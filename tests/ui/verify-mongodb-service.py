"""Run both MongoDB series from the production app and verify their data with the real shell."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--mongod", type=Path, action="append", required=True)
parser.add_argument("--mongosh", type=Path, required=True)
parser.add_argument("--node", type=Path, help="Node interpreter for a JS mongosh launcher")
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()
bins = [b.resolve(strict=True) for b in args.mongod]
series = [subprocess.check_output([b,"--version"],text=True).splitlines()[0].split("v")[-1].rsplit(".",1)[0] for b in bins]
assert len(set(series)) == 2
if args.screenshots_dir:
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)

def free_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1",0))
        return sock.getsockname()[1]

with tempfile.TemporaryDirectory(prefix="flyenv-mongodb-workflow-") as tmp:
    root = Path(tmp).resolve()
    home = root / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    saved = json.loads(visibility.read_text())
    saved["showItem"].update({"mongodb":True,"node":False})
    visibility.write_text(json.dumps(saved))
    env = application_environment(root, root/"fnm",root/"nvm")
    env["PATH"] = os.pathsep.join([*(str(b.parent) for b in bins), env["PATH"]])
    client = root / "shell"
    client.mkdir()
    shell_env = dict(env,HOME=str(client),XDG_CONFIG_HOME=str(client),MONGOSH_DISABLE_TELEMETRY="1")
    ports = [free_port(),free_port()]
    def query(i,insert):
        text = ('db.docs.insertOne({_id:1,series:'+json.dumps(series[i])+'});' if insert else '')
        text += 'print(JSON.stringify([db.adminCommand({ping:1}).ok,db.docs.findOne({_id:1}).series]))'
        cmd = ([str(args.node)] if args.node else []) + [str(args.mongosh),"--quiet","--norc",
               f"mongodb://127.0.0.1:{ports[i]}/proof?serverSelectionTimeoutMS=5000","--eval",text]
        assert json.loads(subprocess.check_output(cmd,env=shell_env,cwd=client,text=True,timeout=20).strip()) == [1,series[i]]
    enter = 'await app.waitFor("id:nav-mongodb")\nawait app.press("id:nav-mongodb")\nawait app.waitFor("id:mongodb-tabs")\nawait app.press("id:tab-service")\n'
    def control(i,start):
        a,b = ("start","stop") if start else ("stop","start")
        q=quote(str(bins[i]),safe="")
        return f'await app.press("id:service-{a}-{q}")\nawait app.waitFor("id:service-{b}-{q}",{{timeout:20000}})\n'
    with live_window("App.tsx",home,env=env,startup_timeout=900) as steps:
        steps(enter)
        for i,version in enumerate(series):
            q=quote(str(bins[i]),safe="")
            steps(f'await app.waitFor("id:select-{q}")\nawait app.press("id:select-{q}")\n'
                  f'await app.waitUntil(()=>app.accessibility("id:select-{q}")?.selected===true)\n'
                  'await app.press("id:tab-config")\nawait app.waitFor("id:mongodb-config-editor")')
            cfg = home / "mongodb" / f"mongodb-{version}.conf"
            contents=cfg.read_text()+f"  port: {ports[i]}\n"
            steps('await app.paste("id:mongodb-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                  + 'await app.paste("id:mongodb-config-editor",{text:'+json.dumps(contents)+'})\n'
                  + 'await app.keyboard.press("mod+s")\nawait app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")))\n'
                  + 'expect(app.count("id:config-check")).toBe(0)\n'
                  + 'await app.press("id:notice-close")\nawait app.press("id:tab-service")\n'+control(i,True))
            assert cfg.read_text()==contents
            query(i,True)
            logfile = home / "mongodb" / f"mongodb-{version}.log"
            events = [json.loads(line) for line in logfile.read_text().splitlines() if line.strip()]
            assert any(event.get("msg") == "Waiting for connections" for event in events)
            first_ids = [str(event["id"]) for event in events[:8] if "id" in event]
            assert first_ids
            steps('await app.press("id:tab-logs")\nawait app.waitFor("id:mongodb-log")\n'
                  + 'await app.waitUntil(()=>'+json.dumps(first_ids)+'.some(id=>app.texts().some(s=>s.includes(id))),{timeout:15000})\n'
                  + 'await app.press("id:tab-service")\n'
                  + ('await app.screenshot('+json.dumps(str((args.screenshots_dir/f"mongodb-{version}-service.png").resolve()))+')\n' if args.screenshots_dir else '')
                  + control(i,False))
            with socket.socket() as sock: assert sock.connect_ex(("127.0.0.1",ports[i])) != 0
    with live_window("App.tsx",home,env=env,startup_timeout=900) as steps:
        steps(enter)
        for i in range(2):
            steps('await app.waitFor("id:service-start-'+quote(str(bins[i]),safe="")+'")\n'+control(i,True))
            query(i,False)
            if i == 0:
                old_pid = int((home / "mongodb/mongodb.pid").read_text())
            else:
                assert int((home / "mongodb/mongodb.pid").read_text()) != old_pid
                with socket.socket() as sock:
                    assert sock.connect_ex(("127.0.0.1",ports[0])) != 0
                steps(f'expect(app.accessibility("id:select-{quote(str(bins[i]),safe="")}")?.selected).toBe(true)\n' + control(i,False))
    print(f"True MongoDB {series} data and logs via AppKit, ports {ports}; both persisted across an application restart")
