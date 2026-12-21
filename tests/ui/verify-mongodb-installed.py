"""Exercise original MongoDB service-table actions with two real macOS installations."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--mongod", type=Path, action="append", required=True)
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()
bins = [b.resolve(strict=True) for b in args.mongod]
versions = [subprocess.check_output([b, "--version"], text=True).splitlines()[0].split("v")[-1] for b in bins]
assert len(set(versions)) == 2
if args.screenshots_dir:
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory(prefix="flyenv-mongo-ui-") as tmp:
    base = Path(tmp).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    file = home / "module-visibility.json"
    config = json.loads(file.read_text())
    config["showItem"].update({"node":False,"mongodb":True})
    file.write_text(json.dumps(config))
    env = application_environment(base,base/"fnm",base/"nvm")
    env["PATH"] = os.pathsep.join([str(b.parent) for b in bins]+[env["PATH"]])
    first, second = (quote(str(b),safe="") for b in bins)
    enter = ('await app.waitFor("id:nav-mongodb")\nawait app.press("id:nav-mongodb")\n'
             'await app.waitFor("id:mongodb-tabs")\nawait app.press("id:tab-service")\n'
             + f'await app.waitFor("id:select-{first}",{{timeout:20000}})\nawait app.waitFor("id:select-{second}")\n')
    with live_window("App.tsx",home,env=env) as steps:
        steps(enter + f'await app.press("id:select-{first}")\n'
              + f'await app.waitUntil(()=>app.accessibility("id:select-{first}")?.selected===true)\n'
              + f'await app.press("id:note-{second}")\nawait app.type("id:edit-note-{second}","test server")\n'
              + 'await app.keyboard.press("enter")\nawait app.waitFor("text:test server")\n'
              + ('await app.screenshot('+json.dumps(str((args.screenshots_dir/"mongodb-installations.png").resolve()))+')' if args.screenshots_dir else ''))
    saved = json.loads((home/"mongodb/preferences.json").read_text())
    assert saved["selected"] == str(bins[0]) and saved["notes"] == {str(bins[1]):"test server"}
    with live_window("App.tsx",home,env=env) as steps:
        steps(enter + f'expect(app.accessibility("id:select-{first}")?.selected).toBe(true)\n'
              + 'await app.waitFor("text:test server")\n' + f'await app.press("id:details-{second}")\n'
              + f'await app.waitFor("id:command-path-{second}")\nawait app.waitFor("id:command-alias-{second}")\n'
              + f'expect(app.count("id:service-close-detail")).toBe(0)\n'
              + f'expect(app.accessibility("id:open-installation-{second}").label.includes({json.dumps(str(bins[1].parent.parent))})).toBe(true)')
    print("Verified two installed MongoDB servers, independent selection and note across reopen:", versions)
