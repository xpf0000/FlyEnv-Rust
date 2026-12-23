"""Verify two real Caddy installations in the normal macOS application."""
import argparse
from contextlib import ExitStack
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
from urllib.error import HTTPError
from urllib.parse import quote
from urllib.request import ProxyHandler, build_opener

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--caddy", nargs=2, type=Path, required=True)
parser.add_argument("--screenshots-dir", type=Path)
parser.add_argument("--restore-running", action="store_true")
args = parser.parse_args()
bins = [b.resolve(strict=True) for b in args.caddy]
versions = [subprocess.check_output([bin, "version"], text=True).split()[0] for bin in bins]
assert len(set(versions)) == 2
if args.screenshots_dir:
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)


def shot(name):
    if not args.screenshots_dir:
        return ""
    return "\nawait app.screenshot(" + json.dumps(str((args.screenshots_dir / name).resolve())) + ")"


def power(index, start):
    action, terminal = ("start", "stop") if start else ("stop", "start")
    row = quote(str(bins[index]), safe="")
    return (f'await app.press("id:service-{action}-{row}")\n'
            f'await app.waitUntil(()=>app.accessibility("id:service-{terminal}-{row}")?.disabled===false,{{timeout:20000}})\n')


def save(contents):
    return ('await app.paste("id:caddy-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
            'await app.paste("id:caddy-config-editor",{text:' + json.dumps(contents) + '})\n'
            'await app.keyboard.press("mod+s")\nawait app.waitUntil(()=>app.texts().some(v=>v.startsWith("Saved")))\n'
            'await app.press("id:notice-close")\n')


def pid(port):
    return int(subprocess.check_output(
        ["/usr/sbin/lsof", "-a", "-tiTCP:" + str(port), "-sTCP:LISTEN"], text=True, timeout=5).strip())


def get(port, path="/"):
    try:
        with build_opener(ProxyHandler({})).open(f"http://127.0.0.1:{port}{path}", timeout=3) as response:
            return response.status, response.read().decode()
    except HTTPError as error:
        with error:
            return error.code, error.read().decode()


enter = ('await app.waitFor("id:nav-caddy")\nawait app.press("id:nav-caddy")\n'
         'await app.waitFor("id:caddy-tabs")\nawait app.press("id:tab-service")\n')

