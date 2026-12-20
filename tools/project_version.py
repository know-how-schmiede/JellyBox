#!/usr/bin/env python3
"""Check or prepare the shared version and its associated timeline entry."""

import argparse
from contextlib import contextmanager
from datetime import datetime
import os
from pathlib import Path
import re
import stat
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parent.parent
SEMVER = r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)"
FILES = ("version.md", "Cargo.toml", "Cargo.lock", "Timeline.md")
LOCK = ".version-update.lock"


class VersionError(ValueError):
    pass


def read_files(root):
    result = {}
    for name in FILES:
        path = root / name
        if path.is_symlink():
            raise VersionError(f"Refusing linked version file: {name}")
        result[name] = path.read_text(encoding="utf-8-sig")
    return result


def central_version(text):
    candidates = [line for line in text.splitlines() if line.startswith("Projektversion:")]
    if len(candidates) != 1:
        raise VersionError("version.md must contain exactly one Projektversion line")
    match = re.fullmatch(rf"Projektversion: `({SEMVER})`", candidates[0])
    if not match:
        raise VersionError("Invalid Projektversion in version.md")
    return match[1]


def validate(files):
    version = central_version(files["version.md"])
    manifest = tomllib.loads(files["Cargo.toml"])
    package = manifest.get("package", {})
    if package.get("name") != "jellybox" or package.get("version") != version:
        raise VersionError("Cargo.toml package version differs from version.md")
    packages = [item for item in tomllib.loads(files["Cargo.lock"]).get("package", [])
                if item.get("name") == "jellybox"]
    if len(packages) != 1 or packages[0].get("version") != version:
        raise VersionError("Cargo.lock jellybox version differs from version.md")
    return version


def check(root=ROOT):
    if (root / LOCK).exists():
        raise VersionError("Version update in progress; check again after it completes")
    return validate(read_files(root))


def replace_package_version(text, version, lockfile=False):
    header = "[[package]]" if lockfile else "[package]"
    lines = text.splitlines(keepends=True)
    section = False
    found = 0
    for index, line in enumerate(lines):
        if line.strip().startswith("["):
            section = line.strip() == header
            if lockfile and section:
                block = "".join(lines[index + 1:]).split("[[package]]", 1)[0]
                section = bool(re.search(r'^name\s*=\s*"jellybox"\s*$', block, re.M))
        if section and re.match(r"^version\s*=", line):
            lines[index] = f'version = "{version}"\n'
            found += 1
    if found != 1:
        raise VersionError("Expected one literal jellybox package version")
    return "".join(lines)


@contextmanager
def update_lock(root):
    path = root / LOCK
    try:
        handle = path.open("x", encoding="ascii")
    except FileExistsError as error:
        raise VersionError("Another version update owns the lock") from error
    try:
        with handle:
            handle.write(f"{os.getpid()}\n")
        yield
    finally:
        path.unlink()


def write_transaction(root, changes):
    """Stage all outputs first; restore replaced files if a replacement fails."""
    staged = {}
    backups = {}
    committed = []
    try:
        for name, text in changes.items():
            target = root / name
            for collection, data in ((staged, text.encode("utf-8")),
                                     (backups, target.read_bytes())):
                descriptor, temporary = tempfile.mkstemp(prefix=".jellybox-version-", dir=root)
                collection[name] = Path(temporary)
                with os.fdopen(descriptor, "wb") as handle:
                    handle.write(data)
                    handle.flush()
                    os.fsync(handle.fileno())
                os.chmod(temporary, stat.S_IMODE(target.stat().st_mode))
        for name, temporary in staged.items():
            os.replace(temporary, root / name)
            committed.append(name)
    except BaseException:
        for name in reversed(committed):
            os.replace(backups[name], root / name)
        raise
    finally:
        for path in (*staged.values(), *backups.values()):
            path.unlink(missing_ok=True)


def sync(root=ROOT):
    with update_lock(root):
        files = read_files(root)
        version = central_version(files["version.md"])
        changed = dict(files)
        changed["Cargo.toml"] = replace_package_version(files["Cargo.toml"], version)
        changed["Cargo.lock"] = replace_package_version(files["Cargo.lock"], version, True)
        validate(changed)
        write_transaction(root, {name: text for name, text in changed.items() if text != files[name]})
        return version


