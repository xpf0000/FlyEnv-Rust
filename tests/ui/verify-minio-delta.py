"""MinIO AppKit cold install, direct row control, error and common settings."""
import argparse
import re
import json
from pathlib import Path
import socket
import signal
import shlex
import os
import shutil
import subprocess
import tempfile
import time
from urllib.parse import quote

from mailpit_window import enter, frozen
enter = enter.replace("mailpit", "minio")
from migration_probes import download_frames, no_service_footer, top_error
from native_window import live_window
from node_window import application_environment, show_node_navigation


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:20000}})\n'


def press(id):
    return wait(id) + f'await app.press("id:{id}")\n'


def shot(name):
    return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(shots/(name+".png")))})\n'


def selected(name):
    return f'await app.waitUntil(()=>app.accessibility("id:tab-{name}")?.selected===true)\n'


def install(step):
    button = "package-" + args.version
    package = owner / "packages" / ("minio-" + args.version)
    step(enter + wait("tab-static") + selected("versions") + wait("tab-brew")
         + 'expect(app.count("id:tab-port")).toBe(0)\n' + wait(button) + shot("catalog"))
    step(press(button) + 'await app.waitUntil(()=>app.texts().includes("下载中 0 B"))\n'
         + press("tab-service") + press("tab-versions") + press(button)
         + 'await app.waitUntil(()=>app.texts().includes("已取消"),{timeout:15000})\n' + shot("cancelled"))
    assert not package.exists()
    print("cancelled across tabs, no publication", flush=True)
    step(press(button) + download_frames(shots))
    receipt = package / ".flyenv-install.json"
    deadline = time.monotonic()+120
    while not receipt.exists() and time.monotonic()<deadline:
        time.sleep(.15)
    assert receipt.exists()
    print("published", json.loads(receipt.read_text())["sha256"], flush=True)
    step(shot("installed") + press(button) + press("version-delete-force") + press("version-delete-back")
         + press("version-delete-cancel"))
    assert receipt.exists()
    step(press(button) + press("version-delete-force") + wait("version-delete-input")
         + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
         + press("version-delete-confirm") + shot("removed"))
    assert not package.exists()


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
                      .replace("tray-service-mongodb", "tray-service-minio"))
    step('const main=app.window("main")\nawait main.pressClose()\nawait app.waitUntil(()=>main.state()?.visible===false)')
    subprocess.run(["swift", helper, host], check=True, timeout=40)
    for _ in range(120):
        if all(not listener(port) for port in ports):
            print("tray stopped", pid, ports, flush=True)
            return
        time.sleep(.1)
    raise AssertionError("MinIO still listening after Tray stop")



def listener(port):
    result = subprocess.run(["/usr/sbin/lsof","-a","-tiTCP:"+str(port),"-sTCP:LISTEN"],text=True,capture_output=True)
    return result.stdout.strip()


def consumer(step, ports):
    key = quote(str(binary), safe="")
    step(enter + wait("service-start-"+key))
    if args.mode == "group":
        step('await app.scroll("id:sidebar",-5000)\nawait app.wait(350)\n'
             + press("nav-startup-group") + press("group-add") + wait("group-name")
             + 'await app.type("id:group-name","Mail")\n' + press("group-next") + press("group-module-minio")
             + press("group-candidate-minio-" + key) + press("group-next") + press("group-save") + 'await app.wait(600)')
        [group] = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"]
        step(press("group-run-" + group["id"]) + 'await app.waitFor("text:Started",{timeout:20000})\n' + shot("group"))
        step(enter + shot("group-back"))
        step(wait("minio-console"))
    else:
        step(press("switch-minio") + wait("minio-console"))
    pid = listener(ports[0])
    assert pid.isdecimal() and pid == listener(ports[1])
    assert binary.name in subprocess.check_output(["ps","-p",pid,"-o","command="],text=True)
    print(args.mode, pid, ports, flush=True)
    if args.mode == "group":
        step(press("switch-minio") + wait("service-start-"+key))
        assert not any(map(listener,ports))
    else:
        tray_stop(step,base,ports,pid)


