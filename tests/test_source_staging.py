import hashlib,importlib.util,io,json,os
from pathlib import Path
import tarfile,tempfile,unittest
from unittest.mock import patch
spec=importlib.util.spec_from_file_location('staging',Path(__file__).resolve().parents[1]/'tools/stage_sources.py')
stage=importlib.util.module_from_spec(spec);spec.loader.exec_module(stage)

@unittest.skipUnless(os.name=='posix','native Linux source staging')
class StagingTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory();self.addCleanup(self.tmp.cleanup)
        self.root=Path(self.tmp.name);self.archive=self.root/'upload.part';self.target=self.root/'verified'
    def pack(self, extra=None):
        source={'src/a.rs':b'code'}
        manifest={n:hashlib.sha256(v).hexdigest() for n,v in source.items()}
        source['SOURCE.json']=json.dumps(manifest).encode()
        if extra:source.update(extra)
        with tarfile.open(self.archive,'w') as archive:
            for n,v in source.items():
                item=tarfile.TarInfo(n);item.size=len(v);archive.addfile(item,io.BytesIO(v))
        return stage.digest(self.archive)
    def test_completed_source_is_reused_and_mutable_build_is_not_overwritten(self):
        digest=self.pack();stage.publish(self.root,self.archive,self.target,digest)
        before=(self.target/'src/a.rs').stat().st_mtime_ns
        stage.publish(self.root,self.archive,self.target,digest)
        self.assertEqual((self.target/'src/a.rs').stat().st_mtime_ns,before)
        work=self.root/'work';stage.build_copy(self.root,self.target,work)
        (work/'src/a.rs').write_text('formatted')
        stage.build_copy(self.root,self.target,work)
        self.assertEqual((work/'src/a.rs').read_text(),'formatted')
        self.assertEqual((self.target/'src/a.rs').read_text(),'code')
    def test_incomplete_upload_cannot_create_or_replace_target(self):
        digest=self.pack();self.archive.write_bytes(self.archive.read_bytes()[:100])
        with self.assertRaises(ValueError):stage.publish(self.root,self.archive,self.target,digest)
        self.assertFalse(self.target.exists())
    def test_corrupted_prepared_source_is_rejected_without_overwrite(self):
        digest=self.pack();stage.publish(self.root,self.archive,self.target,digest)
        (self.target/'src/a.rs').write_text('changed')
        with self.assertRaises(ValueError):stage.publish(self.root,self.archive,self.target,digest)
        self.assertEqual((self.target/'src/a.rs').read_text(),'changed')
    def test_path_escape_unknown_files_and_links_never_publish(self):
        for extra in [{'../outside':b'x'},{'/absolute':b'x'},{'unknown':b'x'}]:
            digest=self.pack(extra)
            with self.assertRaises(ValueError):stage.publish(self.root,self.archive,self.target,digest)
            self.assertFalse(self.target.exists())
        digest=self.pack()
        with tarfile.open(self.archive,'a') as archive:
            item=tarfile.TarInfo('link');item.type=tarfile.SYMTYPE;item.linkname='/etc/passwd';archive.addfile(item)
        with self.assertRaises(ValueError):stage.publish(self.root,self.archive,self.target,stage.digest(self.archive))
        self.assertFalse(self.target.exists())
    def test_parallel_preparation_is_rejected_without_touching_target(self):
        digest=self.pack()
        with stage.lock(self.root):
            with self.assertRaises(RuntimeError):stage.publish(self.root,self.archive,self.target,digest)
        self.assertFalse(self.target.exists())
    def test_interrupted_publish_can_resume_without_partial_target(self):
        digest=self.pack()
        with patch.object(stage.os,'replace',side_effect=KeyboardInterrupt):
            with self.assertRaises(KeyboardInterrupt):stage.publish(self.root,self.archive,self.target,digest)
        self.assertFalse(self.target.exists())
        stage.publish(self.root,self.archive,self.target,digest)
        self.assertEqual((self.target/'src/a.rs').read_text(),'code')
    def test_manifest_and_receipt_symlinks_are_rejected(self):
        digest=self.pack();stage.publish(self.root,self.archive,self.target,digest)
        (self.target/'SOURCE.json').write_text('{}')
        with self.assertRaises(ValueError):stage.publish(self.root,self.archive,self.target,digest)
        receipt=self.target/stage.RECEIPT; receipt.unlink(); receipt.symlink_to(self.archive)
        with self.assertRaises(ValueError):stage.publish(self.root,self.archive,self.target,digest)

if __name__=='__main__':unittest.main()
