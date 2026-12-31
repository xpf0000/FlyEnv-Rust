"""Reopen existing etcd members and the installed Temporal UI in a loopback-only VM."""
import hashlib
from pathlib import Path
import runpy
import tarfile


linux = runpy.run_path(str(Path(__file__).with_name("verify-governance-linux.py")))
guest = linux["guest"]
# Digests from the corresponding upstream release assets for Linux arm64.
ETCD = {
    "3.7.1": "d7e25e08f694b6ed7792fc7b7a891fe2c3f3d3dccfe2f3bfdb1547b0eb75b6da",
    "3.6.14": "fa1b80565ee6fc2df1ae6f57a508b221f3ecc7d591c317c581cd8281b0842b3e",
}
TEMPORAL = [
    ("temporal_1.31.2", "temporal-server", "temporal/1.31.2",
     "662a79276ce97fac71637a76727278b28849078caa4dda25f3b7ba0567109e8b"),
    ("temporal_cli_1.8.1", "temporal", "temporal-cli/1.8.1",
     "f622eba969aa58fdbe8a7b58feba7578b3fc935305079eb071d34bac12ffa5bb"),
    ("ui-server_2.52.1", "ui-server", "temporal-ui",
     "78a3541ced4575b1de74c3cc7d16bd7383449dd46f4240e08c612c28deb2c8c7"),
]

TEST = r"""#!/bin/sh
set -eu
test "$(id -u)" = 1000
umask 077
export FLYENV_GOVERNANCE_GUEST=1
export FLYENV_TEST_ETCD_LEGACY_ROOT="$HOME/.config/FlyEnv"
root=$FLYENV_TEST_ETCD_LEGACY_ROOT
dir="$root/server/etcd"
mkdir -p "$dir"
cp /etcd.yaml "$dir/"
for version in 3.7.1 3.6.14; do
  bin="$root/app/etcd/$version"
  mkdir -p "$bin"
  cp /releases/"$version"/* "$bin/"
  cd "$bin"
  "$bin/etcd" --config-file "$dir/etcd.yaml" >"$dir/etcd-$version-start-out.log" 2>"$dir/etcd-$version-start-error.log" &
  pid=$!
  "$bin/etcdctl" --endpoints=http://127.0.0.1:2379 --command-timeout=20s put /governance/reopen retained
  kill -TERM "$pid"
  wait "$pid" || test "$?" = 143
done
cd "$HOME"
/flyenv_etcd --test-threads=1 legacy::tests::
/flyenv_etcd --ignored existing_default_member_without_launch_or_registration --nocapture
for version in 3.7.1 3.6.14; do
  export FLYENV_GUEST_ETCD_VERSION=$version
  wal="$root/app/etcd/$version/etcd-flyenv-test.etcd/member/wal"
  FLYENV_GUEST_WAL_BUSY=1 /usr/bin/flock --fcntl --exclusive "$wal"/*.wal /legacy_linux --ignored --nocapture
  /legacy_linux --ignored --nocapture
done
cp -R /releases/temporal* "$root/app/"
echo 2.52.1 >"$root/app/temporal-ui/version.txt"
/legacy_panel_linux --ignored --nocapture
"""


def verified_archive(path, digest):
    if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
        raise ValueError(f"Unexpected archive {path.name}")
    return tarfile.open(path)


def main():
    parser = guest.arguments(__doc__)
    parser.add_argument("--dist", type=Path, required=True, help="Official Linux arm64 tarballs")
    args = parser.parse_args()

    def setup(disk, binaries):
        disk.add("etc/passwd", "root:x:0:0:root:/root:/bin/sh\nfly:x:1000:1000::/home/fly:/bin/sh\n")
        disk.add("etc/group", "root:x:0:\nfly:x:1000:\n")
        disk.add("etc/hosts", "127.0.0.1 localhost\n")
        disk.add("init", linux["INIT"], 0o755)
        disk.add("tests", TEST, 0o755)
        disk.add("etcd.yaml", """name: "etcd-flyenv-test"
listen-client-urls: "http://127.0.0.1:2379"
listen-peer-urls: "http://127.0.0.1:2380"
advertise-client-urls: "http://127.0.0.1:2379"
initial-advertise-peer-urls: "http://127.0.0.1:2380"
log-level: "info"
log-outputs: ["stdout"]
""")
        for name in ["flyenv_etcd", "legacy_linux", "legacy_panel_linux"]:
            disk.add(name, (binaries / name).read_bytes(), 0o755)
        for version, digest in ETCD.items():
            folder = f"etcd-v{version}-linux-arm64"
            with verified_archive(args.dist / (folder + ".tar.gz"), digest) as stream:
                for name in ("etcd", "etcdctl"):
                    disk.add(f"releases/{version}/{name}", stream.extractfile(f"{folder}/{name}").read(), 0o755)
        for name, binary, folder, digest in TEMPORAL:
            with verified_archive(args.dist / (name + "_linux_arm64.tar.gz"), digest) as stream:
                disk.add(f"releases/{folder}/{binary}", stream.extractfile(binary).read(), 0o755)

    log = guest.run_guest(args, setup, names=linux["PACKAGES"])
    print(log)
    if "GOVERNANCE_GUEST_DONE rc=0" not in log:
        raise SystemExit("Guest failed")
    for version in ETCD:
        for result in ("refused the open-file-description lock", "round 1 pid", "round 2 pid"):
            if f"Linux {version} {result}" not in log:
                raise SystemExit(f"Missing result for {version} {result}")
    if log.count("HTML and workflows 200") != 2:
        raise SystemExit("Missing repeated Temporal panel and workflow responses")


if __name__ == "__main__":
    main()
