#!/usr/bin/env python3
"""Assemble a complete ARM64 client image using an owned regular file only."""

import argparse
import json
import os
from pathlib import Path
import platform
import re
import shutil
import struct
import subprocess
import tarfile
import tempfile

from build_test_image import (
    ROOT, HDMI_VIDEO, boot_offset, checked_base, extract_base, full_hd_cmdline,
    load_recipe, project_version, sha256, source_manifest, write_json, write_checksums,
)
from prune_test_images import prune
from poweroff_policy import install as install_poweroff_rule, render as render_poweroff_rule

IMAGE_SIZE = 6 * 1024**3
RUNTIME_PACKAGES = [
    "ca-certificates", "python3", "fonts-dejavu-core", "fontconfig",
    "libinput10", "libxkbcommon0", "libgbm1", "libudev1",
    "gstreamer1.0-tools", "gstreamer1.0-plugins-base", "gstreamer1.0-plugins-good",
    "gstreamer1.0-plugins-bad", "gstreamer1.0-plugins-ugly", "gstreamer1.0-libav",
    "gstreamer1.0-alsa", "v4l-utils", "dbus-user-session", "polkitd",
]


def run(*args, **kwargs):
    print("+", " ".join(map(str, args)), flush=True)
    return subprocess.run(list(map(str, args)), check=True, **kwargs)


