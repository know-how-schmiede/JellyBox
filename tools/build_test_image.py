#!/usr/bin/env python3
"""Build a credential-free Pi bootstrap image. Never opens a physical device."""

import argparse
import hashlib
import json
import lzma
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import tarfile
import tempfile
import urllib.request

from prune_test_images import prune

ROOT = Path(__file__).resolve().parents[1]
CHUNK = 1024 * 1024
HDMI_VIDEO = (
    "video=HDMI-A-1:1920x1080M@60",
    "video=HDMI-A-2:1920x1080M@60",
)


def full_hd_cmdline(original):
    """Set both Pi HDMI boot modes while retaining all unrelated arguments."""
    lines = original.decode("ascii").splitlines()
    if (len(lines) != 1 or not lines[0].strip()
            or any(ord(char) < 32 and char != "\t" for char in lines[0])):
        raise ValueError("cmdline.txt must contain exactly one nonempty command line")
    arguments = [
        arg for arg in lines[0].split()
        if not arg.startswith(("video=HDMI-A-1:", "video=HDMI-A-2:"))
    ]
    return (" ".join([*arguments, *HDMI_VIDEO]) + "\n").encode("ascii")


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def project_version(root):
    text = (root / "version.md").read_text(encoding="utf-8")
    lines = re.findall(r"^Projektversion:.*$", text, re.MULTILINE)
    if len(lines) != 1 or not re.fullmatch(
        r"Projektversion: `(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)`", lines[0]
    ):
        raise ValueError("version.md: exactly one valid Projektversion field required")
    return lines[0].split("`")[1]


def git(root, *args):
    return subprocess.check_output(["git", "-C", str(root), *args])


def source_manifest(root):
    paths = git(root, "ls-files", "--cached", "--others", "--exclude-standard", "-z")
    files = []
    for raw in sorted(set(paths.split(b"\0")) - {b""}):
        name = os.fsdecode(raw)
        path = root / name
        if path.is_symlink():
            raise ValueError(f"Source symlinks are not supported: {name}")
        files.append({"path": name, "sha256": sha256(path) if path.is_file() else None})
    encoded = json.dumps(files, sort_keys=True, separators=(",", ":")).encode()
    return {
        "git_commit": git(root, "rev-parse", "HEAD").decode().strip(),
        "git_dirty": bool(git(root, "status", "--porcelain")),
        "source_sha256": hashlib.sha256(encoded).hexdigest(),
        "files": files,
    }


def load_recipe(path):
    recipe = json.loads(path.read_text(encoding="utf-8"))
    if (recipe["schema_version"] != 1 or recipe["architecture"] != "arm64"
            or recipe["init_format"] != "cloudinit-rpi"):
        raise ValueError("Unsupported image recipe")
    if not recipe["url"].startswith("https://downloads.raspberrypi.com/"):
        raise ValueError("Only the official HTTPS image host is supported")
    for key in ("download_sha256", "extract_sha256"):
        if not re.fullmatch(r"[0-9a-f]{64}", recipe[key]):
            raise ValueError(f"Invalid {key}")
    for key in ("download_size", "extract_size"):
        if type(recipe[key]) is not int or recipe[key] <= 0:
            raise ValueError(f"Invalid {key}")
    return recipe


def checked_base(recipe, cache, supplied=None):
    if supplied:
        path = supplied.resolve(strict=True)
    else:
        cache.mkdir(parents=True, exist_ok=True)
        path = cache / (recipe["download_sha256"] + ".img.xz")
        if not path.exists():
            print(f"Downloading {recipe['url']}", flush=True)
            with tempfile.NamedTemporaryFile(dir=cache, delete=False) as stream:
                temporary = Path(stream.name)
                try:
                    with urllib.request.urlopen(recipe["url"], timeout=120) as response:
                        size = 0
                        while block := response.read(CHUNK):
                            size += len(block)
                            if size > recipe["download_size"]:
                                raise ValueError("Download larger than pinned size")
                            stream.write(block)
                    stream.close()
                    verify_download(temporary, recipe)
                    temporary.rename(path)
                finally:
                    temporary.unlink(missing_ok=True)
    verify_download(path, recipe)
    return path


def verify_download(path, recipe):
    if path.stat().st_size != recipe["download_size"]:
        raise ValueError("Base download size mismatch")
    if sha256(path) != recipe["download_sha256"]:
        raise ValueError("Base download SHA256 mismatch")


def extract_base(base, image, recipe):
    digest = hashlib.sha256()
    size = 0
    with lzma.open(base, "rb") as source, image.open("xb") as target:
        while block := source.read(CHUNK):
            size += len(block)
            if size > recipe["extract_size"]:
                raise ValueError("Extracted image larger than pinned size")
            digest.update(block)
            target.write(block)
    if size != recipe["extract_size"] or digest.hexdigest() != recipe["extract_sha256"]:
        raise ValueError("Extracted base size/SHA256 mismatch")


def boot_offset(image):
    with image.open("rb") as stream:
        mbr = stream.read(512)
    if len(mbr) != 512 or mbr[510:] != b"\x55\xaa":
        raise ValueError("Missing MBR signature")
    entry = mbr[446:462]
    start, sectors = struct.unpack_from("<II", entry, 8)
    if (entry[4] not in (0x06, 0x0B, 0x0C, 0x0E) or start < 1
            or sectors < 1 or (start + sectors) * 512 > image.stat().st_size):
        raise ValueError("First partition is not an in-bounds FAT boot partition")
    return start * 512


