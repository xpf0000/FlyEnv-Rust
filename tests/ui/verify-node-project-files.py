"""Read and write independently registered project files through normal AppKit drawers."""
import argparse
import json
from pathlib import Path
import tempfile
from uuid import uuid4

from file_toolbar import file_toolbar
from native_window import live_window, root as workspace
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path)
entries = json.loads((workspace / "docs/v1/INVENTORY.json").read_text())["entries"]
choices = [row["id"].split(".")[1] for row in entries if row.get("group") == "language"
           and row["id"] not in {"module.php", "module.php-fpm", "module.gradle"}]
parser.add_argument("--module", choices=choices, default="node")
args = parser.parse_args()
module, screens = args.module, args.screenshots_dir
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
    editor = "project-log-editor" if name.endswith("-log.png") else "project-config-editor"
    # Original ConfigViewer and LogViewer each use 16 + 30 + 16 before the editor.
    check = f"""
await app.waitUntil(()=>Math.abs(app.layout("id:project-file-tabs").height-30)<1)
expect(app.layout("id:project-file-tabs").y).toBe(16)
expect(app.layout("id:{editor}").y).toBe(62)
"""
    return check + (f'await app.screenshot({json.dumps(str(screens/name))})\n' if screens else "")

def fill(text):
    return ('await app.paste("id:project-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
            +f'await app.paste("id:project-config-editor",{{text:{json.dumps(text)}}})\n')

dismiss = 'await app.keyboard.press("escape")\nawait app.waitUntil(()=>!app.count("id:project-file-tabs"),{timeout:12000})\n'
def drawer(kind):
    return ('expect(app.count("id:project-file-close")).toBe(0)\n'
            + file_toolbar(kind != "config", right=1200 - (20 if kind == "config" else 12))
            + ('expect(app.enabled("id:config-default")).toBe(false)\n' if kind == "config" else ""))


with tempfile.TemporaryDirectory(prefix="flyenv-project-files-") as tmp:
    root = Path(tmp).resolve()
    data = root / "app"
    data.mkdir()
    show_node_navigation(data)
    env = application_environment(root,root/"fnm",root/"nvm")
    env.update(HOME=str(root), CFFIXED_USER_HOME=str(root), ZDOTDIR=str(root))
    visibility = data / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update({"node": False, module: True})
    visibility.write_text(json.dumps(flags))
    owned = data / module
    logs = owned / "project-logs"
    outside=root/"external.ini"
    outside.write_text("external unchanged\n")
    records=[]
    for i in range(2):
        path=root/f"project {i}"
        path.mkdir()
        if module == "roadrunner":
            (path/".rr.yaml").write_text(f"# RR primary {i}\n")
        for name in ("first.ini","second.ini","audit.log",".flyenv"):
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
    def configs(key, i):
        open_first = row_action("configs", key)
        if module == "roadrunner":
            open_first += displayed(f"RR primary {i}") + label("First")
        return open_first + displayed(f"project {i} first.ini")

    with live_window("App.tsx",data,env=env,startup_timeout=900) as steps:
        steps('await app.setViewport(1200,800)\n'+click("nav-" + module)+click("tab-projects")+displayed("Private project 0")+
              configs(first, 0)+drawer("config")+click("config-search")+
              'await app.type("id:config-find","first.ini")\nawait app.waitFor("text:1 matches")\n'+
              click("config-find-close")+
              label("Second")+displayed("project 0 second.ini")+
              fill("active=1\n")+'app.onDialog(()=>"Cancel")\n'+click("config-reload")+displayed("active=1")+label("First")+
              displayed("active=1")+click("config-save")+displayed("Success"))
        assert (a/"second.ini").read_text()=="active=1\n"
        assert (a/"first.ini").read_text()=="project 0 first.ini\n" and (b/"second.ini").read_text()=="project 1 second.ini\n"
        steps(shot(module+"-project-config.png")+fill("uncommitted\n"))
        (a/"second.ini").write_text("external update\n")
        steps(click("config-save")+'await app.waitFor("id:project-file-error")\n'+displayed("uncommitted")+
              'app.onDialog(()=>"Confirm")\n'+label("First")+displayed("project 0 first.ini")+
              label("Second")+displayed("external update")+
              label("External")+displayed("Choose this external file")+
              'expect(app.count("id:project-config-editor")).toBe(0)\n')
        assert outside.read_text()=="external unchanged\n" and (a/"second.ini").read_text()=="external update\n"
        steps(dismiss+configs(second, 1)+
              dismiss+row_action("environment", first)+displayed("project 0 .flyenv")+
              file_toolbar(right=1200 - 20)+
              dismiss+row_action("logs", first)+displayed("No Logs")+drawer("log")+
              'expect(app.count("id:config-export")).toBe(0)\n'+
              'expect(app.enabled("id:log-clear")).toBe(false)\n'+label("Error Log")+displayed("stderr for 0")+
              label("Audit")+displayed("project 0 audit.log")+
              'await app.setViewport(860,640)\n'+shot(module+"-project-log.png")+
              file_toolbar(log=True, right=860 - 12)+
              'app.onDialog(()=>"Cancel")\n'+click("log-clear"))
        assert (a/"audit.log").read_text()=="project 0 audit.log\n"
        # Let the clear notice finish dismissing. Its overlay also owns
        # Escape, which we test separately on the log drawer below.
        steps('app.onDialog(()=>"Confirm")\n'+click("log-clear")+displayed("Success")+
              'await app.waitUntil(()=>!app.count("id:notice-close"),{timeout:8000})\n')
        assert (a/"audit.log").read_bytes()==b""
        with (a/"audit.log").open("a") as file: file.write("added after truncation\n")
        steps(click("log-refresh")+displayed("added after truncation")+click("log-find")+
              'await app.type("id:log-search","truncation")\nawait app.waitFor("text:1 matches")\n'
              'expect(app.shows("text:Replace all")).toBe(false)\n')
        rotated = a / "audit.log.1"
        (a/"audit.log").rename(rotated)
        (a/"audit.log").write_text("輪替後·" * 10000 + "\nnew generation ✓\n")
        steps(click("log-refresh")+'await app.waitFor("text:0 matches")\n'+click("log-tools-close")+
              'await app.waitUntil(()=>!app.count("id:log-tools-close"))\n'
              'expect(app.value("id:project-log-editor")).toContain("new generation")\n'+
              'expect(app.texts().some(s=>s.includes("added after truncation"))).toBe(false)\n'+
              'await app.waitUntil(()=>app.enabled("id:log-refresh"))\n')
        steps(dismiss)
        steps(row_action("logs", second)+label("Audit")+displayed("project 1 audit.log"))
        assert (b/"audit.log").read_text()=="project 1 audit.log\n"
        assert (logs/(first+".err.log")).read_text()=="stderr for 0\n"
        if module == "roadrunner":
            assert (a/".rr.yaml").read_text() == "# RR primary 0\n"
        assert rotated.read_text() == "added after truncation\n"
        assert (a/".flyenv").read_text() == "project 0 .flyenv\n"
        assert json.loads((owned/"projects.json").read_text()) == records
    print(module, "Normal AppKit project config and log drawers preserved project and document identities.")
