"""Nginx main window, sidebar and the actual AppKit tray in one isolated session."""
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from urllib.parse import quote
from urllib.request import urlopen

from native_window import live_window

output = Path(sys.argv[1]).resolve()
output.mkdir(exist_ok=True, parents=True)
with tempfile.TemporaryDirectory(prefix="flyenv-nginx-nav-") as tmp:
    root = Path(tmp).resolve()
    helper = root / "tray"
    subprocess.run(["swiftc", Path(__file__).with_name("mongodb-tray.swift"), "-o", helper], check=True)
    home = root / "data"
    home.mkdir()
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    binary = Path(shutil.which("nginx")).resolve()
    key = quote(str(binary), safe="")
    (home / "nginx-preferences.json").write_text(json.dumps({"dirs":[],"notes":{},"selected":str(binary)}))
    with live_window("App.tsx", home, background=False, startup_timeout=900, reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
        rows = subprocess.check_output(["/bin/ps","-axo","pid=,ppid=,command="],text=True).splitlines()
        processes = [row.split(None, 2) for row in rows if len(row.split(None, 2)) == 3]
        runners = {pid for pid, parent, cmd in processes if parent == str(os.getpid())
                   and cmd.startswith("nsh run App.tsx --window-size ")}
        [host] = [pid for pid, parent, cmd in processes if parent in runners
                  and "/nsh-app-flyenv-native-macos-host --dev-server " in cmd]
        step(f'await app.waitFor("id:tab-service")\nawait app.press("id:tab-service")\n'
             f'await app.waitFor("id:select-{key}")\nawait app.press("id:select-{key}")')
        for width in (800,1200,1500):
            step(f'await app.setViewport({width},800)\n'+"""
if (app.enabled("id:sidebar-fold") && !app.count("id:switch-nginx")) await app.press("id:sidebar-fold")
const tabs=["service","versions","config","errorLog","accessLog"]
let x=-1
for(const tab of tabs){
  const id="id:tab-"+tab
  const frame=app.layout(id)!
  expect(frame.x>x).toBe(true)
  x=frame.x
  await app.press(id)
}
await app.waitFor("id:nginx-access-log")
await app.press("id:nav-settings")
await app.waitFor("id:settings-tray-style")
await app.press("id:nav-nginx")
await app.waitFor("id:nginx-access-log")
""" + f'await app.screenshot("{output}/tabs-{width}.png")\n' + """
if(app.enabled("id:sidebar-fold") && app.count("id:switch-nginx")) await app.press("id:sidebar-fold")
await app.waitUntil(()=>!app.count("id:switch-nginx"))
await app.waitFor("id:nav-nginx")
""" + f'await app.screenshot("{output}/fold-{width}.png")\n' + """
if(app.enabled("id:sidebar-fold")) await app.press("id:sidebar-fold")
if(app.enabled("id:sidebar-fold")) await app.waitFor("id:switch-nginx")
""")
        conf = home / "nginx/common/conf/nginx.conf"
        with socket.socket() as listener:
            listener.bind(("127.0.0.1", 0))
            port = listener.getsockname()[1]
        conf.write_text(conf.read_text().replace("http {", f'http {{\n server {{ listen 127.0.0.1:{port}; location / {{ return 200 "nav-ok"; }} }}'))
        step('''await app.press("id:switch-nginx")
await app.waitUntil(()=>!app.enabled("id:switch-nginx"))
await app.waitFor("id:nginx-access-log")
await app.waitUntil(()=>String(app.accessibility("id:switch-nginx")?.checked)==="true",{timeout:25000})
const main=app.window("main")
await main.pressClose()
await app.waitUntil(()=>main.state()?.visible===false)''')
        pidfile = home / "nginx/common/logs/nginx.pid"
        owner = int(pidfile.read_text())
        assert str(binary) in subprocess.check_output(["ps","-p",str(owner),"-o","command="],text=True)
        with urlopen(f"http://127.0.0.1:{port}/", timeout=3) as response:
            assert response.read() == b"nav-ok"
        subprocess.run([helper, host, "nginx"], check=True, timeout=25)
        deadline = time.monotonic()+15
        while pidfile.exists():
            assert time.monotonic() < deadline
            time.sleep(.1)
        with socket.socket() as client:
            assert client.connect_ex(("127.0.0.1",port)) != 0
        print("Nginx hidden master",owner,port,"stopped via tray")
