#!/usr/bin/env python3
"""Pin main/tag inputs and publish verified assets without replacing a release."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import urllib.error
import urllib.parse
import urllib.request

from build_test_image import ROOT, project_version, sha256
from classify_changes import changed_files, documentation_only


def git(*args):
    return subprocess.check_output(["git", "-C", str(ROOT), *args], text=True).strip()


def resolve(event, ref, release_tag="", check_remote=False):
    commit = git("rev-parse", "HEAD")
    version = project_version(ROOT)
    if event == "pull_request":
        publish = False
    elif event == "workflow_dispatch":
        if ref not in ("refs/heads/main", "refs/heads/dev"):
            raise ValueError("Manual images require main or dev")
        branch = ref.removeprefix("refs/heads/")
        if commit != git("rev-parse", f"origin/{branch}"):
            raise ValueError("Manual images must use the current selected branch checkout")
        publish = branch == "main"
    elif event == "release":
        if release_tag != f"v{version}":
            raise ValueError("Release tag and central project version differ")
        if commit != git("rev-parse", f"refs/tags/{release_tag}^{{commit}}"):
            raise ValueError("Release checkout does not match the tag")
        if subprocess.run(["git", "-C", str(ROOT), "merge-base", "--is-ancestor",
                           commit, "origin/main"], check=False).returncode:
            raise ValueError("Release commit must already be integrated into main")
        publish = True
    else:
        raise ValueError("Unsupported workflow event")
    build = True
    if event == "pull_request" and os.environ.get("PR_BASE"):
        build = any(not documentation_only(path) for path in
                    changed_files(os.environ["PR_BASE"], commit))
    if publish and check_remote:
        completed = completed_release("v" + version, version, commit)
        if completed:
            build = False
            print(f"Complete matching release already exists: {completed}")
            if os.environ.get("GITHUB_STEP_SUMMARY"):
                with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as summary:
                    summary.write(f"Unveränderter Stand bereits vollständig veröffentlicht: [Download]({completed}). Kein Neubau.\n")
    return {"commit": commit, "version": version, "publish": str(publish).lower(),
            "build": str(build).lower()}


def api(route, method="GET", body=None, raw=None, content_type="application/json"):
    repo = os.environ["GITHUB_REPOSITORY"]
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repo):
        raise ValueError("Invalid repository")
    url = route if route.startswith("https://uploads.github.com/") else (
        f"https://api.github.com/repos/{repo}{route}")
    request = urllib.request.Request(url, method=method,
        data=raw if raw is not None else (json.dumps(body).encode() if body is not None else None),
        headers={"Authorization": "Bearer " + os.environ["GH_TOKEN"],
                 "Accept": "application/vnd.github+json", "X-GitHub-Api-Version": "2022-11-28",
                 "Content-Type": content_type, "User-Agent": "JellyBox-release-image"})
    with urllib.request.urlopen(request, timeout=600) as response:
        data = response.read()
        return json.loads(data) if data else None


def release_for(tag):
    try:
        return api("/releases/tags/" + urllib.parse.quote(tag, safe=""))
    except urllib.error.HTTPError as error:
        if error.code != 404:
            raise
        # The tag endpoint can omit drafts. Recover our pinned draft after an
        # interrupted upload instead of accidentally creating another release.
        for page in range(1, 101):
            entries = api(f"/releases?per_page=100&page={page}")
            matches = [entry for entry in entries if entry["tag_name"] == tag]
            if len(matches) > 1:
                raise ValueError("Multiple existing releases use this tag")
            if matches:
                return matches[0]
            if len(entries) < 100:
                return None
        raise ValueError("Release listing exceeded the supported page limit")


def validate_release_source(release, tag, commit):
    result = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--verify",
                             f"refs/tags/{tag}^{{commit}}"], capture_output=True, text=True)
    if result.returncode == 0:
        if result.stdout.strip() != commit:
            raise ValueError("Existing tag points to another source commit")
    elif not release["draft"] or release.get("target_commitish") != commit:
        raise ValueError("Existing draft has no matching pinned source commit")


def completed_release(tag, version, commit):
    """A complete unchanged rerun succeeds without rebuilding mutable APT inputs."""
    release = release_for(tag)
    if not release:
        return None
    validate_release_source(release, tag, commit)
    if release["draft"]:
        return None
    assets = {asset["name"]: asset for asset in api(f"/releases/{release['id']}/assets?per_page=100")}
    if not {"SHA256SUMS", "build-info.json"} <= set(assets):
        return None
    payloads = {}
    for name in ("SHA256SUMS", "build-info.json"):
        asset = assets[name]
        expected = (f"https://github.com/{os.environ['GITHUB_REPOSITORY']}/releases/download/"
                    f"{tag}/{name}")
        if asset["browser_download_url"] != expected or asset["size"] > 1024**2:
            raise ValueError("Invalid existing release metadata asset")
        with urllib.request.urlopen(expected, timeout=60) as response:
            data = response.read(1024**2 + 1)
        if (len(data) != asset["size"]
                or asset.get("digest") != "sha256:" + hashlib.sha256(data).hexdigest()):
            raise ValueError("Existing release metadata checksum mismatch")
        payloads[name] = data
    info = json.loads(payloads["build-info.json"])
    if (info.get("project_version") != version or info.get("git_commit") != commit
            or info.get("kind") != "jellybox-client" or info.get("git_dirty") is not False):
        raise ValueError("Existing release build record differs from the requested source")
    expected_names = set()
    for line in payloads["SHA256SUMS"].decode("ascii").splitlines():
        digest, name = line.split("  ", 1)
        if (not re.fullmatch(r"[0-9a-f]{64}", digest)
                or not re.fullmatch(r"[A-Za-z0-9_.-]+", name) or name in expected_names):
            raise ValueError("Invalid existing release checksum manifest")
        expected_names.add(name)
        if name not in assets or assets[name].get("digest") != "sha256:" + digest:
            return None
    if not {"build-info.json", "source.tar.gz", "source-manifest.json", info["image"]} <= expected_names:
        return None
    if assets[info["image"]]["size"] != info["download_size"]:
        return None
    return release["html_url"]


def verified_assets(folder):
    if folder.is_symlink() or not folder.is_dir():
        raise ValueError("Expected an artifact directory")
    sums = folder / "SHA256SUMS"
    entries = {}
    for line in sums.read_text(encoding="ascii").splitlines():
        digest, name = line.split("  ", 1)
        if (not re.fullmatch(r"[0-9a-f]{64}", digest)
                or not re.fullmatch(r"[A-Za-z0-9_.-]+", name)
                or name in entries or name == "SHA256SUMS"):
            raise ValueError("Invalid or duplicated checksum entry")
        path = folder / name
        if path.is_symlink() or not path.is_file() or sha256(path) != digest:
            raise ValueError(f"Artifact checksum mismatch: {name}")
        entries[name] = digest
    if {p.name for p in folder.iterdir()} != set(entries) | {"SHA256SUMS"}:
        raise ValueError("Artifact has missing or unrecorded files")
    entries["SHA256SUMS"] = sha256(sums)
    info = json.loads((folder / "build-info.json").read_text())
    if info.get("local_test_personalization"):
        raise ValueError("Locally personalized test images must not be published")
    if (info.get("kind") != "jellybox-client" or info.get("git_dirty") is not False
            or info.get("contains_jellybox_app") is not True
            or info.get("image") not in entries
            or entries[info["image"]] != info.get("download_sha256")
            or (folder / info["image"]).stat().st_size != info.get("download_size")):
        raise ValueError("Invalid client image build record")
    return info, entries


def existing_asset_matches(asset, path, digest):
    """GitHub's recorded upload digest avoids downloading a large image again."""
    return (asset.get("size") == path.stat().st_size
            and asset.get("digest") == "sha256:" + digest)


