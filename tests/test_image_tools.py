import contextlib
import hashlib
import json
import lzma
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tarfile
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import build_test_image as image_tools
import classify_changes
from test_image_retention import make_artifact


def command(root, *args):
    return subprocess.check_output(args, cwd=root, stderr=subprocess.STDOUT).decode().strip()


class ImageToolsTest(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        (self.root / ".gitignore").write_text(".build/\n.cache/\n", encoding="utf-8")
        (self.root / "version.md").write_text("Projektversion: `0.0.5`\n", encoding="utf-8")
        (self.root / "image").mkdir()
        (self.root / "image/jellybox-diagnose.sh").write_text("#!/bin/sh\necho fixture\n")
        command(self.root, "git", "init", "-q")
        command(self.root, "git", "config", "user.name", "Image Tools Test")
        command(self.root, "git", "config", "user.email", "test@example.invalid")
        command(self.root, "git", "add", ".")
        command(self.root, "git", "commit", "-qm", "fixture")

    def test_bad_or_duplicate_version_fails(self):
        for value in ("", "Projektversion: `01.2.3`", "Projektversion: `1.2.3`\nProjektversion: `1.2.4`"):
            (self.root / "version.md").write_text(value, encoding="utf-8")
            with self.assertRaises(ValueError):
                image_tools.project_version(self.root)

    def test_incomplete_or_out_of_bounds_partition_fails(self):
        raw = self.root / "bad.img"
        raw.write_bytes(bytes(512))
        with self.assertRaises(ValueError):
            image_tools.boot_offset(raw)
        data = bytearray(512)
        data[510:] = b"\x55\xaa"
        data[450] = 0x0C
        struct.pack_into("<II", data, 454, 2048, 99999)
        raw.write_bytes(data)
        with self.assertRaises(ValueError):
            image_tools.boot_offset(raw)

    def test_full_hd_preserves_boot_arguments_and_single_line(self):
        arguments = "console=serial0,115200 console=tty1 root=PARTUUID=abc-02 rootwait quiet init=/usr/lib/raspberrypi-sys-mods/firstboot"
        expected = (arguments + " video=HDMI-A-1:1920x1080M@60 video=HDMI-A-2:1920x1080M@60\n").encode()
        for ending in (b"", b"\n", b"\r\n"):
            with self.subTest(ending=ending):
                result = image_tools.full_hd_cmdline(arguments.encode() + ending)
                self.assertEqual(result, expected)
                self.assertEqual(image_tools.full_hd_cmdline(result), result)

    def test_full_hd_replaces_only_the_two_hdmi_modes(self):
        original = b"root=PARTUUID=abc-02 video=HDMI-A-1:3840x2160@30 video=DSI-1:800x480@60 video=HDMI-A-2:1280x720@60 video=HDMI-A-1:1024x768@60 rootwait\n"
        self.assertEqual(
            image_tools.full_hd_cmdline(original),
            b"root=PARTUUID=abc-02 video=DSI-1:800x480@60 rootwait video=HDMI-A-1:1920x1080M@60 video=HDMI-A-2:1920x1080M@60\n",
        )

    def test_full_hd_rejects_empty_multiline_and_corrupt_cmdline(self):
        for original in (b"", b" \n", b"root=a\nroot=b\n", b"root=a\n\n", b"root=a\x00\n", b"root=\xff\n"):
            with self.subTest(original=original), self.assertRaises(ValueError):
                image_tools.full_hd_cmdline(original)

    def test_unknown_paths_and_runtime_markdown_are_relevant(self):
        for name in ("README.md", "AGENTS.md", "version.md", "docs/guide.md", "docs/screenshots/01-modellwahl.png", "docs/screenshots/sub/02-image.JPG", "docs/screenshots/03-speicher.webp"):
            self.assertTrue(classify_changes.documentation_only(name), name)
        for name in ("docs/provision.sh", "src/template.md", "image/config.json", ".github/workflows/test.yml", "assets/logo.png", "docs/screenshots/tool.py", "docs/screenshots/page.html", "docs/other.png", "docs/screenshots/../../image/test.png"):
            self.assertFalse(classify_changes.documentation_only(name), name)

    def test_range_includes_code_before_last_documentation_commit(self):
        before = command(self.root, "git", "rev-parse", "HEAD")
        (self.root / "app.rs").write_text("fn main() {}\n")
        command(self.root, "git", "add", ".")
        command(self.root, "git", "commit", "-qm", "code")
        code = command(self.root, "git", "rev-parse", "HEAD")
        (self.root / "README.md").write_text("docs\n")
        (self.root / "docs/screenshots").mkdir(parents=True)
        (self.root / "docs/screenshots/fertig.png").write_bytes(b"path-only Git fixture")
        command(self.root, "git", "add", ".")
        command(self.root, "git", "commit", "-qm", "docs")
        after = command(self.root, "git", "rev-parse", "HEAD")
        with contextlib.chdir(self.root):
            self.assertIn("app.rs", classify_changes.changed_files(before, after))
            self.assertEqual(classify_changes.changed_files(code, after), ["README.md", "docs/screenshots/fertig.png"])
            self.assertTrue(all(classify_changes.documentation_only(name) for name in classify_changes.changed_files(code, after)))
            self.assertFalse(all(classify_changes.documentation_only(name) for name in classify_changes.changed_files(before, after)))
            command(self.root, "git", "mv", "app.rs", "app.md")
            command(self.root, "git", "commit", "-qm", "rename")
            renamed = command(self.root, "git", "rev-parse", "HEAD")
            paths = classify_changes.changed_files(after, renamed)
            self.assertIn("app.rs", paths)
            self.assertIn("app.md", paths)
            self.assertIn("image/jellybox-diagnose.sh", classify_changes.changed_files("0" * 40, after))
            with self.assertRaises(subprocess.CalledProcessError):
                classify_changes.changed_files("1" * 40, after)

    def make_base(self, include_cmdline=True):
        cache = self.root / ".cache"
        cache.mkdir()
        raw = cache / "fixture.img"
        with raw.open("wb") as stream:
            stream.truncate(20 * 1024 * 1024)
            mbr = bytearray(512)
            mbr[450] = 0x0E
            struct.pack_into("<II", mbr, 454, 2048, 32768)
            mbr[510:] = b"\x55\xaa"
            stream.write(mbr)
        subprocess.run(["mformat", "-i", f"{raw}@@1048576", "-T", "32768", "::"], check=True)
        config = cache / "fixture.txt"
        config.write_text("fixture\n")
        for name in ("config.txt", "user-data", "network-config", "meta-data"):
            image_tools.mtool("mcopy", raw, 1048576, config, f"::{name}")
        if include_cmdline:
            config.write_text("console=tty1 root=PARTUUID=fixture-02 rootwait init=/firstboot video=HDMI-A-1:3840x2160@30\n")
            image_tools.mtool("mcopy", raw, 1048576, config, "::cmdline.txt")
        compressed = cache / "fixture.img.xz"
        with raw.open("rb") as source, lzma.open(compressed, "wb", preset=0) as target:
            shutil.copyfileobj(source, target)
        recipe = {
            "schema_version": 1,
            "name": "fixture", "release_date": "2026-12-19",
            "architecture": "arm64", "init_format": "cloudinit-rpi",
            "url": "https://downloads.raspberrypi.com/fixture.img.xz",
            "extract_size": raw.stat().st_size,
            "extract_sha256": image_tools.sha256(raw),
            "download_size": compressed.stat().st_size,
            "download_sha256": image_tools.sha256(compressed),
        }
        recipe_path = self.root / "image/fixture.json"
        image_tools.write_json(recipe_path, recipe)
        return compressed, recipe_path

    @unittest.skipUnless(all(shutil.which(x) for x in ("mformat", "mcopy", "mtype", "xz")), "mtools/xz required")
    def test_real_fat_image_build_and_checksum_rejection(self):
        base, recipe = self.make_base()
        output = self.root / ".build/success"
        base_hash = image_tools.sha256(base)
        info = image_tools.build(self.root, recipe, output, self.root / ".cache", base)
        self.assertFalse(info["contains_jellybox_app"])
        self.assertEqual(info["project_version"], "0.0.5")
        self.assertEqual(base_hash, image_tools.sha256(base))
        self.assertEqual(info["download_sha256"], image_tools.sha256(output / info["image"]))
        with tarfile.open(output / info["source_archive"], "r:gz") as archive:
            self.assertEqual(archive.extractfile("version.md").read(), b"Projektversion: `0.0.5`\n")
            source = json.loads((output / "source-manifest.json").read_text())
            for entry in source["files"]:
                if entry["sha256"] is not None:
                    self.assertEqual(hashlib.sha256(archive.extractfile(entry["path"]).read()).hexdigest(), entry["sha256"])
        raw = self.root / ".cache/result.img"
        with lzma.open(output / info["image"], "rb") as source, raw.open("wb") as target:
            shutil.copyfileobj(source, target)
        marker = image_tools.mtool("mtype", raw, 1048576, "::jellybox-build.json", capture_output=True)
        self.assertEqual(json.loads(marker.stdout)["source_sha256"], info["source_sha256"])
        self.assertEqual(info["console_video"], list(image_tools.HDMI_VIDEO))
        actual_cmdline = image_tools.mtool("mtype", raw, 1048576, "::cmdline.txt", capture_output=True)
        self.assertEqual(
            actual_cmdline.stdout,
            b"console=tty1 root=PARTUUID=fixture-02 rootwait init=/firstboot video=HDMI-A-1:1920x1080M@60 video=HDMI-A-2:1920x1080M@60\n",
        )
        for name in ("config.txt", "user-data", "network-config", "meta-data"):
            original = image_tools.mtool("mtype", raw, 1048576, f"::{name}", capture_output=True)
            self.assertEqual(original.stdout, b"fixture\n")
        self.assertEqual(image_tools.sha256(raw), info["extract_sha256"])
        with self.assertRaisesRegex(ValueError, "already exists"):
            image_tools.build(self.root, recipe, output, self.root / ".cache", base)
        changed = json.loads(recipe.read_text())
        changed["download_sha256"] = "0" * 64
        image_tools.write_json(recipe, changed)
        rejected = self.root / ".build/rejected"
        with self.assertRaisesRegex(ValueError, "SHA256 mismatch"):
            image_tools.build(self.root, recipe, rejected, self.root / ".cache", base)
        self.assertFalse(rejected.exists())

    @unittest.skipUnless(all(shutil.which(x) for x in ("mformat", "mcopy", "mtype", "xz")), "mtools/xz required")
    def test_missing_cmdline_aborts_without_artifact(self):
        old_images = [make_artifact(self.root, number) for number in range(1, 7)]
        base, recipe = self.make_base(include_cmdline=False)
        output = self.root / ".build/missing-cmdline"
        with self.assertRaises(subprocess.CalledProcessError):
            image_tools.build(self.root, recipe, output, self.root / ".cache", base)
        self.assertFalse(output.exists())
        self.assertTrue(all(image.exists() for image in old_images))

    @unittest.skipUnless(all(shutil.which(x) for x in ("mformat", "mcopy", "mtype", "xz")), "mtools/xz required")
    def test_successful_build_prunes_old_images_automatically(self):
        old_images = [make_artifact(self.root, number) for number in range(1, 7)]
        base, recipe = self.make_base()
        output = self.root / ".build/new-success"
        info = image_tools.build(self.root, recipe, output, self.root / ".cache", base)
        self.assertTrue((output / info["image"]).exists())
        self.assertTrue(all(not image.exists() for image in old_images[:3]))
        self.assertTrue(all(image.exists() for image in old_images[3:]))

    def test_output_must_remain_inside_build_area(self):
        with self.assertRaisesRegex(ValueError, "must be beneath"):
            image_tools.build(self.root, self.root / "unused.json", self.root / ".build/../outside", self.root / ".cache")


if __name__ == "__main__":
    unittest.main()
