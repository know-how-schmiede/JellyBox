"""Exercise real temporary links/journals with a controllable service adapter."""
from contextlib import ExitStack
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch
from contextlib import redirect_stdout

spec = importlib.util.spec_from_file_location('deployment', Path(__file__).resolve().parents[1] / 'tools/install_user_service.py')
service = importlib.util.module_from_spec(spec); spec.loader.exec_module(service)


@unittest.skipUnless(os.name == 'posix', 'native Linux deployment/symlink tests')
class RecoveryTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(); self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name) / 'box'; self.release = self.root / 'releases/new'
        self.release.mkdir(parents=True); self.old = self.root / 'releases/old'; self.old.mkdir()
        for directory, data in [(self.release, b'new'), (self.old, b'old')]:
            (directory / 'jellybox').write_bytes(data)
            (directory / 'BUILD.json').write_text(json.dumps({'version':'1.2.3','binary_sha256':hashlib.sha256(data).hexdigest()}))
        video = self.root / 'video'; video.write_bytes(b'video')
        self.p = service.plan(self.root, self.release, video, self.root / 'config')
        self.p['unit'].parent.mkdir(parents=True)
        self.old_unit = '# Managed by JellyBox.\nold'
        self.p['unit'].write_text(self.old_unit); service.activate(self.root, str(self.old))
        self.active = True; self.enabled = True; self.runtime = False; self.running = self.old / 'jellybox'
        self.calls = []; self.failures = {}; self.timeouts = {}; self.interrupt = None
        stack = ExitStack(); self.addCleanup(stack.close)
        stack.enter_context(patch.object(service, 'service_state', side_effect=self.state))
        stack.enter_context(patch.object(service, 'process_matches', side_effect=self.process_matches))
        stack.enter_context(patch.object(service, 'systemctl', side_effect=self.command))
        stack.enter_context(patch.object(service.subprocess, 'check_output', return_value='JellyBox – Version 1.2.3'))
        stack.enter_context(patch.object(service.subprocess, 'run'))
        stack.enter_context(patch.object(service, 'await_condition', side_effect=lambda check: check()))

    def state(self):
        return {'active':self.active,'enabled':self.enabled,'runtime':self.runtime,
                'pid':123 if self.active else 0,'state':'active' if self.active else 'inactive'}

    def process_matches(self, pid, binary, digest):
        return self.active and pid == 123 and binary == self.running and hashlib.sha256(binary.read_bytes()).hexdigest() == digest

    def command(self, *args, **kwargs):
        operation = args[0]; self.calls.append(args)
        if self.failures.get(operation, 0):
            self.failures[operation] -= 1
            raise subprocess.CalledProcessError(1, args)
        if operation == 'stop': self.active = False
        elif operation == 'disable': self.enabled = False; self.runtime = False
        elif operation == 'enable': self.enabled = True; self.runtime = '--runtime' in args
        elif operation == 'start':
            self.active = True; self.running = (self.root / 'current').resolve() / 'jellybox'
        if self.interrupt == operation:
            self.interrupt = None
            raise KeyboardInterrupt('simulated transport/process loss')
        if self.timeouts.get(operation, 0):
            self.timeouts[operation] -= 1
            raise subprocess.TimeoutExpired(args, 25)
        return subprocess.CompletedProcess(args, 0, '', '')

    def record(self):
        return json.loads(service.journal_path(self.p).read_text())

    def assert_old(self):
        self.assertEqual((self.root / 'current').resolve(), self.old)
        self.assertEqual(self.p['unit'].read_text(), self.old_unit)
        self.assertTrue(self.active and self.enabled)
        self.assertEqual(self.running, self.old / 'jellybox')

    def test_success_and_unchanged_repeat_preserve_original_backup(self):
        service.apply(self.p); record = self.record(); calls = list(self.calls)
        self.assertEqual(record['status'], 'committed')
        self.assertEqual(record['previous']['current'], str(self.old))
        service.apply(self.p)
        self.assertEqual(self.record()['id'], record['id'])
        self.assertEqual(self.calls, calls)

    def test_timeouts_after_stop_or_start_are_reconciled_without_resending(self):
        self.timeouts.update(stop=1, start=1)
        service.apply(self.p)
        self.assertEqual(self.record()['status'], 'committed')
        self.assertEqual([x[0] for x in self.calls].count('start'), 1)
        self.assertEqual([x[0] for x in self.calls].count('stop'), 1)

    def test_failed_start_restores_and_verifies_old_state(self):
        self.failures['start'] = 1
        with self.assertRaises(service.RecoveryRequired): service.apply(self.p)
        self.assert_old(); self.assertEqual(self.record()['status'], 'rolled_back')

    def test_failed_rollback_is_retained_and_can_be_recovered(self):
        self.failures['start'] = 2
        with self.assertRaises(service.RecoveryRequired): service.apply(self.p)
        self.assertEqual(self.record()['status'], 'rollback_pending')
        self.assertFalse(self.active)
        service.recover(self.p); self.assert_old()
        self.assertEqual(self.record()['status'], 'rolled_back')

    def test_interruption_after_unit_write_is_recovered_without_new_candidate(self):
        self.interrupt = 'daemon-reload'
        with self.assertRaises(KeyboardInterrupt): service.apply(self.p)
        saved = self.record()
        with self.assertRaises(service.RecoveryRequired): service.apply(self.p)
        self.assertEqual(self.record()['id'], saved['id'])
        (self.release / 'jellybox').unlink()
        service.recover(self.p); self.assert_old()
        self.assertEqual(self.record()['status'], 'rolled_back')

    def test_interruption_after_actual_start_finalizes_without_restarting(self):
        self.interrupt = 'start'
        with self.assertRaises(KeyboardInterrupt): service.apply(self.p)
        calls = list(self.calls)
        service.recover(self.p)
        self.assertEqual(self.record()['status'], 'committed')
        self.assertEqual(calls, self.calls)

    def test_unconfirmed_rollback_stop_keeps_candidate_files_until_recovery(self):
        self.interrupt = 'start'
        with self.assertRaises(KeyboardInterrupt): service.apply(self.p)
        record = self.record(); service.save(self.p, record, status='rollback_pending')
        self.failures['stop'] = 1
        with self.assertRaises(service.RecoveryRequired): service.recover(self.p)
        self.assertEqual((self.root / 'current').resolve(), self.release)
        self.assertEqual(self.p['unit'].read_text(), self.p['content'])
        service.recover(self.p); self.assert_old()

    def test_concurrent_update_cannot_overwrite_journal(self):
        with service.deployment_lock(self.root):
            with self.assertRaises(service.RecoveryRequired): service.apply(self.p)
        self.assertFalse(service.journal_path(self.p).exists())

    def test_completed_record_does_not_claim_success_after_external_stop(self):
        service.apply(self.p); self.active = False
        calls = list(self.calls)
        with self.assertRaises(service.RecoveryRequired): service.recover(self.p)
        self.assertEqual(self.calls, calls)

    def test_broken_journal_stops_without_touching_live_files(self):
        with service.deployment_lock(self.root):
            service.journal_path(self.p).write_text('{broken')
        with self.assertRaises(service.RecoveryRequired): service.apply(self.p)
        with self.assertRaises(service.RecoveryRequired): service.recover(self.p)
        self.assert_old(); self.assertFalse(self.calls)

    def test_build_record_changed_since_preview_cannot_activate(self):
        (self.release / 'BUILD.json').write_text('{}')
        with self.assertRaises(ValueError): service.apply(self.p)
        self.assert_old(); self.assertFalse(self.calls)

    def test_runtime_enabled_predecessor_is_restored_exactly(self):
        self.runtime = True; self.failures['start'] = 1
        with self.assertRaises(service.RecoveryRequired): service.apply(self.p)
        self.assert_old(); self.assertTrue(self.runtime)
        self.assertEqual(self.record()['status'], 'rolled_back')

    def test_existing_stop_transition_is_not_requested_again(self):
        self.interrupt = 'start'
        with self.assertRaises(KeyboardInterrupt): service.apply(self.p)
        record = self.record(); service.save(self.p, record, status='rollback_pending')
        calls = list(self.calls)
        value = dict(self.state(), state='deactivating', active=False)
        with patch.object(service, 'service_state', return_value=value):
            with self.assertRaises(service.RecoveryRequired): service.recover(self.p)
        self.assertEqual(self.calls, calls)
        self.assertEqual((self.root / 'current').resolve(), self.release)
        service.recover(self.p); self.assert_old()

    def test_changed_predecessor_is_never_executed_during_recovery(self):
        self.interrupt = 'start'
        with self.assertRaises(KeyboardInterrupt): service.apply(self.p)
        record = self.record(); service.save(self.p, record, status='rollback_pending')
        (self.old / 'jellybox').write_bytes(b'changed')
        calls = list(self.calls)
        with self.assertRaises(service.RecoveryRequired): service.recover(self.p)
        self.assertEqual(self.calls, calls)
        self.assertEqual((self.root / 'current').resolve(), self.release)

    def test_read_only_status_distinguishes_journal_from_live_state(self):
        service.apply(self.p)
        calls = list(self.calls)
        for active in (True, False):
            self.active = active; output = io.StringIO()
            with patch.object(service.sys, 'argv', ['install', '--root', str(self.root), '--status']), patch.dict(service.os.environ, {'XDG_CONFIG_HOME':str(self.root/'config')}), redirect_stdout(output):
                service.main()
            record = json.loads(output.getvalue())
            self.assertEqual(record['status'], 'committed')
            self.assertEqual(record['target_running_verified'], active)
        self.assertEqual(calls, self.calls)

    def test_foreign_journal_and_unit_are_rejected(self):
        self.interrupt = 'daemon-reload'
        with self.assertRaises(KeyboardInterrupt): service.apply(self.p)
        self.p['unit'].write_text('foreign unit')
        with self.assertRaises(service.RecoveryRequired): service.recover(self.p)
        self.assertEqual(self.p['unit'].read_text(), 'foreign unit')
        record = self.record(); record['previous']['current'] = str(self.root.parent)
        service.atomic_write(service.journal_path(self.p), json.dumps(record))
        with self.assertRaises(service.RecoveryRequired): service.recover(self.p)

    def test_first_install_failure_removes_only_own_files(self):
        self.active = False; self.enabled = False
        (self.root / 'current').unlink(); self.p['unit'].unlink()
        self.failures['start'] = 1
        with self.assertRaises(service.RecoveryRequired): service.apply(self.p)
        self.assertFalse((self.root / 'current').exists())
        self.assertFalse(self.p['unit'].exists())
        self.assertTrue((self.release / 'jellybox').is_file())
        self.assertEqual(self.record()['status'], 'rolled_back')


if __name__ == '__main__': unittest.main()
