"""Isolated Caddy file dialogs, command environment and package manager fixtures."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

enter = 'await app.waitFor("id:nav-caddy")\nawait app.press("id:nav-caddy")\nawait app.waitFor("id:caddy-tabs")\n'
frozen = ("rebuilt App.tsx", "connected, build 2", "hot reload", "Rust code changed")


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:20000}})\n'


def press(id):
    return wait(id) + f'await app.press("id:{id}")\n'


def shot(name):
    return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(shots/(name+".png")))})\n'


def host_pid():
    processes = subprocess.check_output(["ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in processes.splitlines() if len(line.split(None, 2)) == 3]
    [runner] = [p for p, parent, cmd in rows if parent == str(os.getpid()) and "nsh run App.tsx" in cmd]
    [host] = [p for p, parent, cmd in rows if parent == runner and "/nsh-app-flyenv-native-macos-host --dev-server " in cmd]
    return host


def commands(step):
    key=quote(str(binary),safe="")
    step(enter+wait("select-"+key))
    step(f'await app.hover("id:note-cell-{key}")\n' + press("note-" + key) + wait("edit-note-" + key)
         + f'await app.type("id:edit-note-{key}","Local")\nawait app.keyboard.press("enter")\nawait app.wait(700)')
    assert "Local" in (home / engine / "preferences.json").read_text()
    step('app.onDialog(()=>"Confirm")\n' + press("environment-" + key) + 'await app.wait(1500)')
    managed = home / "command-env"
    assert (managed / "env" / engine).resolve(strict=True) == binary.parent
    order = (f'expect(app.layout("id:command-open-{key}").y < app.layout("id:command-path-{key}").y).toBe(true)\n'
             if args.frankenphp else "")
    step(f'await app.hover("id:details-{key}")\n' + wait("command-alias-" + key)
         + order + f'expect(app.layout("id:command-path-{key}").y < app.layout("id:command-alias-{key}").y).toBe(true)\n'
         + shot("menu") + press("command-alias-" + key) + press("alias-add")
         + 'await app.type("id:alias-name","caddylocal")\n' + press("alias-save")
         + 'await app.waitUntil(()=>!app.count("id:alias-editor"))\n' + shot("alias"))
    profiles = managed / "profiles"
    assert "FlyEnv managed commands" in (profiles / ".zshrc").read_text()
    result = subprocess.check_output(
        ["/bin/zsh", "-lic", f"whence -p {engine}; whence -p caddylocal; caddylocal " + ("--version" if args.frankenphp else "version")],
        cwd=home, stderr=subprocess.STDOUT if args.frankenphp else None, env={"HOME": str(home), "ZDOTDIR": str(profiles),
                       "PATH": "/usr/bin:/bin"}, text=True, timeout=25)
    selected, alias, *banner = result.strip().splitlines()
    assert Path(selected).resolve(strict=True) == binary
    assert Path(alias) == managed / "alias/caddylocal"
    assert ("FrankenPHP" if args.frankenphp else "v2.11.2") in " ".join(banner)
    print("private login and alias returned", banner)


def enabled(key):
    return wait(key) + f'await app.waitUntil(()=>app.enabled("id:{key}"))\n'


def files(step, base, instance, shot, mode):
    step(enter + press("tab-config") + wait(engine + "-config-editor"))
    config = instance / "Caddyfile"
    log = instance / "caddy.log"
    if mode == "logs":
        log.write_text("old file\n")
        step(press("tab-logs") + wait("caddy-log") + 'await app.wait(500)')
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
    # Bind the fixture before the shared driver's broader Apache cancel case.
    marker = '\n    case "cancel-open-panel", "cancel-save-panel":'
    assert source.count(marker) == 1
    source = (source.replace(marker, """
    case "cancel-open-panel" where file.lastPathComponent == "Input.conf",
         "cancel-save-panel" where file.lastPathComponent == "Input.conf",
         "export-caddy-Cancel" where file.lastPathComponent == "Caddy-Export",
         "export-caddy-Replace" where file.lastPathComponent == "Caddy-Export":
        return isPrivateFixture(base, prefix: "caddy-ui-") ? base : nil
