"""Execute the standalone Windows helper and verify Imager selection metadata."""

import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
POWERSHELL = shutil.which("pwsh") or shutil.which("powershell")


@unittest.skipUnless(POWERSHELL, "PowerShell is required for the actual manifest helper")
class ImagerManifestTests(unittest.TestCase):
    def test_local_repository_keeps_customization_and_the_image_version(self):
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary) / "download folder #1"
            folder.mkdir()
            image = folder / "jellybox-0.1.18-abcdef123456-arm64-client.img.xz"
            image.write_bytes(b"manifest test fixture, never a storage device")
            info = {"kind": "jellybox-client", "project_version": "0.1.18",
                    "git_commit": "a" * 40, "image": image.name,
                    "download_size": image.stat().st_size,
                    "download_sha256": hashlib.sha256(image.read_bytes()).hexdigest(),
                    "extract_size": 6 * 1024**3, "extract_sha256": "b" * 64,
                    "base": {"init_format": "cloudinit-rpi", "release_date": "2026-12-18"}}
            record = folder / "build-info.json"
            record.write_text(json.dumps(info))
            args = [POWERSHELL, "-NoProfile", "-ExecutionPolicy", "Bypass", "-File",
                    str(ROOT / "tools/New-ImagerManifest.ps1"), "-ImageDirectory", str(folder)]
            result = subprocess.run(args, capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            target = folder / "jellybox-local.rpi-imager-manifest"
            manifest = json.loads(target.read_text(encoding="utf-8-sig"))
            entry = manifest["os_list"][0]
            self.assertEqual(entry["init_format"], "cloudinit-rpi")
            self.assertEqual(entry["devices"], ["pi4-64bit"])
            self.assertEqual(entry["url"], image.as_uri())
            self.assertIn("0.1.18", entry["name"])
            self.assertEqual(manifest["imager"]["default_os"], entry["name"])
            board = manifest["imager"]["devices"][0]
            self.assertIn(entry["devices"][0], board["tags"])
            self.assertEqual(board["name"], "Raspberry Pi 4")
            self.assertNotIn("embedded_default_destination", manifest["imager"])
            info["image_user"] = {"name": "jellybox"}
            record.write_text(json.dumps(info))
            result = subprocess.run(args, capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("App-Nutzer jellybox ist fest eingerichtet", result.stdout)
            before = target.read_bytes()
            image.write_bytes(b"changed")
            result = subprocess.run(args, capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(target.read_bytes(), before)
