"""Exercise FlyEnv's macOS install scripts without authorization or a system service.

Matches the scenarios in FlyEnv scripts/macos-helper-installer-test.ts. Only
private fixture copies use substitute executors. Production has no test flags.
"""

import hashlib
import json
import os
from pathlib import Path
import platform
import plistlib
import runpy
import stat
import subprocess
import sys
import tempfile
import unittest

REPO = Path(__file__).resolve().parents[2]
SRC = REPO / "crates/platform/src"
OUTER = (SRC / "install-helper.sh").read_text()
INNER = (SRC / "helper/flyenv-helper-init.sh").read_text()
PLIST = (SRC / "helper/com.flyenv.helper.plist").read_text()
BUNDLE_ID = json.loads((REPO / "nsh.json").read_text())["id"]
LABEL = "com.flyenv.helper"
ROLE = "501:20"
sys.path.insert(0, str(REPO / "scripts"))
ARCHIVE = runpy.run_path(str(REPO / "scripts/archive-macos.py"))
sys.path.pop(0)


def build_helper(file, arch, identifier="flyenv-helper"):
    subprocess.run(["/bin/sh", "build-darwin.sh", arch, file],
                   cwd=REPO / "helper-go", check=True,
                   env={**os.environ, "GOWORK": "off", "GOFLAGS": "",
                        "GOTOOLCHAIN": "local", "GOPROXY": "off"})
    info = subprocess.check_output(["/usr/bin/xcrun", "vtool", "-show-build", file], text=True)
    if "minos 12.0" not in (line.strip() for line in info.splitlines()):
        raise AssertionError(info)
    subprocess.run(["/usr/bin/codesign", "--force", "--sign", "-", "--timestamp=none",
                    "--identifier", identifier, file], check=True, capture_output=True)


def program(path, body):
    path.write_text("#!/bin/sh\nset -eu\n" + body + "\n")
    path.chmod(0o700)
    return str(path)


def replace(script, old, new):
    if old not in script:
        raise AssertionError("Review updated installer input " + old)
    return script.replace(old, str(new))


def mode(path):
    return stat.S_IMODE(path.stat().st_mode)


