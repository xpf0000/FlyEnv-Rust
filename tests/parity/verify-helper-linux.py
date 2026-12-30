"""Run the ARM64 systemd Helper tests in a throwaway vfkit VM on Apple Silicon.

Use trusted, local Debian 13 packages and Linux test binaries. No network,
shared filesystem, host system directories or persistent guest disks are used.
See docs/v1/evidence/linux/helper.md for inputs and build commands.
"""
import argparse
import gzip
import hashlib
import io
import lzma
from pathlib import Path
import re
import secrets
import stat
import subprocess
import tarfile
import tempfile


ROOT = Path(__file__).resolve().parents[2]
PACKAGES = """
base-files bash busybox-static ca-certificates coreutils dbus dbus-bin dbus-daemon
dbus-session-bus-common dbus-system-bus-common debconf debianutils findutils gcc-14-base
grep init-system-helpers iproute2 kmod libacl1 libapparmor1 libattr1 libaudit-common
libaudit1 libblkid1 libbpf1 libbsd0 libc-bin libc6 libcap-ng0 libcap2 libcap2-bin
libcom-err2 libcrypt1 libdb5.3t64 libdbus-1-3 libelf1t64 libexpat1 libgcc-s1 libgmp10
libgssapi-krb5-2 libk5crypto3 libkeyutils1 libkmod2 libkrb5-3 libkrb5support0 liblastlog2-2
liblsof0 libmd0 libmnl0 libmount1 libncursesw6 libpam-modules libpam-modules-bin
libpam-runtime libpam0g libpcre2-8-0 libproc2-0 libseccomp2 libselinux1 libsmartcols1
libsodium23 libsqlite3-0 libssl3t64 libsystemd-shared libsystemd0 libtinfo6 libtirpc-common
libtirpc3t64 libudev1 libuuid1 libwrap0 libxtables12 libzstd1 lsof mount nginx nginx-common
openssl openssl-provider-legacy procps pure-ftpd pure-ftpd-common sed sudo systemd
systemd-sysv util-linux zlib1g apache2-bin openjdk-21-jre-headless tomcat10 tomcat10-common
libapr1t64 libaprutil1-dbd-sqlite3 libaprutil1-ldap libaprutil1t64 libbrotli1 libbz2-1.0
curl libcurl4t64 libeclipse-jdt-core-compiler-batch-java libeclipse-jdt-core-java libffi8
libgnutls30t64 libhogweed6t64 libidn2-0 libjansson4 libjpeg62-turbo liblcms2-2 libldap2
liblua5.4-0 liblzma5 libnettle8t64 libnghttp2-14 libnghttp3-9 libnspr4 libnss3 libnss3-tools
libp11-kit0 libpcsclite1 libpsl5t64 librtmp1 libsasl2-2 libsasl2-modules-db libssh2-1t64
libstdc++6 libtasn1-6 libtomcat10-java libunistring5 libxml2
""".split()

INIT = r"""#!/bin/busybox sh
export PATH=/usr/bin:/usr/sbin
/bin/busybox mount -t devtmpfs devtmpfs /dev
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox mount -t tmpfs tmpfs /run
/bin/busybox mkdir -p /dev/pts
/bin/busybox mount -t devpts devpts /dev/pts
exec >/dev/hvc0 2>&1
/bin/busybox insmod /virtio-rng.ko
/bin/busybox insmod /autofs4.ko
echo "GUEST_INIT $(uname -a)"
echo "VIRTUAL_ONLY" >/run/flyenv-isolated
chown 1000:1000 /guest-ephemeral
echo "127.0.0.1 localhost" >/etc/hosts
mkdir -p /home/fly/Data /run/user/1000 /usr/local/bin
chown -R 1000:1000 /home/fly /run/user/1000
chmod 1777 /tmp
exec /usr/lib/systemd/systemd --unit=flyenv-test.service --log-target=console --show-status=yes
echo "SYSTEMD FAILED"
"""