def grow_image(image, size=IMAGE_SIZE):
    """Validate the pinned two-partition layout before growing partition two."""
    if image.is_symlink() or not image.is_file():
        raise ValueError("An owned regular image file is required")
    boot = boot_offset(image)
    with image.open("r+b") as stream:
        mbr = bytearray(stream.read(512))
        first = struct.unpack_from("<II", mbr, 446 + 8)
        second = mbr[462:478]
        start, sectors = struct.unpack_from("<II", second, 8)
        if (second[4] != 0x83 or start < first[0] + first[1]
                or sectors < 1 or (start + sectors) * 512 > image.stat().st_size
                or any(mbr[478:510]) or size <= image.stat().st_size
                or size % 512 or size // 512 > 0xFFFFFFFF):
            raise ValueError("Unsupported root partition or target image size")
        struct.pack_into("<I", mbr, 462 + 12, size // 512 - start)
        stream.seek(0)
        stream.write(mbr)
        stream.truncate(size)
    return boot


def check_bundle(bundle, source, version):
    expected = {"BUILD.json", "jellybox", "media"}
    if bundle.is_symlink() or {p.name for p in bundle.iterdir()} != expected:
        raise ValueError("Unexpected client bundle contents")
    info = json.loads((bundle / "BUILD.json").read_text())
    if (info.get("project_version") != version or info.get("architecture") != "aarch64"
            or info.get("git_commit") != source["git_commit"]
            or info.get("source_sha256") != source["source_sha256"]):
        raise ValueError("Client and image must use exactly the same clean source")
    media = bundle / "media"
    if media.is_symlink() or {p.name for p in media.iterdir()} != {
        f"test-{number}.mp4" for number in range(1, 4)
    }:
        raise ValueError("Only the three synthetic diagnostic clips are supported")
    for path in [bundle / "BUILD.json", bundle / "jellybox", *media.iterdir()]:
        if path.is_symlink() or not path.is_file():
            raise ValueError("Bundle links and special files are not allowed")
        expected_hash = (info.get("binary_sha256") if path.name == "jellybox"
                         else info.get("media", {}).get(path.name))
        if path.name != "BUILD.json" and sha256(path) != expected_hash:
            raise ValueError(f"Client bundle checksum mismatch: {path.name}")
    header = (bundle / "jellybox").read_bytes()[:20]
    if len(header) < 20 or header[:6] != b"\x7fELF\x02\x01" or header[18:20] != b"\xb7\x00":
        raise ValueError("Expected a little-endian ARM64 ELF executable")
    return info


def fsck(device):
    result = subprocess.run(["e2fsck", "-pf", str(device)], check=False)
    if result.returncode not in (0, 1):
        raise ValueError(f"Filesystem check failed ({result.returncode}): {device}")


def verify_loop(loop, image):
    if not re.fullmatch(r"/dev/loop\d+", loop):
        raise ValueError("Unexpected loop device name")
    result = run("losetup", "--list", "--json", "--output", "NAME,BACK-FILE",
                 capture_output=True, text=True)
    found = [entry for entry in json.loads(result.stdout)["loopdevices"]
             if entry["name"] == loop]
    if len(found) != 1 or Path(found[0]["back-file"]).resolve() != image:
        raise ValueError("Loop device does not belong to this temporary image")


def copy_file(source, destination, mode=0o644):
    destination.parent.mkdir(parents=True, exist_ok=True)
    if destination.is_symlink():
        raise ValueError(f"Refusing a linked installation target: {destination}")
    shutil.copyfile(source, destination)
    destination.chmod(mode)


def verify_placeholder(mounted):
    """The official image has one locked, nologin pi skeleton for Imager to rename."""
    users = [line.split(":") for line in (mounted / "etc/passwd").read_text().splitlines()]
    ordinary = [user for user in users if 1000 <= int(user[2]) < 60000]
    if (len(ordinary) != 1 or ordinary[0][0] != "pi" or ordinary[0][2] != "1000"
            or ordinary[0][5:] != ["/home/pi", "/usr/sbin/nologin"]):
        raise ValueError("Unexpected configured ordinary account in upstream image")
    shadow = [line.split(":") for line in (mounted / "etc/shadow").read_text().splitlines()]
    pi = [entry for entry in shadow if entry[0] == "pi"]
    if len(pi) != 1 or not pi[0][1].startswith(("!", "*")):
        raise ValueError("The upstream placeholder must be locked")
    home = mounted / "home"
    if {path.name for path in home.iterdir()} != {"pi"} or (home / "pi").is_symlink():
        raise ValueError("Unexpected upstream home directory")
    skeleton = home / "pi"
    if {path.name for path in skeleton.iterdir()} - {".bashrc", ".profile", ".bash_logout"}:
        raise ValueError("Upstream placeholder contains non-skeleton user data")
    if any(path.is_symlink() or not path.is_file() for path in skeleton.iterdir()):
        raise ValueError("Unexpected linked placeholder data")


def prepare_first_boot(mounted):
    """Keep systemd's first-boot condition true for Pi OS host-key generation."""
    unit = mounted / "usr/lib/systemd/system/regenerate_ssh_host_keys.service"
    enabled = mounted / "etc/systemd/system/sysinit.target.wants/regenerate_ssh_host_keys.service"
    if (not unit.is_file() or "ConditionFirstBoot=yes" not in unit.read_text()
            or not enabled.is_symlink()):
        raise ValueError("Expected the enabled Raspberry Pi OS host-key regeneration unit")
    for key in (mounted / "etc/ssh").glob("ssh_host_*_key*"):
        if key.is_symlink() or not key.is_file():
            raise ValueError("Unexpected SSH host-key file")
        key.unlink()
    machine_id = mounted / "etc/machine-id"
    if machine_id.is_symlink():
        raise ValueError("Unexpected machine-id link")
    # An empty file explicitly means NOT first boot to systemd. The native Pi
    # unit uses ConditionFirstBoot=yes and must run before ssh.service.
    machine_id.write_text("uninitialized\n", encoding="ascii")
    dbus_id = mounted / "var/lib/dbus/machine-id"
    if dbus_id.exists() and not dbus_id.is_symlink():
        dbus_id.unlink()


def provision_account(root, mounted):
    """Replace only the verified upstream skeleton; never touch a real device."""
    verify_placeholder(mounted)
    nopass = mounted / "etc/sudoers.d/010_pi-nopasswd"
    if nopass.exists():
        lines = nopass.read_text().splitlines()
        if any(line.strip() and not line.startswith(("#", "pi ")) for line in lines):
            raise ValueError("Unexpected upstream sudo policy")
        nopass.unlink()
    # Complete Pi OS's own rename workflow, including console setup and removal
    # of its temporary SSH rename command. No password is passed to userconf.
    run("chroot", mounted, "/usr/lib/userconf-pi/userconf", "jellybox")
    run("chroot", mounted, "usermod", "-G", "video,render,input,audio", "jellybox")
    (mounted / "home/jellybox").chmod(0o700)
    run("systemctl", "--root", mounted, "mask", "userconfig.service")
    copy_file(root / "image/jellybox-cloud-distro.py",
              mounted / "usr/lib/python3/dist-packages/cloudinit/distros/jellybox.py")
    copy_file(root / "image/jellybox-cloud.cfg", mounted / "etc/cloud/cloud.cfg.d/99_z_jellybox.cfg")
    (mounted / "etc/ssh/sshd_config.d/20-jellybox.conf").write_text("DenyUsers jellybox\n")


def provision(root, bundle, mounted, boot, source, version, work):
    """Install the fixed app account, without device identity or personal sessions."""
    if (mounted / "opt/jellybox").exists():
        raise ValueError("Upstream image already contains JellyBox")
    resolver = mounted / "etc/resolv.conf"
    backup = mounted / "etc/.jellybox-build-resolv.conf"
    policy = mounted / "usr/sbin/policy-rc.d"
    if policy.exists() or policy.is_symlink():
        raise ValueError("Unexpected upstream service-start policy")
    if backup.exists() or backup.is_symlink():
        raise ValueError("Unexpected resolver backup in upstream image")
    resolver.rename(backup)
    try:
        copy_file(Path("/etc/resolv.conf"), resolver)
        policy.write_text("#!/bin/sh\nexit 101\n")
        policy.chmod(0o755)
        env = dict(os.environ, DEBIAN_FRONTEND="noninteractive")
        run("chroot", mounted, "apt-get", "update", env=env)
        run("chroot", mounted, "apt-get", "install", "--no-install-recommends", "-y",
            *RUNTIME_PACKAGES, env=env)
        run("chroot", mounted, "apt-get", "clean")
    finally:
        policy.unlink(missing_ok=True)
        resolver.unlink(missing_ok=True)
        backup.rename(resolver)
    release = mounted / "opt/jellybox/releases" / f"{version}-{source['git_commit'][:12]}"
    copy_file(bundle / "jellybox", release / "jellybox", 0o755)
    copy_file(bundle / "BUILD.json", release / "BUILD.json")
    (mounted / "opt/jellybox/current").symlink_to(f"releases/{release.name}")
    for clip in sorted((bundle / "media").iterdir()):
        copy_file(clip, mounted / "opt/jellybox/media" / clip.name)
    for name in ("jellybox-first-boot.py", "jellybox-session.py"):
        target = "jellybox_session.py" if name == "jellybox-session.py" else name
        copy_file(root / "image" / name, mounted / "usr/lib/jellybox" / target)
    copy_file(root / "tools/poweroff_policy.py", mounted / "usr/lib/jellybox/poweroff_policy.py")
    copy_file(root / "image/jellybox.service", mounted / "usr/lib/systemd/user/jellybox.service")
    for name in ("jellybox-first-boot.service", "jellybox-first-boot.timer"):
        copy_file(root / "image" / name, mounted / "etc/systemd/system" / name)
    run("systemctl", "--root", mounted, "enable", "jellybox-first-boot.timer")
    copy_file(root / "image/jellybox.preset", mounted / "etc/systemd/system-preset/20-jellybox.preset")
    run("chroot", mounted, "systemd-analyze", "verify",
        "/etc/systemd/system/jellybox-first-boot.timer",
        "/etc/systemd/system/jellybox-first-boot.service")
    # An empty public address selects Jellyfin discovery. No account data is embedded.
    write_json(boot / "jellybox-config.json", {"server_url": ""})
    cmdline = boot / "cmdline.txt"
    cmdline.write_bytes(full_hd_cmdline(cmdline.read_bytes()))
    copy_file(root / "image/jellybox-diagnose.sh", boot / "jellybox-diagnose.sh")
    for name in ("config.txt", "user-data", "meta-data", "network-config"):
        if not (boot / name).is_file():
            raise ValueError(f"Missing upstream Imager configuration: {name}")
    (boot / "user-data").write_text(
        "#cloud-config\n# JellyBox is already configured as the application account.\n"
        "# Optional Imager user settings create a separate maintenance account.\n")
    provision_account(root, mounted)
    install_poweroff_rule(mounted / "etc/polkit-1/rules.d/49-jellybox-poweroff.rules",
                          render_poweroff_rule("jellybox"))
    prepare_first_boot(mounted)
    actual = run("chroot", mounted, "/opt/jellybox/current/jellybox", "--version",
                 capture_output=True, text=True).stdout.strip()
    if actual != f"JellyBox – Version {version}":
        raise ValueError(f"Installed application version mismatch: {actual}")
    libraries = run("chroot", mounted, "ldd", "/opt/jellybox/current/jellybox",
                    capture_output=True, text=True).stdout
    if "not found" in libraries:
        raise ValueError(f"Missing client libraries: {libraries}")
    for plugin in ("kmssink", "video4linux2", "avdec_aac", "alsasink", "h264parse"):
        run("chroot", mounted, "gst-inspect-1.0", plugin, stdout=subprocess.DEVNULL)
    packages = run("chroot", mounted, "dpkg-query", "-W",
                   "-f=${Package}\t${Version}\t${Architecture}\n",
                   capture_output=True, text=True).stdout
    return packages


def build(root, bundle, output, cache):
    root = root.resolve(strict=True)
    output = output.resolve()
    cache = cache.resolve()
    bundle = bundle.resolve(strict=True)
    if os.geteuid() != 0 or platform.machine() != "aarch64":
        raise ValueError("Run as root on a native ARM64 Linux build runner")
    for path in (output, cache, bundle):
        if not any(path.is_relative_to(root / name) for name in (".build", ".cache")):
            raise ValueError("Build paths must stay beneath repository .build or .cache")
    if output.exists():
        raise ValueError("Choose a fresh output directory")
    source = source_manifest(root)
    if source["git_dirty"]:
        raise ValueError("Release images require a clean source checkout")
    version = project_version(root)
    client = check_bundle(bundle, source, version)
    recipe = load_recipe(root / "image/base-image.json")
    base = checked_base(recipe, cache)
    output.parent.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="client-image-", dir=output.parent))
    image = work / "client.img"
    mounts = []
    loop = None
    cleaned = False
    try:
        extract_base(base, image, recipe)
        grow_image(image)
        loop = run("losetup", "--find", "--show", "--partscan", image,
                   capture_output=True, text=True).stdout.strip()
        verify_loop(loop, image)
        run("udevadm", "settle", "--timeout=30")
        fsck(loop + "p2")
        run("resize2fs", loop + "p2")
        mounted = work / "root"
        mounted.mkdir()
        run("mount", loop + "p2", mounted)
        mounts.append(mounted)
        boot = mounted / "boot/firmware"
        run("mount", loop + "p1", boot)
        mounts.append(boot)
        for name in ("dev", "proc", "sys"):
            target = mounted / name
            run("mount", "--bind", f"/{name}", target)
            mounts.append(target)
            if name in ("proc", "sys"):
                run("mount", "-o", "remount,bind,ro", target)
        packages = provision(root, bundle, mounted, boot, source, version, work)
        marker = {
            "schema_version": 1, "project": "JellyBox", "project_version": version,
            "kind": "jellybox-client", "contains_jellybox_app": True,
            "hardware_tested": False, "console_video": list(HDMI_VIDEO),
            "git_commit": source["git_commit"], "git_dirty": False,
            "source_sha256": source["source_sha256"], "base": recipe, "client": client,
            "image_user": {"name": "jellybox", "uid": 1000, "home": "/home/jellybox",
                           "password": "locked", "sudo": False, "ssh_default": "disabled"},
            "manual_poweroff": {"user": "jellybox", "scope": "jellybox.service cgroup only",
                                "requires_ssh_setup": False},
        }
        write_json(boot / "jellybox-build.json", marker)
        if sha256(mounted / "opt/jellybox/current/jellybox") != client["binary_sha256"]:
            raise ValueError("Installed binary checksum mismatch")
        while len(mounts) > 1:
            run("umount", mounts[-1])
            mounts.pop()
        from image_boot_smoke import smoke_test
        boot_check = {"without_customization": smoke_test(mounted, work),
                      "optional_maintenance_user": smoke_test(mounted, work, optional_admin=True)}
        if ((mounted / "etc/machine-id").read_text() != "uninitialized\n"
                or list((mounted / "etc/ssh").glob("ssh_host_*_key*"))
                or sha256(mounted / "opt/jellybox/current/jellybox") != client["binary_sha256"]):
            raise ValueError("Cold-boot test modified the production image")
        run("umount", mounts[-1])
        mounts.pop()
        fsck(loop + "p2")
        verify_loop(loop, image)
        run("losetup", "--detach", loop)
        loop = None
        publish = work / "publish"
        publish.mkdir()
        image_name = f"jellybox-{version}-{source['source_sha256'][:12]}-arm64-client.img.xz"
        image_hash = sha256(image)
        with (publish / image_name).open("xb") as stream:
            run("xz", "-T2", "-1", "--stdout", image, stdout=stream)
        info = {
            **marker, "first_boot_test": boot_check, "image": image_name, "extract_size": image.stat().st_size,
            "extract_sha256": image_hash, "download_size": (publish / image_name).stat().st_size,
            "download_sha256": sha256(publish / image_name), "source_archive": "source.tar.gz",
        }
        write_json(publish / "build-info.json", info)
        write_json(publish / "source-manifest.json", source)
        (publish / "runtime-packages.txt").write_text(packages)
        copy_file(root / "tools/New-ImagerManifest.ps1", publish / "New-ImagerManifest.ps1")
        copy_file(root / "docs/IMAGE_INSTALL.md", publish / "INSTALLATION.md")
        with tarfile.open(publish / "source.tar.gz", "w:gz") as archive:
            for entry in source["files"]:
                if entry["sha256"] is not None:
                    archive.add(root / entry["path"], arcname=entry["path"], recursive=False)
        write_checksums(publish)
        if source_manifest(root) != source:
            raise ValueError("Source checkout changed during image assembly")
        publish.rename(output)
        print(f"Verified client image: {output / image_name}", flush=True)
        if output.parent == root / ".build":
            try:
                print(json.dumps(prune(root, apply=True, protect=output)))
            except (OSError, ValueError) as error:
                print(f"Image cleanup skipped: {error}", flush=True)
    finally:
        # Never recursively remove a directory while a host bind mount remains.
        try:
            while mounts:
                run("umount", mounts[-1])
                mounts.pop()
            if loop:
                verify_loop(loop, image)
                run("losetup", "--detach", loop)
            cleaned = True
        finally:
            if cleaned:
                shutil.rmtree(work)
            else:
                print(f"Cleanup incomplete; preserved mount workspace: {work}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bundle", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    build(ROOT, args.bundle, args.output, ROOT / ".cache/images")


if __name__ == "__main__":
    main()
