"""Launch real npm, Yarn and pnpm scripts from the package sheet in the normal macOS app."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time
from uuid import uuid4

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--manager-bin", type=Path, help="Directory containing private npm/yarn/pnpm launchers")
parser.add_argument("--node-a", type=Path, default=Path("/opt/homebrew/opt/node@22/bin/node"))
parser.add_argument("--node-b", type=Path, default=Path("/opt/local/bin/node"))
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()
bins = [path.resolve(strict=True) for path in (args.node_a, args.node_b)]
versions = [subprocess.check_output([path, "-v"], text=True).strip().removeprefix("v") for path in bins]
assert versions[0] != versions[1]

def press(id):
    return f'await app.press("id:{id}")\n'

def wait(id):
    return f'await app.waitFor("id:{id}")\n'

def row(project, manager):
    package = "project-package-" + project["id"]
    return ('await app.scroll("id:project-scroll",940)\n' + press("project-more-" + project["id"]) + wait(package) + press(package)
            + wait("script-" + manager + "-named%20check"))

def launch(project, manager):
    return row(project, manager) + press("script-" + manager + "-named%20check") + wait("terminal-surface")

def exited(code):
    return f'await app.waitFor("text:Exited ({code})",{{timeout:15000}})\n'

def record(project, count, manager):
    path = Path(project["path"]) / "runs.jsonl"
    for _ in range(150):
        lines = path.read_text().splitlines() if path.is_file() else []
        if len(lines) >= count:
            break
        time.sleep(.1)
    assert len(lines) == count, (path, lines)
    data = json.loads(lines[-1])
    assert data["cwd"] == project["path"] and Path(data["bin"]).resolve() == Path(project["binBin"])
    assert data["version"] == project["binVersion"] and data["agent"].split("/")[0] == manager, data
    print(manager, data["version"], data["pid"], data["agent"].split()[0], flush=True)
    return data["pid"]

with tempfile.TemporaryDirectory(prefix="flyenv-package-scripts-") as tmp:
    base = Path(tmp).resolve()
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    env = application_environment(base, base/"fnm", base/"nvm")
    if args.manager_bin:
        env["PATH"] = str(args.manager_bin.resolve(strict=True)) + ":" + env["PATH"]
    private = base / "tools"
    private.mkdir()
    for key in ("npm_config_userconfig", "npm_config_globalconfig"):
        env[key] = str(private / key)
        Path(env[key]).touch()
    env.update(npm_config_cache=str(private/"npm"), YARN_CACHE_FOLDER=str(private/"yarn"),
               XDG_CONFIG_HOME=str(private/"xdgconfig"), XDG_CACHE_HOME=str(private/"xdgcache"),
               COREPACK_HOME=str(private/"corepack"), COREPACK_ENABLE_NETWORK="0",
               npm_config_offline="true", npm_config_update_notifier="false")
    projects = []
    for i in range(2):
        path = base / f"package project {i+1}"
        path.mkdir()
        (path/"package.json").write_text(json.dumps({"name":"private-fixture","version":"1.0.0","private":True,
                                                      "scripts":{"named check":"node check.cjs","--hello":"node check.cjs",
                                                                 "add":"node check.cjs add"}}))
        (path/"check.cjs").write_text("""const fs = require("node:fs")
const record = {cwd: process.cwd(), bin: process.execPath, version: process.versions.node,
  agent: process.env.npm_config_user_agent, pid: process.pid, arg: process.argv[2]}
