"""Offline packager checks. No helper is installed or executed."""
from pathlib import Path
import runpy
import subprocess
import sys
import tarfile
import tempfile
import unittest
from zipfile import ZipFile
from unittest.mock import patch

from package_helper import stage_helper

ARCHIVE = Path(__file__).with_name("archive-linux.py")


class Packager(unittest.TestCase):
    def test_windows_primary_and_backup(self):
        for arch, machine in (("amd64", 0x8664), ("arm64", 0xAA64)):
            with self.subTest(arch=arch), tempfile.TemporaryDirectory() as tmp:
                output = Path(tmp) / "staged"
                subprocess.run([sys.executable, "-B", ARCHIVE.with_name("package_helper.py"),
                                "--arch", arch, output], check=True)
                primary = (output / "helper/flyenv-helper.exe").read_bytes()
                offset = int.from_bytes(primary[60:64], "little")
                self.assertEqual(primary[:2], b"MZ")
                self.assertEqual(primary[offset:offset + 4], b"PE\0\0")
                self.assertEqual(int.from_bytes(primary[offset + 4:offset + 6], "little"), machine)
                self.assertEqual((output / "helper/flyenv-helper-backup.exe").read_bytes(), primary)
                for notice in ("Go-winio.txt", "Go-x-sys.txt", "FlyEnv-Helper.txt"):
                    self.assertTrue((output / "Licenses" / notice).stat().st_size)

    def test_windows_desktop_layout_and_rejection(self):
        script = ARCHIVE.with_name("archive-windows.py")
        check = runpy.run_path(str(script))["check_archive"]
        for arch, target, machine in (("amd64", "x86_64", 0x8664), ("arm64", "aarch64", 0xAA64)):
            with self.subTest(arch=arch), tempfile.TemporaryDirectory() as tmp:
                stage = Path(tmp)
                stage_helper(stage, "windows", arch)
                # Use an actual PE as a stand-in for the matching NSH binary.
                exe = stage / "helper/flyenv-helper.exe"
                stock = stage / "stock.zip"
                with ZipFile(stock, "w") as archive:
                    archive.write(exe, "FlyEnv/FlyEnv.exe")
                    archive.writestr("FlyEnv/bundle", b"application bundle")
                with ZipFile(stock) as archive:
                    with self.assertRaisesRegex(ValueError, "target"):
                        check(archive, 0)
                args = [str(script), str(stock), "--target", target + "-pc-windows-msvc"]
                with patch.object(sys, "argv", args), patch("release_notices.collect_notices"):
                    runpy.run_path(str(script), run_name="__main__")
                with ZipFile(stage / f"FlyEnv-Native-PoC-Windows-{arch}.zip") as release:
                    self.assertIsNone(release.testzip())
                    with self.assertRaisesRegex(ValueError, "without helper"):
                        check(release, machine)
                    release.extractall(stage / "extracted")
                desktop = stage / "extracted/FlyEnv"
                self.assertEqual((desktop / "bundle").read_bytes(), b"application bundle")
                for name in ("FlyEnv.exe", "helper/flyenv-helper.exe", "helper/flyenv-helper-backup.exe"):
                    self.assertEqual((desktop / name).read_bytes(), exe.read_bytes())
                for notice in ("Go-winio.txt", "Go-x-sys.txt", "FlyEnv-Helper.txt"):
                    self.assertTrue((desktop / "Licenses" / notice).stat().st_size)

    def test_linux_stock_archive_and_machine(self):
        packager = runpy.run_path(str(ARCHIVE))
        for arch, machine, target, name in (("amd64", 62, "x86_64", "x64"), ("arm64", 183, "aarch64", "arm64")):
            with self.subTest(arch=arch), tempfile.TemporaryDirectory() as tmp:
                stage = Path(tmp)
                # A real ELF of the expected machine stands in for NSH in the stock archive.
                stage_helper(stage, "linux", arch)
                stock = stage / "stock.tar.gz"
                with tarfile.open(stock, "w:gz") as archive:
                    archive.add(stage / "helper/flyenv-helper", arcname=packager["RUNNER"])
                args = [str(ARCHIVE), str(stock), "--target", target + "-unknown-linux-gnu"]
                with patch.object(sys, "argv", args), patch("release_notices.collect_notices"):
                    runpy.run_path(str(ARCHIVE), run_name="__main__")
                output = stage / f"FlyEnv-Native-PoC-Linux-{name}.tar.gz"
                with tarfile.open(output) as archive:
                    helper = archive.getmember(packager["HELPER"] + "/flyenv-helper")
                    self.assertTrue(helper.isfile() and helper.mode & 0o111)
                    binary = archive.extractfile(helper).read()
                    self.assertEqual(binary[:6], b"\x7fELF\x02\x01")
                    self.assertEqual(int.from_bytes(binary[18:20], "little"), machine)
                    self.assertEqual(binary, archive.extractfile(packager["RUNNER"]).read())
                    for notice in ("Go-x-sys.txt", "FlyEnv-Helper.txt"):
                        self.assertGreater(archive.getmember("Licenses/" + notice).size, 0)
                    with self.assertRaisesRegex(ValueError, "without a Helper"):
                        packager["check_archive"](archive, machine)


if __name__ == "__main__":
    unittest.main()
