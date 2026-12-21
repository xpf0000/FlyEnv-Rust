"""Exercise the real MongoDB toolbar, Node selection and separation of MCP logs."""
import argparse
import json
import os
from pathlib import Path
import socket
import time
import http.client
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("--mongod",type=Path,required=True)
parser.add_argument("--node",type=Path,required=True)
parser.add_argument("--screenshots-dir",type=Path)
parser.add_argument("--online",action="store_true",help="Install private DbGate and open the system browser on loopback")
args=parser.parse_args()
mongo=args.mongod.resolve(strict=True)
node=args.node.resolve(strict=True)
def press(id):
    return 'await app.press('+json.dumps('id:'+id)+')\n'
def wait(id):
    return 'await app.waitFor('+json.dumps('id:'+id)+')\n'
def shot(name):
    if not args.screenshots_dir:return ''
    args.screenshots_dir.mkdir(exist_ok=True,parents=True)
    return 'await app.screenshot('+json.dumps(str((args.screenshots_dir/name).resolve()))+')\n'
with tempfile.TemporaryDirectory(prefix="flyenv-dbgate-ui-") as tmp:
    base=Path(tmp).resolve()
    home=base/"app"
    home.mkdir();show_node_navigation(home)
    visibility=home/"module-visibility.json"
    settings=json.loads(visibility.read_text())
    settings["showItem"]["mongodb"]=True
    visibility.write_text(json.dumps(settings))
    env=application_environment(base,base/"fnm",base/"nvm")
    env["PATH"]=os.pathsep.join([str(mongo.parent),env["PATH"]])
    with socket.socket() as sock:
        sock.bind(("127.0.0.1",0));port=sock.getsockname()[1]
    profile=home/"node/preferences.json"
    if not args.online:
        profile.parent.mkdir(exist_ok=True)
        (profile.parent/"initialized").touch()
        profile.write_text(json.dumps({"dirs":[],"selected":str(base/"gone/bin/node"),"notes":{}}))
    with live_window("App.tsx",home,env=env) as steps:
        suffix=quote(str(mongo),safe="")
        steps(wait("nav-mongodb")+press("nav-mongodb")+wait("mongodb-tabs")+press("tab-service")+wait("select-"+suffix)+press("select-"+suffix)+
            'expect(app.count("id:mongodb-dbgate-open")).toBe(0)\n'+press("tab-config")+wait("mongodb-config-editor"))
        cfg=next((home/"mongodb").glob("mongodb-*.conf"))
        merged=cfg.read_text()+f"  port: {port}\n"
        steps('await app.paste("id:mongodb-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'+
              'await app.paste("id:mongodb-config-editor",{text:'+json.dumps(merged)+'})\nawait app.keyboard.press("mod+s")\n'+
              'await app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")))\n'+press("notice-close")+
              press("tab-service")+press("service-start-"+suffix)+wait("service-stop-"+suffix)+wait("mongodb-dbgate-open")+
              'await app.waitUntil(()=>app.enabled("id:mongodb-dbgate-open"),{timeout:20000})\n'
              'expect(app.accessibility("id:mongodb-dbgate-open").label).toBe("Open DbGate")\n'+shot("mongodb-dbgate.png"))
        selected=Path(json.loads(profile.read_text())["selected"])
        assert selected.is_file() and os.access(selected,os.X_OK)
        if not args.online:
            steps(press("nav-node")+wait("node-tabs")+press("tab-service")+
                  'await app.waitUntil(()=>app.accessibility('+json.dumps("id:select-"+quote(str(selected),safe=""))+')?.selected===true)\n'+
                  press("select-"+quote(str(node),safe=""))+
                  'await app.waitUntil(()=>app.accessibility('+json.dumps("id:select-"+quote(str(node),safe=""))+')?.selected===true)\n')
            steps(press("nav-mongodb")+wait("mongodb-tabs")+press("tab-service")+wait("mongodb-dbgate-open")+
                  'await app.waitUntil(()=>app.enabled("id:mongodb-dbgate-open"))')
            assert json.loads(profile.read_text())["selected"]==str(node)
        steps(press("tab-logs")+wait("mongodb-log"))
        # A genuine unrelated PID belonging to THIS isolated test. The production operation must
        # refuse to adopt it or navigate a system browser.
        panel=home/"dbgate"
        if not args.online:
            # The single server log must not initialize a companion workspace.
            assert not panel.exists()
            panel.mkdir(mode=0o700)
            (panel/"initialized").touch()
            (panel/"dbgate.pid").write_text(str(os.getpid()))
        steps('expect(app.count("id:mongodb-log-files")).toBe(0)\n'+
              'expect(app.count("id:tab-dbgate")).toBe(0)\n'+press("tab-service")+wait("mongodb-dbgate-open")+
              'await app.waitUntil(()=>app.enabled("id:mongodb-dbgate-open"))\n'+press("mongodb-dbgate-open"))
        if args.online:
            steps(wait("message-info")+shot("dbgate-installing.png")+press("message-close")+press("tab-config")+wait("mongodb-config-editor")+
                  press("tab-service")+wait("mongodb-dbgate-open")+
                  'expect(app.enabled("id:mongodb-dbgate-open")).toBe(false)\n'+
                  'expect(app.count("id:message-info")).toBe(0)')
            deadline=time.monotonic()+600
            while not (panel/"dbgate.pid").exists() and time.monotonic()<deadline:
                time.sleep(3)
                steps('if (app.enabled("id:mongodb-dbgate-open") && !app.count("id:message-info")) {'
                      'expect(app.count("id:message-error")).toBe(0)}')
            steps('await app.waitUntil(()=>app.enabled("id:mongodb-dbgate-open"),{timeout:35000})\n'
                  'expect(app.count("id:message-info")).toBe(0)\n'
                  'expect(app.count("id:message-error")).toBe(0)')
            pid=int((panel/"dbgate.pid").read_text())
            local=int((panel/"dbgate.port").read_text())
            assert 3000<=local<3020
            conn=http.client.HTTPConnection("127.0.0.1",local,timeout=5)
            conn.request("GET","/")
            assert conn.getresponse().status==401
            conn.close()
            print("DbGate started",pid,local,flush=True)
        else:
            steps('await app.waitUntil(()=>app.texts().some(t=>t.includes("not owned by this session")))\n'+
                  'expect(app.enabled("id:mongodb-dbgate-open")).toBe(true)\n'+shot("dbgate-refusal.png")+press("message-close"))
        steps(press("service-stop-"+suffix)+wait("service-start-"+suffix)+
              'expect(app.count("id:mongodb-dbgate-open")).toBe(0)')
        if args.online:
            assert not (panel/"dbgate.pid").exists()
            with socket.socket() as sock:
                assert sock.connect_ex(("127.0.0.1",local)) != 0
        else:
            assert (panel/"dbgate.pid").read_text()==str(os.getpid())
            os.kill(os.getpid(),0)
    print("DbGate online" if args.online else "DbGate foreign PID refusal", "and cleanup passed", port)
