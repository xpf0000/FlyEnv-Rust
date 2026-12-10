"""Exercise the real MongoDB toolbar, Node selection and private DbGate log routes."""
import argparse
import json
import os
from pathlib import Path
import socket
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("--mongod",type=Path,required=True)
parser.add_argument("--node",type=Path,required=True)
parser.add_argument("--screenshots-dir",type=Path)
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
    with live_window("App.tsx",home,env=env) as steps:
        suffix=quote(str(mongo),safe="")
        steps(wait("nav-mongodb")+press("nav-mongodb")+wait("mongodb-tabs")+wait("select-"+suffix)+press("select-"+suffix)+
            'expect(app.count("id:mongodb-dbgate-open")).toBe(0)\n'+press("tab-config")+wait("mongodb-config-editor"))
        cfg=next((home/"mongodb").glob("mongodb-*.conf"))
        merged=cfg.read_text()+f"  port: {port}\n"
        steps('await app.paste("id:mongodb-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'+
              'await app.paste("id:mongodb-config-editor",{text:'+json.dumps(merged)+'})\nawait app.keyboard.press("mod+s")\n'+
              'await app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")))\n'+press("notice-close")+
              press("tab-service")+press("service-start-"+suffix)+wait("service-stop-"+suffix)+wait("mongodb-dbgate-open")+
              'expect(app.enabled("id:mongodb-dbgate-open")).toBe(false)\n')
        steps(press("nav-node")+wait("node-tabs")+press("tab-service")+wait("select-"+quote(str(node),safe=""))+
              press("select-"+quote(str(node),safe=""))+
              'await app.waitUntil(()=>app.accessibility('+json.dumps("id:select-"+quote(str(node),safe=""))+')?.selected===true)\n')
        steps(press("nav-mongodb")+wait("mongodb-tabs")+press("tab-service")+wait("mongodb-dbgate-open")+
              'await app.waitUntil(()=>app.enabled("id:mongodb-dbgate-open"))\n'+shot("mongodb-dbgate.png")+
              press("tab-logs")+wait("mongodb-log-files")+press("tab-dbgate-start-out"))
        # A genuine unrelated PID belonging to THIS isolated test. The production operation must
        # refuse to adopt it or navigate a system browser.
        panel=home/"dbgate";(panel/"dbgate.pid").write_text(str(os.getpid()))
        out=panel/"log/dbgate.start.out.log"
        out.write_text("Private panel output fixture\n")
        steps('await app.waitUntil(()=>app.texts().some(t=>t.includes("Private panel output fixture")))\n'+
              press("tab-dbgate-start-error")+press("tab-dbgate")+press("tab-service")+wait("mongodb-dbgate-open")+
              'await app.waitUntil(()=>app.enabled("id:mongodb-dbgate-open"))\n'+press("mongodb-dbgate-open")+
              'await app.waitUntil(()=>app.texts().some(t=>t.includes("not owned by this session")))\n'+
              'expect(app.enabled("id:mongodb-dbgate-open")).toBe(true)\n'+press("notice-close")+press("service-stop-"+suffix)+
              wait("service-start-"+suffix)+'expect(app.count("id:mongodb-dbgate-open")).toBe(0)')
        assert (panel/"dbgate.pid").read_text()==str(os.getpid())
        os.kill(os.getpid(),0)
    print(f"Normal MongoDB toolbar, explicit Node selection, foreign-PID refusal, recovery and private logs passed on {port}")
