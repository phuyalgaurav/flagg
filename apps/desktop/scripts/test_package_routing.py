import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase
from zipfile import ZipFile

from package_routing import FULL, PORTABLE, SERVICE_FILES, package


def manifest(folder, names):
    lines = [f"{hashlib.sha256((folder / name).read_bytes()).hexdigest()}  {name}\r\n" for name in names]
    (folder / "SHA256SUMS.txt").write_bytes("".join(lines).encode("utf-8-sig"))


class PackageTests(TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.desktop = self.root / "desktop"
        self.service = self.root / "service"
        self.desktop.mkdir()
        self.service.mkdir()
        (self.desktop / "BUILD-INFO.json").write_text(json.dumps({"commit": "abc", "version": "1.2.3"}))
        with ZipFile(self.desktop / PORTABLE, "w") as archive:
            archive.writestr("flagg-desktop.exe", b"tested desktop")
            archive.writestr("Inter-OFL.txt", b"license")
            archive.writestr("Quick Start.txt", b"Flagg Desktop 1.2.3 - Quick Start\nSHA256SUMS.txt\n")
        manifest(self.desktop, [PORTABLE])
        (self.service / "COMMIT.txt").write_bytes(b"abc\r\n")
        for name in SERVICE_FILES:
            (self.service / name).write_bytes(name.encode())
        manifest(self.service, SERVICE_FILES)

    def build(self, output="output", version="1.2.3"):
        package(self.desktop, self.service, self.root / output, "abc", version)
        return self.root / output / FULL

    def test_bundle_is_repeatable_and_contains_only_the_verified_files(self):
        (self.service / "unrelated").write_bytes(b"exclude")
        full = self.build()
        self.assertEqual(full.read_bytes(), self.build("repeat").read_bytes())
        with ZipFile(full) as archive:
            self.assertIsNone(archive.testzip())
            self.assertEqual(archive.read("Flagg/flagg-desktop.exe"), b"tested desktop")
            self.assertIn(b"SHA256SUMS-with-routing.txt", archive.read("Flagg/Quick Start.txt"))
            names = {*SERVICE_FILES, "Quick Start.txt", "Inter-OFL.txt", "flagg-desktop.exe"}
            self.assertEqual(set(archive.namelist()), {"Flagg/" + n for n in names | {"SHA256SUMS.txt"}})
            sums = archive.read("Flagg/SHA256SUMS.txt").decode().splitlines()
            for name in names:
                self.assertIn(f"{hashlib.sha256(archive.read('Flagg/' + name)).hexdigest()}  {name}", sums)
        digest = hashlib.sha256(full.read_bytes()).hexdigest()
        self.assertEqual((full.parent / "SHA256SUMS-with-routing.txt").read_text(), f"{digest}  {FULL}\n")
        with self.assertRaises(ValueError):
            self.build()

    def test_mismatched_builds_are_rejected(self):
        with self.assertRaises(ValueError):
            self.build(version="1.2.4")
        (self.service / "COMMIT.txt").write_text("def")
        with self.assertRaises(ValueError):
            self.build()

    def test_tampered_service_or_portable_zip_is_rejected(self):
        for file in (self.service / SERVICE_FILES[0], self.desktop / PORTABLE):
            original = file.read_bytes()
            file.write_bytes(b"modified")
            with self.assertRaisesRegex(ValueError, "checksum"):
                self.build()
            file.write_bytes(original)