class MacInstaller(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="flyenv-setup-", dir="/private/tmp")
        self.addCleanup(self.temp.cleanup)
        self.root = root = Path(self.temp.name)
        self.assertEqual(root.resolve(), root)
        self.assertEqual(mode(root), 0o700)
        self.data = root / "user's 中文 data $literal"
        self.data.mkdir()
        self.app = root / "FlyEnv's 中文 $literal.app"
        self.source = self.app / "Contents/Resources/helper/flyenv-helper"
        self.source.parent.mkdir(parents=True)
        self.stage = root / "stage"
        self.stage.mkdir()
        self.library = root / "Library"
        self.dest = self.library / "Application Support/FlyEnv/Helper"
        self.job = self.library / "LaunchDaemons/com.flyenv.helper.plist"
        self.job.parent.mkdir(parents=True)
        self.dest.parent.parent.mkdir(parents=True)
        self.events = root / "events"
        self.protocol(51)
        self.outer = replace(OUTER, "/private/var/root", self.stage)
        # Keep the original argument order and both signature checks. No real
        # issuer credentials are required to test refusal and publication.
        self.checker = program(root / "signature", r'''
case "$*" in
  *--deep*) check=application ;;
  *) check=binary ;;
esac
echo "$check" >> "$TEST_DIR/events"
test "$check" != "$REFUSE"
''')
        self.outer = replace(self.outer, "/usr/bin/codesign", self.checker)
        program(self.source, r'''
test "$1" = --install-darwin-policy
test "$#" = 3
printf 'policy\n%s\n%s\n' "$2" "$3" >> "$TEST_DIR/events"
test "$REFUSE" != policy
printf '{}' > "$TEST_DIR/Library/Application Support/FlyEnv/Helper/policy.json"
''')
        self.inner = replace(INNER, "/private/var/root", self.stage)
        self.inner = replace(self.inner, "/Library/", str(self.library) + "/")
        self.inner = replace(self.inner, "/usr/bin/id", program(root / "account", 'test "$1" = -u\necho 0'))
        self.inner = replace(self.inner, "/bin/launchctl", program(root / "service", r'''
echo "$1" >> "$TEST_DIR/events"
case "$1" in
  print)
    if [ "$REFUSE" = query ]; then echo "Operation failed"; exit 7; fi
    if [ -f "$TEST_DIR/job" ]; then echo ' pid = 12345'; exit 0; fi
    echo 'Could not find service' >&2; exit 1 ;;
  bootout) test "$REFUSE" != stop; /bin/rm "$TEST_DIR/job" ;;
  enable) test "$2" = system/com.flyenv.helper ;;
  bootstrap)
    test "$2" = system
    test "$3" = "$TEST_DIR/Library/LaunchDaemons/com.flyenv.helper.plist"
    if [ "$REFUSE" = bootstrap ]; then exit 5; fi
    echo ready >> "$TEST_DIR/events" ;;
  *) exit 64 ;;
esac
'''))
        self.inner = replace(self.inner, "/bin/kill", program(root / "alive", r'''
test "$1" = -0
test "$2" = 12345
n=$(/bin/cat "$TEST_DIR/count")
test "$n" -lt "$POLL"
echo "$((n+1))" > "$TEST_DIR/count"
'''))
        self.inner = replace(self.inner, "/bin/sleep", program(root / "delay", r'''
test "$1" = 0.25
echo sleep >> "$TEST_DIR/events"
'''))
        # Run the real install utility, but omit the root owner/group flags.
        self.inner = replace(self.inner, "/usr/bin/install", program(root / "publish", r'''
if [ "$1" = -d ]; then
    shift
    test "$1 $2 $3 $4" = "-o root -g wheel"
    shift 4
    exec /usr/bin/install -d "$@"
fi
test "$REFUSE" != publish
test "$1 $2 $3 $4" = "-o root -g wheel"
shift 4
exec /usr/bin/install "$@"
'''))

    def protocol(self, version):
        path = self.app / "Contents/Info.plist"
        path.write_bytes(plistlib.dumps({"CFBundleIdentifier": BUNDLE_ID, "FlyEnvHelperProtocolVersion": version}))

    def execute(self, *, refuse="", rc=0, outer=None, inner=None, pin="production", polls=0, role=ROLE):
        self.events.write_text("")
        (self.root / "count").write_text("0")
        # The shell and all descendants may write only in this disposable root.
        profile = ('(version 1)(allow default)(deny network*)(deny file-write*)'
                   f'(allow file-write* (subpath {json.dumps(str(self.root))}) (literal "/dev/null"))'
                   '(deny process-exec (regex #"/(su|sudo|launchctl|osascript|installer)$"))')
        run = subprocess.run(
            ["/usr/bin/sandbox-exec", "-p", profile, "/bin/sh", "-c", outer or self.outer,
             "flyenv", self.source, role, self.data, inner or self.inner, PLIST, pin],
            cwd=self.root, env={"TEST_DIR": str(self.root), "REFUSE": refuse, "POLL": str(polls),
                                "PATH": "/usr/bin:/bin:/usr/sbin:/sbin", "LC_ALL": "C"},
            capture_output=True, text=True, timeout=20)
        self.assertEqual(run.returncode, rc, run.stderr)
        self.assertEqual(list(self.stage.iterdir()), [])
        self.log = self.events.read_text().splitlines()
        return run.stderr

    def test_bundle_and_job_identity(self):
        job = plistlib.loads(PLIST.encode())
        self.assertEqual(job["Label"], LABEL)
        self.assertEqual(job["AssociatedBundleIdentifiers"], [BUNDLE_ID])
        self.assertEqual(job["ProgramArguments"], ["/Library/Application Support/FlyEnv/Helper/flyenv-helper"])
        self.assertTrue(job["RunAtLoad"] and job["KeepAlive"])
        self.assertIn('identifier "' + BUNDLE_ID + '"', OUTER)
        self.assertIn('identifier "flyenv-helper"', OUTER)
        self.assertEqual(OUTER.count('subject.OU] = "956BZQ2F2P"'), 2)

    def test_only_three_private_files_and_no_inherited_acl_or_quarantine(self):
        unrelated = self.source.parent.parent / "locked"
        unrelated.write_text("Do not stage")
        subprocess.run(["/usr/bin/xattr", "-w", "com.apple.quarantine", "0083;0;fixture;", self.source], check=True)
        self.allow_inheritance(self.stage)
        check = r'''
set -eu
directory=$(/usr/bin/dirname "$0")
test "$(/usr/bin/find "$directory" -type f | /usr/bin/wc -l)" -eq 3
for file in "$0" "$1" "$2" "$directory"; do
  if /usr/bin/xattr -p com.apple.quarantine "$file" >/dev/null 2>&1; then exit 71; fi
  if /bin/ls -lde "$file" | /usr/bin/grep -Eq '^[[:space:]]+[0-9]+:.*allow'; then exit 72; fi
done
printf 'staged\n%s\n%s\n' "$3" "$4" >> "$TEST_DIR/events"
'''
        subprocess.run(["/usr/bin/chflags", "uchg", unrelated], check=True)
        try:
            self.execute(inner=check)
            self.assertEqual(self.log, ["application", "binary", "staged", ROLE, str(self.data)])
        finally:
            subprocess.run(["/usr/bin/chflags", "nouchg", unrelated], check=True)

    def allow_inheritance(self, directory):
        subprocess.run(["/bin/chmod", "+a", "everyone allow read,write,search,file_inherit,directory_inherit", directory], check=True)
        self.addCleanup(subprocess.run, ["/bin/chmod", "-N", directory], check=True)

    def test_source_and_staged_signature_rejections_do_not_publish(self):
        for which in ("application", "binary"):
            with self.subTest(which=which):
                detail = self.execute(refuse=which, rc=1)
                self.assertIn("FLYENV_HELPER_INSTALL_ERROR:helper_signature_invalid:", detail)
                self.assertIn("FlyEnv " + ("application signature or resources" if which == "application" else "helper signature"), detail)
                self.assertNotIn("print", self.log)
                self.assertFalse(self.dest.exists())

    def test_wrong_protocol_stops_before_staging_binary(self):
        self.protocol(50)
        self.assertIn("helper_version_mismatch:", self.execute(rc=1))
        self.assertEqual(self.log, ["application"])

    def test_signal_cleans_private_stage_before_any_install(self):
        for signal, code in (("HUP", 129), ("INT", 130), ("TERM", 143)):
            with self.subTest(signal=signal):
                pivot = '/bin/chmod -N "$stage"'
                outer = replace(self.outer, pivot, pivot + '\nkill -' + signal + ' "$$"')
                self.execute(rc=code, outer=outer)
                self.assertNotIn("binary", self.log)
                self.assertFalse(self.job.exists())

    def test_symlinked_source_is_not_used(self):
        copy = self.source.with_suffix(".real")
        self.source.rename(copy)
        self.source.symlink_to(copy)
        self.assertIn("helper_signature_invalid:Symlink in installer resource path", self.execute(rc=1))
        self.assertFalse(self.log)

    def test_development_pin_and_real_adhoc_signature(self):
        # As in crates/platform/build.rs. Only inspect the staged file.
        self.source.unlink()
        arch = {"arm64": "arm64", "x86_64": "amd64"}[platform.machine()]
        build_helper(self.source, arch)
        pin = hashlib.sha256(self.source.read_bytes()).hexdigest()
        outer = replace(OUTER, "/private/var/root", self.stage)
        probe = 'test -f "$1" && test -f "$2" && echo verified >> "$TEST_DIR/events"'
        self.assertIn("Explicit administrator development installation:",
                      self.execute(outer=outer, inner=probe, pin=pin))
        self.assertEqual(self.log, ["verified"])
        self.assertIn("helper_signature_invalid:", self.execute(outer=outer, inner=probe, pin="0" * 64, rc=1))
        self.assertFalse(self.log)

    def test_archive_uses_the_native_build_and_copies_only_bytes(self):
        self.source.unlink()
        binary = self.root / "helper for this processor"
        arch = {"arm64": "arm64", "x86_64": "amd64"}[platform.machine()]
        build_helper(binary, arch)
        binary.chmod(0o700)
        subprocess.run(["/usr/bin/xattr", "-w", "com.apple.quarantine", "0083;0;fixture;", binary], check=True)
        ARCHIVE["embed_site_helper"](self.app, binary)
        self.assertEqual(mode(self.source), 0o755)
        self.assertEqual(mode(binary), 0o700)
        self.assertEqual(self.source.read_bytes(), binary.read_bytes())
        def attrs(path):
            return subprocess.check_output(["/usr/bin/xattr", path], text=True).splitlines()

        self.assertNotIn("com.apple.quarantine", attrs(self.source))
        self.assertIn("com.apple.quarantine", attrs(binary))
        with self.assertRaises(ValueError):
            ARCHIVE["embed_site_helper"](self.app, binary)

    def local_app(self, architecture):
        binary = self.app / "Contents/MacOS/FlyEnv"
        binary.parent.mkdir()
        subprocess.run(["/usr/bin/xcrun", "clang", "-arch", architecture, "-x", "c", "-", "-o", binary],
                       input=b"int main(void) { return 0; }", check=True)
        info = self.app / "Contents/Info.plist"
        info.write_bytes(plistlib.dumps({
            **plistlib.loads(info.read_bytes()), "CFBundleExecutable": binary.name,
            "CFBundlePackageType": "APPL", "CFBundleVersion": "1",
        }))
        self.source.unlink()
        build_helper(self.source, {"arm64": "arm64", "x86_64": "amd64"}[platform.machine()])
        subprocess.run(["/usr/bin/codesign", "--force", "--sign", "-", "--timestamp=none",
                        "--identifier", BUNDLE_ID, self.app], check=True, capture_output=True)

    def test_archive_cannot_embed_native_helper_in_another_architecture_app(self):
        self.local_app({"arm64": "x86_64", "x86_64": "arm64"}[platform.machine()])
        ARCHIVE["verify"](self.app)
        with self.assertRaisesRegex(ValueError, "architecture"):
            ARCHIVE["verify_input"](self.app)

    def test_adhoc_archive_does_not_authorize_a_production_install(self):
        self.local_app(platform.machine())
        ARCHIVE["verify_input"](self.app)
        ARCHIVE["verify_site_helper"](self.source)
        outer = replace(OUTER, "/private/var/root", self.stage)
        message = self.execute(outer=outer, rc=1)
        self.assertIn("helper_signature_invalid:FlyEnv application signature", message)
        self.assertFalse(self.log)
        self.assertFalse(self.dest.exists())

    def test_archive_rejects_wrong_architecture_identifier_and_tampering(self):
        self.source.unlink()
        binary = self.root / "helper"
        other = {"arm64": "amd64", "x86_64": "arm64"}[platform.machine()]
        native = {"arm64": "arm64", "x86_64": "amd64"}[platform.machine()]
        build_helper(binary, other)
        with self.assertRaisesRegex(ValueError, "architecture"):
            ARCHIVE["embed_site_helper"](self.app, binary)
        build_helper(binary, native, "different-helper")
        with self.assertRaises(subprocess.CalledProcessError):
            ARCHIVE["embed_site_helper"](self.app, binary)
        build_helper(binary, native)
        link = self.root / "alias"
        link.symlink_to(binary)
        with self.assertRaises(ValueError):
            ARCHIVE["embed_site_helper"](self.app, link)
        with binary.open("r+b") as stream:
            stream.seek(65536)
            byte = stream.read(1)[0]
            stream.seek(65536)
            stream.write(bytes([byte ^ 1]))
        with self.assertRaises(subprocess.CalledProcessError):
            ARCHIVE["embed_site_helper"](self.app, binary)
        self.assertFalse(self.source.exists())

    def test_invalid_account_is_rejected_before_publication(self):
        self.assertIn("invalid installation account", self.execute(role="501:20:0", rc=1))
        self.assertNotIn("print", self.log)

    def test_delayed_exit_and_verified_launch_order(self):
        (self.root / "job").touch()
        self.execute(polls=28)
        self.assertEqual(self.log[:4], ["application", "binary", "print", "bootout"])
        self.assertEqual(self.log[4:-7], ["print", "sleep"] * 28)
        self.assertEqual(self.log[-7:], ["print", "policy", ROLE, str(self.data), "enable", "bootstrap", "ready"])
        self.assertEqual(self.job.read_text(), PLIST)
        self.assertEqual((self.dest / "flyenv-helper").read_bytes(), self.source.read_bytes())
        self.assertEqual((mode(self.job), mode(self.dest / "flyenv-helper")), (0o644, 0o755))

    def test_query_or_stop_failure_preserves_old_policy(self):
        self.dest.mkdir(parents=True)
        policy = self.dest / "policy.json"
        policy.write_text("unchanged")
        (self.root / "job").touch()
        for failure in ("query", "stop"):
            self.execute(refuse=failure, rc=1)
            self.assertNotIn("policy", self.log)
            self.assertEqual(policy.read_text(), "unchanged")
            self.assertFalse(self.job.exists())

    def test_policy_and_write_failures_do_not_register(self):
        for failure in ("policy", "publish"):
            self.execute(refuse=failure, rc=1)
            self.assertNotIn("bootstrap", self.log)
            self.assertFalse(self.job.exists())

    def test_launch_failure_keeps_real_exit_status(self):
        self.execute(refuse="bootstrap", rc=5)
        self.assertEqual(self.log[-1], "bootstrap")

    def test_existing_directories_and_policy_acl(self):
        self.dest.mkdir(parents=True)
        self.dest.parent.chmod(0o775)
        self.dest.chmod(0o777)
        self.allow_inheritance(self.dest)
        self.execute()
        self.assertEqual((mode(self.dest.parent), mode(self.dest)), (0o775, 0o777))
        self.assertNotIn(b"allow", subprocess.check_output(["/bin/ls", "-le", self.dest / "policy.json"]))
        self.assertIn(b"allow", subprocess.check_output(["/bin/ls", "-lde", self.dest]))

    def test_missing_directories_allow_traversal(self):
        self.execute()
        self.assertEqual((mode(self.dest.parent), mode(self.dest)), (0o755, 0o755))


if __name__ == "__main__":
    if sys.platform != "darwin" or os.geteuid() == 0:
        raise SystemExit("Use an ordinary macOS account")
    unittest.main()