""" + marker)
              .replace("qd-delta-", "caddy-ui-").replace("Input.yaml", "Input.conf")
              .replace("Qdrant-Export", "Caddy-Export")
              .replace("old copy/config/config.yaml", str(config.relative_to(base)))
              .replace("app/qdrant/qdrant-1.18.3-start-out.log", str(log.relative_to(base))))
    # Keep the verifier restricted to this process, directory and expected filenames.
    anchor = 'guard AXUIElementPerformAction(cancel, "AXPress" as CFString)'
    assert source.count(anchor) == 1
    source = (source.replace(anchor, """
        if ProcessInfo.processInfo.environment["CADDY_CHECK_FOLDER"] == "1" {
            let root = URL(fileURLWithPath: identifier).deletingLastPathComponent()
            let folder = action == "cancel-save-panel" ? root.appendingPathComponent("Caddy-Export") : root
            guard waitFor({ panelShowsFolder(panel, folder) }) else { exit(42) }
            print("Reopened in", folder.lastPathComponent)
        }
        """ + anchor)
              .replace('let identifier = base64Picker ?', 'let identifier = action.hasPrefix("export-caddy-") ? String(action.dropFirst("export-caddy-".count)) : base64Picker ?')
              .replace('"nginx-custom.conf"', '"Caddyfile-custom.conf"')
              .replace('if action == "decide-config-overwrite"', """
