"""Drive the production Redis module with two verified local redis-server majors."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window


def free_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def screenshot(file):
    return f'await app.screenshot({json.dumps(str(file))})\n'


def click(id_):
    return f'await app.press({json.dumps("id:" + id_)})\n'


def wait(id_):
    return f'await app.waitFor({json.dumps("id:" + id_)},{{timeout:20000}})\n'


def select(bin_path):
    ident = "select-" + quote(str(bin_path), safe="")
    return wait(ident) + click(ident) + f'await app.waitUntil(()=>app.accessibility("id:{ident}")?.selected===true)\n'


def toggle(bin_path, start):
    suffix = quote(str(bin_path), safe="")
    first, second = ("start", "stop") if start else ("stop", "start")
    return wait(f"service-{first}-{suffix}") + click(f"service-{first}-{suffix}") + wait(f"service-{second}-{suffix}")


def cli(port, *args):
    result = subprocess.run(["redis-cli", "-h", "127.0.0.1", "-p", str(port), "--raw", *args],
                            capture_output=True, check=True, text=True, timeout=5)
    return result.stdout.rstrip("\r\n")


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--redis7", required=True, type=Path)
parser.add_argument("--redis8", required=True, type=Path)
parser.add_argument("--screenshots-dir", required=True, type=Path)
args = parser.parse_args()
binaries = {7: args.redis7.resolve(strict=True), 8: args.redis8.resolve(strict=True)}
for major, path in binaries.items():
    banner = subprocess.check_output([path, "-v"], text=True)
    assert re.search(rf"v={major}\.", banner), banner
assert shutil.which("redis-cli")
screens = args.screenshots_dir.resolve()
screens.mkdir(parents=True, exist_ok=True)
env = dict(os.environ, FLYENV_ARCH_REDIS="0", PATH=os.pathsep.join(
    [str(b.parent) for b in binaries.values()] + [os.environ["PATH"]]))
navigate = wait("nav-nginx") + 'await app.scroll("id:nav-nginx",1800)\n' + click("nav-redis") + wait("redis-tabs")
ports = {}
with tempfile.TemporaryDirectory(prefix="flyenv-product-redis-") as temp:
    home = Path(temp).resolve()
    redis = home / "redis"
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    with live_window("App.tsx", home, env=env) as steps:
        steps(navigate + 'await app.waitUntil(()=>app.accessibility("id:tab-versions")?.selected===true)\n'
              + click("tab-service"))
        for major, binary in binaries.items():
            port = ports[major] = free_port()
            steps(select(binary) + click("tab-config") + wait("redis-config-editor") + click("tab-common") + wait("common-port"))
            file = redis / f"redis-{major}.conf"
            before = file.read_bytes()
            steps('await app.type("id:common-port","9")\nawait app.clear("id:common-port")\n'
                  + f'await app.type("id:common-port","{port}")\n' + click("config-save")
                  + 'await app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")))\n' + click("notice-close")
                  + screenshot(screens / f"redis-{major}-common.png"))
            assert file.read_bytes() == before.replace(b"\nport 6379\n", f"\nport {port}\n".encode(), 1)
            steps(click("tab-service") + toggle(binary, True))
            pid = int((redis / "redis.pid").read_text())
            info = cli(port, "INFO", "server")
            assert f"process_id:{pid}" in info and f"redis_version:{major}." in info
            assert cli(port, "CONFIG", "GET", "dir").splitlines() == ["dir", str(redis / f"db-{major}")]
            assert cli(port, "GET", "flyenv-major") == ""
            assert cli(port, "SET", "flyenv-major", str(major)) == "OK"
            assert cli(port, "SAVE") == "OK"
            steps(click("tab-serverLog") + wait("redis-server-log")
                  + 'await app.waitUntil(()=>app.texts().some(s=>s.toLowerCase().includes("ready to accept connections")))\n'
                  + screenshot(screens / f"redis-{major}-log.png") + click("tab-service") + toggle(binary, False))
            # Config mode persists across target changes. Leave code active for the next first visit.
            steps(click("tab-config") + click("tab-code") + click("tab-service"))
            print(f"Redis {major} UI config, owned PID {pid}, port {port}, real log and RDB save passed", flush=True)
        for major, binary in binaries.items():
            steps(toggle(binary, True))
            assert json.loads((redis / "preferences.json").read_text())["selected"] == str(binary)
            assert cli(ports[major], "GET", "flyenv-major") == str(major)
            steps(toggle(binary, False))
        assert not (redis / "instance").exists()
        assert json.loads((redis / "preferences.json").read_text())["selected"] == str(binaries[8])
        digests = [hashlib.sha256((redis / f"db-{m}/dump.rdb").read_bytes()).hexdigest() for m in binaries]
        assert len(set(digests)) == 2
    with live_window("App.tsx", home, env=env) as steps:
        selected = "select-" + quote(str(binaries[8]), safe="")
        steps(navigate + wait(selected) + f'expect(app.accessibility("id:{selected}").selected).toBe(true)\n'
              + click("tab-config") + wait("redis-config-editor")
              + f'await app.waitUntil(()=>app.texts().some(s=>s.trim()==="port {ports[8]}"))')
    print("Reopened selection, two independent on-disk RDBs and original persisted values verified", flush=True)
