"""Check that closing the regular macOS window keeps its Redis owner alive."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--redis", type=Path, required=True)
parser.add_argument("--panel-screenshot", type=Path)
args = parser.parse_args()
redis = args.redis.resolve(strict=True)
version = subprocess.check_output([redis, "--version"], text=True).split("v=")[1].split()[0]
major = version.split(".")[0]


def reply(port, command):
    with socket.create_connection(("127.0.0.1", port), timeout=2) as connection:
        connection.sendall(command)
        with connection.makefile("rb") as stream:
            return stream.readline()


with tempfile.TemporaryDirectory(prefix="flyenv-tray-native-") as temporary:
    base = Path(temporary).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    state = json.loads(visibility.read_text())
    state["showItem"].update({"redis": True, "node": False})
    visibility.write_text(json.dumps(state))
    env = application_environment(base, base / "fnm", base / "nvm")
    env["PATH"] = os.pathsep.join([str(redis.parent), env["PATH"]])
    with socket.socket() as server:
        server.bind(("127.0.0.1", 0))
        port = server.getsockname()[1]
    with live_window("App.tsx", home, env=env, startup_timeout=900,
                     reject_log=("menu icon ",)) as steps:
        row = quote(str(redis), safe="")
        steps('await app.waitFor("id:nav-settings")\nawait app.press("id:nav-settings")\n'
              'await app.waitFor("id:settings-tray-style")\nexpect(app.texts()).toContain("Modern")\n'
              'await app.press("id:settings-tray-style")\nawait app.press("text:Classic")\n'
              'await app.waitUntil(()=>app.texts().includes("Classic"))\n'
              'await app.waitFor("id:nav-redis")\nawait app.press("id:nav-redis")\n'
              'await app.waitFor("id:redis-tabs")\nawait app.press("id:tab-service")\n'
              f'await app.waitFor("id:select-{row}")\nawait app.press("id:select-{row}")\n'
              'await app.press("id:tab-config")\nawait app.waitFor("id:redis-config-editor")')
        config = home / "redis" / f"redis-{major}.conf"
        before = config.read_text()
        assert "\nport 6379\n" in before
        config.write_text(before.replace("\nport 6379\n", f"\nport {port}\n", 1))
        steps('await app.press("id:tab-service")\n'
              f'await app.press("id:service-start-{row}")\n'
              f'await app.waitUntil(()=>app.accessibility("id:service-stop-{row}")?.disabled===false)')
        receipt = home / "redis" / "redis.pid"
        owner = receipt.read_text()
        assert reply(port, b"PING\r\n") == b"+PONG\r\n"
        steps('const window = app.window("main")\n'
              'expect(window.state()?.visible).toBe(true)\n'
              'await window.pressClose()\n'
              'await app.waitUntil(()=>window.state()?.visible===false)\n'
              'expect(app.dialogs().length).toBe(0)')
        assert receipt.read_text() == owner and reply(port, b"PING\r\n") == b"+PONG\r\n"
        assert json.loads((home / "settings.json").read_text())["trayStyle"] == "classic"
        print(f"Hiding the normal window kept Redis {version}, PID {owner.strip()}, port {port} responding.", flush=True)
    deadline = time.monotonic() + 6
    while time.monotonic() < deadline:
        try:
            reply(port, b"PING\r\n")
        except OSError:
            break
        time.sleep(.1)
    else:
        raise AssertionError("Redis still responding after the test app finished")
    with live_window("App.tsx", home, env=env, startup_timeout=900,
                     reject_log=("menu icon ",)) as steps:
        steps('await app.waitFor("id:nav-settings")\nawait app.press("id:nav-settings")\n'
              'await app.waitFor("id:settings-tray-style")\n'
              'await app.waitUntil(()=>app.texts().includes("Classic"))')
    print("Classic tray preference survived reopening the normal window.", flush=True)

    if args.panel_screenshot:
        screenshot = args.panel_screenshot.resolve()
        screenshot.parent.mkdir(parents=True, exist_ok=True)
        with live_window("tests/ui/TrayProbe.tsx", home, env=env, startup_timeout=300) as steps:
            steps('await app.press("id:open-tray")\nconst popup=app.window("tray")\n'
                  'await app.waitUntil(()=>popup.state()?.visible===true)\n'
                  'expect(popup.state()?.contentBounds.size).toEqual({width:270,height:435})\n'
                  'await popup.screenshot(' + json.dumps(str(screenshot)) + ')')
        print("The same Modern panel rendered as a real second AppKit window.", flush=True)