if action.hasPrefix("export-caddy-") && qdrantFixture != nil {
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
    source = source.replace("AXUIElementSetMessagingTimeout(app, 0.7)", "AXUIElementSetMessagingTimeout(app, 5)")
    if mode == "files":
        subprocess.run(["swift", "-e", """
            import CoreGraphics
            import Foundation
            let session = CGSessionCopyCurrentDictionary() as? [String:Any]
            if session?["CGSSessionScreenIsLocked"] as? Bool == true {
                print("Native panels require an unlocked macOS session")
                exit(2)
            }
        """], check=True)
    swift.write_text(source)
    subprocess.run(["swiftc", swift, "-o", driver], check=True)
    drive = [driver, host_pid(), "nsh-app-flyenv-native-macos-host"]
    if mode in ("logs", "reveal"):
        path, tab = (log, "logs") if mode == "logs" else (config, "config")
        (path.parent / ("FlyEnv-Finder-Witness-" + base.name)).touch()
        step(press("tab-" + tab) + enabled("log-reveal" if tab == "logs" else "config-reveal"))
        subprocess.run(drive + ["verify-finder-selection", path], check=True, timeout=75)
        return
    original = config.read_bytes()
    incoming = base / "Input.conf"
    incoming.write_bytes(b"# imported\n" + original)
    dest = base / "Caddy-Export"
    dest.mkdir()
    for action, panel, path in [("import", "open", incoming), ("export", "save", dest)]:
        for _ in range(2):
            step(enabled("config-" + action) + press("config-" + action))
            subprocess.run(drive + ["cancel-" + panel + "-panel", incoming], check=True, timeout=55)
            step('await app.wait(500)')
            assert config.read_bytes() == original and not list(dest.iterdir())
        step(enabled("config-" + action) + press("config-" + action))
        subprocess.run(drive + [action + "-private-config", path], check=True, timeout=150)
        step(enabled("config-save"))
        step(enabled("config-" + action) + press("config-" + action))
        subprocess.run(drive + ["cancel-" + panel + "-panel", incoming], check=True, timeout=90,
                       env=dict(os.environ, CADDY_CHECK_FOLDER="1"))
        step('await app.wait(500)')
    [exported] = dest.iterdir()
    assert exported.read_bytes() == incoming.read_bytes() == b"# imported\n" + original
    assert config.read_bytes() == original
    assert exported.name == "Caddyfile-custom.conf"
    exported.write_bytes(b"protected")
    for decision in ("Cancel", "Replace"):
        step(press("config-export"))
        subprocess.run(drive + ["export-caddy-" + decision, dest], check=True, timeout=90)
        if decision == "Cancel":
            subprocess.run(drive + ["cancel-save-panel", incoming], check=True, timeout=55)
        step('await app.wait(500)')
        assert exported.read_bytes() == (b"protected" if decision == "Cancel" else incoming.read_bytes())
        assert config.read_bytes() == original
    step(press("config-save") + 'await app.wait(750)')
    assert config.read_bytes() == incoming.read_bytes()


def franken_defaults(step):
    config = owner / "Caddyfile"
    backup = owner / "Caddyfile.default"
    step(enter + wait("select-" + quote(str(binary), safe="")))
    assert not config.exists() and not backup.exists()
    step(press("tab-config") + enabled("config-default") + shot("first-open"))
    template = (Path(__file__).resolve().parents[2] / "crates/modules/caddy/src/frankenphp.Caddyfile").read_text()
    original = template.replace("##LOG_FILE##", str(owner/"frankenphp.log")).replace(
        "##VHOST-DIR##", str(home/"vhost/frankenphp"))
    assert config.read_text() == backup.read_text() == original
    step(press("tab-service"))
    config.write_text("# external-main\n" + original)
    step(press("tab-config") + enabled("config-default")
         + 'await app.waitUntil(()=>app.texts().join("").includes("external-main"))\n')
    backup.write_text("# latest-default\n" + original)
    step(press("config-default") + 'await app.waitUntil(()=>app.texts().join("").includes("latest-default"))\n'
         + shot("draft") + press("tab-service") + press("tab-config") + enabled("config-save")
         + 'await app.waitUntil(()=>app.texts().join("").includes("latest-default"))\n')
    assert config.read_text() == "# external-main\n" + original
    stamp = backup.stat().st_mtime_ns
    step(press("config-save") + wait("notice-success") + press("notice-close") + press("tab-service"))
    assert config.read_text() == backup.read_text() == "# latest-default\n" + original
    assert stamp == backup.stat().st_mtime_ns
    backup.unlink()
    step(press("tab-config") + enabled("config-export") + 'await app.wait(400)\n'
         + 'expect(app.enabled("id:config-default")).toBe(false)\n' + shot("missing-copy") + press("tab-service"))
    assert not backup.exists()
    backup.write_text("# preserved-copy\n")
    step(press("tab-config") + enabled("config-default"))
    config.unlink()
    step(press("config-default") + 'await app.waitUntil(()=>app.texts().join("").includes("preserved-copy"))\n'
         + shot("passive-default"))
    assert not config.exists() and backup.read_text() == "# preserved-copy\n"
    print("initialization, clean reopen, dirty draft, fresh copy, save, missing and passive defaults passed")


def brew(step):
    formula = "dunglas/frankenphp/frankenphp" if args.frankenphp else "homebrew/core/caddy"
    target = "change-brew-" + (quote(formula, safe="") if args.frankenphp else "caddy")
    marker = manager / ("brew-" + engine)
    calls = manager / "calls"
    step(enter + press("tab-versions") + press("tab-brew") + wait(target)
         + f'expect(app.count("id:tab-port")).toBe({0 if args.frankenphp else 1})\n' + shot("brew"))
    if args.mode == "upgrade":
        assert "info --json --formula " + engine in calls.read_text()
        key = target.removeprefix("change-brew-")
        step(press("upgrade-brew-" + key) + wait("brew-upgrade-confirm") + shot("preview")
             + press("brew-upgrade-cancel") + wait("cleanup-brew-" + key)
             + press("cleanup-brew-" + key) + wait("brew-cleanup-confirm") + press("brew-cleanup-cancel"))
        assert not (manager/"mutations").exists()
        print("upgrade and cleanup cancelled, zero mutations",flush=True)
        return
    assert "brew info --json --formula " + engine in calls.read_text()
    # The inline install does not ask again. Require the isolated provider's
    # synthetic release on this row before touching any install control.
    done = 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:18000})\n'
    step('expect(app.texts().includes("1.991.27")).toBe(true)\n' + press(target) + wait("brew-task-terminal")
         + press("tab-service") + press("tab-versions") + wait("brew-task-terminal") + shot("brew-reattached"))
    (manager/"pause").unlink()
    step(done + press("brew-task-end") + wait(target))
    assert marker.exists()
    assert "brew install --formula --verbose " + formula in calls.read_text()
    step('app.onDialog(()=>"Cancel")\n' + press(target) + 'await app.wait(500)\n')
    assert marker.exists() and "brew uninstall" not in calls.read_text()
    expected = str(manager / "brew") + " uninstall --formula --verbose " + formula
    step('app.onDialog(d=>JSON.stringify(d).includes('+json.dumps(expected)+')?"Confirm":"Cancel")\n'
         + press(target) + done + press("brew-task-end") + wait(target))
    assert not marker.exists()
    assert "brew uninstall --formula --verbose " + formula in calls.read_text()
    print("fixture brew install, reattach, cancel removal, uninstall, refresh",flush=True)


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("mode", choices=["defaults","pair","commands","logs","reveal","files","brew","upgrade","port","dark"])
parser.add_argument("shots",type=Path)
parser.add_argument("--frankenphp", type=Path, help="Run shared Caddyfile, Homebrew or command checks with a FrankenPHP binary")
args = parser.parse_args()
engine = "frankenphp" if args.frankenphp else "caddy"
if args.frankenphp:
    if args.mode not in ("files", "reveal", "commands", "dark", "brew", "upgrade", "defaults"):
        parser.error("Unsupported FrankenPHP mode")
    enter = enter.replace("caddy", engine)
