"""Frozen AppKit checks for the Neo4j Static and Service entries on macOS."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import runpy
import secrets
import socket
import subprocess
from tempfile import TemporaryDirectory
from urllib.parse import quote

from migration_probes import download_frames, no_service_footer, top_error
from native_window import live_window
from node_window import application_environment

neo = runpy.run_path(str(Path(__file__).with_name("verify-neo4j.py")))
press, wait, enter, version = (neo[k] for k in ("press", "wait", "ENTER", "VERSION"))


def host_pid():
    processes = subprocess.check_output(["ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in processes.splitlines() if len(line.split(None, 2)) == 3]
    [runner] = [p for p, parent, cmd in rows if parent == str(os.getpid()) and "nsh run App.tsx" in cmd]
    [host] = [p for p, parent, cmd in rows if parent == runner and "/nsh-app-flyenv-native-macos-host --dev-server " in cmd]
    return host


def tray_stop(step, base, ports, pid):
    host = host_pid()
    helper = base / "tray.swift"
    helper.write_text(Path(__file__).with_name("mongodb-tray.swift").read_text()
                      .replace("tray-service-mongodb", "tray-service-neo4j"))
    step('const main=app.window("main")\nawait main.pressClose()\nawait app.waitUntil(()=>main.state()?.visible===false)')
    subprocess.run(["swift", helper, host], check=True, timeout=40)
    neo["wait_stopped"](ports, [pid])


def files(step, base, instance, shot):
    config = instance / "conf/neo4j.conf"
    log = instance / "logs/neo4j.log"
    log.write_text("old file\n")
    step(press("tab-logs") + wait("neo4j-log-editor") + neo["selected"]("neo4j.log") + 'await app.wait(500)')
    old = log.with_suffix(".old")
    log.rename(old)
    log.write_text("rotated-日志\n")
    step(press("log-refresh") + 'await app.wait(750)\n' + shot("rotated")
         + 'app.onDialog(()=>"Cancel")\n' + press("log-clear") + 'await app.wait(500)')
    assert log.read_text() == "rotated-日志\n"
    step('app.onDialog(()=>"Confirm")\n' + press("log-clear") + 'await app.wait(600)')
    assert log.read_bytes() == b"" and old.read_text() == "old file\n"
    print("rotation, cancel and clear passed", flush=True)
    driver = base / "driver"
    swift = base / "panels.swift"
    source = Path(__file__).with_name("packaged-application.swift").read_text()
    source = (source.replace('case "import-private-config" where',
                             'case "cancel-open-panel" where file.lastPathComponent == "Input.conf", '
                             '"cancel-save-panel" where file.lastPathComponent == "Input.conf", "import-private-config" where')
              .replace("qd-delta-", "neo-delta-").replace("Input.yaml", "Input.conf")
              .replace("Qdrant-Export", "Neo4j-Export")
              .replace("old copy/config/config.yaml", str(config.relative_to(base)))
              .replace("app/qdrant/qdrant-1.18.3-start-out.log", str(log.relative_to(base)))
              .replace("let root = base.deletingLastPathComponent().deletingLastPathComponent()",
                       "let root = base" + ".deletingLastPathComponent()" * 5))
    swift.write_text(source)
    subprocess.run(["swiftc", swift, "-o", driver], check=True)
    drive = [driver, host_pid(), "nsh-app-flyenv-native-macos-host"]
    for path, tab in [(log, "logs"), (config, "config")]:
        (path.parent / ("FlyEnv-Finder-Witness-" + base.name)).touch()
        step(press("tab-" + tab) + neo["enabled"]("log-reveal" if tab == "logs" else "config-reveal"))
        subprocess.run(drive + ["verify-finder-selection", path], check=True, timeout=75)
    original = config.read_bytes()
    incoming = base / "Input.conf"
    incoming.write_bytes(b"# imported\n" + original)
    dest = base / "Neo4j-Export"
    dest.mkdir()
    for action, panel, path in [("import", "open", incoming), ("export", "save", dest)]:
        for _ in range(2):
            step(press("config-" + action))
            subprocess.run(drive + ["cancel-" + panel + "-panel", incoming], check=True, timeout=55)
            step('await app.wait(500)')
            assert config.read_bytes() == original and not list(dest.iterdir())
        step(press("config-" + action))
        subprocess.run(drive + [action + "-private-config", path], check=True, timeout=150)
        step(neo["enabled"]("config-save"))
    [exported] = dest.iterdir()
    assert exported.read_bytes() == incoming.read_bytes() == b"# imported\n" + original
    assert config.read_bytes() == original
    step(press("config-save") + 'await app.wait(750)')
    assert config.read_bytes() == incoming.read_bytes()


def run_group(step, home, key, shot):
    step('await app.scroll("id:sidebar",-5000)\nawait app.wait(350)\n' + shot("navigation") + press("nav-startup-group") + press("group-add") + wait("group-name")
         + 'await app.type("id:group-name","Graph")\n' + press("group-next") + press("group-module-neo4j")
         + press("group-candidate-neo4j-" + key) + press("group-next") + press("group-save") + 'await app.wait(600)')
    [group] = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"]
    step(press("group-run-" + group["id"]) + 'await app.waitFor("text:Started",{timeout:25000})\n'
         + shot("group") + 'if (!app.count("id:nav-neo4j")) {await app.scroll("id:sidebar",850);await app.wait(350)}\n' + enter + wait("neo4j-web"))


def check(args, base):
    home = base / "app"
    env = application_environment(base, base / "fnm", base / "nvm")
    env["HOME"] = str(base)
    owner = home / "neo4j"
    shots = args.shots.resolve()
    shots.mkdir(parents=True, exist_ok=True)

    def shot(name):
        return neo["capture"](shots, name)

    if args.mode in ("service", "files"):
        with args.archive.open("rb") as stream:
            assert hashlib.file_digest(stream, "sha256").hexdigest() == neo["DIGEST"]
        subprocess.run(["tar", "-xzf", args.archive, "-C", base], check=True)
        install = base / ("neo4j-community-" + version)
        binary = install / "bin/neo4j"
        key = quote(str(binary), safe="")
        start = "service-start-" + key
        neo["set_preferences"](home, [install])
        visibility = home / "module-visibility.json"
        prefs = json.loads(visibility.read_text())
        prefs["showItem"]["startup-group"] = True
        visibility.write_text(json.dumps(prefs))
        neo["appearance"](home, "en", "light")
        neo["setup_sdkman"](base, env, {21: neo["checked_java"](args.jdk, 21)})
    else:
        neo["set_preferences"](home)
        neo["appearance"](home, "zh-CN", "dark")
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=args.mode not in ("service", "files"),
                     reject_log=("rebuilt App.tsx", "connected, build 2", "hot reload")) as step:
        if args.mode not in ("service", "files"):
            button = "package-" + version
            package = owner / "packages" / ("neo4j-" + version)
            step(enter + wait("tab-static") + neo["selected"]("versions") + neo["no_sources"]()
                 + shot("cold") + press(button) + download_frames(shots))
            if args.mode == "cancel":
                step(press("tab-service") + press("tab-versions") + press(button)
                     + neo["contains"]("已取消", 15000) + shot("cancelled"))
                assert not package.exists()
                step(press(button))
            receipt = package / ".flyenv-install.json"
            neo["wait_local"]("official archive", lambda: json.loads(receipt.read_text()), timeout=180)
            assert json.loads(receipt.read_text())["sha256"] == neo["DIGEST"]
            assert (package / "bin/neo4j").is_file()
            step(shot("published") + press(button) + press("version-delete-force")
                 + press("version-delete-back") + press("version-delete-cancel"))
            assert receipt.exists()
            return
        step(enter + wait(start) + neo["selected"]("service") + no_service_footer("Stopped") + shot("first"))
        assert json.loads((owner / "preferences.json").read_text())["selected"] == str(binary)
        java = Path(neo["requires_java"](home, binary, 21)["javaHome"])
        instance = owner / "instances" / hashlib.sha256(str(install).encode()).hexdigest()[:16]
        if args.mode == "files":
            step(press("tab-config") + wait("neo4j-config-editor") + neo["enabled"]("config-reveal"))
            return files(step, base, instance, shot)
        step('await app.setViewport(800,800)\n' + wait("service-table-scroll") + shot("compact")
             + 'const x = id => app.layout("id:service-" + id + "-heading").x\n'
             + 'const a = x("actions"), c = x("controls"), offset = x("alias")\n'
             + 'await app.scroll("id:service-table-scroll",300)\n'
             + 'await app.waitUntil(()=>x("alias") < offset - 20)\n'
             + 'expect(Math.abs(x("actions")-a)).toBeLessThan(2)\n'
             + 'expect(Math.abs(x("controls")-c)).toBeLessThan(2)\n'
             + shot("scroll") + press("details-" + key) + wait("service-close-detail")
             + shot("detail") + press("service-close-detail") + 'await app.setViewport(1440,800)\n'
             + shot("wide") + press("sidebar-fold") + shot("folded") + press("sidebar-fold"))
        http, bolt = neo["new_ports"]()
        neo["configure_instance"](step, base, instance, http, bolt, shots)
        password = "Private-" + secrets.token_hex(12)
        client = neo["client_environment"](base, install, instance, java)
        neo["run"]([install / "bin/neo4j-admin", "dbms", "set-initial-password", password], root=install, env=client)
        with socket.socket() as occupant:
            occupant.bind(("127.0.0.1", bolt))
            occupant.listen()
            step(press("tab-service") + press(start) + top_error(f"Neo4j cannot use port {bolt}", window_width=1440)
                 + shot("occupied") + press("message-close") + press(start) + top_error(f"Neo4j cannot use port {bolt}")
                 + 'await app.wait(7000)\nexpect(app.count("id:message-error")).toBe(0)')
        step(press(start) + no_service_footer("Stopped") + shot("service-starting") + press("tab-logs") + press("tab-service"))
        pid = neo["verify_protocol"](install, instance, java, client, password, http, bolt, "en")
        step(wait("neo4j-web") + no_service_footer("Stopped") + shot("running"))
        # Signal only the JVM identified by both private sockets and the exact command line.
        assert neo["assert_owned"](java, install, instance, (http, bolt)) == pid
        os.kill(int(pid), 15)
        step(top_error("stopped unexpectedly") + shot("exit")
             + 'await app.wait(4200)\nexpect(app.count("id:message-error")).toBe(0)\n')
        neo["wait_stopped"]((http, bolt), [pid])
        run_group(step, home, key, shot)
        pid = neo["verify_protocol"](install, instance, java, client, password, http, bolt, "reopen")
        tray_stop(step, base, (http, bolt), pid)
        print("tray stopped", pid, neo["shutdown_seconds"](instance))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["cancel", "download", "service", "files"])
    parser.add_argument("shots", type=Path)
    parser.add_argument("--archive", type=Path)
    parser.add_argument("--jdk", type=Path)
    options = parser.parse_args()
    with TemporaryDirectory(prefix="neo-delta-", dir="/tmp") as directory:
        check(options, Path(directory).resolve())
    print(options.mode, "passed")
