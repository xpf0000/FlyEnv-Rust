"""Register, edit and remove real private project directories in the normal app."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path)
screens = parser.parse_args().screenshots_dir
if screens:
    screens = screens.resolve()
    screens.mkdir(parents=True, exist_ok=True)

def press(id):
    return f'await app.press("id:{id}")\n'

def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:14000}})\n'

def row_action(action, id):
    target = "project-" + action + "-" + id
    return 'await app.scroll("id:project-scroll",940)\n' + press("project-more-" + id) + wait(target) + press(target)

def field(id, value):
    return f'await app.clear("id:{id}")\nawait app.type("id:{id}",{json.dumps(value)})\n'

def text(value):
    return f'await app.waitFor("text:{value}")\n'

def capture(file):
    return f'await app.screenshot({json.dumps(str(screens / file))})\n' if screens else ""

enter = 'await app.setViewport(1519,934)\n' + wait("nav-node") + press("nav-node") + wait("node-tabs") + wait("project-add")
with tempfile.TemporaryDirectory(prefix="flyenv-node-projects-") as tmp:
    base = Path(tmp).resolve()
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    env = application_environment(base, base/"fnm", base/"nvm")
    paths = [base / f"test project {i}" for i in range(4)]
    protected = {".flyenv":"# preserve existing data\n","package.json":'{"name":"private-project"}\n',"config.txt":"preserve config\n","project.log":"preserve log\n"}
    for path in paths:
        path.mkdir()
        for file, value in protected.items():
            (path / file).write_text(value)
    doc = home/"node/projects.json"
    def snapshot():
        return json.loads(doc.read_text())
    def add_nonservice(steps, path, note):
        steps(press("project-add") + field("project-directory", str(path)) + field("project-comment", note) +
              press("project-service") + press("project-save") + text(note))
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + text("No Data") + 'expect(app.count("id:project-refresh")).toBe(0)\n' +
              press("project-add") + capture("node-project-add.png") + press("project-save") +
              wait("project-command") + capture("node-project-required.png"))
        assert not doc.exists() or snapshot() == []
        steps(field("project-directory",str(paths[0])) + field("project-comment","first entry") +
              press("project-save") + wait("project-command") +
              field("project-command","node server.js") + press("project-service") +
              'expect(app.count("id:project-command")).toBe(0)\n' + capture("node-project-nonservice.png") +
              press("project-service") + 'expect(app.value("id:project-command")).toBe("node server.js")\n' +
              'await app.scroll("id:project-editor-fields",730)\n' +
              field("project-port","3001") + press("project-port-add") + field("project-port-0","3001") +
              press("project-port-add") + field("project-port-1","3200") + press("project-save") +
              text("Use decimal integers from 1 to 65535, with no duplicates or matches with the primary port.") +
              capture("node-project-port-error.png"))
        assert not doc.exists() or snapshot() == []
        steps(field("project-port-0","03100") + press("project-save") + text("first entry"))
        first = snapshot()[0]
        assert first["path"]==str(paths[0]) and first["projectPort"]==3001 and first["additionalProjectPorts"]==[3100,3200]
        # The project binding is separate from the application-wide selection.
        assert not first["binBin"] and first["runCommand"]=="node server.js" and first["isService"]
        # Bind the project to a real scanned runtime using the original version-plus-path choice.
        steps(row_action("edit", first["id"]) + press("project-runtime") +
              'await app.waitUntil(()=>app.texts().some(v=>v.includes("/opt/local/bin/node")))\n'
              'const option=app.texts().find(v=>v.includes("/opt/local/bin/node"))\n'
              'await app.press("text:"+option)\n' + press("project-save") + wait("project-row-"+first["id"]))
        first=snapshot()[0]
        link=f"project-link-{first['id']}-"
        steps(wait(link+"3001")+press("project-ports-"+first["id"])+wait(link+"3100")+wait(link+"3200")+
              f'expect(app.accessibility("id:{link}3100").label).toBe("http://127.0.0.1:3100")\n'+
              press("project-ports-"+first["id"]))
        assert first["binBin"]=="/opt/local/bin/node" and first["binVersion"] and first["binPath"]
        runtime=Path(first["binPath"])
        dirs=":".join(str(d) for d in (runtime,runtime/"bin",runtime/"sbin") if d.is_dir())
        bound=protected[".flyenv"]+f'export PATH="{dirs}:$PATH" #FlyEnv-ID-{first["id"]}'
        assert (paths[0]/".flyenv").read_text()==bound
        version_preference=home/"node/preferences.json"
        assert not version_preference.exists() or not json.loads(version_preference.read_text())["selected"]
        add_nonservice(steps,paths[1],"second entry")
        add_nonservice(steps,paths[2],"third entry")
        rows=snapshot()
        assert [r["comment"] for r in rows]==["third entry","second entry","first entry"]
        second=rows[1]
        steps(field("project-search","second")+wait("project-row-"+second["id"])+
              'await app.waitUntil(()=>app.enabled("id:project-add") && app.accessibility("id:project-add").label==="The free edition supports three projects.")\n'+
              'await app.hover("id:project-add")\nawait app.wait(800)\n'+capture("node-project-lock.png")+
              press("project-add")+wait("license-status")+capture("node-project-license.png"))
        assert snapshot()==rows
        steps(press("nav-node")+wait("project-row-"+second["id"])+field("project-search","second")+
              f'expect(app.count("id:project-row-{first["id"]}")).toBe(0)\n'+
              row_action("edit", second["id"])+field("project-comment","discard me")+press("project-cancel"))
        assert snapshot()==rows
        steps('await app.clear("id:project-search")\n'+capture("node-projects-wide.png"))
    with live_window("App.tsx", home, env=env) as steps:
        steps(enter+text("first entry")+row_action("edit", first["id"])+field("project-comment","my unsaved edit"))
        # An independent writer changes the stored record while this window's draft stays open.
        external=snapshot()
        next(row for row in external if row["id"]==first["id"])["comment"]="external edit"
        doc.write_text(json.dumps(external))
        steps(press("project-save")+wait("project-reload")+'expect(app.value("id:project-comment")).toBe("my unsaved edit")\n')
        assert snapshot()==external
        steps('app.onDialog(()=>"Confirm")\n'+press("project-reload")+
              'await app.waitUntil(()=>app.value("id:project-comment")==="external edit")\n'+
              field("project-comment","accepted edit")+press("project-save")+text("accepted edit"))
        updated=next(row for row in snapshot() if row["id"]==first["id"])
        assert updated=={**first,"comment":"accepted edit"}
        steps(field("project-search","second")+'app.onDialog(()=>"Cancel")\n'+row_action("remove", second["id"])+wait("project-row-"+second["id"]))
        assert any(r["id"]==second["id"] for r in snapshot())
        steps('app.onDialog(()=>"Confirm")\n'+row_action("remove", second["id"])+text("No Data")+
              'await app.clear("id:project-search")\nawait app.setViewport(860,640)\n'+text("accepted edit")+
              capture("node-projects-narrow.png"))
        assert len(snapshot())==2 and all(r["id"]!=second["id"] for r in snapshot())
    before = doc.read_text()
    damaged = snapshot()
    record = next(r for r in damaged if r["id"] == first["id"])
    record.update(projectPort="3001", additionalProjectPorts={"bad": True})
    doc.write_text(json.dumps(damaged))
    with live_window("App.tsx", home, env=env) as steps:
        current = first["id"]
        port = "project-quick-port-" + current
        comment = "project-quick-comment-" + current
        steps(enter + text("accepted edit") + field("project-search", "accepted edit") +
              'await app.keyboard.press("tab")\n' * 3 + 'await app.keyboard.press("f2")\n' +
              f'if (!app.count("id:{port}")) await app.keyboard.press("space")\n' +
              wait(port) + text("http://127.0.0.1:3001") + capture("node-quick-legacy.png") +
              field(comment, "new note") + f'await app.submit("id:{comment}")\n' +
              text("Use decimal integers from 1 to 65535, with no duplicates or matches with the primary port.") +
              wait(port) + capture("node-quick-invalid.png") +
              field(port, "0") + text("-") + 'await app.keyboard.press("escape")\n' +
              'await app.waitUntil(()=>app.enabled("id:project-add"))\n' + press("project-clear"))
        assert snapshot() == damaged
        steps(row_action("edit", first["id"]) +
              'await app.scroll("id:project-editor-fields",730)\n' +
              'expect(app.value("id:project-port")).toBe(' + json.dumps('"3001"') + ')\n' +
              'expect(app.enabled("id:project-port-add")).toBe(false)\n' + press("project-save") +
              wait("project-ports-reset") + capture("node-project-damaged.png"))
        assert snapshot() == damaged
        steps(press("project-ports-reset") + field("project-port","3001") + press("project-save") +
              'await app.waitUntil(()=>!app.count("id:project-save"))\n')
        record.update(projectPort=3001, additionalProjectPorts=[])
        assert snapshot() == damaged
    doc.write_text("{")
    with live_window("App.tsx", home, env=env) as steps:
        steps(enter+wait("project-refresh")+'await app.waitUntil(()=>!app.enabled("id:project-add") && app.enabled("id:project-refresh"))\n'
              +'expect(app.count("id:project-row-'+first["id"]+'")).toBe(0)')
        assert doc.read_text()=="{"
        doc.write_text(before)
        steps(press("project-refresh")+text("accepted edit")+wait("project-row-"+first["id"]))
    assert doc.read_text()==before
    for path in paths:
        for file,value in protected.items():
            expected=bound if path==paths[0] and file==".flyenv" else value
            assert (path/file).read_text()==expected
    print("Native Node project CRUD, revision conflict, invalid ports, three-project limit, search, cancel and on-disk preservation passed.")
