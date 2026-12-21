"""Probe MongoDB service consumers from an isolated production App.tsx window."""
import argparse
import http.client
import json
import os
from pathlib import Path
import secrets
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("output", type=Path)
parser.add_argument("--mongod", type=Path, default=Path("/opt/homebrew/opt/mongodb-community@7.0/bin/mongod"))
parser.add_argument("--mongosh", type=Path, default=Path("/opt/homebrew/bin/mongosh"))
parser.add_argument("--node", type=Path, help="Node interpreter for a JS mongosh launcher")
parser.add_argument("--switch", action="store_true", help="Run only the 8.2 to 7.0 startup group switch")
parser.add_argument("--other", type=Path, default=Path("/opt/homebrew/opt/mongodb-community@8.2/bin/mongod"))
parser.add_argument("--skip-commands", action="store_true", help="Resume group/MCP checks after a successful command menu probe")
args = parser.parse_args()
args.output.mkdir(parents=True, exist_ok=True)
binary = args.mongod.resolve(strict=True)
key = quote(str(binary), safe="")
assert "db version v7.0." in subprocess.check_output([binary, "--version"], text=True)


def press(name):
    scroll = ""
    if name.startswith("nav-"):
        scroll = f'if(!app.count("id:{name}")) {{await app.scroll("id:sidebar", -5000); await app.wait(350)}}\n'
        if name == "nav-mongodb":
            scroll += f'if(!app.count("id:{name}")) {{await app.scroll("id:sidebar", 650); await app.wait(350)}}\n'
    return scroll + f'await app.waitFor("id:{name}")\nawait app.press("id:{name}")\n'


def enabled(name):
    return f'await app.waitUntil(()=>app.count("id:{name}")>0 && app.enabled("id:{name}"),{{timeout:30000}})\n'


def shot(name):
    return f'await app.wait(400)\nawait app.screenshot({json.dumps(str((args.output / (name+".png")).resolve()))})\n'


def free_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def rpc(name, **extra):
    conn = http.client.HTTPConnection("127.0.0.1", mcp_port, timeout=25)
    try:
        params = dict(name=name, arguments=dict(flag="mongodb", **extra))
        conn.request("POST", "/mcp", json.dumps(dict(jsonrpc="2.0", id=1, method="tools/call", params=params)),
                     {"Content-Type": "application/json", "Accept": "application/json, text/event-stream",
                      "Authorization": "Bearer " + token})
        response = conn.getresponse()
        body = response.read().decode()
        assert response.status == 200, response.status
        data = json.loads(body.split("data: ")[-1])
        assert "result" in data, data
        return json.loads(data["result"]["content"][0]["text"])
    finally:
        conn.close()


def verify_instance(pid, port, data, series):
    script = """const options=db.adminCommand({getCmdLineOpts:1}).parsed;
        print(JSON.stringify([Number(db.serverStatus().pid),options.net.port,options.storage.dbPath,db.version()]))"""
    shell = [args.node, args.mongosh] if args.node else [args.mongosh]
    result = subprocess.check_output([*shell, "--quiet", "--norc",
        f"mongodb://127.0.0.1:{port}/admin?serverSelectionTimeoutMS=5000", "--eval", script],
        env=dict(env, HOME=tmp, XDG_CONFIG_HOME=tmp, MONGOSH_DISABLE_TELEMETRY="1"),
        cwd=root, text=True, timeout=20)
    observed = json.loads(result.strip())
    print("mongosh-confirmed instance", observed, flush=True)
    assert observed[:3] == [pid, port, str(data)] and observed[3].startswith(series + ".")


