#!/usr/bin/env python3
"""Add the locally authorized test password to a new copy of a verified image."""

import argparse
import json
import lzma
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import tempfile

from build_client_image import fsck, verify_loop
from build_test_image import ROOT, sha256, write_checksums, write_json
from prune_test_images import artifact, prune


def password_hash(password):
    if not isinstance(password, str) or not password or any(c in password for c in "\r\n\0"):
        raise ValueError("Invalid locally supplied test password")
    result = subprocess.run(["openssl", "passwd", "-6", "-stdin"],
                            input=password + "\n", capture_output=True, text=True, check=True)
    hashed = result.stdout.strip()
    if not re.fullmatch(r"\$6\$[./A-Za-z0-9]{1,16}\$[./A-Za-z0-9]{86}", hashed):
        raise ValueError("Unexpected password-hash format")
    return hashed


def set_shadow(root, hashed):
    account = [line.split(":") for line in (root / "etc/passwd").read_text().splitlines()
               if line.startswith("jellybox:")]
    if (len(account) != 1 or account[0][2] != "1000"
            or account[0][5:] != ["/home/jellybox", "/bin/bash"]):
        raise ValueError("Unexpected fixed image account")
    shadow = root / "etc/shadow"
    if shadow.is_symlink() or not shadow.is_file():
        raise ValueError("Expected a regular shadow file")
    entries = [line.split(":") for line in shadow.read_text().splitlines()]
    matches = [entry for entry in entries if entry[0] == "jellybox"]
    if len(matches) != 1 or not matches[0][1].startswith(("!", "*")):
        raise ValueError("Only the locked, unpersonalized image can be prepared")
    before = shadow.stat()
    matches[0][1] = hashed
    temporary = shadow.with_name(".jellybox-shadow")
    created = False
    try:
        with temporary.open("x", encoding="ascii") as stream:
            created = True
            os.fchmod(stream.fileno(), stat.S_IMODE(before.st_mode))
            os.fchown(stream.fileno(), before.st_uid, before.st_gid)
            stream.write("\n".join(":".join(entry) for entry in entries) + "\n")
            stream.flush()
            os.fsync(stream.fileno())
        temporary.replace(shadow)
    finally:
        if created:
            temporary.unlink(missing_ok=True)


def prepare(directory, output, request_file):
    if os.geteuid() != 0:
        raise ValueError("Run with root privileges for image-file mounts only")
    directory = directory.resolve(strict=True)
    output = output.resolve()
    if (directory.parent != ROOT / ".build" or output.parent != ROOT / ".build"
            or directory.is_symlink() or output.exists()):
        raise ValueError("Use separate, direct .build subdirectories")
    record = artifact(directory)
    if not record or sha256(record["image"]) != record["sha256"]:
        raise ValueError("Input image failed verification")
    info = json.loads((directory / "build-info.json").read_text())
    if info.get("image_user", {}).get("password") != "locked":
        raise ValueError("Expected a fixed-user image without a preset password")
    request = json.loads(request_file.read_text(encoding="utf-8-sig"))
    if (request.get("status") != "next_dev_step_authorized" or request.get("user_name") != "jellybox"
            or request.get("branch") != "dev"):
        raise ValueError("Missing local test-image authorization")
    hashed = password_hash(request.get("requested_test_password"))
    work = Path(tempfile.mkdtemp(prefix="private-test-image-", dir=ROOT / ".build"))
    loop = None
    mounts = []
    try:
        image = work / "client.img"
        with lzma.open(record["image"], "rb") as source, image.open("xb") as target:
            shutil.copyfileobj(source, target)
        if image.stat().st_size != info["extract_size"] or sha256(image) != info["extract_sha256"]:
            raise ValueError("Uncompressed input image failed verification")
        loop = subprocess.check_output(["losetup", "--find", "--show", "--partscan", str(image)],
                                       text=True).strip()
        verify_loop(loop, image)
        subprocess.run(["udevadm", "settle", "--timeout=30"], check=True)
        fsck(loop + "p2")
        mounted = work / "root"
        mounted.mkdir()
        subprocess.run(["mount", loop + "p2", str(mounted)], check=True)
        mounts.append(mounted)
        boot = mounted / "boot/firmware"
        subprocess.run(["mount", loop + "p1", str(boot)], check=True)
        mounts.append(boot)
        marker = json.loads((boot / "jellybox-build.json").read_text())
        if (marker.get("git_commit") != info["git_commit"]
                or marker.get("image_user", {}).get("password") != "locked"
                or (mounted / "etc/machine-id").read_text() != "uninitialized\n"
                or list((mounted / "etc/ssh").glob("ssh_host_*_key*"))):
            raise ValueError("Input image is not an unstarted fixed-user build")
        set_shadow(mounted, hashed)
        marker["image_user"]["password"] = "local-test-preset"
        marker["local_test_personalization"] = True
        write_json(boot / "jellybox-build.json", marker)
        if sha256(mounted / "opt/jellybox/current/jellybox") != info["client"]["binary_sha256"]:
            raise ValueError("Application changed during personalization")
        while mounts:
            subprocess.run(["umount", str(mounts[-1])], check=True)
            mounts.pop()
        fsck(loop + "p2")
        verify_loop(loop, image)
        subprocess.run(["losetup", "--detach", loop], check=True)
        loop = None
        publish = work / "publish"
        publish.mkdir()
        for path in directory.iterdir():
            if path.name not in (info["image"], "build-info.json", "SHA256SUMS"):
                if path.is_symlink() or not path.is_file():
                    raise ValueError("Unexpected input artifact entry")
                shutil.copyfile(path, publish / path.name)
        with (publish / info["image"]).open("xb") as stream:
            subprocess.run(["xz", "-T2", "-1", "--stdout", str(image)], stdout=stream, check=True)
        info.update(marker)
        info.update({"extract_sha256": sha256(image), "download_sha256": sha256(publish / info["image"]),
                     "download_size": (publish / info["image"]).stat().st_size,
                     "personalized_from_download_sha256": record["sha256"],
                     "password_test_scope": "local image-file change; real console login pending"})
        write_json(publish / "build-info.json", info)
        write_checksums(publish)
        publish.rename(output)
        print("Verified local test image:", output / info["image"])
        print(json.dumps(prune(ROOT, apply=True, protect=output)))
    finally:
        # Preserve the workspace if a mount cannot be released.
        while mounts:
            subprocess.run(["umount", str(mounts[-1])], check=True)
            mounts.pop()
        if loop:
            verify_loop(loop, image)
            subprocess.run(["losetup", "--detach", loop], check=True)
        shutil.rmtree(work)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--directory", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--request", type=Path, required=True)
    options = parser.parse_args()
    prepare(options.directory, options.output, options.request)
