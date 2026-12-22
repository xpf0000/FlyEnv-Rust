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


official_modes = ("service", "files", "logs", "reveal", "overlap", "commands")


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


def files(step, base, instance, shot, mode):
    config = instance / "conf/neo4j.conf"
    log = instance / "logs/neo4j.log"
    if mode == "logs":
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
    # Keep the verifier restricted to this process, directory and expected filenames.
    anchor = 'guard AXUIElementPerformAction(cancel, "AXPress" as CFString)'
    assert source.count(anchor) == 1
    source = (source.replace('case "cancel-open-panel" where file.lastPathComponent == "Input.conf",',
                             'case "cancel-open-panel" where file.lastPathComponent == "Input.conf", '
                             '"export-neo-Cancel" where file.lastPathComponent == "Neo4j-Export", '
                             '"export-neo-Replace" where file.lastPathComponent == "Neo4j-Export",')
              .replace(anchor, """
        if ProcessInfo.processInfo.environment["NEO_CHECK_FOLDER"] == "1" {
            let root = URL(fileURLWithPath: identifier).deletingLastPathComponent()
            let folder = action == "cancel-save-panel" ? root.appendingPathComponent("Neo4j-Export") : root
            guard waitFor({ panelShowsFolder(panel, folder) }) else { exit(42) }
            print("Reopened in", folder.lastPathComponent)
        }
        """ + anchor)
              .replace('let identifier = base64Picker ?', 'let identifier = action.hasPrefix("export-neo-") ? String(action.dropFirst("export-neo-".count)) : base64Picker ?')
              .replace('"nginx-custom.conf"', '"neo4j-custom.conf"')
              .replace('if action == "decide-config-overwrite"', """
if action.hasPrefix("export-neo-") && qdrantFixture != nil {
    let result = exportPrivateConfig()
    if result == 0 { exit(decideConfigOverwrite()) }
    exit(result)
}
if action == "decide-config-overwrite" """))
    source = source.replace('let end = Date().addingTimeInterval(12)', 'let end = Date().addingTimeInterval(32)')
    source = source.replace('input = findElement(in: windows, matching: isFocusedInput)', """
        if let focused = attribute(app, "AXFocusedUIElement"), CFGetTypeID(focused) == AXUIElementGetTypeID() {
            let direct = unsafeBitCast(focused, to: AXUIElement.self)
            if isFocusedInput(direct) { input = direct; return true }
        }
        input = findElement(in: windows, matching: isFocusedInput)""")
    # A single AX traversal of a Finder panel can take longer than the default six seconds.
    source = source.replace("let deadline = Date().addingTimeInterval(6)", "let deadline = Date().addingTimeInterval(40)")
    source = source.replace("let navigation = navigatePanel(to: file, accepting: titles)",
                            "let navigation = navigatePanel(to: file, accepting: titles)\n    Thread.sleep(forTimeInterval: 1.2)")
    swift.write_text(source)
    subprocess.run(["swiftc", swift, "-o", driver], check=True)
    drive = [driver, host_pid(), "nsh-app-flyenv-native-macos-host"]
    if mode in ("logs", "reveal"):
        path, tab = (log, "logs") if mode == "logs" else (config, "config")
        (path.parent / ("FlyEnv-Finder-Witness-" + base.name)).touch()
        step(press("tab-" + tab) + neo["enabled"]("log-reveal" if tab == "logs" else "config-reveal"))
        subprocess.run(drive + ["verify-finder-selection", path], check=True, timeout=75)
        return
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
        step(press("config-" + action))
        subprocess.run(drive + ["cancel-" + panel + "-panel", incoming], check=True, timeout=90,
                       env=dict(os.environ, NEO_CHECK_FOLDER="1"))
        step('await app.wait(500)')
    [exported] = dest.iterdir()
    assert exported.read_bytes() == incoming.read_bytes() == b"# imported\n" + original
    assert config.read_bytes() == original
    assert exported.name == "neo4j-custom.conf"
    exported.write_bytes(b"protected")
    for decision in ("Cancel", "Replace"):
        step(press("config-export"))
        subprocess.run(drive + ["export-neo-" + decision, dest], check=True, timeout=90)
        if decision == "Cancel":
            subprocess.run(drive + ["cancel-save-panel", incoming], check=True, timeout=55)
        step('await app.wait(500)')
        assert exported.read_bytes() == (b"protected" if decision == "Cancel" else incoming.read_bytes())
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


