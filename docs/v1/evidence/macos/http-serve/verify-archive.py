"""Check a locally built NSH release and retain its signed unpacked app for AX."""
from argparse import ArgumentParser
from hashlib import file_digest
from pathlib import Path
import plistlib
from subprocess import check_output, run
from zipfile import ZipFile

parser = ArgumentParser(description=__doc__)
parser.add_argument("distribution", type=Path)
parser.add_argument("unpacked", type=Path)
args = parser.parse_args()
app_name = "FlyEnv Native PoC.app"
zip_name = "FlyEnv-Native-PoC-macOS-arm64.zip"
package = args.distribution.resolve(strict=True) / zip_name


def digest(file):
    with file.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


with ZipFile(package) as archive:
    assert archive.testzip() is None
    files = [name for name in archive.namelist() if not name.endswith("/")]
    notices = [name for name in files if name.startswith("Licenses/")]
    assert notices and any(name.startswith(app_name + "/Contents/MacOS/") for name in files)
    print(f"ZIP CRC verified; {len(notices)} license files in the archive.", flush=True)

print(f"ZIP: {package.stat().st_size} bytes SHA-256 {digest(package)}", flush=True)
args.unpacked.mkdir()
run(["/usr/bin/ditto", "-x", "-k", package, args.unpacked], check=True, timeout=90)
bundle = args.unpacked / app_name
run(["/usr/bin/codesign", "--verify", "--deep", "--strict", bundle], check=True, timeout=20)
signature = run(["/usr/bin/codesign", "-dvv", bundle], capture_output=True,
                check=True, timeout=20, text=True).stderr
assert "Signature=adhoc" in signature
info = plistlib.loads((bundle / "Contents/Info.plist").read_bytes())
assert info["CFBundleIdentifier"] == "com.flyenv.native.poc"
executable = Path("Contents/MacOS") / info["CFBundleExecutable"]
program = bundle / executable
assert digest(program) == digest(args.distribution / app_name / executable)
arch = check_output(["/usr/bin/lipo", "-archs", program], text=True).strip()
assert arch == "arm64"
print(f"Unpacked {info['CFBundleIdentifier']} {info['CFBundleShortVersionString']} "
      f"build {info['CFBundleVersion']}, valid ad-hoc signature, {arch} executable; "
      f"{program.stat().st_size} bytes SHA-256 {digest(program)}.", flush=True)
