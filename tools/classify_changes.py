#!/usr/bin/env python3
"""Classify a complete push range. Unknown files remain build/release relevant."""

import argparse
import json
import os
from pathlib import PurePosixPath
import re
import subprocess


def documentation_only(path):
    parts = PurePosixPath(path).parts
    if not parts or ".." in parts:
        return False
    markdown = path.lower().endswith(".md") and (
        len(parts) == 1 or parts[0] == "docs"
    )
    screenshot = (
        len(parts) >= 3
        and parts[:2] == ("docs", "screenshots")
        and PurePosixPath(path).suffix.lower() in (".png", ".jpg", ".jpeg", ".webp")
    )
    return markdown or screenshot


def changed_files(before, after):
    if not all(re.fullmatch(r"[0-9a-f]{40,64}", ref) for ref in (before, after)):
        raise ValueError("Two complete commit IDs are required")
    if set(after) == {"0"}:
        raise ValueError("Deleted branch has no buildable commit")
    if set(before) == {"0"}:
        args = ["ls-tree", "-r", "--name-only", "-z", after]
    else:
        args = ["diff", "--name-only", "--no-renames", "-z", before, after]
    raw = subprocess.check_output(["git", *args])
    return [os.fsdecode(name) for name in raw.split(b"\0") if name]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--before", required=True)
    parser.add_argument("--after", required=True)
    args = parser.parse_args()
    try:
        paths = changed_files(args.before, args.after)
        relevant = [path for path in paths if not documentation_only(path)]
    except (ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Unable to classify changes: {error}\n")
    result = {"build_required": bool(relevant), "relevant_files": relevant}
    print(json.dumps(result, indent=2))
    if os.environ.get("GITHUB_OUTPUT"):
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            output.write(f"build_required={str(bool(relevant)).lower()}\n")


if __name__ == "__main__":
    main()