def commands(step, home, binary, key, java, shot):
    step(f'await app.hover("id:note-cell-{key}")\n' + press("note-" + key) + wait("edit-note-" + key)
         + f'await app.type("id:edit-note-{key}","Local")\nawait app.keyboard.press("enter")\nawait app.wait(700)')
    assert "Local" in (home / "neo4j/preferences.json").read_text()
    step('app.onDialog(()=>"Confirm")\n' + press("environment-" + key) + 'await app.wait(1500)')
    managed = home / "command-env"
    assert (managed / "env/neo4j").resolve(strict=True) == binary.parent.parent
    step(f'await app.hover("id:details-{key}")\n' + wait("command-alias-" + key)
         + f'expect(app.layout("id:command-path-{key}").y < app.layout("id:command-alias-{key}").y).toBe(true)\n'
         + shot("menu") + press("command-alias-" + key) + press("alias-add")
         + 'await app.type("id:alias-name","graphlocal")\n' + press("alias-save")
         + 'await app.waitUntil(()=>!app.count("id:alias-editor"))\n' + shot("alias"))
    profiles = managed / "profiles"
    assert "FlyEnv managed commands" in (profiles / ".zshrc").read_text()
    result = subprocess.check_output(
        ["/bin/zsh", "-lic", "whence -p neo4j; whence -p graphlocal; graphlocal version"],
        cwd=home, env={"HOME": str(home), "ZDOTDIR": str(profiles), "JAVA_HOME": str(java),
                       "PATH": "/usr/bin:/bin"}, text=True, timeout=25)
    selected, alias, *banner = result.strip().splitlines()
    assert Path(selected).resolve(strict=True) == binary
    assert Path(alias) == managed / "alias/graphlocal"
    assert version in " ".join(banner)
    print("private login and alias returned", banner)


def red_channel(path, width, height, x, y):
    rgb = subprocess.check_output(["magick", str(path), "-crop", f"{width}x{height}+{x}+{y}",
                                   "+repage", "-depth", "8", "rgb:-"])
    assert len(rgb) == width * height * 3, (path.name, "expected 2x capture")
    return rgb[::3]


def check_fixed_controls(path):
    # 960 pt, expanded sidebar. Probe the play triangle's left stroke, then
    # the gap before the three dots where Env used to bleed through on hover.
    stroke = red_channel(path, 10, 32, 1486, 416)
    assert sum(min(stroke[i:i+10]) < 200 for i in range(0, len(stroke), 10)) >= 27, "start obscured"
    gap = red_channel(path, 36, 36, 1712, 414)
    assert min(gap) > 225, "unexpected Env mark inside Action"
    assert max(gap) < 255, "row was not hovered"


