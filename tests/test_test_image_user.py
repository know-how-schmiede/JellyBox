"""Local test-image credentials only modify the intended locked account."""

import os
from pathlib import Path
import stat
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from personalize_test_image import password_hash, set_shadow


class TestImageUser(unittest.TestCase):
    def test_password_input_rejects_multiple_records_and_uses_standard_hash(self):
        for value in (None, "", "one\ntwo", "one\rtwo", "a\0b"):
            with self.subTest(value=value), self.assertRaises(ValueError):
                password_hash(value)
        hashed = password_hash("disposable-test-fixture")
        self.assertTrue(hashed.startswith("$6$"))
        self.assertNotIn("disposable-test-fixture", hashed)

    @unittest.skipUnless(hasattr(os, "fchown"), "POSIX shadow permissions required")
    def test_shadow_change_preserves_other_accounts_permissions_and_refuses_repeat(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "etc").mkdir()
            (root / "etc/passwd").write_text("jellybox:x:1000:1000::/home/jellybox:/bin/bash\n")
            shadow = root / "etc/shadow"
            original = "root:!:1:0:99999:7:::\njellybox:!:1:0:99999:7:::\n"
            shadow.write_text(original)
            shadow.chmod(0o640)
            before = shadow.stat()
            hashed = password_hash("disposable-test-fixture")
            foreign = root / "etc/.jellybox-shadow"
            foreign.write_text("unrelated existing file")
            with self.assertRaises(FileExistsError):
                set_shadow(root, hashed)
            self.assertEqual(foreign.read_text(), "unrelated existing file")
            self.assertEqual(shadow.read_text(), original)
            foreign.unlink()
            set_shadow(root, hashed)
            updated = shadow.read_text()
            self.assertEqual(updated.splitlines()[0], original.splitlines()[0])
            self.assertEqual(updated.splitlines()[1], f"jellybox:{hashed}:1:0:99999:7:::")
            self.assertEqual(stat.S_IMODE(shadow.stat().st_mode), 0o640)
            self.assertEqual((shadow.stat().st_uid, shadow.stat().st_gid), (before.st_uid, before.st_gid))
            with self.assertRaises(ValueError):
                set_shadow(root, hashed)
            self.assertEqual(shadow.read_text(), updated)
            self.assertFalse((root / "etc/.jellybox-shadow").exists())
            (root / "etc/passwd").write_text("jellybox:x:0:0::/root:/bin/bash\n")
            with self.assertRaises(ValueError):
                set_shadow(root, hashed)
