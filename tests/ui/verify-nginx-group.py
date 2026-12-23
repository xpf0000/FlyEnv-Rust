"""A named Nginx group must select its bound installation on both cold start and switch."""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import show_node_navigation


def press(name):
    key = json.dumps("id:" + name)
    return f"await app.waitFor({key},{{timeout:20000}})\nawait app.waitUntil(()=>app.enabled({key}))\nawait app.press({key})\n"


def state(text):
    return f'await app.waitUntil(()=>app.texts().includes("{text}"),{{timeout:20000}})\n'


with tempfile.TemporaryDirectory(prefix="flyenv-nginx-group-") as tmp:
    home = Path(tmp).resolve()
    # Keep the two required entries in the virtualized sidebar.
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    inventory = Path(__file__).resolve().parents[2] / "docs/v1/INVENTORY.json"
    for entry in json.loads(inventory.read_text())["entries"]:
        if entry["id"].startswith("module."):
            flags["showItem"][entry["id"].removeprefix("module.")] = False
    flags["showItem"].update({"nginx": True, "startup-group": True, "node": False})
    visibility.write_text(json.dumps(flags))
    dirs = home / "custom"
    a, b = [dirs / name / "sbin/nginx" for name in ("one", "two")]
    for binary in (a, b):
        binary.parent.mkdir(parents=True)
        shutil.copy2(shutil.which("nginx"), binary)
    prefs = home / "nginx-preferences.json"
    prefs.write_text(json.dumps({"dirs": [str(dirs)], "notes": {}, "selected": str(a)}))
    pidfile = home / "nginx/common/logs/nginx.pid"

    def selection():
        return json.loads(prefs.read_text())["selected"]

    def master(expected):
        pid = int(pidfile.read_text())
        command = subprocess.check_output(["ps", "-p", str(pid), "-o", "command="], text=True)
        assert str(expected) in command and selection() == str(expected)
        return pid

    with live_window("App.tsx", home, reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
        enter = press("nav-startup-group")
        step(press("tab-service") + 'await app.waitFor("id:select-' + quote(str(a), safe="") + '")')
        step(enter + press("group-add") + 'await app.waitFor("id:group-name",{timeout:25000})\nawait app.type("id:group-name","Nginx tests")\n' + press("group-next"))
        step(press("group-module-nginx") + press("group-candidate-nginx-" + quote(str(b), safe="")))
        step(press("group-next") + press("group-save") + state("Nginx tests"))
        group = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"][0]
        run = press("group-run-" + group["id"])
        assert selection() == str(a) and not pidfile.exists()
        step(run + state("Running") + state("Started"))
        cold = master(b)
        step(run + state("Stopped"))
        assert not pidfile.exists()
        row = quote(str(a), safe="")
        step(press("nav-nginx") + press("tab-service") + press("service-start-" + row) +
             'await app.waitUntil(()=>app.shows("id:service-stop-' + row + '"))')
        first = master(a)
        step(enter + run + state("Running") + state("Started"))
        switched = master(b)
        assert len({cold, first, switched}) == 3
        step(run + state("Stopped"))
        assert not pidfile.exists() and selection() == str(b)
        print(f"Nginx group cold B {cold}, direct A {first}, group switch B {switched}, stopped.")
