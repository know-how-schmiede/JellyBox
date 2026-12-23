"""Client-image validation, configuration boundaries and release safety."""

import importlib.util
import json
from pathlib import Path
import struct
import subprocess
import shutil
import sys
import tempfile
import unittest
from unittest.mock import patch
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import build_client_image as image
import release_image as release
from build_test_image import sha256, write_json, write_checksums

spec = importlib.util.spec_from_file_location("image_session", ROOT / "image/jellybox-session.py")
session = importlib.util.module_from_spec(spec)
spec.loader.exec_module(session)
sys.modules["jellybox_session"] = session
first_spec = importlib.util.spec_from_file_location("image_first_boot", ROOT / "image/jellybox-first-boot.py")
first_boot = importlib.util.module_from_spec(first_spec)
first_spec.loader.exec_module(first_boot)


class ImageValidation(unittest.TestCase):
    def test_device_identity_reset_preserves_native_first_boot_key_generation(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            unit = root / "usr/lib/systemd/system/regenerate_ssh_host_keys.service"
            unit.parent.mkdir(parents=True)
            unit.write_text("[Unit]\nConditionFirstBoot=yes\n[Service]\nExecStart=/usr/bin/ssh-keygen -A\n")
            enabled = root / "etc/systemd/system/sysinit.target.wants" / unit.name
            enabled.parent.mkdir(parents=True)
            enabled.symlink_to("/usr/lib/systemd/system/" + unit.name)
            (root / "etc/ssh").mkdir()
            (root / "etc/ssh/ssh_host_ed25519_key").write_text("disposable fixture")
            (root / "etc/machine-id").write_text("")
            image.prepare_first_boot(root)
            self.assertEqual((root / "etc/machine-id").read_bytes(), b"uninitialized\n")
            self.assertEqual(list((root / "etc/ssh").iterdir()), [])
            image.prepare_first_boot(root)
            enabled.unlink()
            with self.assertRaises(ValueError):
                image.prepare_first_boot(root)

    @unittest.skipUnless(shutil.which("sha256sum"), "GNU checksum verifier required")
    def test_artifact_checksums_pass_external_verifier_without_hashing_themselves(self):
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary)
            (folder / "image.img.xz").write_bytes(b"compressed image fixture")
            (folder / "build-info.json").write_text("{}\n")
            write_checksums(folder)
            original = (folder / "SHA256SUMS").read_bytes()
            write_checksums(folder)
            self.assertEqual((folder / "SHA256SUMS").read_bytes(), original)
            result = subprocess.run(["sha256sum", "--check", "SHA256SUMS"], cwd=folder, capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertNotIn(b"  SHA256SUMS", original)
            (folder / "image.img.xz").write_bytes(b"changed")
            result = subprocess.run(["sha256sum", "--check", "SHA256SUMS"], cwd=folder, capture_output=True)
            self.assertNotEqual(result.returncode, 0)

    def test_only_the_official_locked_placeholder_is_allowed(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "etc").mkdir()
            (root / "home/pi").mkdir(parents=True)
            (root / "etc/passwd").write_text("pi:x:1000:1000::/home/pi:/usr/sbin/nologin\n")
            shadow = root / "etc/shadow"
            shadow.write_text("pi:!:1:0:99999:7:::\n")
            image.verify_placeholder(root)
            (root / "home/pi/.ssh").mkdir()
            with self.assertRaises(ValueError):
                image.verify_placeholder(root)
            (root / "home/pi/.ssh").rmdir()
            shadow.write_text("pi:$6$example:1:0:99999:7:::\n")
            with self.assertRaises(ValueError):
                image.verify_placeholder(root)

    def test_partition_growth_preserves_boot_and_rejects_bad_layout(self):
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "test.img"
            mbr = bytearray(512)
            mbr[510:] = b"\x55\xaa"
            mbr[450] = 0x0C
            struct.pack_into("<II", mbr, 454, 1, 4)
            mbr[466] = 0x83
            struct.pack_into("<II", mbr, 470, 5, 5)
            path.write_bytes(mbr + bytes(512 * 9))
            original_boot = mbr[446:462]
            self.assertEqual(image.grow_image(path, 512 * 20), 512)
            data = path.read_bytes()
            self.assertEqual(data[446:462], original_boot)
            self.assertEqual(struct.unpack_from("<II", data, 470), (5, 15))
            self.assertEqual(len(data), 512 * 20)
            with self.assertRaises(ValueError):
                image.grow_image(path, 512 * 10)
            changed = bytearray(data)
            changed[482] = 0x83  # A third partition must never be overwritten.
            path.write_bytes(changed)
            with self.assertRaises(ValueError):
                image.grow_image(path, 512 * 30)

    def test_bundle_requires_matching_source_binary_and_all_media(self):
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary)
            media = folder / "media"
            media.mkdir()
            elf = bytearray(20)
            elf[:6] = b"\x7fELF\x02\x01"
            elf[18:20] = b"\xb7\x00"
            (folder / "jellybox").write_bytes(elf)
            for number in range(1, 4):
                (media / f"test-{number}.mp4").write_bytes(bytes([number]))
            source = {"git_commit": "a" * 40, "source_sha256": "b" * 64}
            info = {**source, "project_version": "0.1.18", "architecture": "aarch64",
                    "binary_sha256": sha256(folder / "jellybox"),
                    "media": {p.name: sha256(p) for p in media.iterdir()}}
            write_json(folder / "BUILD.json", info)
            self.assertEqual(image.check_bundle(folder, source, "0.1.18"), info)
            with self.assertRaises(ValueError):
                image.check_bundle(folder, {**source, "git_commit": "c" * 40}, "0.1.18")
            (media / "test-1.mp4").write_text("changed")
            with self.assertRaises(ValueError):
                image.check_bundle(folder, source, "0.1.18")

    def test_loop_ownership_is_checked_before_detach(self):
        response = type("Result", (), {"stdout": json.dumps({"loopdevices": [
            {"name": "/dev/loop7", "back-file": "/another/build.img"}]})})()
        with patch.object(image, "run", return_value=response):
            with self.assertRaises(ValueError):
                image.verify_loop("/dev/loop7", Path("/this/build.img"))
            with self.assertRaises(ValueError):
                image.verify_loop("/dev/sda", Path("/this/build.img"))


