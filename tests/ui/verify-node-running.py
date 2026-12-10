"""Exercise independent Node service projects and sidebar group control through App.tsx on macOS."""
import argparse
import http.client
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
from uuid import uuid4

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("--node-a", type=Path, default=Path("/opt/homebrew/opt/node@22/bin/node"))
parser.add_argument("--node-b", type=Path, default=Path("/opt/local/bin/node"))
parser.add_argument("--screenshots-dir", type=Path)
args=parser.parse_args()
bins=[p.resolve(strict=True) for p in (args.node_a,args.node_b)]
versions=[subprocess.check_output([p,"-v"],text=True).strip().removeprefix("v") for p in bins]
assert versions[0]!=versions[1], "Supply distinct Node versions"
def available_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1",0))
        return sock.getsockname()[1]
def request(port):
    conn=http.client.HTTPConnection("127.0.0.1",port,timeout=.7)
    try:
        conn.request("GET","/")
        return json.loads(conn.getresponse().read())
    finally:
        conn.close()
def until(read):
    last=None
    for _ in range(65):
        try:
            result=read()
            if result:return result
        except (OSError,http.client.HTTPException) as ex:last=ex
        time.sleep(.1)
    raise AssertionError(f"External service assertion did not settle ({last})")
def stopped(port):
    try: request(port)
    except (OSError,http.client.HTTPException): return True
    return False
def checked(id,state):
    return f'await app.waitUntil(()=>app.accessibility("id:project-run-{id}")?.label==="{state}",{{timeout:15000}})\n'
def press(id):
    return f'await app.press("id:{id}")\n'
with tempfile.TemporaryDirectory(prefix="flyenv-ui-two-nodes-") as tmp:
    base=Path(tmp).resolve();home=base/"app";home.mkdir();show_node_navigation(home)
    env=application_environment(base,base/"fnm",base/"nvm")
    ids=[str(uuid4()),str(uuid4())]
    ports=[available_port(),available_port()]
    assert ports[0]!=ports[1]
    projects=[]
    for i in range(2):
        path=base/f"HTTP project {i}";path.mkdir()
        (path/"server.js").write_text("""const http=require("node:http");
http.createServer((req,res)=>res.end(JSON.stringify({
  version:process.versions.node,cwd:process.cwd(),bin:process.execPath,pid:process.pid,label:process.env.FLYENV_PROJECT_TEST
}))).listen(Number(process.env.FLYENV_TEST_PORT),"127.0.0.1");
""")
        run=path/"start server";run.write_text('#!/bin/sh\nexec node server.js\n');run.chmod(0o755)
        variables=f"FLYENV_TEST_PORT={ports[i]}\nFLYENV_PROJECT_TEST=project-{i}\n"
        (path/"local.env").write_text(variables)
        projects.append(dict(id=ids[i],path=str(path),comment=f"HTTP project {i}",binBin=str(bins[i]),
            binVersion=versions[i],binPath=str(bins[i].parent.parent),isService=True,
            commandType=["command","file"][i],runCommand="exec node server.js",runFile="start server",projectPort=ports[i],
            additionalProjectPorts=[],configPath=[],logPath=[],pidPath="",isSudo=False,
            envVarType=["specify","file"][i],envVar=variables if i==0 else "",envFile=str(path/"local.env") if i else "",runInTerminal=False))
    def response(i):
        value=until(lambda:request(ports[i]))
        assert (value["version"],Path(value["bin"]).resolve(),value["cwd"],value["label"])==(versions[i],bins[i],projects[i]["path"],f"project-{i}"), value
        return value["pid"]
    screenshots=args.screenshots_dir
    with live_window("App.tsx",home,env=env) as steps:
        steps('await app.setViewport(1519,934)\n'+press("nav-node")+'await app.waitFor("text:No projects")')
        profile=home/"node/projects.json"
        profile.write_text(json.dumps(projects))
        steps(press("project-refresh")+checked(ids[0],"Start")+checked(ids[1],"Start")+
              press("project-run-"+ids[0])+checked(ids[0],"Stop")+press("project-run-"+ids[1])+checked(ids[1],"Stop"))
        first=[response(0),response(1)]
        assert first[0]!=first[1]
        if screenshots:
            screenshots.mkdir(parents=True, exist_ok=True)
            steps('await app.screenshot('+json.dumps(str((screenshots/"node-running.png").resolve()))+')')
        steps(press("project-run-"+ids[0])+checked(ids[0],"Start")+checked(ids[1],"Stop"))
        until(lambda:stopped(ports[0]));assert response(1)==first[1]
        # A broken executable launch leaves the other service and its PID intact.
        server=Path(projects[0]["path"])/"server.js"
        original=server.read_text()
        server.write_text('process.exit(17)\n')
        steps(press("project-run-"+ids[0])+'await app.waitUntil(()=>app.texts().some(v=>v.includes("17")),{timeout:15000})\n'+checked(ids[0],"Start"))
        assert response(1)==first[1] and stopped(ports[0])
        server.write_text(original)
        steps(press("switch-node")+checked(ids[0],"Start")+checked(ids[1],"Start"))
        until(lambda:stopped(ports[1]))
        steps(press("switch-node")+checked(ids[0],"Stop")+checked(ids[1],"Stop"))
        second=[response(0),response(1)]
        assert first[0]!=second[0] and first[1]!=second[1]
        # Navigate away; ownership remains with the module. Confirmed application exit stops both groups.
        steps(press("nav-nginx")+'await app.waitFor("id:nginx-tabs")')
        assert [response(0),response(1)]==second
        steps('app.onDialog(()=>"Confirm")\n'+press("sidebar-exit"),expect_exit=True)
    for i,port in enumerate(ports):
        until(lambda:stopped(port))
        for pid in [first[i],second[i]]:
            try:os.kill(pid,0)
            except ProcessLookupError:pass
            else:raise AssertionError(f"Owned Node child {pid} remains")
    print(f"Node {versions} HTTP {ports}; independent PIDs {first}, group restart {second}, all ports and processes closed.")