# This script is included as an inert file in the RAM disk. The host never
# invokes a Linux installer, a service manager, sudo or a cross-built test.
VERIFY = r"""#!/usr/bin/bash
set -euo pipefail
test "$(cat /run/flyenv-isolated)" = VIRTUAL_ONLY
test "$(cat /etc/hostname)" = helper-test
test "$PPID" = 1
exec >/dev/hvc0 2>&1
trap 'status=$?; echo "GUEST_DONE status=$status"; /bin/busybox poweroff -f' EXIT
export SYSTEMD_PAGER=cat SYSTEMD_COLORS=0
ip link set lo up
mkdir -p /run/dbus /var/lib/dbus
systemctl start dbus.socket
systemctl start dbus.service
mkdir -p /usr/local/share/ca-certificates /etc/ssl/certs /etc/ca-certificates/update.d
touch /etc/ca-certificates.conf
uname -a
systemctl --version | head -1
as_user() {
  setpriv --reuid=1000 --regid=1000 --clear-groups "$@"
}
install_and_check() {
  /bin/bash /install /test-helper 1000:1000 /home/fly/Data
  sleep 1
  systemctl is-active flyenv-helper
  systemctl is-enabled flyenv-helper
}
# Use actual Tomcat startup scripts, JARs and profiles from the Debian packages.
# Recreate the upstream in-tree layout without Debian's post-install side effects.
export JAVA_HOME=/usr/lib/jvm/java-21-openjdk-arm64
cp -a /usr/share/tomcat10/etc /usr/share/tomcat10/conf
for jar in /usr/share/tomcat10/lib/*.jar; do
  if [ -L "$jar" ] && [ -e "$jar" ]; then
    cp -L "$jar" "$jar.copy"
    mv -f "$jar.copy" "$jar"
  fi
done
mkdir -p /etc/apache2
printf 'LoadModule mpm_event_module /usr/lib/apache2/modules/mod_mpm_event.so\nListen 127.0.0.1:18089\n' > /etc/apache2/apache2.conf
cp /etc/apache2/apache2.conf /usr/apache2.conf
as_user env HOME=/home/fly USER=fly LOGNAME=fly PATH=/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin \
  FLYENV_POC_HOME=/home/fly/Data /test-app linux_before_install_ --ignored --test-threads=1 --nocapture
as_user /test-go -test.timeout=20s -test.run 'TestHelperSiteEditorUsesEnrolledRootAndExactPreview|TestNativeLinuxServiceOptions|TestLinuxServiceBusiness|TestLinuxStrictRequests|TestLinuxRejectsLegacyRootOperations|TestLinuxPortOwnershipQuery|TestLinuxCAUpdateFailureIsRetryable|TestSiteCAOnlyImportsBoundSnapshot|TestLinuxNativeSiteCAKeepsForeignAnchorAndChecksBoundArguments' -test.v
as_user /test-ftp --test-threads=1 --nocapture
as_user env FLYENV_PURE_FTPD_BIN=/usr/sbin/pure-ftpd /test-ftp real_account_round_trip --ignored --nocapture
as_user /test-numa --nocapture
as_user /test-nginx listen_ports --nocapture
as_user /test-rust 'helper::' 'a_pending_helper_prompt_is_still_cancelled_at_shutdown' --nocapture
install_and_check
chmod 600 /etc/hosts
as_user env HOME=/home/fly USER=fly LOGNAME=fly PATH=/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin \
  FLYENV_POC_HOME=/home/fly/Data /test-app linux_private_manual_hosts --ignored --test-threads=1 --nocapture
test "$(stat -c %a /etc/hosts)" = 600
chmod 644 /etc/hosts
as_user /test-rust linux_guest_signed_foreground_services --ignored --nocapture
as_user /test-client certificates::registered:: --nocapture
as_user /test-client helper_ports_ --nocapture
as_user /test-client named_sites_can_share --nocapture
as_user /test-client installed_linux_helper_site_sync_editor_and_shutdown --ignored --nocapture
install_and_check
as_user env HOME=/home/fly USER=fly LOGNAME=fly PATH=/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin \
  FLYENV_POC_HOME=/home/fly/Data /test-app linux_guest_hosts_startup_and_switches --ignored --nocapture
echo "127.0.0.1 helper-test" >> /etc/hosts
as_user env HOME=/home/fly USER=fly LOGNAME=fly PATH=/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin \
  FLYENV_POC_HOME=/home/fly/Data /test-app linux_guest_ --skip linux_guest_hosts_startup_and_switches --ignored --test-threads=1 --nocapture
# Remove only this guest's public CA between independent import triggers.
for trigger in certificate sibling launch; do
  test "$(cat /run/flyenv-isolated)" = VIRTUAL_ONLY
  anchor=/usr/local/share/ca-certificates/FlyEnv-Root-CA.crt
  /bin/busybox cmp "$anchor" /home/fly/Data/hosts/certificates/authority/FlyEnv-Root-CA.crt
  mv "$anchor" /run/flyenv-public-ca-fixture
  chmod 644 /run/flyenv-public-ca-fixture
  # Debian replaces the bundle only when at least one certificate is selected.
  echo mozilla/ISRG_Root_X1.crt > /etc/ca-certificates.conf
  update-ca-certificates --fresh
  /bin/busybox cmp /usr/share/ca-certificates/mozilla/ISRG_Root_X1.crt /etc/ssl/certs/ca-certificates.crt
  if openssl verify -CAfile /etc/ssl/certs/ca-certificates.crt /run/flyenv-public-ca-fixture >/dev/null 2>&1; then
    echo "Tomcat test cannot start with a previously trusted FlyEnv CA"
    exit 1
  fi
  as_user env HOME=/home/fly USER=fly LOGNAME=fly PATH=/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin \
    FLYENV_POC_HOME=/home/fly/Data /test-app "linux_isolated_tomcat_${trigger}" --ignored --nocapture
done
systemctl is-active flyenv-helper
systemctl stop flyenv-helper
"""


