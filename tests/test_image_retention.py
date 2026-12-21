import json
import os
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import prune_test_images as retention


def make_artifact(root, number, kind="bootstrap-only"):
    directory = root / ".build" / f"test-{number}"
    directory.mkdir(parents=True)
    fingerprint = f"{number:064x}"
    suffix = "client" if kind == "jellybox-client" else "bootstrap"
    image = directory / f"jellybox-0.0.{number}-{fingerprint[:12]}-arm64-{suffix}.img.xz"
    image.write_bytes(f"test image {number}".encode())
    info = {
        "project": "JellyBox", "kind": kind, "schema_version": 1,
        "project_version": f"0.0.{number}", "source_sha256": fingerprint,
        "image": image.name, "download_size": image.stat().st_size,
        "download_sha256": retention.sha256(image), "source_archive": "source.tar.gz",
    }
    (directory / "build-info.json").write_text(json.dumps(info))
    (directory / "source-manifest.json").write_text(json.dumps({"source_sha256": fingerprint}))
    (directory / "source.tar.gz").write_bytes(b"source fixture")
    (directory / "SHA256SUMS").write_text("".join(
        f"{retention.sha256(path)}  {path.name}\n" for path in sorted(directory.iterdir())
    ))
    (directory / "jellybox-local.rpi-imager-manifest").write_text("local manifest fixture")
    os.utime(directory / "build-info.json", ns=(number * 10**9, number * 10**9))
    return image


class ImageRetentionTest(unittest.TestCase):
    def test_client_and_bootstrap_images_share_the_same_four_image_limit(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary).resolve()
            images = [make_artifact(root, number, "jellybox-client" if number % 2 else "bootstrap-only")
                      for number in range(1, 7)]
            result = retention.prune(root, apply=True)
            self.assertEqual(set(result["deleted"]), set(map(str, images[:2])))
            self.assertTrue(all(path.is_file() for path in images[2:]))

    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name).resolve()

    def test_preview_keeps_four_without_writing(self):
        images = [make_artifact(self.root, number) for number in range(1, 8)]
        before = {str(path): (path.read_bytes(), path.stat().st_mtime_ns)
                  for path in self.root.rglob("*") if path.is_file()}
        report = retention.prune(self.root)
        self.assertEqual(report["kept"], list(map(str, reversed(images[3:]))))
        self.assertEqual(set(report["candidates"]), set(map(str, images[:3])))
        self.assertEqual(report["deleted"], [])
        self.assertEqual(before, {str(path): (path.read_bytes(), path.stat().st_mtime_ns)
                                for path in self.root.rglob("*") if path.is_file()})

    def test_apply_deletes_only_old_images_and_preserves_sources(self):
        images = [make_artifact(self.root, number) for number in range(1, 8)]
        extra = images[0].parent / "my-notes.txt"
        extra.write_text("keep this")
        report = retention.prune(self.root, apply=True)
        self.assertEqual(set(report["deleted"]), set(map(str, images[:3])))
        self.assertEqual(report["bytes"], sum(len(f"test image {n}") for n in range(1, 4)))
        for image in images:
            for name in ("build-info.json", "source-manifest.json", "source.tar.gz", "SHA256SUMS", "jellybox-local.rpi-imager-manifest"):
                self.assertTrue((image.parent / name).is_file())
        self.assertEqual(extra.read_text(), "keep this")
        self.assertTrue(all(path.exists() for path in images[3:]))
        self.assertEqual(retention.prune(self.root, apply=True)["deleted"], [])

    def test_current_build_is_kept_even_with_older_timestamp(self):
        images = [make_artifact(self.root, number) for number in range(1, 7)]
        report = retention.prune(self.root, apply=True, protect=images[0].parent)
        self.assertTrue(images[0].exists())
        self.assertEqual(set(report["deleted"]), {str(images[1]), str(images[2])})

    def test_unknown_directories_and_path_escape_are_untouched(self):
        outside = self.root / "outside.img.xz"
        outside.write_bytes(b"outside")
        image = make_artifact(self.root, 1)
        info_path = image.parent / "build-info.json"
        info = json.loads(info_path.read_text())
        info["image"] = "../../outside.img.xz"
        info_path.write_text(json.dumps(info))
        unknown = self.root / ".build" / "unknown"
        unknown.mkdir()
        (unknown / "manual.img.xz").write_bytes(b"manual")
        for number in range(2, 7):
            make_artifact(self.root, number)
        report = retention.prune(self.root, apply=True)
        self.assertTrue(report["skipped"])
        self.assertEqual(outside.read_bytes(), b"outside")
        self.assertTrue(image.exists())
        self.assertEqual((unknown / "manual.img.xz").read_bytes(), b"manual")

    def test_changed_image_and_lost_source_archive_are_not_deleted(self):
        images = [make_artifact(self.root, number) for number in range(1, 8)]
        images[0].write_bytes(b"x" * images[0].stat().st_size)
        (images[1].parent / "source.tar.gz").unlink()
        report = retention.prune(self.root, apply=True)
        self.assertTrue(images[0].exists())
        self.assertTrue(images[1].exists())
        self.assertEqual(len(report["skipped"]), 2)

    def test_linked_image_and_directory_are_not_followed(self):
        images = [make_artifact(self.root, number) for number in range(1, 7)]
        outside = self.root / "outside.img.xz"
        outside.write_bytes(images[0].read_bytes())
        images[0].unlink()
        try:
            images[0].symlink_to(outside)
            (self.root / ".build" / "linked").symlink_to(images[-1].parent, target_is_directory=True)
        except OSError as error:
            self.skipTest(f"Symlinks unavailable: {error}")
        report = retention.prune(self.root, apply=True)
        self.assertTrue(images[0].is_symlink())
        self.assertTrue(outside.exists())
        self.assertTrue((self.root / ".build" / "linked").is_symlink())
        self.assertEqual(len(report["skipped"]), 2)

    def test_no_build_directory_is_a_noop(self):
        self.assertEqual(retention.prune(self.root, apply=True)["deleted"], [])
        self.assertFalse((self.root / ".build").exists())


if __name__ == "__main__":
    unittest.main()
