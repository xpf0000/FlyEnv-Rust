"""Start from the sidebar and stop via the hidden window's MongoDB tray switch."""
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

binary = Path("/opt/homebrew/opt/mongodb-community@7.0/bin/mongod").resolve(strict=True)
key = quote(str(binary), safe="")
with tempfile.TemporaryDirectory(prefix="flyenv-mongodb-tray-") as tmp:
    root = Path(tmp).resolve()
    helper = root / "tray"
    subprocess.run(["swiftc", Path(__file__).with_name("mongodb-tray.swift"), "-o", helper], check=True)
    home = root / "data"
    home.mkdir()
    show_node_navigation(home)
    file = home / "module-visibility.json"
    prefs = json.loads(file.read_text())
    prefs["showItem"].update(node=False, mongodb=True)
    file.write_text(json.dumps(prefs))
    env = application_environment(root, root / "fnm", root / "nvm")
    env["PATH"] = str(binary.parent) + os.pathsep + env["PATH"]
    with live_window("App.tsx", home, env=env, background=False, startup_timeout=900) as step:
        rows = subprocess.check_output(["/bin/ps","-axo","pid=,ppid=,command="],text=True).splitlines()
        processes = [row.split(None, 2) for row in rows if len(row.split(None, 2)) == 3]
        runners = {pid for pid, parent, cmd in processes if parent == str(os.getpid())
                   and cmd.startswith("nsh run App.tsx --window-size ")}
        [host] = [pid for pid, parent, cmd in processes if parent in runners
                  and "/nsh-app-flyenv-native-macos-host --dev-server " in cmd]
        step('await app.waitFor("id:nav-mongodb")\nawait app.press("id:nav-mongodb")\n'
             'await app.waitFor("id:tab-service")\nawait app.press("id:tab-service")\n'
             f'await app.waitFor("id:select-{key}")\nawait app.press("id:select-{key}")\n'
             'await app.press("id:tab-config")\nawait app.waitFor("id:mongodb-config-editor")')
        cfg = home / "mongodb/mongodb-7.0.conf"
        with socket.socket() as listener:
            listener.bind(("127.0.0.1", 0))
            port = listener.getsockname()[1]
        cfg.write_text(cfg.read_text()+f"  port: {port}\n")
        step('await app.press("id:switch-mongodb")\n'
             'await app.waitUntil(()=>String(app.accessibility("id:switch-mongodb")?.checked)==="true",{timeout:25000})\n'
             'const main=app.window("main")\nawait main.pressClose()\n'
             'await app.waitUntil(()=>main.state()?.visible===false)')
        receipt = home / "mongodb/mongodb.pid"
        owner = int(receipt.read_text())
        os.kill(owner, 0)
        with socket.create_connection(("127.0.0.1", port), timeout=3):
            print("Hidden MongoDB listener", owner, port, flush=True)
        subprocess.run([helper, host], check=True, timeout=20)
        deadline = time.monotonic()+15
        while receipt.exists() and time.monotonic()<deadline:
            time.sleep(.2)
        assert not receipt.exists()
        with socket.socket() as client:
            assert client.connect_ex(("127.0.0.1", port)) != 0
        print("MongoDB tray stop PASS")
