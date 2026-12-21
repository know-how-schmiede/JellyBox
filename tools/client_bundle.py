#!/usr/bin/env python3
"""Record the native CI binary and synthetic media, without local device data."""

import json
from pathlib import Path
import platform
import subprocess

from build_test_image import ROOT, project_version, sha256, source_manifest, write_json


def main():
    folder = ROOT / ".build/client"
    source = source_manifest(ROOT)
    if source["git_dirty"]:
        raise ValueError("A client release bundle requires a clean checkout")
    if platform.machine() != "aarch64":
        raise ValueError("Native ARM64 build required")
    binary = folder / "jellybox"
    expected = f"JellyBox – Version {project_version(ROOT)}"
    actual = subprocess.check_output([binary, "--version"], text=True).strip()
    if actual != expected:
        raise ValueError(f"Binary version mismatch: {actual!r}")
    write_json(folder / "BUILD.json", {
        "schema_version": 1, "project_version": project_version(ROOT),
        "git_commit": source["git_commit"], "source_sha256": source["source_sha256"],
        "architecture": "aarch64", "binary_sha256": sha256(binary),
        "media": {p.name: sha256(p) for p in sorted((folder / "media").iterdir())},
        "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip(),
        "checks": ["fmt", "clippy-core", "test-core", "clippy-gui", "test-gui"],
        "hardware_tested": False,
    })
    print(json.dumps({"binary_version": actual, "git_commit": source["git_commit"]}))


if __name__ == "__main__":
    main()
