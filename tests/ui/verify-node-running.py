"""Exercise independent Node or Python service projects and sidebar group control through App.tsx on macOS."""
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
parser.add_argument("--python", type=Path, nargs=2, metavar=("PYTHON_A", "PYTHON_B"))
parser.add_argument("--screenshots-dir", type=Path)
args=parser.parse_args()
module = "python" if args.python else "node"
bins = [p.resolve(strict=True) for p in (args.python or (args.node_a, args.node_b))]
versions = [
    subprocess.check_output([p, "--version"], text=True).strip().removeprefix("Python ").removeprefix("v")
    for p in bins
]
assert versions[0] != versions[1], "Supply distinct runtime versions"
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
    run = "id:project-run-" + id
    restart = "id:project-restart-" + id
    return (f'await app.waitUntil(()=>app.count("{run}") > 0 && app.enabled("{run}")'
            f' && app.accessibility("{run}")?.label==="{state}"'
            f' && app.count("{restart}")==={int(state == "Stop")},{{timeout:15000}})\n')
def press(id):
    return f'await app.press("id:{id}")\n'
with tempfile.TemporaryDirectory(prefix=f"flyenv-ui-two-{module}-") as tmp:
    base=Path(tmp).resolve();home=base/"app";home.mkdir();show_node_navigation(home, python=bool(args.python))
    env=application_environment(base,base/"fnm",base/"nvm")
    ids=[str(uuid4()),str(uuid4())]
    ports=[available_port(),available_port()]
    assert ports[0]!=ports[1]
    projects=[]
    for i in range(2):
        path=base/f"HTTP project {i}";path.mkdir()
        if args.python:
            script_name = "server.py"
            script = """import json, os, platform, sys
from http.server import BaseHTTPRequestHandler, HTTPServer

class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.end_headers()
        self.wfile.write(json.dumps(dict(
            version=platform.python_version(), cwd=os.getcwd(), bin=sys.executable,
            pid=os.getpid(), label=os.environ["FLYENV_PROJECT_TEST"],
        )).encode())

HTTPServer(("127.0.0.1", int(os.environ["FLYENV_TEST_PORT"])), Handler).serve_forever()
"""
            command = "exec python server.py"
            executable = "#!/bin/sh\nexec python3 server.py\n"
        else:
            script_name = "server.js"
            script = """const http=require("node:http");
http.createServer((req,res)=>res.end(JSON.stringify({
  version:process.versions.node,cwd:process.cwd(),bin:process.execPath,pid:process.pid,label:process.env.FLYENV_PROJECT_TEST
}))).listen(Number(process.env.FLYENV_TEST_PORT),"127.0.0.1");
"""
            command = "exec node server.js"
            executable = "#!/bin/sh\nexec node server.js\n"
        (path / script_name).write_text(script)
        run = path / "start server"
        run.write_text(executable)
        run.chmod(0o755)
        variables=f"FLYENV_TEST_PORT={ports[i]}\nFLYENV_PROJECT_TEST=project-{i}\n"
        (path/"local.env").write_text(variables)
        projects.append(dict(id=ids[i],path=str(path),comment=f"HTTP project {i}",binBin=str(bins[i]),
            binVersion=versions[i],binPath=str(bins[i].parent.parent),isService=True,
            commandType=["command","file"][i],runCommand=command,runFile="start server",projectPort=ports[i],
            additionalProjectPorts=[],configPath=[],logPath=[],pidPath="",isSudo=False,
            envVarType=["specify","file"][i],envVar=variables if i==0 else "",envFile=str(path/"local.env") if i else "",runInTerminal=False))
    def response(i):
        value=until(lambda:request(ports[i]))
        assert (value["version"],Path(value["bin"]).resolve(),value["cwd"],value["label"])==(versions[i],bins[i],projects[i]["path"],f"project-{i}"), value
        return value["pid"]
    screenshots=args.screenshots_dir
    (home/module).mkdir(exist_ok=True)
    (home/module/"initialized").touch()
    (home / module / "preferences.json").write_text(json.dumps({
        "dirs": [str(binary.parent) for binary in bins], "selected": "", "notes": {},
    }))
    (home/module/"projects.json").write_text(json.dumps(projects))
    aliases = home / module / "project-runtimes"
    def check_launchers(count):
        if args.python:
            def settled():
                return aliases.is_dir() and len(list(aliases.iterdir())) == count
            until(settled)
            print("Private Python launcher directories:", count, flush=True)
    with live_window("App.tsx",home,env=env) as steps:
        steps('await app.setViewport(1519,934)\n'+press("nav-"+module)+checked(ids[0],"Start"))
        steps(press("tab-service") + 'await app.waitUntil(() => app.texts().some(x => x.includes(' + json.dumps(versions[0]) + ')), {timeout: 15000})\n' + press("tab-projects"))
        steps(checked(ids[0],"Start")+checked(ids[1],"Start")+
              press("project-run-"+ids[0])+checked(ids[0],"Stop")+press("project-run-"+ids[1])+checked(ids[1],"Stop"))
        first=[response(0),response(1)]
        assert first[0]!=first[1]
        check_launchers(2)
        if screenshots:
            screenshots.mkdir(parents=True, exist_ok=True)
            steps('await app.screenshot('+json.dumps(str((screenshots/f"{module}-running.png").resolve()))+')')
        doc = home / module / "projects.json"
        before_edit = doc.read_bytes()
        capture = ('await app.screenshot('+json.dumps(str((screenshots/f"{module}-rejected-edit.png").resolve()))+')\n'
                   if screenshots else "")
        # Pick an invalid replacement while the original launch file is still serving.
        steps(press("project-more-"+ids[1]) + f'await app.waitFor("id:project-edit-{ids[1]}")\n'
              + press("project-edit-"+ids[1]) + 'await app.waitFor("id:project-file")\n'
              + 'await app.clear("id:project-file")\nawait app.type("id:project-file","missing-launcher")\n'
              + press("project-save") + 'await app.waitFor("id:project-reload")\n'
              + 'expect(app.value("id:project-file")).toBe("missing-launcher")\n' + capture)
        assert doc.read_bytes() == before_edit
        assert [response(0),response(1)] == first
        check_launchers(2)
        steps(press("project-cancel")+'await app.waitUntil(()=>!app.count("id:project-save"))\n'
              + press("project-run-"+ids[0])+checked(ids[0],"Start")+checked(ids[1],"Stop"))
        until(lambda:stopped(ports[0]));assert response(1)==first[1]
        check_launchers(1)
        # A broken executable launch leaves the other service and its PID intact.
        server=Path(projects[0]["path"])/script_name
        original=server.read_text()
        server.write_text('raise SystemExit(17)\n' if args.python else 'process.exit(17)\n')
        steps(press("project-run-"+ids[0])+'await app.waitUntil(()=>app.texts().some(v=>v.includes("17")),{timeout:15000})\n'+checked(ids[0],"Start"))
        assert response(1)==first[1] and stopped(ports[0])
        check_launchers(1)
        server.write_text(original)
        # A filtered-out sibling still determines the switch and participates in both actions.
        steps('await app.type("id:project-search","project 0")\n'
              + f'await app.waitUntil(()=>app.count("id:project-row-{ids[1]}")===0)\n'
              + press("switch-"+module) + 'await app.waitFor("text:Success")\n')
        steps(press("notice-close") + 'await app.waitUntil(()=>!app.count("id:notice-close"))\n')
        until(lambda:stopped(ports[1]))
        check_launchers(0)
        steps(press("switch-"+module)+checked(ids[0],"Stop")+'await app.waitFor("text:Success")\n'
              +press("project-clear")+checked(ids[1],"Stop"))
        second=[response(0),response(1)]
        assert first[0]!=second[0] and first[1]!=second[1]
        check_launchers(2)
        # Navigate away; ownership remains with the module. Confirmed application exit stops both groups.
        steps(press("nav-nginx")+'await app.waitFor("id:nginx-tabs")')
        assert [response(0),response(1)]==second
        # Keep the dialog handler attached through confirmation and host shutdown.
        steps('expect(app.count("id:notice-close")).toBe(1)\nlet confirmed=false\napp.onDialog(()=>{confirmed=true;return "Confirm"})\n'
              + press("sidebar-exit") + 'await app.waitUntil(()=>confirmed)\nawait app.wait(1500)\n',
              expect_exit=True)
        # Let the app complete its own shutdown before the development host's SIGINT.
        def exited(pid):
            try:
                os.kill(pid, 0)
            except ProcessLookupError:
                return True
            return False
        until(lambda:all(stopped(port) for port in ports) and all(exited(pid) for pid in first+second))
        check_launchers(0)
    for i,port in enumerate(ports):
        until(lambda:stopped(port))
        for pid in [first[i],second[i]]:
            try:os.kill(pid,0)
            except ProcessLookupError:pass
            else:raise AssertionError(f"Owned {module} child {pid} remains")
    if args.python:
        assert aliases.is_dir() and not any(aliases.iterdir()), list(aliases.iterdir())
    print(f"{module} {versions} HTTP {ports}; independent PIDs {first}, group restart {second}, all ports and processes closed.")
