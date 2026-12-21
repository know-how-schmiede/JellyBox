"""Keep the newest four local JellyBox test images; preserve their build records."""

import argparse
import hashlib
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
KEEP_IMAGES = 4


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def regular_file(path, directory):
    # Resolve before unlinking, including Windows junctions and parent links.
    return (path.is_file() and not path.is_symlink()
            and path.resolve() == directory / path.name)


def artifact(directory):
    info_path = directory / "build-info.json"
    source_path = directory / "source-manifest.json"
    sums_path = directory / "SHA256SUMS"
    for path in (info_path, source_path, sums_path):
        if not regular_file(path, directory):
            raise ValueError(f"Missing or linked build record: {path.name}")
    info = json.loads(info_path.read_text(encoding="utf-8"))
    source = json.loads(source_path.read_text(encoding="utf-8"))
    if (info.get("project") != "JellyBox" or info.get("kind") not in ("bootstrap-only", "jellybox-client")
            or info.get("schema_version") != 1):
        raise ValueError("Not a JellyBox image artifact")
    version = info.get("project_version", "")
    fingerprint = info.get("source_sha256", "")
    if (not re.fullmatch(r"\d+\.\d+\.\d+", version)
            or not re.fullmatch(r"[0-9a-f]{64}", fingerprint)
            or source.get("source_sha256") != fingerprint):
        raise ValueError("Invalid version or source record")
    suffix = "bootstrap" if info["kind"] == "bootstrap-only" else "client"
    expected_name = f"jellybox-{version}-{fingerprint[:12]}-arm64-{suffix}.img.xz"
    if info.get("image") != expected_name:
        raise ValueError("Unexpected image filename")
    image = directory / expected_name
    if not image.exists() and not image.is_symlink():
        return None  # Records retained after an earlier cleanup.
    if (not regular_file(image, directory)
            or type(info.get("download_size")) is not int
            or info["download_size"] <= 0
            or image.stat().st_size != info["download_size"]):
        raise ValueError("Linked image or image size mismatch")
    sums = {}
    for line in sums_path.read_text(encoding="ascii").splitlines():
        digest, name = line.split("  ", 1)
        if name in sums or not re.fullmatch(r"[0-9a-f]{64}", digest):
            raise ValueError("Invalid checksum record")
        sums[name] = digest
    if (sums.get(expected_name) != info.get("download_sha256")
            or not re.fullmatch(r"[0-9a-f]{64}", info.get("download_sha256", ""))
            or sums.get(info_path.name) != sha256(info_path)
            or sums.get(source_path.name) != sha256(source_path)):
        raise ValueError("Build record checksum mismatch")
    if "source_archive" in info:
        archive = directory / "source.tar.gz"
        if (info["source_archive"] != archive.name or not regular_file(archive, directory)
                or sums.get(archive.name) != sha256(archive)):
            raise ValueError("Source archive missing or checksum mismatch")
    return {"image": image, "sha256": info["download_sha256"],
            "size": info["download_size"], "completed": info_path.stat().st_mtime_ns}


def prune(root, *, apply=False, protect=None):
    root = root.resolve(strict=True)
    build_dir = root / ".build"
    report = {"kept": [], "candidates": [], "deleted": [], "skipped": [], "bytes": 0}
    if not build_dir.exists() and not build_dir.is_symlink():
        return report
    if build_dir.is_symlink() or build_dir.resolve() != build_dir or not build_dir.is_dir():
        raise ValueError(".build must be a real directory inside the project")
    artifacts = []
    for directory in sorted(build_dir.iterdir()):
        if directory.is_symlink() or directory.resolve() != directory:
            report["skipped"].append(str(directory))
            continue
        if not directory.is_dir() or not (directory / "build-info.json").exists():
            continue
        try:
            item = artifact(directory)
            if item:
                artifacts.append(item)
        except (OSError, ValueError, TypeError, AttributeError) as error:
            report["skipped"].append(f"{directory}: {error}")
    protect = protect.resolve() if protect else None
    artifacts.sort(key=lambda item: (
        item["image"].parent == protect, item["completed"], str(item["image"])
    ), reverse=True)
    report["kept"] = [str(item["image"]) for item in artifacts[:KEEP_IMAGES]]
    for item in artifacts[KEEP_IMAGES:]:
        image = item["image"]
        # Revalidate the exact file and records immediately before deletion.
        try:
            current = artifact(image.parent)
            if current != item or sha256(image) != item["sha256"]:
                raise ValueError("Image changed or checksum mismatch")
            report["candidates"].append(str(image))
            report["bytes"] += item["size"]
            if apply:
                image.unlink()
                report["deleted"].append(str(image))
        except (OSError, ValueError, TypeError, AttributeError) as error:
            report["skipped"].append(f"{image}: {error}")
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--apply", action="store_true", help="Delete listed old image files")
    args = parser.parse_args()
    try:
        print(json.dumps(prune(args.root, apply=args.apply), indent=2))
    except (OSError, ValueError) as error:
        parser.exit(1, f"Image cleanup failed: {error}\n")


if __name__ == "__main__":
    main()