def package(path):
    # Inspect Debian tar members in memory. Never extract a supplied tree
    # onto the host, and never execute a package maintainer script.
    names = subprocess.check_output(["ar", "t", path]).decode().splitlines()
    data = next(n for n in names if n.startswith("data.tar"))
    payload = subprocess.check_output(["ar", "p", path, data])
    return tarfile.open(fileobj=io.BytesIO(payload))


class RamDisk:
    def __init__(self):
        self.files = {}

    def add(self, path, content=b"", mode=0o644, kind=stat.S_IFREG):
        path = path.strip("/")
        if not path or path == ".":
            return
        if ".." in Path(path).parts:
            raise ValueError(path)
        parent = str(Path(path).parent)
        if parent != "." and parent not in self.files:
            self.add(parent, mode=0o755, kind=stat.S_IFDIR)
        if isinstance(content, str):
            content = content.encode()
        self.files[path] = (mode | kind, content)

    def link(self, path, target):
        self.add(path, target, 0o777, stat.S_IFLNK)

    def system(self, packages, kernel_deb, kernel, names=PACKAGES):
        with package(kernel_deb) as archive:
            for entry in archive:
                name = Path(entry.name).name
                if name.startswith("vmlinuz-"):
                    kernel.write_bytes(archive.extractfile(entry).read())
                if name in ("virtio-rng.ko.xz", "autofs4.ko.xz"):
                    self.add(name[:-3], lzma.decompress(archive.extractfile(entry).read()))
        if not kernel.exists() or "virtio-rng.ko" not in self.files:
            raise ValueError("Expected the Debian arm64 cloud kernel with virtio-rng")
        for name in names:
            with package(packages / (name + ".deb")) as archive:
                for entry in archive:
                    path = entry.name.removeprefix("./")
                    if re.match(r"usr/share/(doc|man|locale|bash-completion|info|lintian)/", path):
                        continue
                    if entry.isdir():
                        self.add(path, mode=entry.mode, kind=stat.S_IFDIR)
                    elif entry.issym():
                        self.link(path, entry.linkname)
                    elif entry.isreg() or entry.islnk():
                        self.add(path, archive.extractfile(entry).read(), entry.mode)
        for path in "dev sys proc tmp mnt root etc etc/systemd/system run home var var/log var/lib var/tmp var/lib/systemd usr/local/bin".split():
            self.add(path, mode=0o755, kind=stat.S_IFDIR)
        for name in ("bin", "sbin", "lib"):
            self.link(name, "usr/" + name)
        self.link("usr/bin/sh", "bash")
        self.link("var/run", "/run")

    def boot(self, script, timeout=220):
        self.add("etc/hostname", "helper-test\n")
        self.add("etc/machine-id")
        self.add("etc/passwd", "root:x:0:0:root:/root:/bin/bash\nfly:x:1000:1000::/home/fly:/bin/bash\nnobody:x:65534:65534::/:/usr/sbin/nologin\nmessagebus:x:101:101::/run/dbus:/usr/sbin/nologin\n")
        self.add("etc/group", "root:x:0:\nfly:x:1000:\nnogroup:x:65534:\nmessagebus:x:101:\nsystemd-journal:x:999:\ntty:x:5:\ndisk:x:6:\n")
        self.add("etc/nsswitch.conf", "passwd: files\ngroup: files\nhosts: files\n")
        # Only the private, non-networked guest has this synthetic account.
        # Never put its one-boot input on a command line or in a test report.
        secret = secrets.token_hex(20) + "\n"
        hashed = subprocess.check_output(["openssl", "passwd", "-6", "-stdin"], input=secret.encode()).decode().strip()
        self.add("guest-ephemeral", secret, 0o400)
        self.add("etc/shadow", f"root:!:19000:0:99999:7:::\nfly:{hashed}:19000:0:99999:7:::\n", 0o640)
        self.add("etc/sudoers", "Defaults env_reset,timestamp_timeout=0,lecture=never\nfly ALL=(root) /usr/bin/bash, /bin/bash, /bin/kill ^-9 -- [0-9]+$\n", 0o440)
        self.add("etc/pam.d/sudo", "auth required pam_unix.so\naccount required pam_unix.so\nsession required pam_limits.so\n")
        for group in ("auth", "account", "password", "session", "session-noninteractive"):
            self.add("etc/pam.d/common-" + group, group.split("-")[0] + " required pam_unix.so\n")
        self.add("etc/shells", "/bin/bash\n")
        self.add("etc/systemd/system/flyenv-test.service", """[Unit]
Description=Private offline FlyEnv tests
DefaultDependencies=no
[Service]
Type=oneshot
ExecStart=/verify
StandardOutput=tty
StandardError=tty
TTYPath=/dev/hvc0
TimeoutStartSec=%d
""" % timeout)
        self.add("init", INIT, 0o755)
        self.add("verify", script, 0o755)

    def executable(self, name, path):
        binary = path.read_bytes()
        if not binary.startswith(b"\x7fELF\x02\x01") or int.from_bytes(binary[18:20], "little") != 183:
            raise ValueError(f"Expected Linux arm64 ELF for {name}")
        self.add(name, binary, 0o755)

    def fixtures(self, binaries):
        self.boot(VERIFY)
        self.add("install", (ROOT / "crates/platform/src/helper/linux-install.sh").read_bytes(), 0o755)
        for name in ("test-helper", "test-go", "test-client", "test-rust", "test-app", "test-nginx", "test-ftp", "test-numa"):
            self.executable(name, binaries / name)
        self.add("helper/flyenv-helper", (binaries / "test-helper").read_bytes(), 0o755)
        numa = (binaries / "numa.tgz").read_bytes()
        if hashlib.sha256(numa).hexdigest() != "195dc95ecfa9c97992877cff089f2ff3d8d4de29a2c4661cb1a0f16130c7b146":
            raise ValueError("Expected Numa v0.25.4 Linux arm64")
        with tarfile.open(fileobj=io.BytesIO(numa)) as archive:
            self.add("usr/local/bin/numa", archive.extractfile("numa").read(), 0o755)
        caddy = (binaries / "caddy.tgz").read_bytes()
        if hashlib.sha256(caddy).hexdigest() != "501e955fa634c5aab63247458c3ac655cfdd6cbf1e0436528f41248451c190ac":
            raise ValueError("Expected Caddy v2.10.2 Linux arm64")
        with tarfile.open(fileobj=io.BytesIO(caddy)) as archive:
            self.add("usr/local/bin/caddy", archive.extractfile("caddy").read(), 0o755)
        franken = (binaries / "frankenphp").read_bytes()
        if hashlib.sha256(franken).hexdigest() != "3e033e074033f533ab3040bfab28a1337b389ac2699c01a9967680203adc2afb":
            raise ValueError("Expected FrankenPHP v1.14.3 Linux aarch64")
        self.add("usr/local/bin/frankenphp", franken, 0o755)
        listener = (binaries / "listener").read_bytes()
        for name in ("httpd", "caddy", "frankenphp", "catalina.sh"):
            self.add("fixture/" + name, listener, 0o755)

    def write(self, destination):
        self.add("TRAILER!!!", mode=0, kind=0)
        with gzip.open(destination, "wb", compresslevel=1) as stream:
            def padded(data):
                stream.write(data)
                stream.write(bytes((-stream.tell()) % 4))
            for index, (key, (mode, content)) in enumerate(self.files.items(), 101):
                path = key.encode() + b"\0"
                # Linux initramfs uses newc headers, root UID/GID and 4-byte padding.
                fields = [index, mode, 0, 0, 1, 1780000000, len(content), 0, 0, 0, 0, len(path), 0]
                padded(b"070701" + "".join(f"{v:08x}" for v in fields).encode() + path)
                padded(content)
            stream.write(bytes((-stream.tell()) % 512))


