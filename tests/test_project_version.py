"""Version preparation, read-only rejection, repeatability and rollback."""

import importlib.util
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

TOOLS = Path(__file__).resolve().parent.parent / "tools"
SPEC = importlib.util.spec_from_file_location("project_version", TOOLS / "project_version.py")
versioning = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(versioning)


class ProjectVersionTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        for name, text in {
            "version.md": "# Version\n\nProjektversion: `0.0.15`\n",
            "Cargo.toml": '[package]\nname = "jellybox"\nversion = "0.0.15"\nedition = "2021"\n',
            "Cargo.lock": 'version = 4\n\n[[package]]\nname = "jellybox"\nversion = "0.0.15"\n\n[[package]]\nname = "external"\nversion = "2.0.0"\n',
            "Timeline.md": "# Timeline\n\nIntro.\n\n## Old history\n\nKeep this.\n",
        }.items():
            (self.root / name).write_text(text, encoding="utf-8")
        self.arguments = dict(change_id="sample", summary="Textdemo", source="test source",
                              checks="not yet run", installation="not installed",
                              open_tests="hardware open", timestamp="2026-12-20T16:00:00+01:00")

    def snapshot(self):
        return {name: (self.root / name).read_bytes() for name in versioning.FILES}

    def prepare(self, **overrides):
        return versioning.prepare(self.root, **(self.arguments | overrides))

    def test_check_is_read_only(self):
        before = self.snapshot()
        self.assertEqual(versioning.check(self.root), "0.0.15")
        self.assertEqual(before, self.snapshot())

    def test_invalid_missing_and_duplicate_source_are_rejected(self):
        for text in ("", "Projektversion: `x`\n", "Projektversion: `01.2.3`\n",
                     "Projektversion: `1.2.3`\nProjektversion: `1.2.3`\n"):
            (self.root / "version.md").write_text(text, encoding="utf-8")
            before = self.snapshot()
            with self.assertRaises(versioning.VersionError):
                versioning.check(self.root)
            self.assertEqual(before, self.snapshot())
        (self.root / "version.md").unlink()
        with self.assertRaises(FileNotFoundError):
            versioning.check(self.root)

    def test_each_cargo_derivative_must_match(self):
        for name in ("Cargo.toml", "Cargo.lock"):
            original = (self.root / name).read_text(encoding="utf-8")
            (self.root / name).write_text(original.replace('"0.0.15"', '"0.0.14"'), encoding="utf-8")
            before = self.snapshot()
            with self.assertRaises(versioning.VersionError):
                versioning.check(self.root)
            self.assertEqual(before, self.snapshot())
            (self.root / name).write_text(original, encoding="utf-8")

    def test_prepare_syncs_minor_version_and_preserves_history_and_dependencies(self):
        self.assertEqual(self.prepare(bump="minor"), "0.1.0")
        self.assertEqual(versioning.check(self.root), "0.1.0")
        self.assertIn('version = "2.0.0"', (self.root / "Cargo.lock").read_text())
        self.assertIn("## Old history\n\nKeep this.", (self.root / "Timeline.md").read_text())

    def test_repeat_is_byte_identical_and_amend_does_not_increment(self):
        self.prepare()
        before = self.snapshot()
        self.prepare()
        self.assertEqual(before, self.snapshot())
        self.assertEqual(self.prepare(amend=True, checks="passed"), "0.0.16")
        self.assertIn("passed", (self.root / "Timeline.md").read_text())

    def test_changed_entry_requires_explicit_amend(self):
        self.prepare()
        before = self.snapshot()
        with self.assertRaises(versioning.VersionError):
            self.prepare(checks="changed")
        self.assertEqual(before, self.snapshot())

    def test_completed_older_entry_cannot_be_amended(self):
        self.prepare()
        self.prepare(change_id="next")
        before = self.snapshot()
        with self.assertRaises(versioning.VersionError):
            self.prepare(amend=True)
        self.assertEqual(before, self.snapshot())

    def test_explicit_sync_repairs_only_derivatives(self):
        (self.root / "version.md").write_text("Projektversion: `1.2.3`\n", encoding="utf-8")
        before = self.snapshot()
        self.assertEqual(versioning.sync(self.root), "1.2.3")
        self.assertEqual(versioning.check(self.root), "1.2.3")
        self.assertEqual(before["Timeline.md"], self.snapshot()["Timeline.md"])

    def test_replace_failure_rolls_back_every_original_and_removes_temporaries(self):
        before = self.snapshot()
        original_replace = versioning.os.replace
        calls = 0

        def fail_second(source, target):
            nonlocal calls
            calls += 1
            if calls == 2:
                raise OSError("simulated replace failure")
            return original_replace(source, target)

        with patch.object(versioning.os, "replace", side_effect=fail_second):
            with self.assertRaises(OSError):
                self.prepare(bump="minor")
        self.assertEqual(before, self.snapshot())
        self.assertEqual(sorted(path.name for path in self.root.iterdir()), sorted(versioning.FILES))

    def test_existing_lock_blocks_read_and_write_without_removing_it(self):
        lock = self.root / versioning.LOCK
        lock.write_text("another process", encoding="ascii")
        before = self.snapshot()
        with self.assertRaises(versioning.VersionError):
            versioning.check(self.root)
        with self.assertRaises(versioning.VersionError):
            self.prepare()
        self.assertEqual(before, self.snapshot())
        self.assertTrue(lock.exists())

    def test_invalid_timeline_input_leaves_all_files_untouched(self):
        before = self.snapshot()
        with self.assertRaises(versioning.VersionError):
            self.prepare(summary="first\nsecond")
        self.assertEqual(before, self.snapshot())

    def test_cli_returns_failure_for_lockfile_drift(self):
        path = self.root / "Cargo.lock"
        path.write_text(path.read_text().replace('"0.0.15"', '"9.9.9"'))
        result = subprocess.run([sys.executable, str(TOOLS / "project_version.py"),
                                 "--root", str(self.root), "check"], capture_output=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(b"Cargo.lock", result.stderr)

    @unittest.skipIf(os.name == "nt", "The build guard is exercised on the native Linux target")
    def test_build_guard_rejects_drift_before_cargo_can_modify_the_lockfile(self):
        tools = self.root / "tools"
        tools.mkdir()
        for name in ("cargo.py", "project_version.py"):
            shutil.copyfile(TOOLS / name, tools / name)
        executable = self.root / "cargo"
        executable.write_text("#!/bin/sh\ntouch cargo-was-called\nexit 0\n")
        executable.chmod(0o755)
        lockfile = self.root / "Cargo.lock"
        lockfile.write_text(lockfile.read_text().replace('"0.0.15"', '"9.9.9"'))
        before = self.snapshot()
        env = dict(os.environ, PATH=str(self.root) + os.pathsep + os.environ.get("PATH", ""))
        result = subprocess.run([sys.executable, str(tools / "cargo.py"), "build", "--locked", "--offline"],
                                env=env, cwd=self.root, capture_output=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse((self.root / "cargo-was-called").exists())
        self.assertEqual(before, self.snapshot())

    @unittest.skipIf(os.name == "nt", "The build guard is exercised on the native Linux target")
    def test_build_guard_preserves_cargo_failure_status(self):
        tools = self.root / "tools"
        tools.mkdir()
        for name in ("cargo.py", "project_version.py"):
            shutil.copyfile(TOOLS / name, tools / name)
        executable = self.root / "cargo"
        executable.write_text("#!/bin/sh\nexit 7\n")
        executable.chmod(0o755)
        env = dict(os.environ, PATH=str(self.root) + os.pathsep + os.environ.get("PATH", ""))
        result = subprocess.run([sys.executable, str(tools / "cargo.py"), "build"], env=env, cwd=self.root)
        self.assertEqual(result.returncode, 7)


if __name__ == "__main__":
    unittest.main()