with tempfile.TemporaryDirectory(prefix="flyenv-caddy-appkit-") as temp, ExitStack() as stack:
    base = Path(temp).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update({"caddy": True, "node": False})
    visibility.write_text(json.dumps(flags))
    env = application_environment(base, base / "fnm", base / "nvm")
    env["PATH"] = os.pathsep.join([*(str(bin.parent) for bin in bins), env["PATH"]])
    config = home / "caddy" / "Caddyfile"
    sockets = [stack.enter_context(socket.socket()) for _ in bins]
    for server in sockets:
        server.bind(("127.0.0.1", 0))
    ports = [server.getsockname()[1] for server in sockets]
    for server in sockets:
        server.close()
    with live_window("App.tsx", home, env=env, startup_timeout=300, reject_log=("rebuilt App.tsx", "connected, build 2", "hot reload", "Rust code changed")) as steps:
        steps(enter)
        for i, release in enumerate(versions):
            row = quote(str(bins[i]), safe="")
            steps(f'await app.waitFor("id:select-{row}")\nawait app.press("id:select-{row}")\n'
                  f'await app.waitUntil(()=>app.accessibility("id:select-{row}")?.selected===true)\n'
                  'await app.press("id:tab-config")\nawait app.waitFor("id:caddy-config-editor")')
            default = config.with_name("Caddyfile.default").read_text()
            www = config.parent / "www"
            www.mkdir(exist_ok=True)
            (www / "index.html").write_text("FlyEnv Caddy")
            contents = default + (f'\nhttp://127.0.0.1:{ports[i]} {{\n bind 127.0.0.1\n'
                                  f' root * "{www}"\n file_server\n log\n}}\n')
            if args.restore_running:
                steps(save(contents) + 'await app.press("id:tab-service")\n' + power(i, True))
                owner = pid(ports[i])
                assert get(ports[i]) == (200, "FlyEnv Caddy")
                steps('await app.press("id:tab-config")\nawait app.waitUntil(()=>app.enabled("id:config-default"))\n'
                      'await app.press("id:config-default")\nawait app.wait(250)')
                assert config.read_text() == contents and pid(ports[i]) == owner
                steps('await app.press("id:config-save")\n'
                      'await app.waitUntil(()=>app.texts().some(v=>v.startsWith("Saved")))\n'
                      'await app.press("id:notice-close")')
                assert config.read_text() == default
                deadline = time.monotonic() + 15
                while time.monotonic() < deadline:
                    files = list((config.parent / "runtime").glob("run-*/engine.pid"))
                    if len(files) == 1 and files[0].read_text().strip().isdigit():
                        new = int(files[0].read_text())
                        if new != owner and b"caddy.json" in subprocess.run(
                                ["ps", "-p", str(new), "-o", "command="], capture_output=True).stdout:
                            break
                    time.sleep(.15)
                else:
                    raise AssertionError("No new foreground owner after default save")
                with socket.socket() as probe:
                    assert probe.connect_ex(("127.0.0.1", ports[i])) != 0
                steps('await app.press("id:tab-service")\n' + power(i, False))
                assert config.read_text() == default == config.with_name("Caddyfile.default").read_text()
                print(f"{release} restored live {owner} -> {new}, released {ports[i]}, stopped")
                continue
            steps(save(contents) + 'await app.press("id:config-check")\n'
                  'await app.waitUntil(()=>app.texts().some(v=>v.includes("Configuration check passed")))\n'
                  'await app.press("id:notice-close")\nawait app.press("id:tab-service")\n' + power(i, True)
                  + shot(f"caddy-{release}-service.png"))
            assert config.read_text() == contents
            owner = pid(ports[i])
            assert get(ports[i])[0] == 200 and "FlyEnv Caddy" in get(ports[i])[1]
            request = f"/caddy-native-{i}"
            assert get(ports[i], request)[0] == 404
            assert request in (home / "caddy" / "caddy.log").read_text()
            steps('await app.press("id:tab-logs")\nawait app.waitFor("id:caddy-log")\n'
                  'await app.waitUntil(()=>app.enabled("id:log-clear"))\n'
                  'await app.keyboard.press("mod+f")\nawait app.waitFor("id:log-search")\n'
                  + f'await app.paste("id:log-search",{{text:{json.dumps(request)}}})\n'
                  'await app.keyboard.press("enter")\nawait app.press("id:log-tools-close")\n'
                  + f'await app.waitUntil(()=>app.texts().join("").includes("{request}"),{{timeout:15000}})'
                  + shot(f"caddy-{release}-log.png"))
            steps('await app.press("id:tab-config")\nawait app.waitFor("id:caddy-config-editor")\n'
                  + save(contents.replace("file_server", f'respond "Configured Caddy {release}"')))
            deadline = time.monotonic() + 15
            while time.monotonic() < deadline:
                try:
                    if pid(ports[i]) != owner and get(ports[i]) == (200, f"Configured Caddy {release}"):
                        break
                except (OSError, subprocess.CalledProcessError):
                    pass
                time.sleep(.15)
            else:
                raise AssertionError("Validated Caddyfile was not activated by the saved restart")
            assert pid(ports[i]) != owner
            steps('await app.press("id:tab-service")\n' + power(i, False))
            with socket.socket() as probe:
                assert probe.connect_ex(("127.0.0.1", ports[i])) != 0
            print(f"Caddy {release} HTTP, saved restart, access log and stopped owner on port {ports[i]}", flush=True)
    if args.restore_running:
        raise SystemExit(0)
    with live_window("App.tsx", home, env=env, startup_timeout=300, reject_log=("rebuilt App.tsx", "connected, build 2", "hot reload", "Rust code changed")) as steps:
        row = quote(str(bins[-1]), safe="")
        steps(enter + f'await app.waitUntil(()=>app.accessibility("id:select-{row}")?.selected===true)\n' + power(1, True))
        assert get(ports[1]) == (200, f"Configured Caddy {versions[1]}")
        previous = pid(ports[1])
        steps(power(0, True))
        assert pid(ports[1]) != previous
        assert get(ports[1]) == (200, f"Configured Caddy {versions[1]}")
        steps(power(0, False))
    print("Caddy configuration and selected exact version persisted across native windows.", flush=True)
