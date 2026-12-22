"""Use the actual startup group editor or the sidebar switch and AX tray in a private app."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from mailpit_window import enter, frozen
from native_window import live_window
from node_window import application_environment

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("mode", choices=["group", "tray"])
parser.add_argument("shots", type=Path)
args = parser.parse_args()
shots = args.shots.resolve()
shots.mkdir(parents=True, exist_ok=True)
enter = enter.replace("mailpit", "apache")
binary = Path("/opt/homebrew/bin/httpd").resolve(strict=True)
preferred = Path("/usr/sbin/httpd").resolve(strict=True) if args.mode == "group" else binary
key = quote(str(binary), safe="")


def wait(widget):
    return f'await app.waitFor("id:{widget}",{{timeout:25000}})\n'


def press(widget):
    return wait(widget) + f'await app.press("id:{widget}")\n'


def shot(name):
    return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(shots / (name + ".png")))})\n'


def tray_stop(step, base):
    processes = subprocess.check_output(["ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in processes.splitlines() if len(line.split(None, 2)) == 3]
    [runner] = [p for p, parent, cmd in rows if parent == str(os.getpid()) and "nsh run App.tsx" in cmd]
    [host] = [p for p, parent, cmd in rows if parent == runner and "/nsh-app-flyenv-native-macos-host --dev-server " in cmd]
    helper = base / "tray.swift"
    helper.write_text(Path(__file__).with_name("mongodb-tray.swift").read_text()
                      .replace("tray-service-mongodb", "tray-service-apache"))
    step('const main=app.window("main")\nawait main.pressClose()\nawait app.waitUntil(()=>main.state()?.visible===false)')
    subprocess.run(["swift", helper, host], check=True, timeout=40)


def run_group(step, home):
    step('await app.scroll("id:sidebar",-5000)\nawait app.wait(350)\n'
         + press("nav-startup-group") + press("group-add") + wait("group-name")
         + 'await app.type("id:group-name","Apache local")\n'
         + press("group-next") + press("group-module-apache") + press("group-candidate-apache-" + key)
         + press("group-next") + press("group-save") + "await app.wait(600)")
    [group] = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"]
    [item] = group["items"]
    assert item["versionBin"] == str(binary) and item["module"] == "apache"
    step(press("group-run-" + group["id"]) + 'await app.waitFor("text:Started",{timeout:20000})\n' + shot("group"))
    step(enter)


with tempfile.TemporaryDirectory(prefix="flyenv-apache-consumer-") as temp, socket.socket() as web:
    base = Path(temp).resolve()
    home = base / "state"
    owner = home / "apache"
    configs = owner / "common/conf"
    configs.mkdir(parents=True)
    (owner / "initialized").touch()
    prefs = owner / "preferences.json"
    prefs.write_text(json.dumps({"selected": str(preferred), "notes": {}, "dirs": []}))
    flags = {"apache": True, "startup-group": True}
    if args.mode == "tray":
        inventory = Path(__file__).resolve().parents[2] / "docs/v1/INVENTORY.json"
        flags.update({item["id"][7:]: False for item in json.loads(inventory.read_text())["entries"]
                      if item["id"].startswith("module.") and item["id"] != "module.apache"})
    (home / "module-visibility.json").write_text(json.dumps({"showItem": flags, "onboardingVersion": 1}))
    (home / "settings.json").write_text(json.dumps({"locale": "en", "theme": "light", "accent": "#409eff"}))
    web.bind(("127.0.0.1", 0))
    address = web.getsockname()
    path = configs / (hashlib.sha256(os.fsencode(binary)).hexdigest() + ".conf")
    path.write_text(f"Listen 127.0.0.1:{address[1]}\nLogLevel info\n")
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base))
    with live_window("App.tsx", home, env=env, startup_timeout=900,
                     reject_log=frozen, background=args.mode != "tray") as step:
        selected = f'await app.waitUntil(()=>app.accessibility("id:select-{quote(str(preferred), safe="")}")?.selected===true)\n'
        step(enter + wait("service-start-" + key) + selected)
        web.close()
        if args.mode == "group":
            run_group(step, home)
        else:
            step(press("switch-apache"))
        step(wait("service-stop-" + key) + selected + shot(args.mode + "-running"))
        [pidfile] = (owner / "runtime").glob("run-*/httpd.pid")
        pid = int(pidfile.read_text().strip())
        command = subprocess.check_output(["ps", "-p", str(pid), "-o", "command="], text=True)
        assert str(binary) in command and str(owner) in command, command
        assert "FlyEnv Apache" in subprocess.check_output(
            ["/usr/bin/curl", "--noproxy", "*", "-fsS", "--max-time", "3", f"http://127.0.0.1:{address[1]}/"], text=True)
        print(args.mode, pid, address, "HTTP 200", preferred, flush=True)
        if args.mode == "group":
            step(press("switch-apache") + wait("service-start-" + key))
        else:
            tray_stop(step, base)
        for _ in range(120):
            try:
                os.kill(pid, 0)
            except ProcessLookupError:
                with socket.socket() as probe:
                    if probe.connect_ex(address):
                        break
            time.sleep(.1)
        else:
            raise AssertionError("Apache still active")
        assert json.loads(prefs.read_text())["selected"] == str(preferred)
        print("PID and port released, preferred selection unchanged", flush=True)