def arguments(description):
    parser = argparse.ArgumentParser(description=description)
    parser.add_argument("--vfkit", default="vfkit")
    parser.add_argument("--packages", type=Path, required=True, help="Trusted Debian 13 arm64 <name>.deb files")
    parser.add_argument("--kernel-deb", type=Path, required=True)
    parser.add_argument("--binaries", type=Path, required=True)
    return parser


def run_guest(args, setup, names=PACKAGES, timeout=240):
    with tempfile.TemporaryDirectory(prefix="flyenv-guest-") as directory:
        folder = Path(directory)
        kernel, ram, console = (folder / n for n in ("vmlinuz", "initrd", "console"))
        disk = RamDisk()
        disk.system(args.packages, args.kernel_deb, kernel, names)
        setup(disk, args.binaries)
        disk.write(ram)
        del disk
        console.touch()
        subprocess.run([
            args.vfkit, "-k", kernel, "-i", ram, "-c", "2", "-m", "2560",
            "-C", "console=hvc0 rdinit=/init panic=-1 systemd.volatile=no systemd.log_level=warning audit=0",
            "--device", "virtio-rng", "--device", "virtio-serial,logFilePath=" + str(console),
        ], timeout=timeout, check=True)
        log = console.read_text(errors="replace")
        return log[log.index("GUEST_INIT"):]