fs.appendFileSync("runs.jsonl", JSON.stringify(record) + "\\n")
console.log("PACKAGE SCRIPT OUTPUT", record.version, record.pid)
const timer = setInterval(() => {
  if (!fs.existsSync("hold")) { clearInterval(timer); process.exit(fs.existsSync("fail") ? 7 : 0) }
}, 75)
""")
        projects.append(dict(id=str(uuid4()),path=str(path),comment=f"Package project {i+1}",binBin=str(bins[i]),
            binVersion=versions[i],binPath=str(bins[i].parent.parent),isService=False,
            commandType="command",runCommand="",runFile="",projectPort=3000,additionalProjectPorts=[],
            configPath=[],logPath=[],pidPath="",isSudo=False,envVarType="none",envVar="",envFile="",runInTerminal=False))
    a, b = projects
    ap, bp = Path(a["path"]), Path(b["path"])
    (home/"node").mkdir(exist_ok=True)
    (home/"node"/"initialized").touch()
    (home / "node" / "preferences.json").write_text(json.dumps({
        "dirs": [str(binary.parent) for binary in bins], "selected": "", "notes": {},
    }))
    (home/"node/projects.json").write_text(json.dumps(projects))
    with live_window("App.tsx",home,env=env) as steps:
        steps(press("nav-node") + wait("project-more-"+a["id"]))
        if args.screenshots_dir:
            dest = args.screenshots_dir.resolve()
            dest.mkdir(parents=True,exist_ok=True)
            steps(row(a,"npm") + 'await app.screenshot('+json.dumps(str(dest/"node-package-scripts.png"))+')\n'+press("package-back"))
        (ap/"hold").touch()
        steps(launch(a,"npm"))
        running = record(a,1,"npm")
        steps(press("nav-settings") + press("tab-editor") + press("settings-codeFont-filter")
              + 'await app.paste("id:settings-codeFont-filter", {text:"Monaco"})\n'
              + 'await app.waitFor("text:AaBbCc")\nawait app.press("text:Monaco")\n')
        assert json.loads((home / "settings.json").read_text())["codeFont"] == "Monaco"
        os.kill(running, 0)
        steps(press("nav-nginx") + wait("nginx-tabs") + press("nav-node") + launch(b,"yarn") + exited(0))
        record(b,1,"yarn")
        steps(press("terminal-hide") + launch(a,"npm"))
        assert record(a,1,"npm") == running
        (ap/"hold").unlink()
        steps(exited(0))
        if args.screenshots_dir:
            steps('await app.screenshot('+json.dumps(str(dest/"node-package-script-terminal.png"))+')')
        steps(press("terminal-hide")+launch(a,"npm")+exited(0))
        assert record(a,2,"npm") != running
        (bp/"fail").touch()
        steps(press("terminal-hide")+row(b,"pnpm")+press("script-pnpm---hello")+exited(7))
        record(b,2,"pnpm")
        (bp/"fail").unlink()
        steps(press("terminal-hide")+row(b,"npm"))
        original = (bp/"package.json").read_text()
        (bp/"package.json").write_text(original.replace("node check.cjs","node changed.cjs"))
        steps(press("script-npm-named%20check")+
              'await app.waitUntil(()=>app.texts().some(v=>v.includes("command changed")))')
        assert len((bp/"runs.jsonl").read_text().splitlines()) == 2
        (bp/"package.json").write_text(original)
        steps(press("terminal-hide")+launch(b,"npm")+exited(0))
        record(b,3,"npm")
        # A script named like the built-in "add" must run the project's
        # script, without invoking a dependency operation in either manager.
        for count, manager in enumerate(("yarn", "pnpm"), start=4):
            steps(press("terminal-hide") + row(b, manager) + press("script-" + manager + "-add") + exited(0))
            record(b, count, manager)
            assert json.loads((bp / "runs.jsonl").read_text().splitlines()[-1])["arg"] == "add"
            assert (bp/"package.json").read_text() == original
            assert not any((bp / name).exists() for name in ("yarn.lock", "pnpm-lock.yaml", "node_modules"))
        (bp/"hold").touch()
        steps(press("terminal-hide")+launch(b,"npm"))
        pending = record(b,6,"npm")
        steps(press("nav-nginx")+wait("nginx-tabs"))
        os.kill(pending, 0)
        steps('app.onDialog(()=>"Confirm")\n'+press("sidebar-exit"), expect_exit=True)
    try:
        for _ in range(75):
            os.kill(pending,0)
            time.sleep(.1)
        raise AssertionError("the hidden Node script survived app shutdown")
    except ProcessLookupError:
        pass
    assert not any((Path(p["path"])/"node_modules").exists() for p in projects)
    print("Two bound runtimes, three real package managers, detached/resumed output, rerun, nonzero exit and stale manifest passed")