def check_arrow(path, up, row=0):
    # 1440x800 light window at 2x. The 134x24 trigger starts at (840, 204).
    # Exclude the border, text and popup. Compare the tip with both wings.
    red = red_channel(path, 32, 40, 1908, 412 + 106 * row)
    ink = [(i % 32, i // 32) for i, value in enumerate(red) if value < 200]
    assert ink, (path.name, row, "missing arrow")
    left, right = min(x for x, y in ink), max(x for x, y in ink)
    top, bottom = min(y for x, y in ink), max(y for x, y in ink)
    assert abs((top + bottom) / 2 - 19.5) <= 2, (path.name, row, "off center", top, bottom)
    assert 9 <= right - left <= 24, (path.name, row, left, right)
    center = (left + right) / 2
    tip = [y for x, y in ink if abs(x - center) <= 1]
    assert tip, (path.name, row, "missing tip")
    for edge in (left, right):
        wing = [y for x, y in ink if abs(x - edge) <= 2]
        delta = sum(tip) / len(tip) - sum(wing) / len(wing)
        assert (delta < -2 if up else delta > 2), (path.name, row, "wrong direction", delta)


def arrows(step, home, shots, shot, binary):
    selector = "neo4j-java-" + quote(str(binary), safe="")
    java = neo["requires_java"](home, binary, 21)["javaHome"]
    choice = "neo4j-java-choice-" + quote(java, safe="")
    check_arrow(shots / "rows-1440.png", False)
    check_arrow(shots / "rows-1440.png", False, row=1)
    # capture() already waits 250 ms. Let the 300 ms transition settle.
    step(press(selector) + wait(choice) + 'await app.wait(150)\n' + shot("arrow-open")
         + 'await app.keyboard.press("escape")\nawait app.wait(150)\n' + shot("arrow-escape"))
    check_arrow(shots / "arrow-open.png", True)
    check_arrow(shots / "arrow-escape.png", False)
    step(press(selector) + wait(choice) + 'await app.wait(400)\n' + press(choice)
         + 'await app.wait(150)\n' + shot("arrow-selected")
         + 'await app.waitFor("text:Java arrow motion verified",{timeout:2000})\n')
    check_arrow(shots / "arrow-selected.png", False)


def frames(step, home, shots, shot, binary, arrow_only):
    step(enter + wait("select-" + quote(str(binary), safe="")) + neo["table_columns"]("en")
         + neo["contains"]("Unsupported Neo4j version", 15000) + neo["contains"]("Java 21", 15000))
    assert json.loads((home / "neo4j/preferences.json").read_text())["selected"] == str(binary)
    for width in ((1440,) if arrow_only else (1200, 800, 959, 960, 1440)):
        # Original Aside/Index.vue folds below 960 and allows manual expansion on return.
        if width == 960:
            step('await app.setViewport(960,800)\nawait app.wait(450)\n'
                 + 'expect(app.layout("id:sidebar").width).toBe(45)\n' + press("sidebar-fold"))
        step(f'await app.setViewport({width},800)\nawait app.wait(450)\n'
             + f'expect(app.layout("id:sidebar").width).toBe({45 if width < 960 else 280})\n'
             + shot("rows-" + str(width)))
        if width == 960:
            key = quote(str(binary), safe="")
            step(f'await app.hover("id:select-{key}")\n' + shot("fixed-hover"))
            check_fixed_controls(shots / "fixed-hover.png")
    arrows(step, home, shots, shot, binary)
    if arrow_only:
        return
    step(press("tab-versions") + wait("package-2026.11.0")
         + 'await app.scroll("id:static-catalog",9000)\n' + wait("package-5.23.0") + shot("last"))


def check(args, base):
    home = base / "app"
    env = application_environment(base, base / "fnm", base / "nvm")
    env["HOME"] = str(base)
    owner = home / "neo4j"
    shots = args.shots.resolve()
    shots.mkdir(parents=True, exist_ok=True)

    def shot(name):
        return neo["capture"](shots, name)

    if args.mode == "missing":
        binary = neo["version_fixture"](base / "fixtures", version)
        neo["set_preferences"](home, [binary.parent.parent])
        neo["appearance"](home, "en", "light")
        env["SDKMAN_DIR"] = str(base / "no-sdkman")
    elif args.mode in ("frames", "arrow"):
        bins = [neo["version_fixture"](base / "fixtures", v) for v in ("2026.11.0", version, "5.22.0")]
        neo["set_preferences"](home, [b.parent.parent for b in bins])
        neo["json_file"](owner / "preferences.json", dict(selected=str(base / "missing"), notes={},
                         dirs=[str(b.parent.parent) for b in bins]))
        neo["json_file"](owner / "cache/versions-mac-arm64.json", ["2026.11.0"] +
                         [f"5.26.{i}" for i in range(35, -1, -1)] + ["5.23.0"])
        neo["appearance"](home, "en", "light")
        neo["setup_sdkman"](base, env, {21: neo["checked_java"](args.jdk, 21)})
    elif args.mode in official_modes:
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
    if args.mode == "recovery":
        [catalog] = (owner / "cache").glob("versions-mac-*.json")
        catalog.write_text("[]")
        cached = owner / "cache" / f"neo4j-{version}.tar.gz"
        cached.write_bytes(b"bad digest")
    env["ZDOTDIR"] = env["HOME"]
    probe = args.mode in ("frames", "arrow")
    entry = "tests/ui/Neo4jArrowProbe.tsx" if probe else "App.tsx"
    with live_window(entry, home, env=env,
                     startup_timeout=900, background=args.mode not in official_modes,
                     reject_log=(f"rebuilt {entry}", "connected, build 2", "hot reload", "Rust code changed")) as step:
        if args.mode == "missing":
            button = "neo4j-install-java-" + quote(str(binary), safe="")
            step(enter + wait(button) + shot("missing") + press(button) + wait("java-tabs") + shot("java"))
            return
        if probe:
            return frames(step, home, shots, shot, bins[0], args.mode == "arrow")
        if args.mode not in official_modes:
            button = "package-" + version
            package = owner / "packages" / ("neo4j-" + version)
            step(enter + wait("tab-static") + neo["selected"]("versions") + neo["no_sources"]())
            if args.mode == "recovery":
                def live_releases():
                    rows = json.loads(catalog.read_text())
                    if not rows:
                        raise ValueError("empty catalog")
                    return rows

                releases = neo["wait_local"]("catalog refresh", live_releases, timeout=45)
                assert releases == sorted(set(releases), key=lambda v: tuple(map(int, v.split("."))), reverse=True)
                print("live catalog", len(releases), releases[0], releases[-1], releases.index(version), flush=True)
                step(shot("live") + f'for(let i=0;i<20 && !app.count("id:{button}");i++){{'
                     + 'await app.scroll("id:static-catalog",360);await app.wait(350)}\n'
                     + wait(button) + shot("target") + press(button))
            else:
                step(shot("cold") + press(button) + download_frames(shots))
            if args.mode == "cancel":
                step(press("tab-service") + press("tab-versions") + press(button)
                     + neo["contains"]("已取消", 15000) + shot("cancelled"))
                assert not package.exists()
                step(press(button))
            receipt = package / ".flyenv-install.json"
            neo["wait_local"]("official archive", lambda: json.loads(receipt.read_text()), timeout=180)
            assert json.loads(receipt.read_text())["sha256"] == neo["DIGEST"]
            assert (package / "bin/neo4j").is_file()
            if args.mode == "recovery":
                with cached.open("rb") as stream:
                    assert hashlib.file_digest(stream, "sha256").hexdigest() == neo["DIGEST"]
                return
            step(shot("published") + press(button) + press("version-delete-force")
                 + press("version-delete-back") + press("version-delete-cancel"))
            assert receipt.exists()
            return
        step(enter + wait(start) + neo["selected"]("service") + no_service_footer("Stopped") + shot("first"))
        assert json.loads((owner / "preferences.json").read_text())["selected"] == str(binary)
        java = Path(neo["requires_java"](home, binary, 21)["javaHome"])
        if args.mode == "commands":
            return commands(step, home, binary, key, java, shot)
        instance = owner / "instances" / hashlib.sha256(str(install).encode()).hexdigest()[:16]
        if args.mode in ("files", "logs", "reveal"):
            step(press("tab-config") + wait("neo4j-config-editor") + neo["enabled"]("config-reveal"))
            return files(step, base, instance, shot, args.mode)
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
        if args.mode == "overlap":
            with socket.socket() as occupant:
                occupant.bind(("127.0.0.1", bolt))
                occupant.listen()
                step('await app.setViewport(960,800)\nawait app.wait(450)\n'
                     + 'if(app.layout("id:sidebar").width===45){await app.press("id:sidebar-fold");await app.wait(450)}\n'
                     + 'expect(app.layout("id:sidebar").width).toBe(280)\n'
                     + press("tab-service") + wait(start) + shot("before-click")
                     + press(start) + top_error(f"Neo4j cannot use port {bolt}", window_width=960)
                     + shot("after-click") + press("message-close"))
                step('await app.scroll("id:service-table-scroll",350)\nawait app.wait(500)\n'
                     + press("neo4j-java-" + key) + wait("neo4j-java-choice-" + quote(str(java), safe=""))
                     + shot("popup") + 'await app.keyboard.press("escape")\n')
            return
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
    parser.add_argument("mode", choices=["cancel", "download", "recovery", *official_modes, "frames", "arrow", "missing"])
    parser.add_argument("shots", type=Path, nargs="?")
    parser.add_argument("--archive", type=Path)
    parser.add_argument("--jdk", type=Path)
    options = parser.parse_args()
    with TemporaryDirectory(prefix="neo-delta-", dir="/tmp") as directory:
        base = Path(directory).resolve()
        if options.mode in ("frames", "arrow") and not options.jdk:
            options.jdk = Path(subprocess.check_output(["/usr/libexec/java_home", "-v", "21"], text=True).strip())
        if not options.shots and options.mode != "frames":
            parser.error("provide a screenshot directory")
        options.shots = options.shots or base / "shots"
        check(options, base)
    print(options.mode, "passed")
