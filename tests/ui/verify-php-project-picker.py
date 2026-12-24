"""Verify native PHP project directory selection and cancellation in a private profile."""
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

with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-php-project-picker-") as tmp:
    base = Path(tmp).resolve()
    home, env = projects["sandbox"](base, dict(module="php", brew=[]))
    env["CFFIXED_USER_HOME"] = env["HOME"]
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
        step(enter + press("project-add") + wait("project-choose"))
        before = store.read_bytes()
        def choose(action, directory):
            step(press("project-choose"))
            subprocess.run([helper, panel["host_pid"](), panel["HOST"], action, directory],
                           check=True, timeout=45)

        choose("cancel-folder-panel", base)
        step('expect(app.value("id:project-directory")).toBe("")')
        assert store.read_bytes() == before
        choose("choose-private-folder", folder)
        expected = json.dumps(str(folder))
        step(f'await app.waitUntil(()=>app.value("id:project-directory")==={expected})')
        choose("cancel-folder-panel", base)
        step(f'expect(app.value("id:project-directory")).toBe({expected})')
        assert store.read_bytes() == before
        step(press("project-service") + press("project-save")
             + 'await app.waitUntil(()=>!app.count("id:project-save"))')
        rows = json.loads(store.read_text())
        assert len(rows) == 1 and rows[0]["path"] == str(folder), rows
        row = "project-path-" + rows[0]["id"]

    with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
        step(enter + wait(row) + f'expect(app.accessibility("id:{row}")?.label).toBe({expected})')
    assert json.loads(store.read_text()) == rows
    assert witness.read_text() == "private PHP picker fixture"
    print("PHP native project picker: two cancellations, exact directory selection, save and reopen passed.")
