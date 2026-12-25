"""Verify PHP registration or creation folder panels in a private profile."""
import argparse
import json
from pathlib import Path
import runpy
import subprocess
import tempfile

from native_window import live_window

HERE = Path(__file__).resolve().parent
panel = runpy.run_path(str(HERE / "verify-tools-json.py"))
projects = runpy.run_path(str(HERE / "verify-ruby-perl.py"))
press, wait = projects["press"], projects["wait"]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--creation", action="store_true", help="Open the new project wizard from PHP and Sites")
args = parser.parse_args()


def verify_creation(step, choose, folder):
    pick = "php-create-choose"
    empty = 'expect(app.texts().includes("Document Root Directory")).toBe(true)\n'
    exact = f'await app.waitUntil(() => app.texts().includes({json.dumps(str(folder))}))\n'
    step(press("nav-php") + wait("php-tabs") + press("tab-create")
         + press("php-create-card-Laravel") + wait(pick) + empty)
    choose(pick, "cancel-folder-panel", folder.parent)
    step(empty + 'expect(app.enabled("id:php-create-confirm")).toBe(false)\n')
    choose(pick, "choose-private-folder", folder)
    step(exact)
    choose(pick, "cancel-folder-panel", folder.parent)
    step(exact + press("php-create-close"))
    step('await app.scroll("id:sidebar",-6000)\nawait app.wait(350)\n'
         + press("nav-hosts") + press("site-more") + press("site-create-project")
         + wait("site-new-project") + press("php-create-card-Laravel") + wait(pick) + exact)
    step(press("php-create-cancel") + press("site-create-close"))

with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-php-project-picker-") as tmp:
    base = Path(tmp).resolve()
    home, env = projects["sandbox"](base, dict(module="php", brew=[]))
    env["CFFIXED_USER_HOME"] = env["HOME"]
    if args.creation:
        visibility = home / "module-visibility.json"
        prefs = json.loads(visibility.read_text())
        prefs["showItem"]["hosts"] = True
        visibility.write_text(json.dumps(prefs))
    folder = base / "FlyEnv-Positive-PHP Project"
    folder.mkdir()
    witness = folder / "keep.txt"
    witness.write_text("private PHP picker fixture")
    helper = base / "drive-panel"
    subprocess.run(["/usr/bin/swiftc", HERE / "packaged-application.swift", "-o", helper],
                   check=True, timeout=120)
    store = home / "php/projects.json"
    enter = press("nav-php") + wait("php-tabs") + wait("project-add")

    with live_window("App.tsx", home, env=env, background=False, startup_timeout=900,
                     reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
        def choose(control, action, directory):
            step(press(control))
            subprocess.run([helper, panel["host_pid"](), panel["HOST"], action, directory],
                           check=True, timeout=45)

        if args.creation:
            verify_creation(step, choose, folder)
            assert not store.exists() or not json.loads(store.read_text())
            hosts = home / "hosts/host.json"
            assert not hosts.exists() or not json.loads(hosts.read_text())
            assert list(folder.iterdir()) == [witness]
            print("PHP creation folder panel: two cancellations, selection, and shared Sites draft passed.")
        else:
            step(enter + press("project-add") + wait("project-choose"))
            before = store.read_bytes()
            choose("project-choose", "cancel-folder-panel", base)
            step('expect(app.value("id:project-directory")).toBe("")')
            assert store.read_bytes() == before
            choose("project-choose", "choose-private-folder", folder)
            expected = json.dumps(str(folder))
            step(f'await app.waitUntil(()=>app.value("id:project-directory")==={expected})')
            choose("project-choose", "cancel-folder-panel", base)
            step(f'expect(app.value("id:project-directory")).toBe({expected})')
            assert store.read_bytes() == before
            step(press("project-service") + press("project-save")
                 + 'await app.waitUntil(()=>!app.count("id:project-save"))')
            rows = json.loads(store.read_text())
            assert len(rows) == 1 and rows[0]["path"] == str(folder), rows
            row = "project-path-" + rows[0]["id"]

    if not args.creation:
        with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
            step(enter + wait(row) + f'expect(app.accessibility("id:{row}")?.label).toBe({expected})')
        assert json.loads(store.read_text()) == rows
        print("PHP native project picker: two cancellations, exact directory selection, save and reopen passed.")
    assert witness.read_text() == "private PHP picker fixture"
