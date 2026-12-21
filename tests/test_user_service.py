import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

spec=importlib.util.spec_from_file_location("user_service",Path(__file__).resolve().parents[1]/"tools/install_user_service.py")
service=importlib.util.module_from_spec(spec)
spec.loader.exec_module(service)

class UserServiceTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root=Path(self.tmp.name)/"box"
        self.release=self.root/"releases/new"
        self.release.mkdir(parents=True)
        self.binary=self.release/"jellybox";self.binary.write_bytes(b"candidate")
        (self.release/"BUILD.json").write_text(json.dumps({"version":"1.2.3","binary_sha256":hashlib.sha256(b"candidate").hexdigest()}))
        self.video=self.root/"reference.mp4";self.video.write_bytes(b"testvideo")
        self.config=Path(self.tmp.name)/"config"
    def plan(self):return service.plan(self.root,self.release,self.video,self.config)
    def test_preview_does_not_create_any_target(self):
        before=set(self.root.rglob("*"));p=self.plan()
        self.assertIn("--kiosk",p["content"])
        self.assertEqual(before,set(self.root.rglob("*")))
        self.assertFalse(self.config.exists())
    def test_bad_binary_hash_is_rejected(self):
        self.binary.write_bytes(b"modified")
        with self.assertRaises(ValueError):self.plan()
    def test_jellyfin_mode_has_private_session_outside_release_and_optional_manual_address(self):
        p=service.plan(self.root,self.release,self.video,self.config,server='https://example.test/jellyfin')
        self.assertIn('--jellyfin',p['content'])
        self.assertIn('--session-file '+service.quote(str(self.root/'state/jellyfin-session.json')),p['content'])
        self.assertIn('--server-url "https://example.test/jellyfin"',p['content'])
        discovered=service.plan(self.root,self.release,self.video,self.config,jellyfin=True)
        self.assertIn('--jellyfin',discovered['content'])
        self.assertNotIn('--server-url',discovered['content'])
        self.assertNotIn('--jellyfin',self.plan()['content'])
    def test_invalid_or_secret_bearing_server_address_creates_no_targets(self):
        for server in ['file:///tmp/x','http://user:password@example.test','http://example.test/?token=hidden','http://example.test/#x','http://example.test/\nnext']:
            with self.assertRaises(ValueError):service.plan(self.root,self.release,self.video,self.config,server=server)
        self.assertFalse(self.config.exists())
    def test_three_files_remain_three_distinct_service_arguments(self):
        second=self.root/'second clip.mp4';third=self.root/'third.mp4'
        second.write_bytes(b'second');third.write_bytes(b'third')
        p=service.plan(self.root,self.release,[self.video,second,third],self.config)
        self.assertEqual(p['videos'],[self.video,second,third])
        self.assertEqual(p['content'].count('--test-video '),3)
        for path in p['videos']:self.assertIn(service.quote(str(path)),p['content'])
    def test_invalid_multifile_configuration_never_creates_targets(self):
        with self.assertRaises(ValueError):service.plan(self.root,self.release,[],self.config)
        with self.assertRaises(ValueError):service.plan(self.root,self.release,[self.video]*4,self.config)
        with self.assertRaises(FileNotFoundError):service.plan(self.root,self.release,[self.video,self.root/'absent.mp4'],self.config)
        self.assertFalse(self.config.exists())
    def test_real_current_directory_and_foreign_unit_are_protected(self):
        (self.root/"current").mkdir()
        with self.assertRaises(ValueError):self.plan()
        (self.root/"current").rmdir()
        unit=self.config/"systemd/user/jellybox.service";unit.parent.mkdir(parents=True)
        unit.write_text("foreign")
        with self.assertRaises(ValueError):self.plan()
        self.assertEqual(unit.read_text(),"foreign")
    def test_outside_release_is_rejected(self):
        with self.assertRaises(ValueError):service.plan(self.root,self.config.parent,self.video,self.config)
    def test_atomic_activation_and_return_do_not_remove_releases(self):
        old=self.root/"releases/old";old.mkdir()
        service.activate(self.root,str(old));service.activate(self.root,str(self.release))
        self.assertEqual((self.root/"current").resolve(),self.release)
        service.activate(self.root,str(old));self.assertEqual((self.root/"current").resolve(),old)
        service.activate(self.root,None)
        self.assertTrue(old.is_dir());self.assertTrue(self.release.is_dir())
    def test_systemd_argument_escaping(self):
        self.assertEqual(service.quote('a%$"b'), '"a%%$$\\"b"')
        with self.assertRaises(ValueError):service.quote("bad\npath")
    def test_failed_first_start_removes_only_own_unit_and_link(self):
        p=self.plan()
        def fake_ctl(*args,**kwargs):
            return subprocess.CompletedProcess(args,3 if args[0] in ["is-active","is-enabled"] else 0,"","")
        with patch.object(service,"systemctl",side_effect=fake_ctl),patch.object(service.subprocess,"check_output",return_value="JellyBox – Version 1.2.3"),patch.object(service.subprocess,"run"),patch.object(service.time,"monotonic",side_effect=[0,20]):
            with self.assertRaises(RuntimeError):service.apply(p)
        self.assertFalse((self.root/"current").exists());self.assertFalse(p["unit"].exists())
        self.assertTrue(self.binary.exists())
    def test_failed_update_restores_old_unit_link_and_service(self):
        old=self.root/"releases/old";old.mkdir();service.activate(self.root,str(old))
        p=self.plan();p["unit"].parent.mkdir(parents=True);p["unit"].write_text("# Managed by JellyBox.\nold")
        with patch.object(service,"systemctl",return_value=subprocess.CompletedProcess([],0,"","")) as ctl,patch.object(service.subprocess,"check_output",return_value="JellyBox – Version 1.2.3"),patch.object(service.subprocess,"run"),patch.object(service.time,"monotonic",side_effect=[0,20]):
            with self.assertRaises(RuntimeError):service.apply(p)
        self.assertEqual((self.root/"current").resolve(),old)
        self.assertEqual(p["unit"].read_text(),"# Managed by JellyBox.\nold")
        self.assertEqual(ctl.call_args.args,("start","jellybox.service"))

if __name__=="__main__":unittest.main()
