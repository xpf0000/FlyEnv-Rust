"""Check that closing the regular macOS window keeps its Redis owner alive."""
import argparse
from concurrent.futures import ThreadPoolExecutor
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
parser.add_argument("--with-auto-start", action="store_true",
                    help="Exercise the General service switch and a default group with an existing healthy Helper")
args = parser.parse_args()
redis = args.redis.resolve(strict=True)
version = subprocess.check_output([redis, "--version"], text=True).split("v=")[1].split()[0]
major = version.split(".")[0]


def check_dock_policy():
    """Observe only the NSH host launched by this test. No foreground input."""
    table = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,comm="], text=True)
    rows = [parts for line in table.splitlines() if len(parts := line.split(None, 2)) == 3]
    runners = {pid for pid, parent, name in rows if parent == str(os.getpid()) and Path(name).name == "nsh"}
    [host] = [pid for pid, parent, name in rows if parent in runners and Path(name).name == "nsh-app-flyenv-native-macos-host"]
    read = ("ObjC.import('AppKit'); "
            f"$.NSRunningApplication.runningApplicationWithProcessIdentifier({int(host)}).activationPolicy")
    # Background hosts start out prohibited (2). The production hide/show
    # commands should select accessory (1), then regular (0) for the same PID.
    observed = []
    deadline = time.monotonic() + 20
    while time.monotonic() < deadline:
        policy = int(subprocess.check_output(["/usr/bin/osascript", "-l", "JavaScript", "-e", read], timeout=3))
        if not observed or observed[-1] != policy:
            observed.append(policy)
        if observed[-2:] == [1, 0]:
            print(f"AppKit PID {host} switched from accessory to regular. Observed {observed}.", flush=True)
            return
        time.sleep(.1)
    raise AssertionError(f"Missing Dock transition on PID {host}, observed {observed}")


def reply(port, command):
    with socket.create_connection(("127.0.0.1", port), timeout=2) as connection:
        connection.sendall(command)
        with connection.makefile("rb") as stream:
            return stream.readline()


def stopped(port):
    deadline = time.monotonic() + 6
    while time.monotonic() < deadline:
        try:
            reply(port, b"PING\r\n")
        except OSError:
            break
        time.sleep(.1)
    else:
        raise AssertionError("Redis still responding after the test app finished")


def responding(receipt, port):
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        try:
            pid = int(receipt.read_text())
            if reply(port, b"PING\r\n") == b"+PONG\r\n":
                output = subprocess.check_output(["/usr/sbin/lsof", "-nP", "-a", "-p", str(pid),
                                                 "-iTCP", "-sTCP:LISTEN"], text=True)
                assert f"127.0.0.1:{port} (LISTEN)" in output
                return pid
        except (OSError, ValueError):
            pass
        time.sleep(.1)
    raise AssertionError("The default group did not start the isolated Redis")