class ImageSession(unittest.TestCase):
    def test_missing_normal_user_is_reported_without_running_as_root_or_unlocking_pi(self):
        user = SimpleNamespace(pw_uid=1000, pw_name="jellybox", pw_dir="/home/jellybox", pw_shell="/bin/bash")
        first_boot.validate_account(user)
        for changes in ({"pw_uid": 0}, {"pw_shell": "/usr/sbin/nologin"},
                        {"pw_dir": "/root"}, {"pw_name": "root"}, {"pw_name": "maintenance"}):
            bad = SimpleNamespace(**(vars(user) | changes))
            with self.subTest(changes=changes), self.assertRaises(first_boot.UserSetupRequired):
                first_boot.validate_account(bad)

    def test_user_setup_is_repeatable_and_preserves_a_foreign_service(self):
        with tempfile.TemporaryDirectory() as temporary, patch.object(first_boot.os, "getuid", return_value=1000):
            home = Path(temporary)
            boot = home / "boot.json"
            boot.write_text('{"server_url":"http://server:8096"}')
            first_boot.configure_user(home, boot)
            config = home / ".config/jellybox/image.json"
            self.assertEqual(json.loads(config.read_text())["server_url"], "http://server:8096")
            link = home / ".config/systemd/user/default.target.wants/jellybox.service"
            self.assertEqual(link.readlink().as_posix(), "/usr/lib/systemd/user/jellybox.service")
            config.write_text('{"server_url":"http://changed:8096"}')
            first_boot.configure_user(home, boot)
            self.assertIn("changed", config.read_text())
            link.unlink()
            link.write_text("foreign service")
            with self.assertRaises(FileExistsError):
                first_boot.configure_user(home, boot)
            self.assertEqual(link.read_text(), "foreign service")

    def test_no_shell_or_credentials_and_private_per_user_state(self):
        for value in ("http://user:pass@server:8096", "file:///etc/passwd",
                      "https://server/?api_key=secret", "https://server/#secret", "http://server\n"):
            with self.subTest(value=value), self.assertRaises(ValueError):
                session.server_url(value)
        with tempfile.TemporaryDirectory() as temporary:
            home = Path(temporary)
            config = home / ".config/jellybox/image.json"
            config.parent.mkdir(parents=True)
            config.write_text(json.dumps({"server_url": "http://my-server:8096/base/"}))
            args = session.arguments(home)
            self.assertEqual(args[-2:], ["--server-url", "http://my-server:8096/base"])
            self.assertEqual(args.count("--test-video"), 3)
            self.assertIn(str(home / ".local/state/jellybox/jellyfin-session.json"), args)
            config.write_text('{"token":"do-not-accept"}')
            with self.assertRaises(ValueError):
                session.arguments(home)