shots = args.shots.resolve()
shots.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(prefix="caddy-ui-",dir="/tmp") as tmp:
    base = Path(tmp).resolve()
    home = base/"app"
    owner = home/engine
    home.mkdir()
    show_node_navigation(home)
    visibility = home/"module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update({engine: True, "node": False})
    visibility.write_text(json.dumps(flags))
    dark = args.mode == "dark"
    (home/"settings.json").write_text(json.dumps(dict(locale="zh-CN" if dark else "en",
        theme="dark" if dark else "light",accent="#409eff",
        editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))))
    env = application_environment(base,base/"fnm",base/"nvm")
    env.update(HOME=str(base),ZDOTDIR=str(base))
    if args.mode in ("brew","upgrade","port"):
        manager = base/"managers"
        manager.mkdir()
        (manager/"isolated-test").touch()
        (manager/"Cellar").mkdir()
        program = manager / ("port" if args.mode == "port" else "brew")
        fixture = Path(__file__).resolve().parents[1]/"fixtures/server-catalog/manager.py"
        if args.mode == "port":
            description = "Fast, multi-platform web server with automatic HTTPS"
            rows = {"caddy": ("2.991.27", description), "caddy9": ("9.0", description),
                    "caddy8": ("8.0", "unrelated package")}
            program.write_text(fixture.read_text()
                               .replace("ports = {", "ports = {**" + repr(rows) + ", ")
                               .replace('version, "server", description',
                                        'version, "server" if name == "caddy9" else "www", description'))
        elif args.mode == "brew":
            (manager/"pause").touch()
            if args.frankenphp:
                (manager/"franken-tapped").touch()
                program.write_text(fixture.read_text().replace('"dunglas/frankenphp/frankenphp": "1.12.2"', '"dunglas/frankenphp/frankenphp": "1.991.27"'))
            else:
                program.write_text(fixture.read_text().replace('formulae = {', 'formulae = {"caddy":"1.991.27", '))
        else:
            (manager/"upgrade-test").write_text("fail")
            tap = "dunglas/frankenphp" if args.frankenphp else "homebrew/core"
            for version in (["1.9.1", "1.10.1"] if args.frankenphp else ["2.8.4","2.11.2"]):
                keg=manager/"Cellar"/engine/version
                keg.mkdir(parents=True)
                (keg/"INSTALL_RECEIPT.json").write_text(json.dumps(dict(source=dict(tap=tap))))
            source = fixture.with_name("upgrade.py").read_text().replace("composer", engine).replace("2.8.7", "1.991.27")
            if args.frankenphp:
                source = source.replace("homebrew/core/frankenphp", tap + "/" + engine)
                source = source.replace('full_name="frankenphp", tap="homebrew/core"', f'full_name=name, tap="{tap}"')
                source = source.replace('elif args == ["--prefix"]:', 'elif args == ["tap"]:\n    print("dunglas/frankenphp")\nelif args == ["--prefix"]:')
            program.write_text(source)
        program.chmod(0o700)
        env["PATH"] = str(manager) + os.pathsep + env["PATH"]
        assert shutil.which(program.name,path=env["PATH"])==str(program)
    else:
        binary = (args.frankenphp or Path.home() / "Library/PhpWebStudy/env/caddy/caddy").resolve(strict=True)
        owner.mkdir()
        (owner/"initialized").touch()
        (owner/"preferences.json").write_text(json.dumps(dict(selected=str(base/"gone"),notes={},dirs=[str(binary.parent)])))
    if args.mode == "defaults" and not args.frankenphp:
        env["PATH"] = os.environ["PATH"]
        visible = shutil.which("caddy")
        assert visible
    with live_window("App.tsx", home, env=env, startup_timeout=300, reject_log=frozen,
                     background=args.mode not in ("logs","files","reveal")) as step:
        if args.mode in ("logs","files","reveal"):
            files(step,base,owner,shot,args.mode)
        elif args.mode in ("brew","upgrade"):
            brew(step)
        elif args.mode == "port":
            step(enter + press("tab-versions") + press("tab-port") + wait("change-port-caddy")
                 + 'expect(app.texts().includes("2.991.27")).toBe(true)\n'
                 + 'expect(app.count("id:change-port-caddy9")).toBe(0)\n'
                 + 'expect(app.count("id:change-port-caddy8")).toBe(0)\n' + shot("port"))
            calls = manager / "calls"
            assert "port search" in calls.read_text() and "port installed" not in calls.read_text()
            step('app.onDialog(()=>"Cancel")\n' + press("change-port-caddy") + 'await app.wait(700)')
            print(calls.read_text())
            assert "port install " not in calls.read_text()
        elif args.mode == "defaults" and args.frankenphp:
            franken_defaults(step)
        elif args.mode == "defaults":
            config = owner / "Caddyfile"
            backup = owner / "Caddyfile.default"
            step(enter + wait("select-" + quote(str(Path(visible).resolve()), safe="")) + shot("host-path"))
            assert not config.exists() and not backup.exists()
            step(press("tab-config") + enabled("config-default") + shot("first-open"))
            subprocess.run(["node", Path(__file__).resolve().parents[1] / "parity/caddy-default.cjs", home], check=True)
            original = config.read_bytes()
            before = config.stat().st_mtime_ns
            step(press("config-save") + 'await app.wait(500)\n')
            assert config.stat().st_mtime_ns == before
            fresh = b"# edited after opening\n" + original
            backup.write_bytes(fresh)
            stamp = backup.stat().st_mtime_ns
            step(press("config-default") + 'await app.wait(500)\n' + shot("default-draft"))
            assert config.read_bytes() == original
            step(press("config-save") + 'await app.waitUntil(()=>app.texts().some(v=>v.startsWith("Saved")))\n')
            assert config.read_bytes() == backup.read_bytes() == fresh and backup.stat().st_mtime_ns == stamp
            print("host PATH", visible, "unchanged save skipped, click read fresh default, only main saved")
            step(press("notice-close") + press("tab-service"))
            backup.unlink()
            step(press("tab-config") + enabled("config-export") + 'await app.wait(500)\n'
                 + 'expect(app.enabled("id:config-default")).toBe(false)\n' + shot("missing-copy"))
            assert config.read_bytes() == fresh and not backup.exists()
            print("existing main retained, missing default disabled")
        elif args.mode == "pair":
            (owner/"Caddyfile").write_text("http://127.0.0.1:18180 {\n    respond Caddy\n}\n")
            (owner/"Caddyfile.default").write_bytes((owner/"Caddyfile").read_bytes())
            (owner/"caddy.log").write_text("Caddy access log\n")
            step(enter + press("tab-config") + wait(engine + "-config-editor") + enabled("config-default") +
                 shot("Caddyfile") + press("tab-logs") + enabled("log-clear") +
                 'await app.waitUntil(()=>app.texts().join("").includes("Caddy access log"))\n' + shot("caddy.log"))
        elif args.mode == "commands":
            commands(step)
        else:
            key = quote(str(binary),safe="")
            step(enter + wait("select-"+key) + 'await app.setViewport(800,600)\n' +
                 f'await app.waitUntil(()=>app.accessibility("id:select-{key}")?.selected===true)\n' +
                 shot("dark-service") + press("tab-config") + wait(engine + "-config-editor") +
                 shot("dark-config") + press("tab-logs") + shot("dark-log"))