def publish(folder, prerelease=True):
    info, entries = verified_assets(folder)
    version, commit = info["project_version"], info["git_commit"]
    if version != project_version(ROOT) or commit != git("rev-parse", "HEAD"):
        raise ValueError("Publication checkout and artifact must match exactly")
    tag = "v" + version
    release = release_for(tag)
    if release:
        validate_release_source(release, tag, commit)
    else:
        # A conflicting tag can exist without a release. Never move it.
        found = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--verify",
                                f"refs/tags/{tag}^{{commit}}"], capture_output=True, text=True)
        if found.returncode == 0 and found.stdout.strip() != commit:
            raise ValueError("Existing tag points to another commit")
        release = api("/releases", "POST", {
            "tag_name": tag, "target_commitish": commit, "name": f"JellyBox {tag} – SD-Image-Test",
            "draft": True, "prerelease": prerelease,
            "body": (f"Vollständiges ARM64-SD-Image mit JellyBox, Laufzeitpaketen und Autostart.\n\n"
                     f"Quelle: `{commit}` (main). Version: `{version}`.\n\n"
                     "Nativ auf einem ARM64-GitHub-Runner gebaut; Formatierung, Clippy, Rust-Tests, "
                     "Image-Dateisystem, Bibliotheken und Prüfsummen geprüft. Der erste Start auf "
                     "einem zweiten Raspberry Pi und dessen Bild/Ton/CEC sind noch zu prüfen.\n\n"
                     "Anleitung: INSTALLATION.md. Image, build-info.json und New-ImagerManifest.ps1 "
                     "in denselben Ordner herunterladen. Das feste App-Konto jellybox/UID 1000 "
                     "hat ein gesperrtes Passwort und keinen SSH-Zugang. SSH ist standardmäßig aus; "
                     "Imager kann Netzwerk und einen getrennten optionalen Wartungsnutzer einrichten. "
                     "Keine privaten Zugangsdaten enthalten. Manuelles Ausschalten ist im Image "
                     "vorbereitet; automatischer Full Shutdown bleibt gesperrt. Die enthaltenen "
                     "Testbild-Clips sind stumm. SHA256SUMS enthält die Prüfsummen.\n")})
    assets = api(f"/releases/{release['id']}/assets?per_page=100")
    known = {asset["name"]: asset for asset in assets}
    # Validate every existing asset before the first mutation. No clobber/delete API.
    for name in set(known) & set(entries):
        if not existing_asset_matches(known[name], folder / name, entries[name]):
            raise ValueError(f"Existing asset differs: {name}; rerun the original publish job")
    for name in sorted(entries):
        if name in known:
            print(f"Already uploaded, matching digest: {name}", flush=True)
            continue
        path = folder / name
        # GitHub's upload endpoint needs Content-Length. A bytes body is bounded by
        # the release asset limit; the runner has enough RAM for this compressed image.
        if path.stat().st_size >= 2 * 1024**3:
            raise ValueError("Release asset exceeds the supported 2 GiB limit")
        endpoint = release["upload_url"].split("{", 1)[0] + "?name=" + urllib.parse.quote(name)
        uploaded = api(endpoint, "POST", raw=path.read_bytes(), content_type="application/octet-stream")
        if not existing_asset_matches(uploaded, path, entries[name]):
            raise ValueError(f"Uploaded asset verification failed: {name}")
        print(f"Uploaded and verified: {name}", flush=True)
    if release["draft"]:
        release = api(f"/releases/{release['id']}", "PATCH", {"draft": False})
    print(release["html_url"], flush=True)
    return release["html_url"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("resolve")
    publish_args = sub.add_parser("publish")
    publish_args.add_argument("--directory", type=Path, required=True)
    args = parser.parse_args()
    if args.command == "resolve":
        values = resolve(os.environ["GITHUB_EVENT_NAME"], os.environ["GITHUB_REF"],
                         os.environ.get("RELEASE_TAG", ""), check_remote=True)
        print(json.dumps(values))
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            for key, value in values.items():
                output.write(f"{key}={value}\n")
    else:
        url = publish(args.directory)
        if os.environ.get("GITHUB_STEP_SUMMARY"):
            with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as output:
                output.write(f"[SD-Image und Prüfsummen herunterladen]({url})\n")


if __name__ == "__main__":
    main()