def commands(step):
    key=quote(str(binary),safe="")
    step(enter+wait("select-"+key))
    step(f'await app.hover("id:note-cell-{key}")\n' + press("note-" + key) + wait("edit-note-" + key)
         + f'await app.type("id:edit-note-{key}","Local")\nawait app.keyboard.press("enter")\nawait app.wait(700)')
    assert "Local" in (home / "minio/preferences.json").read_text()
    step('app.onDialog(()=>"Confirm")\n' + press("environment-" + key) + 'await app.wait(1500)')
    managed = home / "command-env"
    assert (managed / "env/minio").resolve(strict=True) == binary.parent
    step(f'await app.hover("id:details-{key}")\n' + wait("command-alias-" + key)
         + f'expect(app.layout("id:command-path-{key}").y < app.layout("id:command-alias-{key}").y).toBe(true)\n'
         + shot("menu") + press("command-alias-" + key) + press("alias-add")
         + 'await app.type("id:alias-name","miolocal")\n' + press("alias-save")
         + 'await app.waitUntil(()=>!app.count("id:alias-editor"))\n' + shot("alias"))
    profiles = managed / "profiles"
    assert "FlyEnv managed commands" in (profiles / ".zshrc").read_text()
    result = subprocess.check_output(
        ["/bin/zsh", "-lic", "whence -p minio; whence -p miolocal; miolocal --version"],
        cwd=home, env={"HOME": str(home), "ZDOTDIR": str(profiles),
                       "PATH": "/usr/bin:/bin"}, text=True, timeout=25)
    selected, alias, *banner = result.strip().splitlines()
    assert Path(selected).resolve(strict=True) == binary
    assert Path(alias) == managed / "alias/miolocal"
    assert "RELEASE." in " ".join(banner)
    print("private login, PATH and alias matched")


def enabled(key):
    return wait(key) + f'await app.waitUntil(()=>app.enabled("id:{key}"))\n'