def prepare(root=ROOT, *, change_id, summary, source, checks, installation, open_tests,
            bump="patch", amend=False, timestamp=None):
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,63}", change_id):
        raise VersionError("Use a short lowercase change ID")
    fields = [summary, source, checks, installation, open_tests]
    if any(not value.strip() or "\n" in value or "\r" in value or "<!--" in value
           for value in fields):
        raise VersionError("Timeline fields must be nonempty single lines")
    with update_lock(root):
        files = read_files(root)
        current = validate(files)
        timeline = files["Timeline.md"]
        pattern = rf"<!-- jellybox-change:{re.escape(change_id)} version=({SEMVER}) -->\n(.*?)<!-- /jellybox-change:{re.escape(change_id)} -->\n"
        matches = list(re.finditer(pattern, timeline, re.S))
        if len(matches) > 1:
            raise VersionError("Duplicate change ID in Timeline.md")
        previous = matches[0] if matches else None
        if previous:
            version = previous[1]
            if version != current:
                raise VersionError("Cannot amend an older completed version")
            heading = previous[2].splitlines()[0]
            stamp = heading.removeprefix("## ").split(" · Version ", 1)[0]
        else:
            major, minor, patch = map(int, current.split("."))
            version = {"patch": f"{major}.{minor}.{patch + 1}",
                       "minor": f"{major}.{minor + 1}.0",
                       "major": f"{major + 1}.0.0"}[bump]
            stamp = timestamp or datetime.now().astimezone().isoformat(timespec="seconds")
            if "\n" in stamp or "\r" in stamp:
                raise VersionError("Invalid timeline timestamp")
        block = (
            f"<!-- jellybox-change:{change_id} version={version} -->\n"
            f"## {stamp} · Version {version} · {summary}\n\n"
            f"- **Änderung:** {summary}\n"
            f"- **Quellstand:** {source}\n"
            f"- **Prüfungen:** {checks}\n"
            f"- **Übertragung/Installation:** {installation}\n"
            f"- **Offene Nachtests:** {open_tests}\n\n"
            f"<!-- /jellybox-change:{change_id} -->\n"
        )
        if previous:
            if previous[0] == block:
                return version
            if not amend:
                raise VersionError("Change already prepared; use --amend to update its open entry")
            timeline = timeline[:previous.start()] + block + timeline[previous.end():]
        else:
            first = re.search(r"^(?:## |<!-- jellybox-change:)", timeline, re.M)
            position = first.start() if first else len(timeline)
            timeline = timeline[:position] + block + "\n" + timeline[position:]
        changed = dict(files)
        changed["version.md"] = re.sub(r"^Projektversion: `[^`]+`$", f"Projektversion: `{version}`", files["version.md"], flags=re.M)
        changed["Cargo.toml"] = replace_package_version(files["Cargo.toml"], version)
        changed["Cargo.lock"] = replace_package_version(files["Cargo.lock"], version, True)
        changed["Timeline.md"] = timeline
        validate(changed)
        write_transaction(root, {name: text for name, text in changed.items() if text != files[name]})
        return version


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("check", help="read-only consistency check")
    commands.add_parser("sync", help="explicitly repair Cargo derivatives from version.md")
    change = commands.add_parser("prepare", help="prepare one named change; never run from CI")
    change.add_argument("--change-id", required=True)
    change.add_argument("--bump", choices=("patch", "minor", "major"), default="patch")
    change.add_argument("--summary", required=True)
    change.add_argument("--source", required=True)
    change.add_argument("--checks", required=True)
    change.add_argument("--installation", required=True)
    change.add_argument("--open-tests", required=True)
    change.add_argument("--amend", action="store_true")
    args = vars(parser.parse_args())
    command = args.pop("command")
    try:
        version = {"check": check, "sync": sync, "prepare": prepare}[command](**args)
    except (OSError, ValueError) as error:
        parser.exit(1, f"Version check/update failed: {error}\n")
    print(f"JellyBox version: {version}")


if __name__ == "__main__":
    main()
