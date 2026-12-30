"""macOS prompt identity and result regressions. Never request authorization."""
import hashlib
import os
from pathlib import Path
import plistlib
import shlex
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "crates/platform/src/elevation/prompt"
ACTION = "do shell script cmd with administrator privileges"
PIN = "a1" * 32
IDENTIFIER = "com.flyenv.native.poc.helper-prompt"
ICON = "6e21c1759177f5515e6dfe44f8a7a7de06aeb5126983b27ab8102897fa14a66a"


@unittest.skipUnless(sys.platform == "darwin", "macOS applets")
class Prompt(unittest.TestCase):
    def setUp(self):
        private = tempfile.TemporaryDirectory(prefix="flyenv prompt's ", dir="/private/tmp")
        self.addCleanup(private.cleanup)
        self.base = Path(private.name)
        self.prompt = self.base / "src/elevation/prompt"
        self.app = self.base / "FlyEnv.app"
        self.helper = self.base / "a helper's file"
        self.data = self.base / "站点 '$HOME' ;$(false)\nsecond line"
        self.data.mkdir()
        self.assertTrue((SOURCE / "build.sh").is_file())
        shutil.copytree(SOURCE, self.prompt)
        entry = self.prompt / "main.applescript"
        text = entry.read_text()
        self.assertEqual(text.count(ACTION), 1)
        text = text.replace(ACTION, 'do shell script cmd')
        self.assertNotIn("administrator privileges", text)
        entry.write_text(text)
        # Only this harmless stand-in can ever be executed. No install files
        # are copied into this temporary source tree.
        (self.base / "src/install-helper.sh").write_text("""set -eu
test "$#" -eq 6
for part in "$@"; do printf '%s' "$part" >> "$3/seen"; printf '\\0' >> "$3/seen"; done
if [ -s "$1" ]; then /bin/cat "$1" >&2; exit 19; fi
""")
        self.helper.write_bytes(b"")
        resources = self.base / "src/helper"
        resources.mkdir()
        self.body = "literal 'lines\\\\\\n\nFLYENV_HELPER_INSTALL_ERROR:helper_acl_invalid:decoy\n"
        self.plist = "<plist>\n'\n</plist>\n"
        (resources / "flyenv-helper-init.sh").write_text(self.body)
        (resources / "com.flyenv.helper.plist").write_text(self.plist)

    def build(self, mode=PIN):
        subprocess.run(["/bin/sh", self.prompt / "build.sh", self.app, mode], check=True)
        return self.app / "Contents"

    def invoke(self, *args):
        binary = self.app / "Contents/MacOS/applet"
        return subprocess.run([binary, *args], env={}, cwd="/", capture_output=True,
                              timeout=20, check=True).stdout

    def test_identity_literal_arguments_and_real_error(self):
        contents = self.build()
        props = plistlib.loads((contents / "Info.plist").read_bytes())
        self.assertEqual(props["CFBundleName"], "FlyEnv Password Prompt")
        self.assertTrue(props["LSUIElement"])
        self.assertEqual(props["CFBundleIdentifier"], IDENTIFIER)
        self.assertEqual(props["CFBundleIconFile"], "applet.icns")
        icon = contents / "Resources/applet.icns"
        self.assertEqual(hashlib.sha256(icon.read_bytes()).hexdigest(), ICON)
        self.assertEqual(self.invoke(self.helper, self.data), b"0\n")
        expected = [self.helper, f"{os.getuid()}:{os.getgid()}", self.data, self.body, self.plist, PIN]
        self.assertEqual((self.data / "seen").read_bytes(),
                         b"".join(os.fsencode(x) + b"\0" for x in expected))
        for code in ["signature", "acl", "version"]:
            label = "version_mismatch" if code == "version" else code + "_invalid"
            detail = f"codesign diagnostic\nFLYENV_HELPER_INSTALL_ERROR:helper_{label}:detail (1)"
            self.helper.write_text(detail)
            reply = self.invoke(self.helper, self.data).decode().replace("\r", "\n")
            self.assertEqual(reply, "19\n" + detail)
        subprocess.run(["/usr/bin/codesign", "--verify", "--strict",
                        "--all-architectures", self.app], check=True)
        icon.write_bytes(b"tampered")
        self.assertNotEqual(subprocess.run(["/usr/bin/codesign", "--verify", "--strict",
                                           self.app], capture_output=True).returncode, 0)

    def test_cancelled_request_never_runs_command_or_emits_success(self):
        entry = self.prompt / "main.applescript"
        text = entry.read_text()
        self.assertEqual(text.count("do shell script cmd"), 1)
        entry.write_text(text.replace("do shell script cmd", 'error "cancelled" number -128'))
        self.build()
        self.assertEqual(self.invoke(self.helper, self.data), b"")
        self.assertFalse((self.data / "seen").exists())

    def test_real_install_resources_reach_the_fixed_command_as_literal_arguments(self):
        # Inspect the command in a separate copy of the applet. Do not execute
        # any part of the installation script, even without elevation.
        entry = self.prompt / "main.applescript"
        text = entry.read_text()
        self.assertEqual(text.count("do shell script cmd"), 1)
        capture = text.replace("do shell script cmd", 'my replyToFlyEnv(7, cmd)\n        return')
        self.assertNotIn("do shell script cmd", capture)
        entry.write_text(capture)
        bootstrap, inner, job = ["install-helper.sh", "helper/flyenv-helper-init.sh",
                                 "helper/com.flyenv.helper.plist"]
        for path in (bootstrap, inner, job):
            shutil.copyfile(ROOT / "crates/platform/src" / path, self.base / "src" / path)
        self.build()
        data = self.invoke(self.helper, self.data).decode()
        code, command = data.split("\n", 1)
        self.assertEqual(code, "7")
        files = [self.base / "src" / name for name in [bootstrap, inner, job]]
        self.assertEqual(shlex.split(command), [
            "/usr/bin/env", "-i", "PATH=/usr/bin:/bin:/usr/sbin:/sbin", "/bin/sh", "-c",
            files[0].read_text(), "flyenv", str(self.helper), f"{os.getuid()}:{os.getgid()}",
            str(self.data), files[1].read_text(), files[2].read_text(), PIN])
        self.assertFalse((self.data / "seen").exists())

    def test_signed_profile_and_script_are_both_required(self):
        contents = self.build()
        def verify(profile):
            requirement = f'=identifier "{IDENTIFIER}" and info[FlyEnvHelperAuthorization] = "{profile}"'
            return subprocess.run(["/usr/bin/codesign", "--verify", "--strict", "--deep",
                                   "--all-architectures", "-R", requirement, self.app],
                                  capture_output=True).returncode
        self.assertEqual(verify(PIN), 0)
        self.assertNotEqual(verify("production"), 0)
        self.assertNotEqual(verify("b" * 64), 0)
        (contents / "Resources/Scripts/main.scpt").write_bytes(b"changed")
        self.assertNotEqual(verify(PIN), 0)

    def test_invalid_calls_are_not_an_authorization_cancel(self):
        self.build()
        for args in [(), (self.helper,), (self.helper, self.data, "ignored"),
                     (self.helper, "relative"), ("/unexpected/helper", self.data)]:
            with self.subTest(args=args):
                status, _, diagnostic = self.invoke(*args).partition(b"\n")
                self.assertNotIn(status, [b"", b"0", b"-128"])
                self.assertTrue(diagnostic)
        self.assertFalse((self.data / "seen").exists())

    def test_unrelated_application_cannot_pick_an_installer(self):
        self.app = self.base / "Host's App.app/Contents/Helpers/FlyEnv.app"
        self.app.parent.mkdir(parents=True)
        self.build("production")
        self.assertIn(b"helper_signature_invalid", self.invoke(self.helper, self.data))
        self.assertFalse((self.data / "seen").exists())
        packaged = self.app.parent.parent / "Resources/helper/flyenv-helper"
        packaged.parent.mkdir(parents=True)
        packaged.write_bytes(b"")
        self.assertEqual(self.invoke(packaged, self.data), b"0\n")
        fields = (self.data / "seen").read_bytes().split(b"\0")
        self.assertEqual(fields[0], os.fsencode(packaged))
        self.assertEqual(fields[5], b"production")

    def test_destination_or_profile_must_not_be_substituted(self):
        other = self.base / "other"
        other.mkdir()
        self.app.symlink_to(other)
        for mode in [PIN, "untrusted", ""]:
            result = subprocess.run(["/bin/sh", self.prompt / "build.sh", self.app, mode],
                                    capture_output=True)
            self.assertNotEqual(result.returncode, 0)
        self.assertEqual(list(other.iterdir()), [])
        self.app.unlink()
        for mode in ["untrusted", ""]:
            result = subprocess.run(["/bin/sh", self.prompt / "build.sh", self.app, mode],
                                    capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertFalse(self.app.exists())


if __name__ == "__main__":
    unittest.main()