def files(step, base, instance, shot, mode):
    if mode != "picker":
        step(enter + press("tab-config") + wait("minio-config-editor"))
    config = instance / "minio.conf"
    version = subprocess.check_output([binary, "--version"], text=True).split()[2]
    log = instance / f"minio-{version}-start-error.log"
    if mode == "logs":
        log.write_text("old file\n")
        log.chmod(0o600)
        step(press("tab-logs") + wait("minio-log") + 'await app.wait(500)')
        old = log.with_suffix(".old")
        log.rename(old)
        log.write_text("rotated-日志\n")
        log.chmod(0o600)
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
              .replace("qd-delta-", "minio-ui-").replace("Input.yaml", "Input.conf")
              .replace("Qdrant-Export", "Minio-Export")
              .replace("old copy/config/config.yaml", str(config.relative_to(base)))
              .replace("app/qdrant/qdrant-1.18.3-start-out.log", str(log.relative_to(base))))
    # Keep the verifier restricted to this process, directory and expected filenames.
    anchor = 'guard AXUIElementPerformAction(cancel, "AXPress" as CFString)'
    assert source.count(anchor) == 1
    source = (source.replace('case "cancel-open-panel" where file.lastPathComponent == "Input.conf",',
                             'case "cancel-open-panel" where file.lastPathComponent == "Input.conf", '
                             '"export-minio-Cancel" where file.lastPathComponent == "Minio-Export", '
                             '"export-minio-Replace" where file.lastPathComponent == "Minio-Export",')
              .replace(anchor, """
        if ProcessInfo.processInfo.environment["MINIO_CHECK_FOLDER"] == "1" {
            let root = URL(fileURLWithPath: identifier).deletingLastPathComponent()
            let folder = action == "cancel-save-panel" ? root.appendingPathComponent("Minio-Export") : root
            guard waitFor({ panelShowsFolder(panel, folder) }) else { exit(42) }
            print("Reopened in", folder.lastPathComponent)
        }
        """ + anchor)
              .replace('let identifier = base64Picker ?', 'let identifier = action.hasPrefix("export-minio-") ? String(action.dropFirst("export-minio-".count)) : base64Picker ?')
              .replace('"nginx-custom.conf"', '"minio-custom.conf"')
              .replace('if action == "decide-config-overwrite"', """
if action.hasPrefix("export-minio-") && qdrantFixture != nil {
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
    source = source.replace("flyenv-postgresql-goal-","minio-ui-")
    swift.write_text(source)
    subprocess.run(["swiftc", swift, "-o", driver], check=True)
    drive = [driver, host_pid(), "nsh-app-flyenv-native-macos-host"]
    if mode == "picker":
        folder = base/"FlyEnv-Positive-Storage"
        folder.mkdir()
        step(enter+press("minio-change-directory"))
        for decision in ("Cancel","Confirm"):
            from concurrent.futures import ThreadPoolExecutor
            with ThreadPoolExecutor(1) as pool:
                panel = pool.submit(subprocess.run,drive+["choose-private-folder",folder],check=True,timeout=100)
                step('app.onDialog(()=>"'+decision+'")\n'
                     +press("minio-choose")
                     +'await app.wait(22500)\nawait app.wait(600)')
                panel.result()
            if decision == "Cancel":
                assert not (instance/"storage.json").exists() and not list(folder.iterdir())
        assert json.loads((instance/"storage.json").read_text())["locations"][str(binary)]==str(folder)
        row = quote(str(binary),safe="")
        step(press("service-start-"+row)+wait("minio-console"))
        pid=listener(ports[0])
        assert pid and listener(ports[1])==pid and (folder/".minio.sys/format.json").is_file()
        step(press("service-stop-"+row)+wait("service-start-"+row))
        print("System picker cancel, confirm, owned start and stop",pid)
        return
    if mode in ("logs", "reveal"):
        path, tab = (log, "logs") if mode == "logs" else (config, "config")
        (path.parent / ("FlyEnv-Finder-Witness-" + base.name)).touch()
        step(press("tab-" + tab) + enabled("log-reveal" if tab == "logs" else "config-reveal"))
        subprocess.run(drive + ["verify-finder-selection", path], check=True, timeout=75)
        return
    original = config.read_bytes()
    incoming = base / "Input.conf"
    imported = re.sub(rb"(?m)^(MINIO_ROOT_(?:USER|PASSWORD)=).*$", rb"\1other-test-value", original)
    assert imported != original
    incoming.write_bytes(b"# imported\n" + imported)
    dest = base / "Minio-Export"
    dest.mkdir()
    for action, panel, path in [("import", "open", incoming), ("export", "save", dest)]:
        for _ in range(2):
            step(press("config-" + action))
            subprocess.run(drive + ["cancel-" + panel + "-panel", incoming], check=True, timeout=55)
            step('await app.wait(500)')
            assert config.read_bytes() == original and not list(dest.iterdir())
        step(press("config-" + action))
        subprocess.run(drive + [action + "-private-config", path], check=True, timeout=150)
        step(enabled("config-save"))
        step(press("config-" + action))
        subprocess.run(drive + ["cancel-" + panel + "-panel", incoming], check=True, timeout=90,
                       env=dict(os.environ, MINIO_CHECK_FOLDER="1"))
        step('await app.wait(500)')
    [exported] = dest.iterdir()
    redacted = re.sub(rb"(?m)^(MINIO_ROOT_(?:USER|PASSWORD)=).*$", rb"\1<stored-credential>", incoming.read_bytes())
    assert exported.read_bytes() == redacted != incoming.read_bytes()
    assert incoming.read_bytes() == b"# imported\n" + imported
    assert config.read_bytes() == original
    assert exported.name == "minio-custom.conf"
    exported.write_bytes(b"protected")
    for decision in ("Cancel", "Replace"):
        step(press("config-export"))
        subprocess.run(drive + ["export-minio-" + decision, dest], check=True, timeout=90)
        if decision == "Cancel":
            subprocess.run(drive + ["cancel-save-panel", incoming], check=True, timeout=55)
        step('await app.wait(500)')
        assert exported.read_bytes() == (b"protected" if decision == "Cancel" else redacted)
        assert config.read_bytes() == original
    step(press("config-save") + 'await app.wait(750)')
    assert config.read_bytes() == b"# imported\n" + original


def brew(step):
    target = "change-brew-minio"
    marker = manager / "brew-minio"
    calls = manager / "calls"
    step(enter + press("tab-versions") + press("tab-brew") + wait(target)
         + 'expect(app.count("id:tab-port")).toBe(0)\n' + shot("brew"))
    if args.mode == "upgrade":
        assert "info --json --formula minio" in calls.read_text()
        step(press("upgrade-brew-minio") + wait("brew-upgrade-confirm") + shot("preview")
             + press("brew-upgrade-cancel") + wait("cleanup-brew-minio")
             + press("cleanup-brew-minio") + wait("brew-cleanup-confirm") + press("brew-cleanup-cancel"))
        assert not (manager/"mutations").exists()
        print("upgrade and cleanup cancelled, zero mutations",flush=True)
        return
    assert "brew info --json --formula minio" in calls.read_text()
    # The inline install does not ask again. Require the isolated provider's
    # synthetic release on this row before touching any install control.
    done = 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:18000})\n'
    step('expect(app.texts().includes("1.991.27")).toBe(true)\n' + press(target) + wait("brew-task-terminal")
         + press("tab-service") + press("tab-versions") + wait("brew-task-terminal") + shot("brew-reattached"))
    (manager/"pause").unlink()
    step(done + press("brew-task-end") + wait(target))
    assert marker.exists()
    assert "brew install --formula --verbose homebrew/core/minio" in calls.read_text()
    step('app.onDialog(()=>"Cancel")\n' + press(target) + 'await app.wait(500)\n')
    assert marker.exists() and "brew uninstall" not in calls.read_text()
    expected = str(manager / "brew") + " uninstall --formula --verbose homebrew/core/minio"
    step('app.onDialog(d=>JSON.stringify(d).includes('+json.dumps(expected)+')?"Confirm":"Cancel")\n'
         + press(target) + done + press("brew-task-end") + wait(target))
    assert not marker.exists()
    assert "brew uninstall --formula --verbose homebrew/core/minio" in calls.read_text()
    print("fixture brew install, reattach, cancel removal, uninstall, refresh",flush=True)


def unexpected(step, ports):
    key = quote(str(binary),safe="")
    start = "service-start-"+key
    step(enter + press(start) + f'expect(app.enabled("id:{start}")).toBe(false)\n'
         + shot("starting-service") + wait("minio-console"))
    pid = listener(ports[0])
    assert pid.isdecimal() and pid == listener(ports[1])
    work = next((owner/"runtime").glob("server-*/launched.pid"))
    assert work.read_text().strip() == pid
    os.kill(int(pid),signal.SIGTERM)
    step(top_error("MinIO",window_width=1200) + shot("exited") + press("message-close")
         + 'await app.wait(3000)\nexpect(app.count("id:message-error")).toBe(0)\n'
         + press(start) + wait("minio-console"))
    new = listener(ports[0])
    assert new.isdecimal() and new != pid and new == listener(ports[1])
    step(press("service-stop-"+key) + wait(start))
    print("unexpected exit and restart",pid,new,flush=True)


def direct(step, web):
    key = quote(str(binary),safe="")
    start, stop = "service-start-"+key, "service-stop-"+key
    step(enter + wait(start) + selected("service") + no_service_footer("Stopped") + shot("direct"))
    assert json.loads((owner/"preferences.json").read_text())["selected"] == str(binary)
    step(press(start) + top_error(str(web.getsockname()[1]), window_width=1200) + shot("error")
         + press("message-close") + wait(start))
    step(press(start) + top_error(str(web.getsockname()[1])) + 'await app.wait(6500)\n'
         + 'expect(app.count("id:message-error")).toBe(0)\n')
    web.close()
    step(press(start) + wait(stop) + wait("minio-console") + shot("running") + press(stop) + wait(start))
    print("occupied twice, manual and automatic dismissal, direct retry and stop", flush=True)


def frames(step):
    key = quote(str(binary),safe="")
    step(enter + wait("select-"+key) + selected("service") + 'await app.setViewport(800,800)\n'
         + wait("service-table-scroll") + shot("compact")
         + 'const x = id=>app.layout("id:service-"+id+"-heading").x\n'
         + 'const a=x("actions"), c=x("controls"), offset=x("alias")\n'
         + 'await app.scroll("id:service-table-scroll",300)\n'
         + 'await app.waitUntil(()=>x("alias") < offset-20)\n'
         + 'expect(Math.abs(x("actions")-a)).toBeLessThan(2)\n'
         + 'expect(Math.abs(x("controls")-c)).toBeLessThan(2)\n'
         + shot("scroll") + press("details-"+key) + wait("service-close-detail")
         + shot("detail") + press("service-close-detail") + 'await app.setViewport(1440,800)\n'
         + shot("wide") + press("sidebar-fold") + shot("folded") + press("sidebar-fold"))
    print("800 scroll, details and back, 1440 fold")



def common(step):
    step(enter + press("tab-config") + wait("minio-config-editor") + press("tab-common")
         + wait("common-MINIO_CONSOLE_ADDRESS") + shot("common")
         + 'await app.setViewport(1500,800)\n' + shot("common-wide")
         + 'await app.setViewport(800,800)\n' + shot("common-small")
         + 'await app.setViewport(1200,800)\n')
    config = owner/"minio.conf"
    prior = config.read_text()
    step('await app.paste("id:common-MINIO_CONSOLE_ADDRESS",{text:"5"})\nawait app.keyboard.press("mod+a")\n'
         'await app.paste("id:common-MINIO_CONSOLE_ADDRESS",{text:":19017"})\n' + press("config-save")
         + press("notice-close") + press("tab-code"))
    assert config.read_text() == prior.replace("127.0.0.1:9001", '":19017"')
    before = config.stat().st_mtime_ns
    step(press("config-save") + 'await app.wait(500)')
    assert config.stat().st_mtime_ns == before
    print("Common immediate save and unchanged mtime")


def handoff(step):
    key = quote(str(binary),safe="")
    step(enter+press("service-start-"+key)+wait("minio-console"))
    pid = listener(ports[1])
    assert pid.isdecimal() and listener(ports[0])==pid
    if args.mode == "handoff":
        cfg = (owner/"minio.conf").read_text().splitlines()
        for button, name in [("username","MINIO_ROOT_USER"),("password","MINIO_ROOT_PASSWORD")]:
            step(press("minio-copy-"+button)+press("notice-close"))
            try:
                assert subprocess.check_output(["pbpaste"],text=True)==next(row.partition("=")[2] for row in cfg if row.startswith(name+"="))
            finally:
                subprocess.run(["pbcopy"],input=b"",check=True)
        print("Both clipboard values matched current PID",pid,flush=True)
    else:
        # Chrome may release the connection before lsof samples it. Verify the
        # actual login tab in the default browser alongside this test.
        print("Check browser login tab for PID", pid, "on", ports[1], flush=True)
        step(press("minio-console")+'await app.wait(1200)\n'+shot("web-click"))
    step(press("service-stop-"+key)+wait("service-start-"+key))


parser = argparse.ArgumentParser()
parser.add_argument("mode", choices=["picker","web","files","logs","reveal","handoff","upgrade","exit","brew","commands","group","tray","install", "frames", "common", "direct"])
parser.add_argument("shots",type=Path)
parser.add_argument("--bin",type=Path)
parser.add_argument("--version",default="20260804000000.0.0")
args = parser.parse_args()
shots = args.shots.resolve()
shots.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(prefix="minio-ui-",dir="/tmp") as tmp, socket.socket() as web:
    base = Path(tmp).resolve()
    home = base/"app"
    owner = home/"minio"
    home.mkdir()
    show_node_navigation(home)
    visibility = home/"module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update(minio=True,node=False)
    flags["showItem"]["startup-group"] = True
    if args.mode == "tray":
        # Keep the target on the first page of the real tray, outside its overflow.
        inventory = Path(__file__).resolve().parents[2]/"docs/v1/INVENTORY.json"
        for item in json.loads(inventory.read_text())["entries"]:
            if item["id"].startswith("module.") and item["id"] != "module.minio":
                flags["showItem"][item["id"].split(".",1)[1]] = False
    visibility.write_text(json.dumps(flags))
    dark = args.mode in ("install","frames")
    (home/"settings.json").write_text(json.dumps(dict(locale="zh-CN" if dark else "en",
        theme="dark" if dark else "light",accent="#409eff")))
    env = application_environment(base,base/"fnm",base/"nvm")
    env.update(HOME=str(base),ZDOTDIR=str(base))
    if args.mode in ("brew","upgrade"):
        manager = base/"managers"
        manager.mkdir()
        (manager/"isolated-test").touch()
        (manager/"Cellar").mkdir()
        program = manager / "brew"
        fixture = Path(__file__).resolve().parents[1]/"fixtures/server-catalog/manager.py"
        if args.mode == "brew":
            (manager/"pause").touch()
            program.write_text(fixture.read_text().replace('formulae = {', 'formulae = {"minio":"1.991.27", '))
        else:
            (manager/"upgrade-test").write_text("fail")
            for version in ["1.30.0","1.31.2"]:
                keg=manager/"Cellar/minio"/version
                keg.mkdir(parents=True)
                (keg/"INSTALL_RECEIPT.json").write_text(json.dumps(dict(source=dict(tap="homebrew/core"))))
            program.write_text(fixture.with_name("upgrade.py").read_text().replace("composer","minio").replace("2.8.7","1.991.27"))
        program.chmod(0o700)
        env["PATH"] = str(manager) + os.pathsep + env["PATH"]
        assert shutil.which("brew",path=env["PATH"])==str(program)
    if args.mode not in ("install","brew","upgrade"):
        binary = args.bin.resolve(strict=True)
        if args.mode == "exit":
            real = binary
            binary = base/"delayed"/"minio"
            binary.parent.mkdir()
            binary.write_text('#!/bin/sh\nif [ "$1" != --version ]; then sleep 2; fi\nexec '+shlex.quote(str(real))+' "$@"\n')
            binary.chmod(0o700)
        owner.mkdir()
        (owner/"initialized").touch()
        (owner/"preferences.json").write_text(json.dumps(dict(selected=str(base/"gone"),notes={},dirs=[str(binary.parent)])))
    if args.mode in ("direct","group","tray","exit","handoff","web","picker"):
        web.bind(("127.0.0.1",0))
        web.listen()
        with socket.socket() as smtp:
            smtp.bind(("127.0.0.1",0))
            ports = (web.getsockname()[1],smtp.getsockname()[1])
            config = owner/"minio.conf"
        import secrets
        config.write_text(f"MINIO_ADDRESS=127.0.0.1:{ports[0]}\nMINIO_CONSOLE_ADDRESS=127.0.0.1:{ports[1]}\n"
                          f"MINIO_ROOT_USER={secrets.token_hex(10)}\nMINIO_ROOT_PASSWORD={secrets.token_hex(22)}\n")
        config.chmod(0o600)
        if args.mode!="direct":
            web.close()
    with live_window("App.tsx",home,env=env,startup_timeout=900,reject_log=frozen,background=args.mode not in ("tray","logs","files","reveal","picker","web")) as step:
        if args.mode == "exit":
            unexpected(step,ports)
        elif args.mode in ("group","tray"):
            consumer(step,ports)
        elif args.mode in ("brew","upgrade"):
            brew(step)
        elif args.mode in ("logs","files","reveal","picker"):
            files(step,base,owner,shot,args.mode)
        elif args.mode == "direct":
            direct(step,web)
        else:
            {"web":handoff,"handoff":handoff,"install":install,"common":common,"frames":frames,"commands":commands}[args.mode](step)
