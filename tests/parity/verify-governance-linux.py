"""Run service-governance test binaries in a disposable, offline arm64 Linux VM.

The guest has only loopback, no shared filesystem and no persistent volumes.
Inputs are local Debian 13 packages, Linux test executables and, optionally,
the five upstream archives listed in service_governance.rs.
"""
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
import tarfile


spec = spec_from_file_location("guest", Path(__file__).with_name("verify-helper-linux.py"))
guest = module_from_spec(spec)
spec.loader.exec_module(guest)
PACKAGES = """
busybox-static libc6 libgcc-s1 libssl3t64 libacl1 libselinux1 libpcre2-8-0 tar
gzip bash libtinfo6 coreutils libgmp10 libattr1 libcap2 zlib1g libstdc++6 liblzma5
libzstd1 util-linux procps libproc2-0 libsystemd0 libncursesw6 liblz4-1 libgcrypt20
libgpg-error0 lsof libtirpc3t64 libkrb5-3 libgssapi-krb5-2 libk5crypto3 libcom-err2
libkrb5support0 libkeyutils1 libmount1 libblkid1 libsmartcols1 libuuid1 libpam0g
libaudit1 libcap-ng0 liblsof0 libtirpc-common unzip libbz2-1.0 libcrypt1
ca-certificates libmd0 zsh zsh-common
""".split()
ARCHIVES = (
    "consul-2.1.1.zip", "etcd-3.7.5.zip", "rnacos-0.8.10.tgz",
    "temporal-1.33.0.tar.gz", "temporal-cli-1.11.0.tar.gz",
)
INIT = """#!/bin/busybox sh
export PATH=/usr/bin:/usr/sbin
/bin/busybox mount -t devtmpfs devtmpfs /dev
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox mount -t tmpfs tmpfs /tmp
/bin/busybox mkdir -p /dev/pts
/bin/busybox mount -t devpts devpts /dev/pts
exec >/dev/hvc0 2>&1
/bin/busybox insmod /virtio-rng.ko
echo "GUEST_INIT $(/bin/busybox uname -a)"
/bin/busybox --install -s /usr/bin
/bin/busybox ip link set lo up
chmod 1777 /tmp
mkdir -p /home/fly
chown -R 1000:1000 /home/fly
cd /home/fly
export HOME=/home/fly USER=fly LOGNAME=fly RUST_BACKTRACE=0
/bin/busybox su -s /bin/sh fly -c /tests
echo "GOVERNANCE_GUEST_DONE rc=$?"
/bin/busybox poweroff -f
"""


def main():
    parser = guest.arguments(__doc__)
    parser.add_argument("--dist", type=Path, help="Also install, start, stop and remove official releases")
    parser.add_argument("--panel", type=Path, help="Also start the Temporal UI from a local ui-server tarball")
    args = parser.parse_args()
    if args.panel and not args.dist:
        parser.error("--panel requires --dist")

    def setup(disk, binaries):
        disk.add("etc/passwd", "root:x:0:0:root:/root:/bin/sh\nfly:x:1000:1000::/home/fly:/bin/sh\n")
        disk.add("etc/group", "root:x:0:\nfly:x:1000:\n")
        disk.add("etc/hosts", "127.0.0.1 localhost\n")
        disk.add("init", INIT, 0o755)
        jobs = [
            "#!/bin/sh", 'test "$(id -u)" = 1000 || exit 1', "rc=0",
            "export FLYENV_GOVERNANCE_DIST=/archives FLYENV_GOVERNANCE_GUEST=1",
        ]
        for name in ("flyenv_consul", "flyenv_etcd", "flyenv_rnacos", "flyenv_temporal", "service_governance"):
            disk.add(name, (binaries / name).read_bytes(), 0o755)
            jobs.append(f"echo TESTING-{name}")
            jobs.append(f"/{name} --test-threads=1 --nocapture || rc=1")
        disk.add("flyenv_core", (binaries / "flyenv_core").read_bytes(), 0o755)
        jobs.append("/flyenv_core command_env:: --test-threads=1 --nocapture || rc=1")
        if args.dist:
            for name in ARCHIVES:
                disk.add("archives/" + name, (args.dist / name).read_bytes())
            jobs.append("/service_governance --ignored --exact official_archives_in_desktop_cache --nocapture || rc=1")
        if args.panel:
            for archive, folder, binary in [
                (args.dist / ARCHIVES[3], "temporal/1.33.0", "temporal-server"),
                (args.dist / ARCHIVES[4], "temporal-cli/1.11.0", "temporal"),
                (args.panel, "temporal-ui", "ui-server"),
            ]:
                with tarfile.open(archive) as stream:
                    disk.add(f"releases/{folder}/{binary}", stream.extractfile(binary).read(), 0o755)
            jobs.append("export FLYENV_GOVERNANCE_RELEASES=/releases")
            jobs.append("/service_governance --ignored --exact temporal_legacy_panel_and_hidden_cli --nocapture || rc=1")
        jobs.append('exit "$rc"')
        disk.add("tests", "\n".join(jobs) + "\n", 0o755)

    log = guest.run_guest(args, setup, names=PACKAGES, timeout=420)
    print(log)
    if "GOVERNANCE_GUEST_DONE rc=0" not in log:
        raise SystemExit("Failed service-governance tests in the guest")


if __name__ == "__main__":
    main()
