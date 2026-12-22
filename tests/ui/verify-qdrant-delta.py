"""Qdrant 1.18.3, a private existing store, and real AppKit consumers."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import time
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment, show_node_navigation

assets, shots = (Path(p).resolve() for p in sys.argv[1:3])
shots.mkdir(parents=True, exist_ok=True)
mode = sys.argv[3] if len(sys.argv) > 3 else "all"


def wait(key):
    return f'await app.waitFor("id:{key}",{{timeout:20000}})\n'


def press(key):
    scroll = ""
    if key.startswith("nav-"):
        scroll = f'if (!app.count("id:{key}")) {{await app.scroll("id:sidebar",-5000); await app.wait(350)}}\n'
        if key == "nav-qdrant":
            scroll += 'if (!app.count("id:nav-qdrant")) {await app.scroll("id:sidebar",850); await app.wait(350)}\n'
    return scroll + wait(key) + f'await app.press("id:{key}")\n'


def shot(key):
    return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(shots / (key+".png")))})\n'


def fetch(port, path, data=None):
    cmd = ["curl", "-q", "--noproxy", "*", "-fsS", "--max-time", "4"]
    if data:
        cmd += ["-X", "PUT", "-H", "Content-Type: application/json", "-d", json.dumps(data)]
    return subprocess.check_output(cmd + [f"http://127.0.0.1:{port}" + path], stderr=subprocess.DEVNULL)


def ready(port):
    for _ in range(200):
        try:
            if fetch(port, "/readyz").strip() == b"all shards are ready":
                return
        except subprocess.CalledProcessError:
            pass
        time.sleep(.1)
    raise AssertionError(port)


def point(port):
    ready(port)
    assert json.loads(fetch(port, "/collections/legacy/points/42"))["result"]["payload"] == {"old": True}


def snapshot():
    return {str(f.relative_to(directory)): hashlib.sha256(f.read_bytes()).digest()
            for f in directory.rglob("*") if f.is_file()}


def host_pid():
    rows = subprocess.check_output(["ps", "-axo", "pid=,ppid=,command="], text=True).splitlines()
    processes = [row.split(None, 2) for row in rows if len(row.split(None, 2)) == 3]
    runners = {pid for pid, parent, cmd in processes if parent == str(os.getpid()) and "nsh run App.tsx" in cmd}
    [host] = [pid for pid, parent, cmd in processes if parent in runners and "/nsh-app-flyenv-native-macos-host --dev-server " in cmd]
    return host


def tray(step):
    host = host_pid()
    helper = base / "tray.swift"
    helper.write_text(Path(__file__).with_name("mongodb-tray.swift").read_text().replace("tray-service-mongodb", "tray-service-qdrant"))
    step('const main=app.window("main")\nawait main.pressClose()\nawait app.waitUntil(()=>main.state()?.visible===false)')
    subprocess.run(["swift", helper, host], check=True, timeout=40)
    for _ in range(100):
        if not pid_file.exists():
            break
        time.sleep(.15)
    assert not pid_file.exists()
    print("Q1.tray stopped", flush=True)


with tempfile.TemporaryDirectory(prefix="qd-delta-", dir="/tmp") as tmp:
    base = Path(tmp).resolve()
    home = base / "app"
    home.mkdir()
    env = application_environment(base, base / "fnm", base / "nvm")
    env["HOME"] = str(base)
    show_node_navigation(home)
    visible = home / "module-visibility.json"
    prefs = json.loads(visible.read_text())
    prefs["showItem"].update({"qdrant": True, "node": False, "startup-group": True})
    visible.write_text(json.dumps(prefs))
    owner = home / "qdrant"
    (owner / "cache").mkdir(parents=True)
    (owner / "initialized").touch()
    shutil.copyfile(assets / "web.zip", owner / "cache/qdrant-web-ui-v0.2.13.zip")
    directory = base / "old copy"
    binary = directory / "qdrant"
    key = quote(str(binary), safe="")
    (directory / "config").mkdir(parents=True)
    shutil.copy2(assets / "qdrant", binary)
    (owner / "preferences.json").write_text(json.dumps(dict(dirs=[str(directory)], selected=str(binary), notes={})))
    with socket.socket() as a, socket.socket() as b, socket.socket() as c:
        for s in (a, b, c):
            s.bind(("127.0.0.1", 0))
        http, grpc, new = (s.getsockname()[1] for s in (a, b, c))
    template = (root / "crates/modules/qdrant/src/template.yaml").read_text()
    config = (template.replace("host: 0.0.0.0", "host: 127.0.0.1")
              .replace("http_port: 6333", f"http_port: {http}")
              .replace("grpc_port: 6334", f"grpc_port: {grpc}")
              .replace("telemetry_disabled: false", "telemetry_disabled: true"))
    cfg = directory / "config/config.yaml"
    cfg.write_text(config)
    pid_file = owner / "qdrant.pid"
    if mode in ("all", "register", "dark", "freeze", "direct"):
        proc = subprocess.Popen([binary], cwd=directory, env={"HOME": str(base), "PATH": "/usr/bin:/bin"},
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            ready(http)
            fetch(http, "/collections/legacy", {"vectors": {"size": 2, "distance": "Dot"}})
            fetch(http, "/collections/legacy/points?wait=true", {"points": [{"id": 42, "vector": [.2,.1], "payload": {"old": True}}]})
        finally:
            proc.send_signal(signal.SIGINT)
            proc.wait(timeout=10)
        before = snapshot()
    if mode in ("dark", "direct", "download"):
        (home / "settings.json").write_text(json.dumps(dict(locale="zh-CN", theme="dark" if mode == "dark" else "light", accent="#409eff")))
    enter = press("nav-qdrant") + press("tab-service") + wait("select-" + key)
    with live_window("App.tsx", home, env=env, background=False, startup_timeout=900, reject_log=("rebuilt App.tsx", "connected, build 2", "hot reload")) as step:
        step(enter)
        if mode == "download":
            step(press("tab-versions") + press("package-1.19.2")
                 + 'await app.waitUntil(()=>app.texts().some(s=>s === "下载中 0 B"))\n'
                 + f'await app.screenshot({json.dumps(str(shots / "starting.png"))})\n'
                 + 'await app.waitUntil(()=>app.texts().some(s=>/^下载中 [1-9][0-9]?%$/.test(s)),{timeout:40000})\n'
                 + f'await app.screenshot({json.dumps(str(shots / "receiving.png"))})\n'
                 + press("package-1.19.2") + 'await app.waitUntil(()=>app.texts().includes("已取消"),{timeout:15000})')
            assert not (owner / "packages/qdrant-1.19.2").exists()
            print("Q3.progress and cancel", flush=True)
            sys.exit(0)
        if mode == "direct":
            start = "service-start-" + key
            stop = "service-stop-" + key
            step(wait("qdrant-register") + 'expect(app.texts().includes("已停止")).toBe(false)\n'
                 + shot("no-footer") + 'app.onDialog(()=>"取消")\n' + press(start)
                 + 'await app.waitUntil(()=>JSON.stringify(app.dialogs()).includes("登记并启动"))\n'
                 + wait("qdrant-register") + 'expect(app.count("id:message-error")).toBe(0)')
            assert not pid_file.exists() and not list(owner.glob("storage-*.json")) and before == snapshot()
            print("Q6.direct cancel", flush=True)
            step('app.onDialog(()=>"确定")\n' + press(start) + wait(stop) + wait("qdrant-web")
                 + 'expect(app.texts().some(s=>s.startsWith("PID "))).toBe(false)\n' + shot("direct"))
            point(http)
            assert len(list(owner.glob("storage-*.json"))) == 1
            print("Q6.direct", pid_file.read_text().strip(), http, "point 42", flush=True)
            step(press(stop) + wait(start))
            assert not pid_file.exists()
            # A substituted store must still fail, without a second registration prompt.
            snapshots = directory / "snapshots"
            snapshots.rename(directory / "original")
            snapshots.mkdir()
            step(press(start) + wait("message-error") + 'expect(app.count("id:message-error")).toBe(1)\n'
                 + 'expect(app.count("id:notice-close")).toBe(0)\n'
                 + 'expect(app.accessibility("id:message-error").label).toContain("无法核实")\n'
                 + 'expect(Math.abs(app.layout("id:message-error").y-16)<1).toBe(true)\n'
                 + shot("toast") + press("message-close"))
            assert not pid_file.exists()
            print("Q6.toast protected store", flush=True)
            sys.exit(0)
        if mode in ("panels", "finder", "files"):
            driver = base / "driver"
            subprocess.run(["swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", driver], check=True)
            drive = [driver, host_pid(), "nsh-app-flyenv-native-macos-host"]
            default = cfg.with_name("config.default.yaml")
            default.write_text(template)
            step(press("tab-config") + wait("qdrant-config-editor") + 'await app.waitUntil(()=>app.enabled("id:config-default"))')
            if mode in ("panels", "finder"):
                for file, tab in [(cfg, "config"), (owner / "qdrant-1.18.3-start-out.log", "out")]:
                    (file.parent / ("FlyEnv-Finder-Witness-" + base.name)).touch()
                    if tab == "out":
                        file.write_text("Qdrant output\n")
                        step(press("tab-out") + wait("qdrant-out-log") + 'await app.waitUntil(()=>app.enabled("id:log-reveal"))')
                    subprocess.run(drive + ["verify-finder-selection", file], timeout=75, check=True)
                step(press("tab-config") + wait("qdrant-config-editor"))
                print("Q5/7 Finder", flush=True)
            if mode in ("panels", "files"):
                source = base / "Input.yaml"
                source.write_text("# imported\n" + config)
                dest = base / "Qdrant-Export"
                dest.mkdir()
                for action, path in [("import", source), ("export", dest)]:
                    step(press("config-" + action))
                    subprocess.run(drive + [action + "-private-config", path], timeout=150, check=True)
                    step('await app.waitUntil(()=>app.enabled("id:config-save"))')
                assert (dest / "config-custom.yaml").read_bytes() == source.read_bytes()
                assert cfg.read_text() == config
                step(press("config-default") + 'await app.wait(400)\n' + press("config-save") + 'await app.wait(750)')
                assert cfg.read_text() == template
                print("Q5 import + export + default (stopped)", flush=True)
            sys.exit(0)
        if mode == "commands":
            step(press("note-" + key) + wait("edit-note-" + key)
                 + f'await app.type("id:edit-note-{key}","vector")\nawait app.keyboard.press("enter")\nawait app.wait(700)')
            assert "vector" in (owner / "preferences.json").read_text()
            step('app.onDialog(()=>"Confirm")\n' + press("environment-" + key) + 'await app.wait(1500)')
            path = home / "command-env/env/qdrant"
            assert path.resolve(strict=True) == directory
            print("Q2.note + PATH", path.resolve(), flush=True)
        if mode in ("alias", "commands"):
            step('app.onDialog(()=>"Confirm")\n' + f'await app.hover("id:details-{key}")\n'  + press("command-alias-" + key)
                 + press("alias-add") + 'await app.type("id:alias-name","qdlegacy")\n' + press("alias-save")
                 + 'await app.waitUntil(()=>!app.count("id:alias-editor"))')
            assert "1.18.3" in subprocess.check_output([home / "command-env/alias/qdlegacy", "--version"], cwd=base, text=True)
            print("Q2.alias", flush=True)
            sys.exit(0)
        if mode == "dark":
            step('await app.setViewport(800,800)\n' + wait("qdrant-register") + wait("service-table-scroll")
                 + 'expect(app.accessibility("id:qdrant-register").label).toBe("登记已有 Qdrant 数据")\n'
                 + f'expect(app.accessibility("id:open-installation-{key}").label).toContain({json.dumps(str(directory))})\n'
                 + wait("note-" + key) + wait("environment-" + key) + shot("register-dark")
                 + 'const x = id => app.layout("id:service-" + id + "-heading").x\n'
                 + 'const a = x("actions"), c = x("controls"), offset = x("alias")\n'
                 + 'await app.scroll("id:service-table-scroll",300)\n'
                 + 'await app.waitUntil(()=>x("alias") < offset - 25)\n'
                 + 'expect(Math.abs(x("actions")-a)).toBeLessThan(2)\n'
                 + 'expect(Math.abs(x("controls")-c)).toBeLessThan(2)\n'
                 + shot("scrolled") + press("details-" + key) + wait("service-close-detail")
                 + shot("details") + press("service-close-detail"))
            print("Q1/2 narrow columns", flush=True)
            sys.exit(0)
        if mode in ("all", "register", "freeze"):
            step(wait("qdrant-register") + shot("registered-candidate" if mode == "freeze" else "register") + 'app.onDialog(()=>"Cancel")\n' + press("qdrant-register")
                 + 'await app.waitUntil(()=>JSON.stringify(app.dialogs()).includes("old copy"))\n')
            assert not list(owner.glob("storage-*.json")) and snapshot() == before
            step('app.onDialog(()=>"Confirm")\n' + press("qdrant-register")
                 + 'await app.waitUntil(()=>app.count("id:qdrant-register")===0)\n')
            assert len(list(owner.glob("storage-*.json"))) == 1 and snapshot() == before and not pid_file.exists()
            print("Q6.register cancel + confirm, unchanged files", len(before), flush=True)
        if mode in ("all", "group"):
            step(press("nav-startup-group") + press("group-add") + wait("group-name")
                 + 'await app.type("id:group-name","Qdrant")\n' + press("group-next") + press("group-module-qdrant")
                 + press("group-candidate-qdrant-" + key) + press("group-next") + press("group-save") + 'await app.wait(600)')
            group = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"][0]
            step(press("group-run-" + group["id"]) + 'await app.waitFor("text:Started",{timeout:25000})\n'
                 + shot("group") + enter)
        else:
            step(press("service-start-" + key if mode == "freeze" else "switch-qdrant"))
        step(wait("qdrant-web") + wait("service-stop-" + key))
        ready(http)
        pid = pid_file.read_text()
        if mode in ("all", "register", "freeze"):
            point(http)
        print("Q1.start", mode, pid, http, flush=True)
        if mode in ("all", "save"):
            changed = config.replace(f"http_port: {http}", f"http_port: {new}")
            step(press("tab-config") + wait("qdrant-config-editor")
                 + 'await app.waitUntil(()=>app.enabled("id:config-save"))\n'
                 + 'await app.paste("id:qdrant-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                 + 'await app.paste("id:qdrant-config-editor",{text:' + json.dumps(changed) + '})\n'
                 + 'await app.keyboard.press("mod+s")\nawait app.wait(1300)\n')
            assert cfg.read_text() == changed
            ready(new)
            assert pid_file.read_text() != pid
            with socket.socket() as s:
                assert s.connect_ex(("127.0.0.1", http)) != 0
            http = new
            if mode == "all":
                point(http)
            print("Q5.save new PID + port", pid_file.read_text(), new, flush=True)
            step(shot("saved") + press("tab-service"))
        if mode in ("all", "web", "freeze"):
            step(shot("running") + press("qdrant-web") + 'await app.wait(1800)')
            access = (owner / "qdrant-1.18.3-start-out.log").read_text().splitlines()
            assert any("GET /dashboard HTTP/1.1" in row and " 200 " in row and "Mozilla/" in row for row in access)
            print("Q7.default browser GET /dashboard 200", flush=True)
            url = f"http://127.0.0.1:{http}/dashboard"
            dom = subprocess.check_output(["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
                    "--headless", "--no-first-run", "--disable-background-networking", "--user-data-dir=" + str(base / "chrome"),
                    "--virtual-time-budget=5000", "--dump-dom", url], stderr=subprocess.DEVNULL, timeout=30)
            assert b"Collections" in dom, len(dom)
            print("Q7.web rendered", url, len(dom), flush=True)
        if mode in ("all", "logs"):
            step(press("tab-error") + wait("qdrant-error-log") + 'await app.wait(450)')
            log = owner / "qdrant-1.18.3-start-error.log"
            log.rename(log.with_suffix(".old"))
            log.write_text("rotated-qdrant\n")
            step(press("log-refresh") + 'await app.wait(800)\n' + shot("rotated")
                 + 'app.onDialog(()=>"Cancel")\n' + press("log-clear") + 'await app.wait(400)')
            assert log.read_text() == "rotated-qdrant\n"
            step('app.onDialog(()=>"Confirm")\n' + press("log-clear") + 'await app.wait(600)')
            assert log.read_bytes() == b""
            print("Q7.rotation cancel + clear", flush=True)
        if mode in ("all", "tray"):
            tray(step)
        else:
            step(press("switch-qdrant") + wait("service-start-" + key))
    if mode in ("all", "register", "freeze"):
        with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
            step(enter + press("switch-qdrant") + wait("qdrant-web"))
            point(http)
            step(press("switch-qdrant") + wait("service-start-" + key))
            print("Q6.reopen point 42", flush=True)
    for port in (http, grpc):
        with socket.socket() as s:
            assert s.connect_ex(("127.0.0.1", port)) != 0