def main():
    args = arguments(__doc__).parse_args()
    log = run_guest(args, RamDisk.fixtures)
    print(log)
    if "GUEST_DONE status=0" not in log.splitlines() or "test result: FAILED" in log:
        raise SystemExit("The guest did not complete every Helper test")
    results = re.findall(r"test result: ok\. (\d+) passed", log)
    required = [
        "a_pending_helper_prompt_is_still_cancelled_at_shutdown",
        "shutdown_cancels_health_retries_without_opening_a_terminal",
        "TestSiteCAOnlyImportsBoundSnapshot", "TestHelperSiteEditorUsesEnrolledRootAndExactPreview",
        "PortKill sudo only terminated the selected test child",
        "PortKill verified sibling survival, empty re-query and listener rebind",
        "Root-only hosts signed read, replace, unchanged, stale and restored",
        *(f"port {number} confirmed through signed tools.getPortPids" for number in (53, 10553, 81, 18088, 83, 84, 85, 86)),
        "linux_guest_signed_foreground_services", "installed_linux_helper_site_sync_editor_and_shutdown",
        "linux_guest_hosts_startup_and_switches", "FTP account lifecycle",
        "linux_before_install_preserves_ordinary_and_failed_start", "linux_guest_apache_http",
        "linux_guest_caddy_http", "linux_guest_frankenphp_http", "linux_guest_tomcat_http",
        "linux_guest_interactive_install_and_verified_repair", "linux_guest_nginx_low_port_and_ordinary_restart",
        *(f"Tomcat SNI verified with system trust after automatic repair ({op})" for op in ("save", "sibling", "launch")),
        "linux_guest_numa_low_and_ordinary_port", "linux_guest_site_automatic_certificate_trust", "linux_guest_pure_ftpd_accounts_and_owned_service",
    ]
    if len(results) < 14 or "0" in results or any(name not in log for name in required):
        raise SystemExit("Missing a required guest suite")


if __name__ == "__main__":
    main()
