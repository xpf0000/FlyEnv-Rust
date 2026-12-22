"""ClickHouse AppKit deltas. Supply two verified, unpacked binaries and a screenshot directory."""
import json
import os
import time
import urllib.request
from pathlib import Path
import runpy
import shlex
import socket
import subprocess
import sys
import tempfile
from urllib.parse import quote

from migration_probes import download_frames, no_service_footer, top_error
from native_window import live_window
from node_window import application_environment

ch = runpy.run_path(str(Path(__file__).with_name("verify-clickhouse.py")))
press, wait, capture = (ch[key] for key in ("press", "wait", "capture"))
lts, stable, shots = (Path(arg).resolve() for arg in sys.argv[1:4])
shots.mkdir(exist_ok=True, parents=True)
mode = sys.argv[4]


def shot(name):
    return capture(shots, name)


def sql(query):
    return subprocess.check_output([stable, "client", "--host", "127.0.0.1", "--port", "9000",
                                    "--query", query], timeout=15, text=True).strip()


def host_pid():
    rows = subprocess.check_output(["ps", "-axo", "pid=,ppid=,command="], text=True).splitlines()
    processes = [row.split(None, 2) for row in rows if len(row.split(None, 2)) == 3]
    runners = {pid for pid, parent, cmd in processes if parent == str(os.getpid()) and "nsh run App.tsx" in cmd}
    [host] = [pid for pid, parent, cmd in processes if parent in runners and "/nsh-app-flyenv-native-macos-host --dev-server " in cmd]
    return host