class ReleaseValidation(unittest.TestCase):
    def test_local_test_credentials_prevent_publication_even_with_valid_checksums(self):
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary)
            write_json(folder / "build-info.json", {"local_test_personalization": True})
            write_checksums(folder)
            with self.assertRaisesRegex(ValueError, "must not be published"):
                release.verified_assets(folder)

    def test_completed_release_skips_rebuild_and_publication_inputs_stay_pinned(self):
        with patch.object(release, "git", return_value="a" * 40), \
                patch.object(release, "project_version", return_value="0.1.18"), \
                patch.object(release, "completed_release", return_value="https://github.com/example/repo/releases/tag/v0.1.18"):
            result = release.resolve("workflow_dispatch", "refs/heads/main", check_remote=True)
            self.assertEqual(result["build"], "false")
            self.assertEqual(result["commit"], "a" * 40)

    def test_conflicting_asset_stops_before_upload_or_release_mutation(self):
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary)
            path = folder / "image.img.xz"
            path.write_bytes(b"new image")
            info = {"project_version": "0.1.18", "git_commit": "a" * 40}
            old_release = {"id": 123, "draft": False}
            with patch.object(release, "verified_assets", return_value=(info, {path.name: sha256(path)})), \
                    patch.object(release, "project_version", return_value="0.1.18"), \
                    patch.object(release, "git", return_value="a" * 40), \
                    patch.object(release, "validate_release_source"), \
                    patch.object(release, "release_for", return_value=old_release), \
                    patch.object(release, "api", return_value=[{"name": path.name, "size": 1,
                                                               "digest": "sha256:" + "b" * 64}]) as remote:
                with self.assertRaises(ValueError):
                    release.publish(folder)
                self.assertEqual(remote.call_count, 1)
                self.assertEqual(remote.call_args.args, ("/releases/123/assets?per_page=100",))

    def test_interrupted_pinned_draft_is_recovered_without_a_tag(self):
        from urllib.error import HTTPError
        draft = {"tag_name": "v0.1.18", "draft": True, "target_commitish": "a" * 40}
        error = HTTPError("https://api.github.com", 404, "missing", {}, None)
        try:
            with patch.object(release, "api", side_effect=[error, [draft]]):
                self.assertEqual(release.release_for("v0.1.18"), draft)
        finally:
            error.close()
        missing_tag = type("Result", (), {"returncode": 1, "stdout": ""})()
        with patch.object(release.subprocess, "run", return_value=missing_tag):
            release.validate_release_source(draft, "v0.1.18", "a" * 40)
            with self.assertRaises(ValueError):
                release.validate_release_source({**draft, "target_commitish": "main"}, "v0.1.18", "a" * 40)

    def test_manual_dev_builds_without_publishing_and_release_requires_matching_tag(self):
        with patch.object(release, "git", return_value="a" * 40), \
                patch.object(release, "project_version", return_value="0.1.18"):
            self.assertEqual(release.resolve("workflow_dispatch", "refs/heads/dev")["publish"], "false")
            self.assertEqual(release.resolve("workflow_dispatch", "refs/heads/main")["publish"], "true")
            with self.assertRaises(ValueError):
                release.resolve("workflow_dispatch", "refs/heads/unapproved")
            with self.assertRaises(ValueError):
                release.resolve("release", "refs/tags/v0.1.17", "v0.1.17")
            self.assertEqual(release.resolve("pull_request", "refs/pull/3/merge")["publish"], "false")

    def test_checksum_manifest_rejects_traversal_and_unrecorded_files(self):
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary)
            (folder / "SHA256SUMS").write_text("a" * 64 + "  ../secret\n")
            with self.assertRaises(ValueError):
                release.verified_assets(folder)
            (folder / "extra.txt").write_text("unrecorded")
            (folder / "SHA256SUMS").write_text("")
            with self.assertRaises(ValueError):
                release.verified_assets(folder)

    def test_existing_asset_requires_github_digest_and_size(self):
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "asset"
            path.write_bytes(b"image")
            digest = sha256(path)
            self.assertTrue(release.existing_asset_matches(
                {"size": 5, "digest": "sha256:" + digest}, path, digest))
            self.assertFalse(release.existing_asset_matches({"size": 5}, path, digest))
            self.assertFalse(release.existing_asset_matches(
                {"size": 5, "digest": "sha256:" + "a" * 64}, path, digest))


if __name__ == "__main__":
    unittest.main()
