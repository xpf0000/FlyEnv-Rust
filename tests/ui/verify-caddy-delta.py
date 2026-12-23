"""Exercise Caddy's real selected and unselected binaries, group and system tray."""
import argparse
import json
import os
import signal
import socket
import subprocess
import tempfile
import time
from pathlib import Path
from urllib.parse import quote
from http.client import HTTPConnection

from native_window import live_window
from node_window import application_environment, show_node_navigation
from migration_probes import no_service_footer, top_error

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--mode", choices=["service", "group", "tray"], default="service")
args = parser.parse_args()
shots = args.screenshots_dir.resolve()
shots.mkdir(parents=True, exist_ok=True)
first = (Path.home() / "Library/PhpWebStudy/env/caddy/caddy").resolve(strict=True)
second = Path("/opt/homebrew/bin/caddy").resolve(strict=True)
key, other = (quote(str(bin), safe="") for bin in [first, second])


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:18000}})\n'


def press(name):
    return wait(name) + f'await app.press("id:{name}")\n'


def shot(name):
    return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(shots/(name+".png")))})\n'


def listener():
    return subprocess.run(["/usr/sbin/lsof", "-a", "-tiTCP:" + str(port), "-sTCP:LISTEN"],
                          capture_output=True, text=True, timeout=5).stdout.strip()


def expect_body(text):
    for _ in range(80):
        conn = HTTPConnection("127.0.0.1", port, timeout=1)
        try:
            conn.request("GET", "/")
            if text in conn.getresponse().read().decode():
                return
        except OSError:
            pass
        finally:
            conn.close()
        time.sleep(.12)
    raise AssertionError(text)


def tray_stop():
    rows = [line.split(None, 2) for line in subprocess.check_output(["ps", "-axo", "pid=,ppid=,command="], text=True).splitlines()]
    [runner] = [p for p, parent, cmd in rows if parent == str(os.getpid()) and "nsh run App.tsx" in cmd]
    [host] = [p for p, parent, cmd in rows if parent == runner and "/nsh-app-flyenv-native-macos-host --dev-server " in cmd]
    helper = base / "tray.swift"
    helper.write_text(Path(__file__).with_name("mongodb-tray.swift").read_text().replace("tray-service-mongodb", "tray-service-caddy"))
    step('const main=app.window("main")\nawait main.pressClose()\nawait app.waitUntil(()=>main.state()?.visible===false)')
    subprocess.run(["swift", helper, host], check=True, timeout=40)
    for _ in range(100):
        if not listener():
            return
        time.sleep(.12)
    raise AssertionError("Tray did not stop Caddy")


with tempfile.TemporaryDirectory(prefix="flyenv-caddy-delta-") as tmp, socket.socket() as reserved:
    base = Path(tmp).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update({"caddy": True, "node": False, "startup-group": True})
    if args.mode == "tray":
        inventory = Path(__file__).resolve().parents[2] / "docs/v1/INVENTORY.json"
        for item in json.loads(inventory.read_text())["entries"]:
            if item["id"].startswith("module.") and item["id"] != "module.caddy":
                flags["showItem"][item["id"].split(".",1)[1]] = False
    visibility.write_text(json.dumps(flags))
    env = application_environment(base, base / "fnm", base / "nvm")
    env["PATH"] = os.pathsep.join([str(first.parent), str(second.parent), env["PATH"]])
    reserved.bind(("127.0.0.1", 0))
    port = reserved.getsockname()[1]
    reserved.listen()
    config = home / "caddy/Caddyfile"
    enter = press("nav-caddy") + wait("caddy-tabs")
    selected = f'await app.waitUntil(()=>app.accessibility("id:select-{key}")?.selected===true)\n'
    with live_window("App.tsx", home, env=env, startup_timeout=300, background=args.mode != "tray",
                     reject_log=("rebuilt App.tsx", "connected, build 2", "hot reload", "Rust code changed")) as step:
        step(enter + wait("service-start-" + key) + wait("service-start-" + other) + selected)
        assert not config.exists()
        contents = ("{\n admin off\n auto_https off\n}\n"
                    f"http://127.0.0.1:{port} {{\n bind 127.0.0.1\n respond \"FlyEnv Caddy\"\n}}\n")
        config.write_text(contents)
        if args.mode == "service":
            step("".join(f'await app.setViewport({width},800)\n' + shot(str(width) + "-service")
                         for width in (1200, 1440, 800)) + 'await app.setViewport(1200,800)\n' + press("service-start-" + key) +
                 top_error(str(port), window_width=1200) + shot("conflict") +
                 'await app.wait(6200)\nexpect(app.count("id:message-error")).toBe(0)\n')
            assert listener() == str(os.getpid())
            print("first selection and conflict", port, flush=True)
        reserved.close()
        target = first
        if args.mode == "group":
            target = second
            step('await app.scroll("id:sidebar",-5000)\nawait app.wait(350)\n' +
                 press("nav-startup-group") + press("group-add") + wait("group-name") +
                 'await app.type("id:group-name","Caddy")\n' + press("group-next") + press("group-module-caddy") +
                 press("group-candidate-caddy-" + other) + press("group-next") + press("group-save") + 'await app.wait(600)')
            [group] = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"]
            step(press("group-run-" + group["id"]) + 'await app.waitFor("text:Started",{timeout:20000})\n' +
                 shot("group") + enter + wait("service-stop-" + other) + selected)
        else:
            step(press("switch-caddy" if args.mode == "tray" else "service-start-" + key) +
                 wait("service-stop-" + key) + no_service_footer("Stopped") + shot(args.mode + "-running"))
        expect_body("FlyEnv Caddy")
        pid = listener()
        assert pid.isdecimal() and str(target) in subprocess.check_output(["ps", "-p", pid, "-o", "command="], text=True)
        print(args.mode, target, port, pid, flush=True)
        if args.mode == "tray":
            tray_stop()
        elif args.mode == "group":
            step(press("switch-caddy") + wait("service-start-" + other))
            assert not listener()
        else:
            config.write_text(contents.replace("FlyEnv Caddy", "external"))
            expect_body("external")
            assert listener() != pid
            current = listener()
            print("external edit applied", current, flush=True)
            receipt = next((home / "caddy/runtime").glob("run-*/launched.pid"))
            assert current.isdecimal() and receipt.read_text().strip() == current
            os.kill(int(current), signal.SIGTERM)
            step(top_error("Caddy", window_width=1200) + shot("exit") + press("message-close") +
                 'await app.wait(3200)\nexpect(app.count("id:message-error")).toBe(0)\n' +
                 press("service-start-" + key) + wait("service-stop-" + key))
            expect_body("external")
            assert listener() != current
            print("exit notification dismissed, retry", listener(), flush=True)
    assert not listener()
    print("owner released", flush=True)
