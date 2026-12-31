"""Test the original R-Nacos and Consul services without host networking or volumes."""
import hashlib
import json
from pathlib import Path
import runpy
import tarfile
import zipfile

linux = runpy.run_path(str(Path(__file__).with_name("verify-governance-linux.py")))
guest = linux["guest"]
PACKAGES = {
    "rnacos-0.7.10.tgz": "7f90efcd816410b4fb37fc36a62affc08918ba250c06eed04ada8d4ec75c910c",
    "rnacos-0.8.6.tgz": "4a89d20084bf8671781c0f50b7941144005382a9b73e8a05159005b84640db71",
    "consul-2.0.3.zip": "7551d8f07cbfb633d260fe27a9f7144ce08f1cb964e31e15788309dfb6c2fda5",
}

TEST = r"""#!/bin/sh
set -eu
test "$(id -u)" = 1000
umask 077
export FLYENV_GOVERNANCE_GUEST=1
root="$HOME/.config/FlyEnv"
mkdir -p "$root/app" "$root/server"
cp -R /releases/* "$root/app/"
wait_http() {
  for n in $(seq 1 120); do
    if /bin/busybox wget -qO- "$1" | grep -q "$2"; then return 0; fi
    if ! kill -0 "$pid" 2>/dev/null; then break; fi
    sleep 0.2
  done
  tail "$log" "$logerr"
  exit 1
}
dir="$root/server/rnacos"
mkdir "$dir"
cd "$root/app/rnacos/0.7.10"
echo "RNACOS_HTTP_PORT=8848" >"$dir/rnacos.env"
log="$dir/rnacos-0.7.10-start-out.log"
logerr="$dir/rnacos-0.7.10-start-error.log"
RNACOS_DATA_DIR="$dir/data" ./rnacos -e "$dir/rnacos.env" >"$log" 2>"$logerr" &
pid=$!
wait_http http://127.0.0.1:8848/health success
/bin/busybox wget -qO- --post-data=content=retained 'http://127.0.0.1:8848/nacos/v1/cs/configs?dataId=private&group=DEFAULT_GROUP' | grep -q true
kill -INT "$pid"
wait "$pid"
cd "$HOME"
/existing_rnacos_linux --ignored --nocapture
dir="$root/server/consul"
mkdir "$dir"
cd "$root/app/consul/2.0.3"
cp /default "$dir/consul-2.default"
cp /default "$dir/consul-2.json"
log="$dir/consul-2.0.3-start-out.log"
logerr="$dir/consul-2.0.3-start-error.log"
./consul agent -bind=127.0.0.1 -config-file="$dir/consul-2.json" -data-dir="$dir/consul-2-data" -log-file="$dir/consul.log" -pid-file="$dir/consul.pid" >"$log" 2>"$logerr" &
pid=$!
wait_http http://127.0.0.1:8500/v1/status/leader 8300
./consul kv put governance/reopen retained
kill -INT "$pid"
wait "$pid" || test "$?" = 1
grep -q "agent: shutdown complete" "$log" || { tail "$log" "$logerr"; exit 1; }
chmod 0777 "$dir"
cd "$HOME"
/existing_consul_linux --ignored --nocapture
"""


def main():
    parser = guest.arguments(__doc__)
    parser.add_argument("--dist", type=Path, required=True)
    args = parser.parse_args()

    def setup(disk, binaries):
        disk.add("etc/passwd", "root:x:0:0:root:/root:/bin/sh\nfly:x:1000:1000::/home/fly:/bin/sh\n")
        disk.add("etc/group", "root:x:0:\nfly:x:1000:\n")
        disk.add("etc/hosts", "127.0.0.1 localhost\n")
        disk.add("init", linux["INIT"], 0o755)
        disk.add("tests", TEST, 0o755)
        disk.add("default", json.dumps(dict(server=True, bootstrap_expect=1, client_addr="127.0.0.1",
                                            ui_config=dict(enabled=True)), indent=2))
        for name in ["existing_consul_linux", "existing_rnacos_linux"]:
            disk.executable(name, binaries / name)
        for name, digest in PACKAGES.items():
            source = args.dist / name
            if hashlib.sha256(source.read_bytes()).hexdigest() != digest:
                raise ValueError(name)
            module, version = source.stem.split("-")
            if module == "rnacos":
                with tarfile.open(source) as release:
                    contents = release.extractfile(module).read()
            else:
                with zipfile.ZipFile(source) as release:
                    contents = release.read(module)
            disk.add(f"releases/{module}/{version}/{module}", contents, 0o755)

    log = guest.run_guest(args, setup, names=linux["PACKAGES"])
    print(log)
    if "GOVERNANCE_GUEST_DONE rc=0" not in log or log.count("retained original data and configuration") != 5:
        raise AssertionError("Expected three R-Nacos and two Consul verified reopens")


if __name__ == "__main__":
    main()
