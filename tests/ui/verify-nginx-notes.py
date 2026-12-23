"""Drive double-click and focus loss in an isolated macOS Nginx service row."""
import json
import os
from pathlib import Path
import shutil
import sys
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window


def host_pid():
    table = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in table.splitlines() if len(line.split(None, 2)) == 3]
    runners = {pid for pid, parent, args in rows if parent == str(os.getpid())
               and Path(args.split()[0]).name == "nsh" and args.split()[1:3] == ["run", "App.tsx"]}
    [pid] = [pid for pid, parent, args in rows if parent in runners
             and "/nsh-app-flyenv-native-macos-host --dev-server " in args and "--app-id com.flyenv.native.poc" in args]
    return pid


with tempfile.TemporaryDirectory(prefix="nginx-notes-") as tmp:
    home = Path(tmp).resolve()
    driver = home / "click"
    subprocess.run(["swiftc", Path(__file__).with_name("nginx-double-click.swift"), "-o", driver], check=True)
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    binary = home / ("test-" + home.name) / "sbin/nginx"
    binary.parent.mkdir(parents=True)
    shutil.copy2(shutil.which("nginx"), binary)
    prefs = home / "nginx-preferences.json"
    prefs.write_text(json.dumps({"dirs": [str(binary.parent)], "notes": {}, "selected": str(binary)}))
    row = quote(str(binary), safe="")
    if "--path" in sys.argv:
        with live_window("App.tsx", home) as steps:
            steps(f'await app.waitFor("id:open-installation-{row}")\nawait app.press("id:open-installation-{row}")')
            subprocess.run([driver, "path", binary.parent.parent], check=True)
        sys.exit(0)
    with live_window("App.tsx", home, background=False) as steps:
        steps(f'''await app.setViewport(1200,800)
await app.waitFor("id:note-cell-{row}")
await app.press("id:note-cell-{row}")
expect(app.count("id:edit-note-{row}")).toBe(0)
await app.wait(400)
const cell=app.layout("id:note-cell-{row}")
await app.screenshot({json.dumps(str(home / "cell-"))}+Math.round(cell.x+cell.width/2)+"-"+Math.round(cell.y+cell.height/2)+".png")''')
        [shot] = home.glob("cell-*.png")
        subprocess.run([driver, host_pid(), *shot.stem.split("-")[1:]], check=True)
        steps(f'''await app.waitFor("id:edit-note-{row}")
await app.type("id:edit-note-{row}","切换焦点")
await app.press("id:select-{row}")
await app.waitFor("text:切换焦点")
await app.waitFor("id:note-cell-{row}")''')
        assert json.loads(prefs.read_text())["notes"] == {str(binary): "切换焦点"}
        print("Nginx single click, double click and commit on blur passed")