def exercise(base):
    home = base / "profile"
    owner = home / "clickhouse"
    cache = owner / "cache"
    cache.mkdir(parents=True)
    (owner / "initialized").touch()
    (cache / "versions-mac-arm64.json").write_text(json.dumps(ch["RELEASES"]))
    ch["visibility"](home)
    path = home / "module-visibility.json"
    visibility = json.loads(path.read_text())
    visibility["showItem"]["startup-group"] = True
    path.write_text(json.dumps(visibility))
    download = mode == "download"
    (home / "settings.json").write_text(json.dumps(dict(locale="zh-CN" if download else "en",
                                                       theme="light", accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    env["HOME"] = str(base)
    env["ZDOTDIR"] = str(base)
    candidate = stable
    if mode == "transition":
        candidate = base / "delayed" / "clickhouse"
        candidate.parent.mkdir()
        candidate.write_text("#!/bin/sh\n" +
                             f'if [ "$1" = server ]; then echo once >> {shlex.quote(str(base / "launched"))}; sleep 3; fi\n' +
                             f'exec {shlex.quote(str(stable))} "$@"\n')
        candidate.chmod(0o700)
    key = quote(str(candidate), safe="")
    start, stop = "service-start-" + key, "service-stop-" + key
    if mode == "remove":
        subprocess.run(["cp","-c",lts.parent / "archive",cache / "clickhouse-26.3.77.6-lts.bin"], check=True)
    if not download and mode != "remove":
        for port in [8123, 9000] if mode in ("group", "panel", "direct", "error", "logs", "existing", "unexpected", "transition") else []:
            with socket.socket() as s:
                s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
                s.bind(("127.0.0.1", port))
        (owner / "preferences.json").write_text(json.dumps(dict(
            dirs=[str(lts.parent), str(candidate.parent)], selected=str(base / "missing") if mode == "stale" else "", notes={})))
    if mode == "invalid":
        bad = base / "bad" / "clickhouse"
        bad.parent.mkdir()
        bad.write_text("#!/bin/sh\necho 'ClickHouse local version 28.1'\nexit 1\n")
        bad.chmod(0o700)
        (owner / "preferences.json").write_text(json.dumps(dict(
            dirs=[str(stable.parent), str(bad.parent)], selected=str(stable), notes={})))
    if mode == "long":
        releases = [f"26.9.{n}.1-stable" for n in range(120,0,-1)]
        (cache / "versions-mac-arm64.json").write_text(json.dumps(releases))
    if mode == "existing":
        # Build a real database without FlyEnv. The only app input is a copy.
        original = base / "foreign"
        original.mkdir()
        subprocess.run([stable, "local", "--path", original, "--query",
                        "CREATE TABLE default.legacy (n UInt32) ENGINE=MergeTree ORDER BY n; INSERT INTO default.legacy VALUES (714);"],
                       cwd=base, check=True, timeout=40, env={"HOME": str(base), "PATH": "/usr/bin:/bin"})
        subprocess.run(["cp", "-cR", original, owner / "data"], check=True)
    enter = press("nav-clickhouse") + wait("clickhouse-tabs")
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=mode not in ("group", "files", "cancel", "reopen"),
                     reject_log=("rebuilt App.tsx", "connected, build 2", "hot reload")) as step:
        if mode == "remove":
            button = "package-26.3.77.6-lts"
            package = owner / "packages/clickhouse-26.3.77.6-lts/clickhouse"
            step(enter + wait("tab-static") + press(button))
            for _ in range(90):
                if package.is_file():
                    break
                time.sleep(1)
            step(shot("publication-state") + 'await app.waitFor("label:Uninstall ClickHouse-26.3.77.6-lts",{timeout:15000})\n' + shot("published"))
            assert package.is_file()
            step(press(button) + press("version-delete-force")
                 + 'expect(app.enabled("id:version-delete-confirm")).toBe(false)\n'
                 + press("version-delete-back") + press("version-delete-cancel") + 'await app.wait(500)')
            assert package.is_file()
            step(press(button) + press("version-delete-force") + wait("version-delete-input")
                 + 'await app.type("id:version-delete-input","Force Delete")\n'
                 + shot("confirmed") + press("version-delete-confirm")
                 + 'await app.waitFor("label:Install ClickHouse-26.3.77.6-lts",{timeout:15000})')
            assert not package.exists() and (cache / "clickhouse-26.3.77.6-lts.bin").is_file()
            print("remove passed", flush=True)
            # An ordinary return lets the host check its frozen build log.
            return
        if download:
            button = "package-26.3.77.6-lts"
            step(enter + wait("tab-static") + press(button) + download_frames(shots)
                 + press("tab-service") + press("tab-versions") + press(button)
                 + 'await app.waitUntil(()=>app.texts().includes("已取消"),{timeout:15000})')
            assert not (owner / "packages/clickhouse-26.3.77.6-lts").exists()
            print("CH2 cancelled after leaving and returning", flush=True)
            # An ordinary return lets the host check its frozen build log.
            return
        step(enter + wait(start) + no_service_footer("Stopped") + (shot("first") if mode in ("direct","frame") else ""))
        if mode != "existing":
            assert not (owner / "data").exists()
        if mode == "invalid":
            suffix = quote(str(bad), safe="")
            step(wait("open-invalid-" + suffix) + shot("invalid")
                 + f'expect(app.count("id:service-start-{suffix}")).toBe(0)')
        if mode == "long":
            step(press("tab-versions") + wait("package-" + releases[0])
                 + 'await app.scroll("id:static-catalog",9000)\n' + wait("package-" + releases[-1])
                 + shot("last"))
        if mode == "transition":
            step(press(start) + 'await app.waitFor("label:Loading…")\n'
                 + f'expect(app.enabled("id:{start}")).toBe(false)\n'
                 + f'expect(app.enabled("id:service-start-{quote(str(lts),safe="")}")).toBe(false)\n'
                 + no_service_footer("Stopped") + shot("loading") + press("tab-logs") + press("tab-service")
                 + wait(stop) + no_service_footer("Stopped"))
            assert sql("SELECT version()") == "26.11.19.9"
            assert (base / "launched").read_text().splitlines() == ["once"]
            step(press(stop) + wait(start))
        if mode == "stale":
            assert json.loads((owner / "preferences.json").read_text())["selected"] == str(stable)
            step(press("tab-config") + wait("clickhouse-config-editor") + press("tab-logs") + wait("log-panel"))
        if mode == "existing":
            step(press(start) + wait(stop))
            assert sql("SELECT n FROM legacy") == "714"
            step(press("service-restart-" + key) + 'await app.wait(2000)\n' + wait(stop))
            assert sql("SELECT n FROM legacy") == "714"
            print("external marker 714 read after restart", flush=True)
            step(press(stop) + wait(start))
            storage = owner / "data"
            original = owner / "preserved"
            storage.rename(original)
            step(press("tab-config") + wait("clickhouse-config-editor") + press("tab-service"))
            assert not storage.exists()
            storage.mkdir()
            sentinel = storage / "precious"
            sentinel.write_text("unchanged")
            step(press(start) + top_error("Restore the original") + press("message-close"))
            assert list(storage.iterdir()) == [sentinel] and sentinel.read_text() == "unchanged"
            storage.rename(owner / "replacement")
            outside = base / "other"
            outside.mkdir()
            storage.symlink_to(outside)
            step(press(start) + top_error(None) + press("message-close"))
            assert not list(outside.iterdir())
            storage.unlink()
            original.rename(storage)
            step(press(start) + wait(stop))
            assert sql("SELECT n FROM legacy") == "714"
            step('app.onDialog(()=>"Confirm")\n' + press("sidebar-exit"), expect_exit=True)
        if mode == "rows":
            step('await app.setViewport(800,800)\n' + wait("service-table-scroll")
                 + 'const x = id => app.layout("id:service-" + id + "-heading").x\n'
                 + 'const a = x("actions"), c = x("controls"), offset = x("alias")\n'
                 + 'await app.scroll("id:service-table-scroll",300)\n'
                 + 'await app.waitUntil(()=>x("alias") < offset - 20)\n'
                 + 'expect(Math.abs(x("actions")-a)).toBeLessThan(2)\n'
                 + 'expect(Math.abs(x("controls")-c)).toBeLessThan(2)\n'
                 + shot("scrolled") + press("details-" + key) + wait("service-close-detail")
                 + shot("detail") + press("service-close-detail"))
        if mode == "unexpected":
            step(press(start) + wait(stop))
            assert sql("SELECT version()") == "26.11.19.9"
            pid = subprocess.check_output(["lsof", "-nP", "-t", "-iTCP:8123", "-sTCP:LISTEN"], text=True).strip()
            command = subprocess.check_output(["ps","-p",pid,"-o","command="],text=True)
            assert str(stable) in command and str(owner / "config.xml") in command
            os.kill(int(pid), 15)
            step(wait(start) + top_error("stopped unexpectedly") + shot("exit")
                 + 'await app.wait(4000)\nexpect(app.count("id:message-error")).toBe(0)\n'
                 + no_service_footer("Stopped") + shot("exit-later"))

        if mode == "direct":
            step(press(start) + wait("clickhouse-web") + wait(stop) + no_service_footer("Stopped")
                 + shot("running"))
            assert sql("SELECT version()") == "26.11.19.9"
            sql("CREATE TABLE probe (n UInt32) ENGINE=MergeTree ORDER BY n")
            sql("INSERT INTO probe VALUES (419)")
            step(press("switch-clickhouse") + wait(start))
            print("CH4 SQL 419 + sidebar stop", flush=True)
            step(press("switch-clickhouse") + wait(stop))
            assert sql("SELECT n FROM probe") == "419"
            step(press(stop) + wait(start))
            print("CH4 persisted after sidebar start", flush=True)
        if mode == "error":
            with socket.socket() as occupied:
                occupied.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
                occupied.bind(("127.0.0.1", 8123))
                occupied.listen()
                step(press(start) + top_error("cannot use port 8123", window_width=1200) + shot("occupied")
                     + press("message-close") + 'await app.wait(2000)\nexpect(app.count("id:message-error")).toBe(0)')
                step(press(start) + top_error("8123") + 'await app.wait(4200)\nexpect(app.count("id:message-error")).toBe(0)')
            step(press(start) + wait(stop) + press(stop) + wait(start))
        if mode == "group":
            other = quote(str(lts), safe="")
            selected = json.loads((owner / "preferences.json").read_text())["selected"]
            assert selected == str(stable)
            step('await app.scroll("id:sidebar",-5000)\nawait app.wait(350)\n' + press("nav-startup-group") + press("group-add") + wait("group-name")
                 + 'await app.type("id:group-name","ClickHouse")\n' + press("group-next") + press("group-module-clickhouse")
                 + press("group-candidate-clickhouse-" + other) + press("group-next") + press("group-save") + 'await app.wait(600)')
            group = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"][0]
            step(press("group-run-" + group["id"]) + 'await app.waitFor("text:Started",{timeout:25000})\n'
                 + shot("group") + 'if (!app.count("id:nav-clickhouse")) {await app.scroll("id:sidebar",850);await app.wait(350)}\n' + enter + wait("clickhouse-web"))
            assert sql("SELECT version()") == "26.3.77.6"
            assert json.loads((owner / "preferences.json").read_text())["selected"] == selected
            print("group LTS, selection unchanged", flush=True)
            helper = base / "tray.swift"
            helper.write_text(Path(__file__).with_name("mongodb-tray.swift").read_text().replace("tray-service-mongodb", "tray-service-clickhouse"))
            host = host_pid()
            step('const main=app.window("main")\nawait main.pressClose()\nawait app.waitUntil(()=>main.state()?.visible===false)')
            subprocess.run(["swift", helper, host], check=True, timeout=40)
            for _ in range(100):
                with socket.socket() as test:
                    if test.connect_ex(("127.0.0.1", 9000)) != 0:
                        break
                time.sleep(.15)
            else:
                raise AssertionError("tray did not stop ClickHouse")
        if mode == "panel":
            step(press(start) + wait("clickhouse-web"))
            with socket.socket() as occupied:
                occupied.bind(("127.0.0.1", 3488))
                occupied.listen()
                step(press("clickhouse-web") + press("tab-config") + press("tab-service")
                     + 'await app.waitFor("id:message-error",{timeout:75000})\n'
                     + top_error("CH-UI cannot use port 3488") + shot("panel-error") + press("message-close"))
            step(press("clickhouse-web"))
            for _ in range(120):
                try:
                    with urllib.request.urlopen("http://127.0.0.1:3488/", timeout=2) as response:
                        assert response.status == 200
                    break
                except OSError:
                    time.sleep(.25)
            else:
                raise AssertionError("panel failed to start")
            step(press(stop) + wait(start))
            with socket.socket() as probe:
                assert probe.connect_ex(("127.0.0.1", 3488)) != 0
        if mode == "logs":
            step(press(start) + wait(stop) + press(stop) + wait(start)
                 + press("tab-logs") + wait("clickhouse-log-editor") + 'await app.wait(450)')
            log = owner / "log/server.log"
            old = log.with_suffix(".old")
            log.rename(old)
            before = old.read_bytes()
            assert before
            log.write_text("rotated-日志\n")
            step(press("log-refresh") + 'await app.wait(750)\n' + shot("rotated")
                 + 'app.onDialog(()=>"Cancel")\n' + press("log-clear") + 'await app.wait(400)')
            assert log.read_text() == "rotated-日志\n"
            step('app.onDialog(()=>"Confirm")\n' + press("log-clear") + 'await app.wait(600)')
            assert log.read_bytes() == b"" and old.read_bytes() == before
        if mode in ("files", "cancel", "reopen"):

            driver = base / "driver"
            swift = base / "panels.swift"
            swift.write_text(Path(__file__).with_name("packaged-application.swift").read_text()
                             .replace('case "import-private-config" where', 'case "cancel-open-panel" where file.lastPathComponent == "Input.xml", "cancel-save-panel" where file.lastPathComponent == "Input.xml", "import-private-config" where')
                             .replace("qd-delta-", "ch-window-").replace("Input.yaml", "Input.xml")
                             .replace("Qdrant-Export", "ClickHouse-Export")
                             .replace("old copy/config/config.yaml", "profile/clickhouse/config.xml")
                             .replace("app/qdrant/qdrant-1.18.3-start-out.log", "profile/clickhouse/log/server.log")
                             .replace("let root = base.deletingLastPathComponent().deletingLastPathComponent()",
                                      'let root = (file.lastPathComponent == "server.log" ? base.deletingLastPathComponent() : base).deletingLastPathComponent().deletingLastPathComponent()'))
            if mode == "reopen":
                anchor = 'guard AXUIElementPerformAction(cancel, "AXPress" as CFString)'
                assert swift.read_text().count(anchor) == 1
                swift.write_text(swift.read_text().replace(anchor, """
        let root = URL(fileURLWithPath: identifier).deletingLastPathComponent()
        let folder = action == "cancel-save-panel" ? root.appendingPathComponent("ClickHouse-Export") : root
        guard waitFor({ panelShowsFolder(panel, folder) }) else { exit(42) }
        print("Reopened in", folder.lastPathComponent)
        """ + anchor))
            subprocess.run(["swiftc", swift, "-o", driver], check=True)
            drive = [driver, host_pid(), "nsh-app-flyenv-native-macos-host"]
            cfg = owner / "config.xml"
            step(press("tab-config") + wait("clickhouse-config-editor") + 'await app.waitUntil(()=>app.enabled("id:config-default"))')
            original = cfg.read_text()
            if mode == "cancel":
                (base / "Input.xml").write_text(original)
                for action, panel in [("import", "open"), ("export", "save")]:
                    for _ in range(2):
                        step(press("config-" + action))
                        subprocess.run(drive + ["cancel-" + panel + "-panel", base / "Input.xml"], timeout=55, check=True)
                        step('await app.wait(500)')
                        assert cfg.read_text() == original
                print("native open/save cancel twice", flush=True)
                return
            for file in (() if mode == "reopen" else (cfg, owner / "log/server.log")):
                (file.parent / ("FlyEnv-Finder-Witness-" + base.name)).touch()
                if file != cfg:
                    file.write_text("ClickHouse output\n")
                    step(press("tab-logs") + wait("clickhouse-log-editor") + 'await app.waitUntil(()=>app.enabled("id:log-reveal"))')
                subprocess.run(drive + ["verify-finder-selection", file], timeout=75, check=True)
            step(press("tab-config") + wait("clickhouse-config-editor"))
            source = base / "Input.xml"
            source.write_text("<!-- import -->\n" + original)
            dest = base / "ClickHouse-Export"
            dest.mkdir()
            for action, path in [("import", source), ("export", dest)]:
                step(press("config-" + action))
                subprocess.run(drive + [action + "-private-config", path], timeout=150, check=True)
                step('await app.waitUntil(()=>app.enabled("id:config-save"))')
                if mode == "reopen":
                    step(press("config-" + action))
                    panel = "open" if action == "import" else "save"
                    subprocess.run(drive + ["cancel-" + panel + "-panel", source], timeout=55, check=True)
                    step('await app.wait(500)')
            assert (dest / "config-custom.xml").read_bytes() == source.read_bytes()
            assert cfg.read_text() == original
            if mode == "reopen":
                return
            step(press("config-save") + 'await app.wait(750)')
            assert cfg.read_bytes() == source.read_bytes()
            step(press("config-default") + 'await app.wait(400)\n' + press("config-save") + 'await app.wait(750)')
            assert cfg.read_text() == original
        if mode == "commands":
            step(f'await app.hover("id:note-cell-{key}")\n' + press("note-" + key) + wait("edit-note-" + key)
                 + f'await app.type("id:edit-note-{key}","analytics")\nawait app.keyboard.press("enter")\nawait app.wait(700)')
            assert "analytics" in (owner / "preferences.json").read_text()
            step('app.onDialog(()=>"Confirm")\n' + press("environment-" + key) + 'await app.wait(1500)')
            assert (home / "command-env/env/clickhouse").resolve(strict=True) == stable.parent
            step(f'await app.hover("id:details-{key}")\n' + press("command-alias-" + key)
                 + press("alias-add") + 'await app.type("id:alias-name","chlocal")\n' + press("alias-save")
                 + 'await app.waitUntil(()=>!app.count("id:alias-editor"))')
            assert "26.11.19.9" in subprocess.check_output([home / "command-env/alias/chlocal", "--version"], cwd=base, text=True)
            # Development roots write an isolated rc file. Use it as ZDOTDIR
            # in a fresh login with no selected version on its initial PATH.
            profiles = home / "command-env/profiles"
            assert "FlyEnv managed commands" in (profiles / ".zshrc").read_text()
            login = subprocess.check_output(["/bin/zsh", "-lic", "whence -p clickhouse; whence -p chlocal; chlocal --version"],
                                            cwd=base, env={"HOME": str(base), "ZDOTDIR": str(profiles),
                                                           "PATH": "/usr/bin:/bin"}, text=True, timeout=10)
            binary, alias, version = login.strip().splitlines()
            assert Path(binary).resolve(strict=True) == stable
            assert Path(alias) == home / "command-env/alias/chlocal"
            assert "26.11.19.9" in version
            print("private zsh login resolved stable and chlocal", flush=True)
        if mode == "wide":
            step('await app.setViewport(1440,800)\n' + wait(start) + shot("wide"))
        if mode == "frame":
            for width in (800, 1440):
                step(f"await app.setViewport({width},800)\n" + wait(start) + shot(str(width)))
    if mode in ("group", "panel", "direct", "error", "logs", "existing", "unexpected", "transition"):
        for port in (8123, 9000):
            for _ in range(100):
                with socket.socket() as s:
                    if s.connect_ex(("127.0.0.1", port)) != 0:
                        break
                time.sleep(.1)
            else:
                raise AssertionError(f"still listening on {port}")
    print(mode, "passed", flush=True)


with tempfile.TemporaryDirectory(prefix="ch-window-", dir="/tmp") as tmp:
    exercise(Path(tmp).resolve())
