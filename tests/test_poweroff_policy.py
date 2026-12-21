import importlib.util
from pathlib import Path
import unittest
import tempfile
import os

spec = importlib.util.spec_from_file_location("poweroff_policy", Path(__file__).resolve().parents[1] / "tools/poweroff_policy.py")
policy = importlib.util.module_from_spec(spec)
spec.loader.exec_module(policy)


class PoweroffPolicyTests(unittest.TestCase):
    @unittest.skipUnless(hasattr(os, "fchmod"), "Linux policy file installation")
    def test_creation_is_repeatable_and_symlinks_are_rejected(self):
        with tempfile.TemporaryDirectory() as folder:
            destination = Path(folder) / "rule"
            rule = policy.render("test_user")
            policy.install(destination, rule)
            self.assertEqual(destination.stat().st_mode & 0o777, 0o644)
            policy.install(destination, rule)
            alias = Path(folder) / "alias"
            alias.symlink_to(destination)
            with self.assertRaises(ValueError):
                policy.install(alias, rule)

    def test_existing_rules_are_preserved(self):
        with tempfile.TemporaryDirectory() as folder:
            destination = Path(folder) / "rule"
            destination.write_text("existing policy", encoding="utf-8")
            with self.assertRaises(ValueError):
                policy.install(destination, policy.render("test_user"))
            self.assertEqual(destination.read_text(encoding="utf-8"), "existing policy")

    def test_user_input_cannot_insert_javascript_or_target_root(self):
        for value in ["", "root", "user\nname", 'name"; evil()', "../root", "a" * 33]:
            with self.assertRaises(ValueError):
                policy.render(value)

    def test_policy_is_scoped_to_user_service_and_poweroff(self):
        rule = policy.render("test_user")
        self.assertIn('subject.user !== "test_user"', rule)
        self.assertIn('/jellybox.service\\n', rule)
        self.assertNotIn('power-off-ignore-inhibit', rule)
        self.assertNotIn('org.freedesktop.login1.reboot', rule)


if __name__ == "__main__":
    unittest.main()