with tempfile.TemporaryDirectory(prefix="flyenv-tray-native-") as temporary:
    base = Path(temporary).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    state = json.loads(visibility.read_text())
    state["showItem"].update({"redis": True, "node": False, "startup-group": args.with_auto_start})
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
              'await app.scroll("id:setup-base-scroll", 900)\nawait app.wait(600)\nawait app.press("id:settings-tray-classic")\n'
              'await app.waitUntil(()=>String(app.accessibility("id:settings-tray-classic")?.checked) === "true")\n')
        # The current module catalog can put Redis outside the mounted rows.
        steps('for(let i=0;i<5 && !app.count("id:nav-redis");i++) {'
              'await app.scroll("id:sidebar",650); await app.wait(350)}\n'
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
    stopped(port)
    with live_window("App.tsx", home, env=env, startup_timeout=900,
                     reject_log=("menu icon ",)) as steps:
        steps('await app.waitFor("id:nav-settings")\nawait app.press("id:nav-settings")\n'
              'await app.waitFor("id:settings-tray-style")\n'
              'await app.waitUntil(()=>String(app.accessibility("id:settings-tray-classic")?.checked) === "true")')
        if args.with_auto_start:
            steps('await app.scroll("id:sidebar",-5000)\nawait app.wait(500)\n'
                  'await app.waitFor("id:nav-startup-group")\nawait app.press("id:nav-startup-group")\n'
                  'await app.waitUntil(()=>app.enabled("id:group-add"))\nawait app.press("id:group-add")\n'
                  'await app.waitFor("id:group-name")\nawait app.type("id:group-name","General Redis")\n'
                  'await app.press("id:group-next")\nawait app.waitFor("id:group-module-redis")\n'
                  'await app.press("id:group-module-redis")\n'
                  f'await app.waitFor("id:group-candidate-redis-{row}")\nawait app.press("id:group-candidate-redis-{row}")\n'
                  'await app.press("id:group-next")\nawait app.waitFor("id:group-item-order-0")\n'
                  'await app.press("id:group-save")\nawait app.waitFor("text:General Redis")\n'
                  'await app.press("label:Default startup group")\nawait app.wait(500)')
            group_file = home / "startup-group" / "flyenv-startup-groups.json"
            state = json.loads(group_file.read_text())
            [group] = state["groups"]
            assert state["defaultStartupGroupId"] == group["id"]
            assert [item["module"] for item in group["items"]] == ["redis"]
            stopped(port)
            general = ('await app.press("id:nav-settings")\nawait app.waitFor("id:auto-start-service")\n'
                       'await app.scroll("id:setup-base-scroll",900)\nawait app.wait(600)\n')
            toggle = 'await app.press("id:auto-start-service")\nawait app.wait(500)\n'
            steps(general + toggle)
            assert json.loads((home / "settings.json").read_text())["autoStartService"]
            first = responding(receipt, port)
            print(f"General enabled the selected Redis group, PID {first}.", flush=True)
    print("Classic tray preference survived reopening the normal window.", flush=True)

    if args.with_auto_start:
        stopped(port)
        with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
            steps('await app.waitFor("id:nav-settings")')
            cold = responding(receipt, port)
            assert cold != first
            steps(general + 'await app.press("id:tab-editor")\nawait app.press("id:tab-base")\n'
                  'await app.scroll("id:setup-base-scroll",900)\nawait app.wait(700)\n' + toggle)
            assert not json.loads((home / "settings.json").read_text())["autoStartService"]
            assert responding(receipt, port) == cold
            print(f"Cold startup used PID {cold}. Changing tabs and disabling auto-start left it running.", flush=True)
        stopped(port)
        with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
            steps('await app.waitFor("id:nav-settings")\nawait app.wait(3500)')
            stopped(port)
            assert not receipt.exists()
        print("Disabled startup did not start the saved Redis group.", flush=True)

    if args.panel_screenshot:
        screenshot = args.panel_screenshot.resolve()
        screenshot.parent.mkdir(parents=True, exist_ok=True)
        with live_window("tests/ui/TrayProbe.tsx", home, env=env, startup_timeout=300) as steps:
            with ThreadPoolExecutor(max_workers=1) as observer:
                policy = observer.submit(check_dock_policy)
                steps('await app.press("id:restore-hidden")\n'
                      'await app.waitUntil(()=>app.window("main").state()?.visible===false)\n'
                      'await app.waitUntil(()=>app.window("main").state()?.visible===true,{timeout:8000})\n'
                      'expect(app.windowIds()).toEqual(["main"])\n')
                policy.result()
            print("The real hidden AppKit window became visible again through the Show Main Window command.", flush=True)
            steps('await app.press("id:open-tray")\nconst popup=app.window("tray")\n'
                  'await app.waitUntil(()=>popup.state()?.visible===true)\n'
                  'expect(popup.state()?.contentBounds.size).toEqual({width:270,height:435})\n'
                  'await popup.screenshot(' + json.dumps(str(screenshot)) + ')')
        print("The same Modern panel rendered as a real second AppKit window.", flush=True)
