#!/usr/bin/env python3
"""Run Cargo only after the central version and lockfile pass a read-only check."""

from pathlib import Path
import subprocess
import sys

from project_version import check


def main():
    root = Path(__file__).resolve().parent.parent
    try:
        check(root)
    except (OSError, ValueError) as error:
        print(f"Cargo blocked by version check: {error}", file=sys.stderr)
        return 1
    if len(sys.argv) < 2:
        print("Usage: python3 tools/cargo.py <cargo arguments>", file=sys.stderr)
        return 2
    return subprocess.call(["cargo", *sys.argv[1:]], cwd=root)


if __name__ == "__main__":
    sys.exit(main())
