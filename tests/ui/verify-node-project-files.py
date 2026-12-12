"""Read and write independently registered project files through normal AppKit drawers."""
import argparse
import json
from pathlib import Path
import tempfile
from uuid import uuid4

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path)
screens = parser.parse_args().screenshots_dir
if screens:
    screens = screens.resolve()
    screens.mkdir(parents=True, exist_ok=True)

def click(id):
    return f'await app.press("id:{id}")\n'

def row_action(action, id):
    target = "project-" + action + "-" + id
    return 'await app.scroll("id:project-scroll",940)\n' + click("project-more-" + id) + f'await app.waitFor("id:{target}")\n' + click(target)

def label(name):
    return f'await app.press("label:{name}")\n'

def displayed(value):
    return f'await app.waitUntil(()=>app.texts().some(v=>v.includes({json.dumps(value)})),{{timeout:12000}})\n'

def shot(name):
    return f'await app.screenshot({json.dumps(str(screens/name))})\n' if screens else ""

def fill(text):
    return ('await app.paste("id:project-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
            +f'await app.paste("id:project-config-editor",{{text:{json.dumps(text)}}})\n')

with tempfile.TemporaryDirectory(prefix="flyenv-project-files-") as tmp:
    root = Path(tmp).resolve()
    data = root / "app"
    data.mkdir()
    show_node_navigation(data)
    env = application_environment(root,root/"fnm",root/"nvm")
    owned = data / "node"
    logs = owned / "project-logs"
    outside=root/"external.ini"
    outside.write_text("external unchanged\n")
    records=[]
    for i in range(2):
        path=root/f"project {i}"
        path.mkdir()
        for name in ("first.ini","second.ini","audit.log"):
            (path/name).write_text(f"project {i} {name}\n")
        id=uuid4().hex
        records.append({"id":id,"path":str(path),"comment":f"Private project {i}","binBin":"","binPath":"","binVersion":"",
            "isService":False,"commandType":"command","runCommand":"","runFile":"","projectPort":3000,
            "additionalProjectPorts":[],"configPath":[{"name":"First","path":str(path/"first.ini")},{"name":"Second","path":str(path/"second.ini")}],
            "logPath":[{"name":"Audit","path":str(path/"audit.log")}],"pidPath":"","envVarType":"none",
            "envVar":"","envFile":"","runInTerminal":False,"isSudo":False})
    records[0]["configPath"].append({"name":"External","path":str(outside)})
    first,second=[r["id"] for r in records]
    a,b=[Path(r["path"]) for r in records]
    logs.mkdir(parents=True, exist_ok=True)
    for i,row in enumerate(records):
        (logs/(row["id"]+".err.log")).write_text(f"stderr for {i}\n")
    (owned/"initialized").touch()
    (owned/"projects.json").write_text(json.dumps(records))
    with live_window("App.tsx",data,env=env) as steps:
        steps('await app.setViewport(1200,800)\n'+click("nav-node")+displayed("Private project 0")+
              row_action("configs", first)+displayed("project 0 first.ini")+
              label("Second")+displayed("project 0 second.ini")+
              fill("active=1\n")+'app.onDialog(()=>"Cancel")\n'+label("First")+
              displayed("active=1")+click("config-save")+displayed("Saved"))
        assert (a/"second.ini").read_text()=="active=1\n"
        assert (a/"first.ini").read_text()=="project 0 first.ini\n" and (b/"second.ini").read_text()=="project 1 second.ini\n"
        steps(shot("node-project-config.png")+fill("uncommitted\n"))
        (a/"second.ini").write_text("external update\n")
        steps(click("config-save")+'await app.waitFor("id:project-file-error")\n'+displayed("uncommitted")+
              'app.onDialog(()=>"Confirm")\n'+click("config-reload")+displayed("external update")+
              label("External")+displayed("Choose this external file")+
              'expect(app.count("id:project-config-editor")).toBe(0)\n')
        assert outside.read_text()=="external unchanged\n" and (a/"second.ini").read_text()=="external update\n"
        steps(click("project-file-close")+row_action("configs", second)+displayed("project 1 first.ini")+
              click("project-file-close")+row_action("logs", first)+displayed("No Logs")+
              'expect(app.enabled("id:log-clear")).toBe(false)\n'+label("Error Log")+displayed("stderr for 0")+
              label("Audit")+displayed("project 0 audit.log")+
              'await app.setViewport(860,640)\n'+shot("node-project-log.png")+
              'app.onDialog(()=>"Cancel")\n'+click("log-clear"))
        assert (a/"audit.log").read_text()=="project 0 audit.log\n"
        steps('app.onDialog(()=>"Confirm")\n'+click("log-clear")+displayed("Log cleared"))
        assert (a/"audit.log").read_bytes()==b""
        with (a/"audit.log").open("a") as file: file.write("added after truncation\n")
        steps(click("log-refresh")+displayed("added after truncation")+click("project-file-close")+
              row_action("logs", second)+label("Audit")+displayed("project 1 audit.log"))
        assert (b/"audit.log").read_text()=="project 1 audit.log\n"
        assert (logs/(first+".err.log")).read_text()=="stderr for 0\n"
    print("Normal AppKit project config and log drawers preserved project and document identities.")