def mtool(command, image, offset, *args, **kwargs):
    return subprocess.run(
        [command, "-i", f"{image}@@{offset}", *map(str, args)],
        check=True, **kwargs,
    )


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def write_checksums(directory):
    entries = []
    for path in sorted(directory.iterdir()):
        if path.name == "SHA256SUMS":
            continue
        if path.is_symlink() or not path.is_file():
            raise ValueError(f"Expected a regular release asset: {path.name}")
        entries.append(f"{sha256(path)}  {path.name}\n")
    (directory / "SHA256SUMS").write_text("".join(entries), encoding="ascii", newline="\n")


def build(root, recipe_path, output, cache, base=None):
    root = root.resolve(strict=True)
    output = output.resolve()
    cache = cache.resolve()
    # Output and cache must stay outside the source file set used for provenance.
    for path in (output, cache):
        if not path.is_relative_to(root / ".build") and not path.is_relative_to(root / ".cache"):
            raise ValueError("Output/cache must be beneath repository .build or .cache")
    if output.exists():
        raise ValueError(f"Output already exists; choose a fresh directory: {output}")
    version = project_version(root)
    recipe = load_recipe(recipe_path)
    for tool in ("mcopy", "mtype", "xz"):
        if not shutil.which(tool):
            raise ValueError(f"Missing build tool: {tool}")
    source = source_manifest(root)
    base = checked_base(recipe, cache, base)
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="image-", dir=output.parent) as temp:
        work = Path(temp)
        image = work / "bootstrap.img"
        print("Checking and extracting pinned base image", flush=True)
        extract_base(base, image, recipe)
        offset = boot_offset(image)
        # Refuse the wrong upstream layout rather than applying a legacy firstrun recipe.
        for name in ("config.txt", "user-data", "meta-data", "network-config"):
            mtool("mtype", image, offset, f"::{name}", stdout=subprocess.DEVNULL)
        original_cmdline = mtool("mtype", image, offset, "::cmdline.txt", capture_output=True)
        cmdline = full_hd_cmdline(original_cmdline.stdout)
        cmdline_path = work / "cmdline.txt"
        cmdline_path.write_bytes(cmdline)
        mtool("mcopy", image, offset, "-o", cmdline_path, "::cmdline.txt")
        actual = mtool("mtype", image, offset, "::cmdline.txt", capture_output=True)
        if actual.stdout != cmdline:
            raise ValueError("Embedded HDMI command line verification failed")
        marker = {
            "schema_version": 1,
            "project": "JellyBox",
            "project_version": version,
            "kind": "bootstrap-only",
            "contains_jellybox_app": False,
            "hardware_tested": False,
            "console_video": list(HDMI_VIDEO),
            "git_commit": source["git_commit"],
            "git_dirty": source["git_dirty"],
            "source_sha256": source["source_sha256"],
            "base": recipe,
        }
        marker_path = work / "jellybox-build.json"
        write_json(marker_path, marker)
        mtool("mcopy", image, offset, marker_path, "::jellybox-build.json")
        diagnose = root / "image" / "jellybox-diagnose.sh"
        mtool("mcopy", image, offset, diagnose, "::jellybox-diagnose.sh")
        actual = mtool("mtype", image, offset, "::jellybox-build.json", capture_output=True)
        if json.loads(actual.stdout) != marker:
            raise ValueError("Embedded build marker verification failed")
        actual = mtool("mtype", image, offset, "::jellybox-diagnose.sh", capture_output=True)
        if actual.stdout != diagnose.read_bytes():
            raise ValueError("Embedded diagnostic script verification failed")
        publish = work / "publish"
        publish.mkdir()
        image_name = f"jellybox-{version}-{source['source_sha256'][:12]}-arm64-bootstrap.img.xz"
        image_hash = sha256(image)
        print("Compressing bootstrap image (two threads)", flush=True)
        with (publish / image_name).open("xb") as stream:
            subprocess.run(["xz", "-T2", "-1", "--stdout", str(image)], stdout=stream, check=True)
        build_info = {
            **marker,
            "image": image_name,
            "extract_size": image.stat().st_size,
            "extract_sha256": image_hash,
            "download_size": (publish / image_name).stat().st_size,
            "download_sha256": sha256(publish / image_name),
            "source_archive": "source.tar.gz",
        }
        # A fingerprint alone cannot recover uncommitted build inputs.
        with tarfile.open(publish / "source.tar.gz", "w:gz") as archive:
            for entry in source["files"]:
                if entry["sha256"] is not None:
                    archive.add(root / entry["path"], arcname=entry["path"], recursive=False)
        write_json(publish / "build-info.json", build_info)
        write_json(publish / "source-manifest.json", source)
        write_checksums(publish)
        # Disallow a changing source tree during a long download/build.
        if source_manifest(root) != source:
            raise ValueError("Source tree changed during build; build again from a fixed stand")
        publish.rename(output)
    print(f"Verified bootstrap artifact: {output / image_name}", flush=True)
    # Limit cleanup to completed artifacts immediately below this project's .build.
    if output.parent == root / ".build":
        try:
            report = prune(root, apply=True, protect=output)
            print(f"Image retention: {json.dumps(report)}", flush=True)
        except (OSError, ValueError) as error:
            # A cleanup failure must not invalidate the newly verified artifact.
            print(f"Image cleanup skipped: {error}", flush=True)
    return build_info


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--recipe", type=Path, default=ROOT / "image/base-image.json")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--cache", type=Path, default=ROOT / ".cache/images")
    parser.add_argument("--base", type=Path, help="Use an already downloaded pinned .img.xz")
    args = parser.parse_args()
    try:
        build(args.root, args.recipe, args.output, args.cache, args.base)
    except (OSError, ValueError, subprocess.CalledProcessError, lzma.LZMAError) as error:
        parser.exit(1, f"Image build failed: {error}\n")


if __name__ == "__main__":
    main()
