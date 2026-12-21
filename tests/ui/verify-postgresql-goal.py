"""Private AppKit PostgreSQL deltas. Only the picker probe needs foreground and Accessibility."""
import argparse
import http.client
import json
import os
from pathlib import Path
import secrets
import shutil
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("probe", choices=["legacy", "picker", "en", "zh", "mcp", "commands", "group", "vector"])
parser.add_argument("output", type=Path)
args = parser.parse_args()
args.output.mkdir(parents=True, exist_ok=True)
bins = [Path(f"/opt/homebrew/opt/postgresql@{major}/bin/pg_ctl").resolve(strict=True) for major in [17, 18]]
legacy = args.probe == "legacy"
key = quote(str(bins[1 if legacy else 0]), safe="")
zh = args.probe == "zh"
picker = args.probe == "picker"


def press(name):
    scroll = ""
    if name.startswith("nav-"):
        scroll = f'if(!app.count("id:{name}")) {{await app.scroll("id:sidebar", -5000); await app.wait(350)}}\n'
        if name == "nav-postgresql":
            scroll += f'if(!app.count("id:{name}")) {{await app.scroll("id:sidebar", 650); await app.wait(350)}}\n'
    return scroll + f'await app.waitFor("id:{name}")\nawait app.press("id:{name}")\n'


def enabled(name):
    return f'await app.waitUntil(()=>app.count("id:{name}") && app.enabled("id:{name}"),{{timeout:30000}})\n'


def shot(name):
    return f'await app.wait(400)\nawait app.screenshot({json.dumps(str((args.output / (name+".png")).resolve()))})\n'


def choose(step, directory):
    helper = directory.parent / "picker"
    subprocess.run(["swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", helper], check=True)
    host = "nsh-app-flyenv-native-macos-host"
    processes = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in processes.splitlines() if len(line.split(None, 2)) == 3]
    runners = {pid for pid, parent, cmd in rows
               if parent == str(os.getpid()) and cmd.startswith("nsh run App.tsx --window-size ")}
    [pid] = [pid for pid, parent, cmd in rows if parent in runners
             and "/" + host + " --dev-server " in cmd and "--app-id com.flyenv.native.poc" in cmd]
    directory.mkdir(mode=0o700)
    with subprocess.Popen([helper, pid, host, "choose-private-folder", directory]) as panel:
        step('app.onDialog(()=>"Confirm")\n' + press("postgresql-change-dir"))
        assert panel.wait(timeout=25) == 0
    step('await app.waitUntil(()=>app.texts().some(t=>t.includes(' + json.dumps(str(directory)) + ')))\n'
         + shot("picked"))


def free_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def rpc(name, **extra):
    conn = http.client.HTTPConnection("127.0.0.1", mcp_port, timeout=25)
    try:
        params = dict(name=name, arguments=dict(flag="postgresql", **extra))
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


