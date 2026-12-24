"""A refused/challenged Polkit request differs from a broken authorization check."""

from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import image_poweroff_check as check


@unittest.skipUnless(Path("/proc/self/stat").is_file(), "Linux process identity required")
class ImagePoweroffCheck(unittest.TestCase):
    def test_denial_and_authentication_challenge_never_count_as_authorized(self):
        for code in (0, 1, 2, 3):
            result = subprocess.CompletedProcess([], code, stdout="", stderr="diagnostic")
            with self.subTest(code=code), patch.object(check.subprocess, "run", return_value=result):
                self.assertEqual(check.authorized("reboot"), code == 0)

    def test_invocation_or_authority_errors_cannot_pass_as_a_denial(self):
        for code in (126, 127):
            result = subprocess.CompletedProcess([], code, stdout="", stderr="unavailable")
            with self.subTest(code=code), patch.object(check.subprocess, "run", return_value=result):
                with self.assertRaises(ValueError):
                    check.authorized("power-off")
