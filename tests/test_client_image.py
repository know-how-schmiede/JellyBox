"""Client-image validation, configuration boundaries and release safety."""

import importlib.util
import json
from pathlib import Path
import struct
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import build_client_image as image
import release_image as release
from build_test_image import sha256, write_json

spec = importlib.util.spec_from_file_location("image_session", ROOT / "image/jellybox-session.py")
session = importlib.util.module_from_spec(spec)
spec.loader.exec_module(session)


class ImageValidation(unittest.TestCase):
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
    def test_manual_requires_main_and_release_requires_matching_tag(self):
        with patch.object(release, "git", return_value="a" * 40), \
                patch.object(release, "project_version", return_value="0.1.18"):
            with self.assertRaises(ValueError):
                release.resolve("workflow_dispatch", "refs/heads/dev")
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