with tempfile.TemporaryDirectory(prefix="flyenv-postgresql-goal-", dir="/tmp") as tmp:
    root = Path(tmp).resolve()
    home = root / "app"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    prefs = json.loads(visibility.read_text())
    prefs["showItem"].update(postgresql=True, node=False, mcp=args.probe == "mcp" or picker)
    prefs["showItem"]["startup-group"] = args.probe == "group"
    visibility.write_text(json.dumps(prefs))
    (home / "settings.json").write_text(json.dumps(dict(locale="zh-CN" if zh or legacy else "en",
        theme="dark" if zh else "light", accent="#409eff")))
    env = application_environment(root, root / "fnm", root / "nvm")
    if args.probe == "vector":
        # Never point an install attempt at a system installation. This pg_config
        # stub cannot invoke system PGXS. Its local makefile deliberately fails.
        tools = root / "pg/bin"
        tools.mkdir(parents=True)
        for name in ["pg_ctl", "initdb", "postgres", "psql"]:
            shutil.copy2(bins[0].with_name(name), tools / name)
        bins[0] = tools / "pg_ctl"
        key = quote(str(bins[0]), safe="")
        config = tools / "pg_config"
        config.write_text(f"""#!/bin/sh
for arg in "$@"; do
case "$arg" in
--version) echo 'PostgreSQL 17.10' ;;
--bindir) echo '{tools}' ;;
--sharedir) echo '{tools.parent}/share' ;;
--pgxs) echo '{tools.parent}/pgxs.mk' ;;
*) exit 1 ;;
esac
done
""")
        config.chmod(0o700)
        (tools.parent / "pgxs.mk").write_text("all:\n\t@echo private-probe\n\t@sleep 20\n\t@false\n")
    env["PATH"] = os.pathsep.join([*(str(b.parent) for b in bins), env["PATH"]])
    if args.probe == "mcp" or picker:
        mcp_port, token = free_port(), secrets.token_hex(24)
        config = home / "mcp.json"
        config.write_text(json.dumps(dict(host="127.0.0.1", port=mcp_port, token=token, approval={},
            enabledTools=["get_database_connection_info", "get_managed_file_map"], allowRemote=False,
            allowedOrigins=[], autoStart=False, independentService=False, maskSecrets=True)))
        config.chmod(0o600)
    with live_window("App.tsx", home, env=env, background=not picker, startup_timeout=1200) as step:
        step(press("nav-postgresql") + ('await app.setViewport(800,640)\n' if zh else '') +
             press("tab-service") + press("select-" + key) + enabled("postgresql-change-dir"))
        menu = (press("details-" + key) + enabled("command-path-" + key)
                + f'expect(app.count("id:command-open-{key}")).toBe(0)\n'
                + f'expect(app.count("id:postgresql-profile-{key}")).toBe(0)\n'
                + f'expect(app.count("id:postgresql-diagnostics-{key}")).toBe(0)\n'
                + f'expect(app.layout("id:command-path-{key}").y<app.layout("id:command-alias-{key}").y).toBe(true)\n'
                + f'expect(app.layout("id:command-alias-{key}").y<app.layout("id:postgresql-extension-{key}").y).toBe(true)\n')
        if args.probe in ["en", "zh"]:
            step(menu + shot("menu-" + args.probe) + press("postgresql-extension-" + key)
                 + enabled("pgvector-install") + shot("pgvector-" + args.probe)
                 + 'expect(Math.abs(app.layout("id:pgvector-drawer").width-' + str(640 if zh else 960) + ')<3).toBe(true)\n'
                 + press("pgvector-refresh") + enabled("pgvector-install") + ('app.onDialog(()=>"取消")\n' if zh else 'app.onDialog(()=>"Cancel")\n')
                 + press("pgvector-install") + 'expect(app.count("id:pgvector-terminal")).toBe(0)\n'
                 + press("pgvector-close") + 'await app.waitUntil(()=>!app.count("id:pgvector-drawer"))')
        elif args.probe == "vector":
            before = set(Path("/tmp").glob("flyenv-pgvector-*"))
            drawer = menu + press("postgresql-extension-" + key)
            install = enabled("pgvector-install") + 'app.onDialog(()=>"Confirm")\n' + press("pgvector-install")
            step(drawer + install + enabled("pgvector-cancel") + 'await app.wait(1800)\n' +
                 press("pgvector-close") + 'await app.wait(500)\n' + drawer + enabled("pgvector-cancel")
                 + shot("vector-active"))
            assert set(Path("/tmp").glob("flyenv-pgvector-*")) - before
            step(press("pgvector-cancel") + enabled("pgvector-install"))
            assert not set(Path("/tmp").glob("flyenv-pgvector-*")) - before
            print("running task reopened and cancelled", flush=True)
            (tools.parent / "pgxs.mk").write_text("all:\n\t@echo expected-failure\n\t@false\n")
            step(install + 'await app.waitFor("id:pgvector-confirm",{timeout:60000})\n' + shot("vector-failed")
                 + press("pgvector-confirm") + enabled("pgvector-install"))
            assert not set(Path("/tmp").glob("flyenv-pgvector-*")) - before
            assert not (tools.parent / "share/extension/vector.control").exists()
        elif args.probe == "commands":
            step(menu + enabled("command-path-" + key) + press("command-path-" + key)
                 + 'await app.wait(1200)\nawait app.keyboard.press("escape")')
            owner = home / "command-env"
            assert (owner / "env/postgresql").resolve(strict=True) == bins[0].parent.parent
            step(menu + press("command-alias-" + key) + press("alias-add") +
                 'await app.type("id:alias-name","pgctl17")\n' + press("alias-save")
                 + 'await app.waitUntil(()=>!app.count("id:alias-editor"))')
            assert "17." in subprocess.check_output([owner / "alias/pgctl17", "--version"], text=True)
        else:
            profile = home / "postgresql" / ("postgresql18" if legacy else "postgresql17")
            if picker:
                profile = root / "FlyEnv-Positive-PostgreSQL"
                choose(step, profile)
            details = press("postgresql-profile")
            confirm, ready = ("确定", "数据目录已就绪") if legacy else ("Confirm", "Data directory is ready")
            if legacy:
                step('await app.setViewport(1448,949)\n' + shot("stopped") + press("tab-logs")
                     + 'await app.waitFor("id:postgresql-log")\nexpect(app.enabled("id:log-clear")).toBe(false)\n'
                     + shot("missing") + press("tab-service") + menu + shot("menu-stopped") + press("postgresql-extension-" + key) + press("pgvector-close"))
                step(details + press("postgresql-panel-diagnostics") + press("postgresql-diagnostics-close"))
            step(details + enabled("postgresql-initialize") + f'app.onDialog(()=>"{confirm}")\n' + press("postgresql-initialize")
                 + f'await app.waitUntil(()=>app.texts().includes("{ready}"),{{timeout:90000}})\n' + press('postgresql-profile-close'))
            cfg = profile / "postgresql.conf"
            port = free_port()
            address = "127.0.0.1"
            if args.probe == "mcp":
                other = socket.socket()
                other.bind((address, port))
                other.listen()
                address = ""
            with cfg.open("a") as file:
                file.write(f"\nport = {port}\nlisten_addresses = '{address}'\n")
            if picker:
                step(press("nav-mcp") + enabled("mcp-control") + press("mcp-control")
                     + 'await app.waitUntil(()=>!app.enabled("id:mcp-host"))')
                info = rpc("get_database_connection_info")
                print(info, flush=True)
                assert info["port"] == port and not info["running"]
                assert info["configFiles"][0]["path"] == str(cfg)
                step(press("mcp-control") + enabled("mcp-host") + press("nav-postgresql") + press("tab-service"))
            if args.probe == "group":
                step(press("nav-startup-group") + enabled("group-add") + press("group-add")
                     + 'await app.waitFor("id:group-name")\nawait app.type("id:group-name","PostgreSQL")\n' + press("group-next")
                     + press("group-module-postgresql") + press("group-candidate-postgresql-" + key)
                     + press("group-next") + press("group-save") + 'await app.wait(600)')
                group = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"][0]
                step(press("group-run-" + group["id"]) + 'await app.waitFor("text:Started",{timeout:25000})\n'
                     + shot("group") + press("nav-postgresql") + press("tab-service"))
            else:
                step(press("service-start-" + key))
            step(enabled("service-stop-" + key)
                 + 'expect(app.enabled("id:postgresql-change-dir")).toBe(false)\n' + shot(args.probe + "-running"))
            if legacy:
                step(menu + shot("menu-running") + press("postgresql-extension-" + key) + press("pgvector-close")
                     + 'await app.rightClick("id:postgresql-pgadmin-open")\n'
                     + shot("diagnostics") + press("postgresql-diagnostics-close")
                     + press("tab-logs") + enabled("log-refresh") + shot("log") + press("tab-service")
                     + 'await app.setViewport(800,640)\nawait app.waitFor("id:service-table-scroll")\n' + shot("compact") + press("tab-logs") + shot("compact-log")
                     + press("tab-service") + 'await app.setViewport(1448,949)\n')
            receipt = (profile / "postmaster.pid").read_text().splitlines()
            assert Path(receipt[1]) == profile and int(receipt[3]) == port
            if picker:
                step(press("postgresql-open-directory") + 'await app.wait(800)')
            elif args.probe == "mcp":
                # A saved but unapplied edit must not be reported as the live port.
                with cfg.open("a") as file:
                    file.write(f"\nport = {free_port()}\n")
                step(press("nav-mcp") + enabled("mcp-control") + press("mcp-control")
                     + 'await app.waitUntil(()=>!app.enabled("id:mcp-host"))')
                info = rpc("get_database_connection_info")
                print(info, flush=True)
                assert info["port"] == port and info["user"] == "root" and info["running"]
                assert Path(info["socket"]).is_socket() and info["host"] == receipt[4]
                result = subprocess.check_output([bins[0].with_name("psql"), "-XAtw", "-U", info["user"],
                    "-h", info["host"], "-p", str(port), "-d", "postgres", "-c", "SELECT 42"],
                    env={"HOME": tmp}, text=True)
                assert result.strip() == "42"
                other.close()
                files = rpc("get_managed_file_map", scope="service")["files"]
                assert files["config"][0]["path"] == str(cfg) and files["log"][0]["path"] == str(profile / "pg.log")
                assert any(row["path"] == info["socket"] for row in files["runtime"])
                step(press("mcp-control") + enabled("mcp-host") + press("nav-postgresql") + press("tab-service"))
            step(press("service-stop-" + key) + enabled("service-start-" + key))
            assert not (profile / "postmaster.pid").exists()
            if picker:
                step(details + enabled("postgresql-default-dir") + press("postgresql-default-dir") + 'await app.waitUntil(()=>!app.count("id:postgresql-default-dir"))\n' + press("postgresql-profile-close")
                     + 'await app.waitUntil(()=>app.texts().some(s=>s.includes("postgresql17")))')
                assert cfg.is_file()
    print(args.probe, "PASS")
