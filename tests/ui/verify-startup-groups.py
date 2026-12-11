"""Create and operate a real MongoDB/Redis startup group from the normal macOS desktop window."""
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


def click(identifier):
    return f"await app.press({json.dumps('id:' + identifier)})\n"


def wait(identifier):
    return f"await app.waitFor({json.dumps('id:' + identifier)},{{timeout:25000}})\n"


def ready(identifier):
    return f"await app.waitUntil(()=>app.enabled({json.dumps('id:' + identifier)}),{{timeout:25000}})\n"


def text(value):
    return f"await app.waitUntil(()=>app.texts().some(x=>x==={json.dumps(value)}),{{timeout:25000}})\n"


def set_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--redis", required=True, type=Path)
parser.add_argument("--mongod", required=True, type=Path)
parser.add_argument("--selected-redis", required=True, type=Path, help="A second installed Redis version")
parser.add_argument("--selected-mongod", required=True, type=Path, help="A second installed MongoDB series")
parser.add_argument("--original-fixture", type=Path, help="Export the real native group for the pinned Vue editor")
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()
redis, mongo = (p.resolve(strict=True) for p in [args.redis, args.mongod])
preferred_redis, preferred_mongo = (p.resolve(strict=True) for p in [args.selected_redis, args.selected_mongod])
assert preferred_redis != redis and preferred_mongo != mongo
redis_major = subprocess.check_output([redis, "-v"], text=True).split("v=")[1].split(".")[0]
mongo_series = subprocess.check_output([mongo,"--version"], text=True).splitlines()[0].split("v")[-1].rsplit(".",1)[0]
if args.screenshots_dir:
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)


def shot(name):
    if not args.screenshots_dir:
        return ""
    return f"await app.screenshot({json.dumps(str((args.screenshots_dir / name).resolve()))})\n"


def verify_redis(port, expected_pid):
    response = subprocess.check_output(["redis-cli","-h","127.0.0.1","-p",str(port),"--raw","INFO","server"],text=True)
    assert f"process_id:{expected_pid}\n" in response


def verify_mongo_socket(port, pid):
    listing = subprocess.check_output(["/usr/sbin/lsof","-a","-nP","-p",str(pid),"-iTCP","-sTCP:LISTEN"],text=True)
    assert f"127.0.0.1:{port} (LISTEN)" in listing, listing