with tempfile.TemporaryDirectory(prefix="flyenv-mongodb-goal-", dir="/tmp") as tmp:
    root = Path(tmp).resolve()
    home = root / "app"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    prefs = json.loads(visibility.read_text())
    prefs["showItem"].update({"mongodb": True, "node": False, "mcp": True, "startup-group": True})
    visibility.write_text(json.dumps(prefs))
    (home / "settings.json").write_text(json.dumps(dict(locale="en", theme="light", accent="#409eff")))
    env = application_environment(root, root / "fnm", root / "nvm")
    env["PATH"] = os.pathsep.join([str(binary.parent), env["PATH"]])
    if args.switch:
        other = args.other.resolve(strict=True)
        other_key = quote(str(other), safe="")
        env["PATH"] = os.pathsep.join([str(other.parent), env["PATH"]])
    mcp_port, token = free_port(), secrets.token_hex(24)
    config = home / "mcp.json"
    config.write_text(json.dumps(dict(host="127.0.0.1", port=mcp_port, token=token, approval={},
        enabledTools=["get_database_connection_info", "get_managed_file_map"], allowRemote=False,
        allowedOrigins=[], autoStart=False, independentService=False, maskSecrets=True)))
    config.chmod(0o600)
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(press("nav-mongodb") + press("tab-service") + press("select-" + key)
             + f'await app.waitUntil(()=>app.accessibility("id:select-{key}")?.selected===true)')
        if not args.switch and not args.skip_commands:
            menu = (press("details-" + key) + enabled("command-path-" + key)
                    + f'expect(app.count("id:command-open-{key}")).toBe(0)\n'
                    + f'expect(app.count("id:postgresql-extension-{key}")).toBe(0)\n'
                    + f'expect(app.layout("id:command-path-{key}").y<app.layout("id:command-alias-{key}").y).toBe(true)\n')
            step(menu + shot("mongodb-command-menu") + press("command-path-" + key)
                 + 'await app.wait(1200)\nawait app.keyboard.press("escape")')
            owner = home / "command-env"
            assert (owner / "env/mongodb").resolve(strict=True) == binary.parent.parent
            step(menu + press("command-alias-" + key) + press("alias-add")
                 + 'await app.type("id:alias-name","mongod70")\n' + press("alias-save")
                 + 'await app.waitUntil(()=>!app.count("id:alias-editor"))')
            assert "db version v7.0." in subprocess.check_output([owner / "alias/mongod70", "--version"], text=True)
            print("PATH + alias verified", binary, flush=True)

        step(press("tab-config") + 'await app.waitFor("id:mongodb-config-editor")')
        directory = home / "mongodb"
        cfg = directory / "mongodb-7.0.conf"
        pidfile = directory / "mongodb.pid"
        data = directory / "data-7.0"
        port = free_port()
        while port in (27017, mcp_port):
            port = free_port()
        cfg.write_text(cfg.read_text() + f"  port: {port}\n")
        step(press("tab-service"))
        if args.switch:
            old_port = free_port()
            while old_port in (port, mcp_port, 27017):
                old_port = free_port()
            step(press("select-" + other_key)
                 + f'await app.waitUntil(()=>app.accessibility("id:select-{other_key}")?.selected===true)\n'
                 + press("tab-config") + 'await app.waitFor("id:mongodb-config-editor")')
            old_cfg = directory / "mongodb-8.2.conf"
            old_cfg.write_text(old_cfg.read_text() + f"  port: {old_port}\n")
            step(press("tab-service") + press("service-start-" + other_key) + enabled("service-stop-" + other_key))
            old_pid = int(pidfile.read_text())
            verify_instance(old_pid, old_port, directory / "data-8.2", "8.2")
        step(press("nav-startup-group") + enabled("group-add") + press("group-add")
             + 'await app.waitFor("id:group-name")\nawait app.type("id:group-name","MongoDB")\n'
             + press("group-next") + press("group-module-mongodb") + press("group-candidate-mongodb-" + key)
             + press("group-next") + press("group-save") + 'await app.wait(600)')
        group = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"][0]
        step(press("group-run-" + group["id"]) + 'await app.waitFor("text:Started",{timeout:25000})\n'
             + shot("mongodb-group-switch" if args.switch else "mongodb-group") + press("nav-mongodb") + press("tab-service") + enabled("service-stop-" + key))
        pid = int(pidfile.read_text())
        verify_instance(pid, port, data, "7.0")

        if args.switch:
            assert pid != old_pid
            try:
                os.kill(old_pid, 0)
            except ProcessLookupError:
                pass
            else:
                raise AssertionError(f"Previous mongod PID {old_pid} still present")
            with socket.socket() as sock:
                assert sock.connect_ex(("127.0.0.1", old_port)) != 0
            assert json.loads((directory / "preferences.json").read_text())["selected"] == str(binary)
            step(f'await app.waitUntil(()=>app.accessibility("id:select-{key}")?.selected===true)\n'
                 + shot("mongodb-group-selected") + press("tab-config")
                 + 'await app.waitFor("id:mongodb-config-editor")\n'
                 + f'await app.waitUntil(()=>app.texts().some(t=>t.includes("{port}")))\n'
                 + shot("mongodb-group-config") + press("tab-logs") + 'await app.waitFor("id:mongodb-log")\n'
                 + f'await app.waitUntil(()=>app.texts().some(t=>t.includes("{port}")))\n'
                 + shot("mongodb-group-log") + press("tab-service")
                 + press("service-stop-" + key) + enabled("service-start-" + key))
            assert not pidfile.exists()
        else:
            # A saved edit must not displace a live endpoint until restart.
            edited = free_port()
            while edited in (port, mcp_port, 27017):
                edited = free_port()
            cfg.write_text(cfg.read_text().replace(f"port: {port}", f"port: {edited}"))
            assert f"port: {edited}" in cfg.read_text()
            print("Unapplied port", edited, flush=True)
            step(press("nav-mcp") + enabled("mcp-control") + press("mcp-control")
                 + 'await app.waitUntil(()=>!app.enabled("id:mcp-host"))')
            info = rpc("get_database_connection_info")
            files = rpc("get_managed_file_map", scope="service")["files"]
            print("MCP reported", info["host"], info["port"], "running", info["running"], files, flush=True)
            assert info["running"] and info["host"] == "127.0.0.1"
            assert info["configFiles"][0]["path"] == str(cfg)
            assert files["config"] == [dict(name="main", path=str(cfg), exists=True)]
            assert files["log"] == [
                dict(name="log", path=str(directory / "mongodb-7.0.log"), exists=True),
                *(dict(name=name, path=str(home / "dbgate/log" / filename), exists=False)
                  for name, filename in [("dbgate-start-out", "dbgate.start.out.log"),
                                         ("dbgate-start-error", "dbgate.start.error.log"), ("dbgate", "dbgate.log")])]
            assert dict(name="pid", path=str(pidfile), exists=True) in files["runtime"]
            assert dict(name="data-dir", path=str(data), exists=True) in files["data"]
            step(press("mcp-control") + enabled("mcp-host") + press("nav-mongodb") + press("tab-service")
                 + press("service-stop-" + key) + enabled("service-start-" + key))
            assert not pidfile.exists()
            with socket.socket() as sock:
                assert sock.connect_ex(("127.0.0.1", port)) != 0
            step(press("nav-mcp") + enabled("mcp-control") + press("mcp-control")
                 + 'await app.waitUntil(()=>!app.enabled("id:mcp-host"))')
            stopped = rpc("get_database_connection_info")
            step(press("mcp-control") + enabled("mcp-host"))
            assert not stopped["running"] and stopped["port"] == 27017
            assert stopped["sourceHints"]["port"] == "default"
            print("MCP files + stop + default verified", flush=True)
            # Never connect to the upstream default when it differs from the private instance.
            assert info["port"] == port, (info["port"], port)
            assert all(info["sourceHints"][field] == "runtime" for field in ("host", "port"))
    print("MongoDB consumers PASS")