with tempfile.TemporaryDirectory(prefix="flyenv-startup-group-") as temporary:
    base = Path(temporary).resolve()
    data = base / "data"
    data.mkdir()
    show_node_navigation(data)
    visible = data / "module-visibility.json"
    visibility = json.loads(visible.read_text())
    visibility["showItem"].update({"mongodb":True,"redis":True,"startup-group":True,"node":False})
    visible.write_text(json.dumps(visibility))
    env = application_environment(base,base/"fnm",base/"nvm")
    env["PATH"] = os.pathsep.join([str(redis.parent),str(mongo.parent),str(preferred_redis.parent),str(preferred_mongo.parent),env["PATH"]])
    mongo_port, redis_port = set_port(), set_port()
    while mongo_port == redis_port:
        redis_port = set_port()
    save_file = data / "startup-group" / "flyenv-startup-groups.json"

    def choose(steps, module, binary):
        choice = "select-" + quote(str(binary),safe="")
        steps(wait("nav-"+module)+click("nav-"+module)+wait(module+"-tabs")+click("tab-service")+
              wait(choice)+click(choice)+f'await app.waitUntil(()=>app.accessibility("id:{choice}")?.selected===true)\n'
              )

    def configure(steps,module,binary,editor):
        choose(steps,module,binary)
        steps(click("tab-config")+wait(editor))

    def file_state():
        return json.loads(save_file.read_text())

    enter = wait("nav-startup-group") + click("nav-startup-group") + wait("group-add") + ready("group-add")
    with live_window("App.tsx", data, env=env) as steps:
        configure(steps,"redis",redis,"redis-config-editor")
        redis_conf = data / "redis" / f"redis-{redis_major}.conf"
        old = redis_conf.read_text()
        assert "\nport 6379\n" in old
        redis_conf.write_text(old.replace("\nport 6379\n",f"\nport {redis_port}\n",1))
        configure(steps,"mongodb",mongo,"mongodb-config-editor")
        mongo_conf = data / "mongodb" / f"mongodb-{mongo_series}.conf"
        mongo_conf.write_text(mongo_conf.read_text()+f"  port: {mongo_port}\n")
        steps(enter+click("group-add")+wait("group-name")+click("group-next")+text("Enter a startup group name.")+
              'await app.type("id:group-name","Local data services")\n'
              'await app.type("id:group-description","Integration workspace")\n'+shot("startup-group-information.png")+click("group-next"))
        for module,binary in [("redis",redis),("mongodb",mongo)]:
            test_id = "group-candidate-"+module+"-"+quote(str(binary),safe="")
            steps(wait("group-module-"+module)+click("group-module-"+module)+wait(test_id)+click(test_id))
        steps(shot("startup-group-candidates.png")+click("group-next")+wait("group-item-order-1")+
              'const first=app.layout("id:group-item-order-0"), second=app.layout("id:group-item-order-1")\n'
              'await app.drag("id:group-item-order-1",{y:first.y-second.y})\n'
              'await app.waitUntil(()=>app.accessibility("id:group-item-order-0")?.label?.includes("MongoDB"))\n'
              +click("group-item-order-0")+wait("group-item-order-0-later")+click("group-item-order-0-later")+
              click("group-item-order-1")+
              wait("group-item-order-1-earlier")+click("group-item-order-1-earlier")+shot("startup-group-editor.png")+
              click("group-save")+text("Local data services"))
        if args.original_fixture:
            args.original_fixture.write_text(json.dumps({**file_state(), "versions": {
                "mongodb":subprocess.check_output([mongo,"--version"],text=True).splitlines()[0].split("v")[-1],
                "redis":subprocess.check_output([redis,"--version"],text=True).split("v=")[1].split()[0],
            }}))
        group = file_state()["groups"][0]
        assert [m["module"] for m in group["items"]] == ["mongodb","redis"]
        assert group["items"][0]["id"] and group["items"][0]["id"] != group["items"][1]["id"]
        gid = group["id"]
        control = "group-run-"+gid
        choose(steps,"redis",preferred_redis)
        choose(steps,"mongodb",preferred_mongo)
        steps(enter+'await app.press("label:Default startup group")\n'+click(control)+text("Running")+text("Started"))
        assert file_state()["defaultStartupGroupId"] == gid
        mongo_pid = int((data/"mongodb"/"mongodb.pid").read_text())
        verify_mongo_socket(mongo_port,mongo_pid)
        redis_pid = int((data/"redis"/"redis.pid").read_text())
        verify_redis(redis_port,redis_pid)
        for module, selected in [("redis",preferred_redis),("mongodb",preferred_mongo)]:
            assert json.loads((data/module/"preferences.json").read_text())["selected"] == str(selected)
        # A damaged snapshot cannot route the header to the cached group or to visible services.
        saved_bytes = save_file.read_bytes()
        save_file.write_text("{invalid")
        steps(ready("sidebar-group") + click("sidebar-group") +
              'await app.waitUntil(()=>!app.shows(' + json.dumps("id:" + control) + '))\n' +
              'expect(app.enabled("id:group-add")).toBe(false)\n' +
              'expect(app.accessibility("id:sidebar-group").label).toBe("Startup Groups")')
        verify_redis(redis_port, redis_pid)
        verify_mongo_socket(mongo_port, mongo_pid)
        assert save_file.read_text() == "{invalid"
        save_file.write_bytes(saved_bytes)
        # A title retry must resolve the saved group again and stop both owned children.
        steps(ready("sidebar-group") + click("sidebar-group") + wait(control) +
              'await app.waitUntil(()=>app.texts().filter(t=>t==="Stopped").length>=3,{timeout:25000})\n' +
              ready("sidebar-group") +
              'expect(app.accessibility("id:sidebar-group").label).toBe("Start or stop Local data services")')
        assert not (data/"redis/redis.pid").exists() and not (data/"mongodb/mongodb.pid").exists()
        steps(click("sidebar-group") + text("Running") + ready("sidebar-group"))
        verify_redis(redis_port,int((data/"redis/redis.pid").read_text()))
        verify_mongo_socket(mongo_port,int((data/"mongodb/mongodb.pid").read_text()))
        settings=click("nav-settings")+wait("tab-module")+click("tab-module")+wait("visible-startup-group")
        steps(settings+'app.onDialog(()=>"Cancel")\n'+click("visible-startup-group")+
              'await app.waitUntil(()=>app.enabled("id:visible-startup-group"))\n'+
              'expect(app.accessibility("id:visible-startup-group").checked).toBe("true")')
        assert (data/"redis/redis.pid").exists() and (data/"mongodb/mongodb.pid").exists()
        steps('app.onDialog(()=>"Confirm")\n'+click("visible-startup-group")+
              'await app.waitUntil(()=>!app.shows("id:nav-startup-group"),{timeout:20000})\n'+
              'await app.waitUntil(()=>app.accessibility("id:sidebar-group")?.label==="Start or stop visible services")')
        assert not (data/"redis/redis.pid").exists() and not (data/"mongodb/mongodb.pid").exists()
        steps(click("visible-startup-group")+wait("nav-startup-group")+enter+ready(control)+click(control)+text("Running"))
        mongo_pid=int((data/"mongodb/mongodb.pid").read_text())
        redis_pid=int((data/"redis/redis.pid").read_text())
        steps(shot("startup-group-running.png")+click("member-run-"+group["items"][1]["id"])+text("Partially running"))
        verify_mongo_socket(mongo_port,mongo_pid)
        with socket.socket() as sock:
            assert sock.connect_ex(("127.0.0.1",redis_port)) != 0
        steps(click(control)+text("Stopped")+click("group-add")+text("Without a license, only one startup group can be created."))
        with socket.socket() as sock:
            assert sock.connect_ex(("127.0.0.1",mongo_port)) != 0
        steps(click("group-edit-"+gid)+wait("group-name")+
              'await app.type("id:group-name"," changed")\napp.onDialog(()=>"Cancel")\n'+click("group-cancel")+
              'expect(app.count("id:group-name")).toBe(1)\napp.onDialog(()=>"Confirm")\n'+click("group-cancel")+
              text("Local data services"))
        assert file_state()["groups"][0]["name"]=="Local data services"

    # Existing licensed/legacy multiple groups stay editable when no active entitlement exists.
    saved = file_state()
    other = dict(id="existing-second",name="Other workspace",items=[],createdAt=1,updatedAt=1)
    saved["groups"].append(other)
    save_file.write_text(json.dumps(saved))
    with live_window("App.tsx",data,env=env) as steps:
        steps(enter+text("Other workspace")+click("group-order-existing-second")+wait("group-order-existing-second-earlier")+
              click("group-order-existing-second-earlier")+text("Other workspace")+'await app.setViewport(860,640)\n'+
              'await app.setColorScheme("dark")\n'+shot("startup-group-order-dark.png"))
        assert [g["id"] for g in file_state()["groups"]]==["existing-second",gid]
        assert file_state()["defaultStartupGroupId"]==gid
        steps('app.onDialog(()=>"Cancel")\n'+click("group-remove-existing-second")+text("Other workspace")+
              'app.onDialog(()=>"Confirm")\n'+click("group-remove-existing-second")+
              'await app.waitUntil(()=>!app.texts().includes("Other workspace"))')
        assert [g["id"] for g in file_state()["groups"]]==[gid]
    print("Real MongoDB and Redis group lifecycle, member ordering, persisted default, two-group reorder and removal passed.")
