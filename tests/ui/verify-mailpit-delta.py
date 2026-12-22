"""Mailpit AppKit cold install, direct row control, error and common settings."""
import argparse
import hashlib
import smtplib
import sqlite3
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

from mailpit_window import enter, frozen, paired_clients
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
    package = owner / "packages" / ("mailpit-" + args.version)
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


def recovery(step):
    version = "mailpit-" + args.version
    archive = owner/"cache"/(version+".tar.gz")
    package = owner/"packages"/version
    receipt = package/".flyenv-install.json"
    button = "package-"+args.version
    step(enter + press(button))
    deadline = time.monotonic()+120
    while not receipt.exists() and time.monotonic()<deadline:
        time.sleep(.25)
    assert hashlib.sha256(archive.read_bytes()).hexdigest()==json.loads(receipt.read_text())["sha256"]
    print("cache repaired",archive.stat().st_size,flush=True)
    key = "poc-"+args.version
    step(press("tab-service")+press("service-start-"+key)+wait("mailpit-open-inbox"))
    pid = listener(ports[0])
    assert pid.isdecimal() and pid==listener(ports[1])
    print("running",pid,ports,flush=True)
    host = host_pid()

    def connections(before=()):
        result = subprocess.run(["/usr/sbin/lsof", "-nP", "-iTCP:"+str(ports[0]), "-sTCP:ESTABLISHED"],
                                text=True, capture_output=True, timeout=5)
        if result.returncode != 0 and (result.returncode != 1 or result.stderr):
            result.check_returncode()
        return paired_clients(result.stdout, pid, ports[0], host, before=before)

    before = connections()
    step(press("mailpit-open-inbox"))
    for _ in range(30):
        new = connections(before)
        if new:
            break
        time.sleep(.4)
    assert new, "No new external client paired with the running Mailpit Web listener"
    print("inbox client PID, command and peer", sorted(new), flush=True)
    with smtplib.SMTP("127.0.0.1",ports[1],timeout=6) as smtp:
        smtp.sendmail("a@example.invalid","b@example.invalid","Subject: preserve-on-remove\r\n\r\nhello")
    step(press("tab-versions")+press(button)+press("version-delete-cancel"))
    assert receipt.exists() and listener(ports[0])==pid==listener(ports[1])
    step(press(button)+press("version-delete-force")+wait("version-delete-input")
         + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
         + press("version-delete-confirm") + 'await app.wait(1500)\n'+shot("running-removal"))
    assert not package.exists() and not any(map(listener,ports))
    with sqlite3.connect((owner/"data/inbox.sqlite").as_uri()+"?mode=ro",uri=True) as db:
        assert db.execute("select count(*) from mailbox").fetchone()==(1,)
    print("cancel kept PID, removal retained message",flush=True)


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
                      .replace("tray-service-mongodb", "tray-service-mailpit"))
    step('const main=app.window("main")\nawait main.pressClose()\nawait app.waitUntil(()=>main.state()?.visible===false)')
    subprocess.run(["swift", helper, host], check=True, timeout=40)
    for _ in range(120):
        if all(not listener(port) for port in ports):
            print("tray stopped", pid, ports, flush=True)
            return
        time.sleep(.1)
    raise AssertionError("Mailpit still listening after Tray stop")



def listener(port):
    result = subprocess.run(["/usr/sbin/lsof","-a","-tiTCP:"+str(port),"-sTCP:LISTEN"],text=True,capture_output=True)
    return result.stdout.strip()


def consumer(step, ports):
    key = quote(str(binary), safe="")
    step(enter + wait("service-start-"+key))
    if args.mode == "group":
        step('await app.scroll("id:sidebar",-5000)\nawait app.wait(350)\n'
             + press("nav-startup-group") + press("group-add") + wait("group-name")
             + 'await app.type("id:group-name","Mail")\n' + press("group-next") + press("group-module-mailpit")
             + press("group-candidate-mailpit-" + key) + press("group-next") + press("group-save") + 'await app.wait(600)')
        [group] = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"]
        step(press("group-run-" + group["id"]) + 'await app.waitFor("text:Started",{timeout:20000})\n' + shot("group"))
        step(enter + wait("mailpit-open-inbox"))
    else:
        step(press("switch-mailpit") + wait("mailpit-open-inbox"))
    pid = listener(ports[0])
    assert pid.isdecimal() and pid == listener(ports[1])
    assert binary.name in subprocess.check_output(["ps","-p",pid,"-o","command="],text=True)
    print(args.mode, pid, ports, flush=True)
    if args.mode == "group":
        step(press("switch-mailpit") + wait("service-start-"+key))
        assert not any(map(listener,ports))
    else:
        tray_stop(step,base,ports,pid)


def commands(step):
    key=quote(str(binary),safe="")
    step(enter+wait("select-"+key))
    step(f'await app.hover("id:note-cell-{key}")\n' + press("note-" + key) + wait("edit-note-" + key)
         + f'await app.type("id:edit-note-{key}","Local")\nawait app.keyboard.press("enter")\nawait app.wait(700)')
    assert "Local" in (home / "mailpit/preferences.json").read_text()
    step('app.onDialog(()=>"Confirm")\n' + press("environment-" + key) + 'await app.wait(1500)')
    managed = home / "command-env"
    assert (managed / "env/mailpit").resolve(strict=True) == binary.parent
    step(f'await app.hover("id:details-{key}")\n' + wait("command-alias-" + key)
         + f'expect(app.layout("id:command-path-{key}").y < app.layout("id:command-alias-{key}").y).toBe(true)\n'
         + shot("menu") + press("command-alias-" + key) + press("alias-add")
         + 'await app.type("id:alias-name","maillocal")\n' + press("alias-save")
         + 'await app.waitUntil(()=>!app.count("id:alias-editor"))\n' + shot("alias"))
    profiles = managed / "profiles"
    assert "FlyEnv managed commands" in (profiles / ".zshrc").read_text()
    result = subprocess.check_output(
        ["/bin/zsh", "-lic", "whence -p mailpit; whence -p maillocal; maillocal version --no-release-check"],
        cwd=home, env={"HOME": str(home), "ZDOTDIR": str(profiles),
                       "PATH": "/usr/bin:/bin"}, text=True, timeout=25)
    selected, alias, *banner = result.strip().splitlines()
    assert Path(selected).resolve(strict=True) == binary
    assert Path(alias) == managed / "alias/maillocal"
    assert "v1.31.2" in " ".join(banner)
    print("private login and alias returned", banner)


def enabled(key):
    return wait(key) + f'await app.waitUntil(()=>app.enabled("id:{key}"))\n'


def files(step, base, instance, shot, mode):
    step(enter + press("tab-config") + wait("mailpit-config-editor"))
    config = instance / "mailpit.conf"
    log = instance / "mailpit.log"
    if mode == "logs":
        log.write_text("old file\n")
        step(press("tab-logs") + wait("mailpit-log") + 'await app.wait(500)')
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
              .replace("qd-delta-", "mailpit-ui-").replace("Input.yaml", "Input.conf")
              .replace("Qdrant-Export", "Mailpit-Export")
              .replace("old copy/config/config.yaml", str(config.relative_to(base)))
              .replace("app/qdrant/qdrant-1.18.3-start-out.log", str(log.relative_to(base))))
    # Keep the verifier restricted to this process, directory and expected filenames.
    anchor = 'guard AXUIElementPerformAction(cancel, "AXPress" as CFString)'
    assert source.count(anchor) == 1
    source = (source.replace('case "cancel-open-panel" where file.lastPathComponent == "Input.conf",',
                             'case "cancel-open-panel" where file.lastPathComponent == "Input.conf", '
                             '"export-mailpit-Cancel" where file.lastPathComponent == "Mailpit-Export", '
                             '"export-mailpit-Replace" where file.lastPathComponent == "Mailpit-Export",')
              .replace(anchor, """
        if ProcessInfo.processInfo.environment["MAILPIT_CHECK_FOLDER"] == "1" {
            let root = URL(fileURLWithPath: identifier).deletingLastPathComponent()
            let folder = action == "cancel-save-panel" ? root.appendingPathComponent("Mailpit-Export") : root
            guard waitFor({ panelShowsFolder(panel, folder) }) else { exit(42) }
            print("Reopened in", folder.lastPathComponent)
        }
        """ + anchor)
              .replace('let identifier = base64Picker ?', 'let identifier = action.hasPrefix("export-mailpit-") ? String(action.dropFirst("export-mailpit-".count)) : base64Picker ?')
              .replace('"nginx-custom.conf"', '"mailpit-custom.conf"')
              .replace('if action == "decide-config-overwrite"', """
if action.hasPrefix("export-mailpit-") && qdrantFixture != nil {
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
        step(press("tab-" + tab) + enabled("log-reveal" if tab == "logs" else "config-reveal"))
        subprocess.run(drive + ["verify-finder-selection", path], check=True, timeout=75)
        return
    original = config.read_bytes()
    incoming = base / "Input.conf"
    incoming.write_bytes(b"# imported\n" + original)
    dest = base / "Mailpit-Export"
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
                       env=dict(os.environ, MAILPIT_CHECK_FOLDER="1"))
        step('await app.wait(500)')
    [exported] = dest.iterdir()
    assert exported.read_bytes() == incoming.read_bytes() == b"# imported\n" + original
    assert config.read_bytes() == original
    assert exported.name == "mailpit-custom.conf"
    exported.write_bytes(b"protected")
    for decision in ("Cancel", "Replace"):
        step(press("config-export"))
        subprocess.run(drive + ["export-mailpit-" + decision, dest], check=True, timeout=90)
        if decision == "Cancel":
            subprocess.run(drive + ["cancel-save-panel", incoming], check=True, timeout=55)
        step('await app.wait(500)')
        assert exported.read_bytes() == (b"protected" if decision == "Cancel" else incoming.read_bytes())
        assert config.read_bytes() == original
    step(press("config-save") + 'await app.wait(750)')
    assert config.read_bytes() == incoming.read_bytes()


def brew(step):
    target = "change-brew-mailpit"
    marker = manager / "brew-mailpit"
    calls = manager / "calls"
    step(enter + press("tab-versions") + press("tab-brew") + wait(target)
         + 'expect(app.count("id:tab-port")).toBe(0)\n' + shot("brew"))
    if args.mode == "upgrade":
        assert "info --json --formula mailpit" in calls.read_text()
        step(press("upgrade-brew-mailpit") + wait("brew-upgrade-confirm") + shot("preview")
             + press("brew-upgrade-cancel") + wait("cleanup-brew-mailpit")
             + press("cleanup-brew-mailpit") + wait("brew-cleanup-confirm") + press("brew-cleanup-cancel"))
        assert not (manager/"mutations").exists()
        print("upgrade and cleanup cancelled, zero mutations",flush=True)
        return
    assert "brew info --json --formula mailpit" in calls.read_text()
    # The inline install does not ask again. Require the isolated provider's
    # synthetic release on this row before touching any install control.
    done = 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:18000})\n'
    step('expect(app.texts().includes("1.991.27")).toBe(true)\n' + press(target) + wait("brew-task-terminal")
         + press("tab-service") + press("tab-versions") + wait("brew-task-terminal") + shot("brew-reattached"))
    (manager/"pause").unlink()
    step(done + press("brew-task-end") + wait(target))
    assert marker.exists()
    assert "brew install --formula --verbose homebrew/core/mailpit" in calls.read_text()
    step('app.onDialog(()=>"Cancel")\n' + press(target) + 'await app.wait(500)\n')
    assert marker.exists() and "brew uninstall" not in calls.read_text()
    expected = str(manager / "brew") + " uninstall --formula --verbose homebrew/core/mailpit"
    step('app.onDialog(d=>JSON.stringify(d).includes('+json.dumps(expected)+')?"Confirm":"Cancel")\n'
         + press(target) + done + press("brew-task-end") + wait(target))
    assert not marker.exists()
    assert "brew uninstall --formula --verbose homebrew/core/mailpit" in calls.read_text()
    print("fixture brew install, reattach, cancel removal, uninstall, refresh",flush=True)


def unexpected(step, ports):
    key = quote(str(binary),safe="")
    start = "service-start-"+key
    step(enter + press(start) + f'expect(app.enabled("id:{start}")).toBe(false)\n'
         + shot("starting-service") + wait("mailpit-open-inbox"))
    pid = listener(ports[0])
    assert pid.isdecimal() and pid == listener(ports[1])
    work = next((owner/"runtime").glob("inbox-*/launched.pid"))
    assert work.read_text().strip() == pid
    os.kill(int(pid),signal.SIGTERM)
    step(top_error("Mailpit",window_width=1200) + shot("exited") + press("message-close")
         + 'await app.wait(3000)\nexpect(app.count("id:message-error")).toBe(0)\n'
         + press(start) + wait("mailpit-open-inbox"))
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
    step(press(start) + wait(stop) + wait("mailpit-open-inbox") + shot("running") + press(stop) + wait(start))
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
    print("800 scroll, details and back, 1440 fold", flush=True)


def external(step):
    key = quote(str(binary),safe="")
    config = owner/"mailpit.conf"
    before = config.read_bytes()
    step(enter + press("service-start-"+key)+wait("mailpit-open-inbox"))
    pid = listener(ports[0])
    assert pid.isdecimal() and pid == listener(ports[1])
    assert (base/"External data/capture.out").is_file()
    assert (base/"External data/inbox").is_file()
    step(no_service_footer("Stopped") + press("service-stop-"+key)
         + wait("service-start-"+key)+press("tab-config")+enabled("config-default")
         + press("config-default") + 'await app.wait(300)\n')
    assert config.read_bytes()==before and not any(map(listener,ports))
    step(press("config-save")+press("notice-close"))
    assert config.read_bytes()==(owner/"mailpit.conf.default").read_bytes()
    print("custom paths, stopped, restored draft then saved",pid,ports,flush=True)


def handoff(step):
    key = quote(str(binary),safe="")
    config = owner/"mailpit.conf"
    step(enter + wait("select-"+key) + selected("service")
         + ''.join(wait("tab-"+name) for name in ["service","versions","config","logs"])
         + 'expect(app.count("id:mailpit-open-inbox")).toBe(0)\n'
         + press("tab-config") + wait("mailpit-config-editor"))
    defaults = config.read_text()
    assert defaults == (owner/"mailpit.conf.default").read_text()
    assert "MP_UI_BIND_ADDR=0.0.0.0:8025" in defaults
    value = defaults.replace("0.0.0.0:", "127.0.0.1:").replace(":8025",f":{ports[0]}").replace(":1025",f":{ports[1]}")
    value += "MP_WEBROOT=preview\nMP_LABEL=check=1\nMP_FLYENV_FUTURE_OPTION=a=b\n"
    step('await app.paste("id:mailpit-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
         + 'await app.paste("id:mailpit-config-editor",{text:'+json.dumps(value)+'})\n'
         + press("tab-common") + wait("common-MP_MAX_MESSAGES") + shot("original-defaults")
         + press("tab-code") + press("config-save") + press("notice-close"))
    assert value == config.read_text()
    step(press("tab-service")+press("service-start-"+key)+wait("mailpit-open-inbox")+shot("handoff"))
    pid = listener(ports[0])
    assert pid.isdecimal() and pid==listener(ports[1])
    print("original defaults -> custom settings -> actual PID",pid,ports,flush=True)
    step(press("service-stop-"+key)+wait("service-start-"+key))
    assert not any(map(listener,ports))


def common(step):
    step(enter + press("tab-config") + wait("mailpit-config-editor") + press("tab-common")
         + wait("common-MP_MAX_MESSAGES") + shot("common"))
    step('await app.paste("id:common-MP_MAX_MESSAGES",{text:"5"})\nawait app.keyboard.press("mod+a")\n'
         'await app.paste("id:common-MP_MAX_MESSAGES",{text:"217"})\n' + press("config-save")
         + wait("notice-close") + press("notice-close") + press("tab-code") + shot("edited"))
    path = owner / "mailpit.conf"
    assert 'MP_MAX_MESSAGES=217' in path.read_text().splitlines()
    before = path.stat().st_mtime_ns
    step(press("config-save") + 'await app.wait(350)\n')
    assert before == path.stat().st_mtime_ns
    print("common immediate save 217 and no rewrite", flush=True)


parser = argparse.ArgumentParser()
parser.add_argument("mode", choices=["external","handoff","recovery","upgrade","exit","brew","logs","files","reveal","commands","group","tray","install", "frames", "common", "direct"])
parser.add_argument("shots",type=Path)
parser.add_argument("--bin",type=Path)
parser.add_argument("--version",default="1.35.1")
args = parser.parse_args()
shots = args.shots.resolve()
shots.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(prefix="mailpit-ui-",dir="/tmp") as tmp, socket.socket() as web:
    base = Path(tmp).resolve()
    home = base/"app"
    owner = home/"mailpit"
    home.mkdir()
    show_node_navigation(home)
    visibility = home/"module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update(mailpit=True,node=False)
    flags["showItem"]["startup-group"] = True
    if args.mode == "tray":
        # Keep the target on the first page of the real tray, outside its overflow.
        inventory = Path(__file__).resolve().parents[2]/"docs/v1/INVENTORY.json"
        for item in json.loads(inventory.read_text())["entries"]:
            if item["id"].startswith("module.") and item["id"] != "module.mailpit":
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
            program.write_text(fixture.read_text().replace('formulae = {', 'formulae = {"mailpit":"1.991.27", '))
        else:
            (manager/"upgrade-test").write_text("fail")
            for version in ["1.30.0","1.31.2"]:
                keg=manager/"Cellar/mailpit"/version
                keg.mkdir(parents=True)
                (keg/"INSTALL_RECEIPT.json").write_text(json.dumps(dict(source=dict(tap="homebrew/core"))))
            program.write_text(fixture.with_name("upgrade.py").read_text().replace("composer","mailpit").replace("2.8.7","1.991.27"))
        program.chmod(0o700)
        env["PATH"] = str(manager) + os.pathsep + env["PATH"]
        assert shutil.which("brew",path=env["PATH"])==str(program)
    if args.mode == "recovery":
        (owner/"cache").mkdir(parents=True)
        (owner/"initialized").touch()
        (owner/"cache"/("mailpit-"+args.version+".tar.gz")).write_bytes(b"broken")
    elif args.mode not in ("install","brew","upgrade"):
        binary = args.bin.resolve(strict=True)
        if args.mode == "exit":
            real = binary
            binary = base/"delayed"/"mailpit"
            binary.parent.mkdir()
            binary.write_text('#!/bin/sh\nif [ "$1" != version ]; then sleep 2; fi\nexec '+shlex.quote(str(real))+' "$@"\n')
            binary.chmod(0o700)
        owner.mkdir()
        (owner/"initialized").touch()
        (owner/"preferences.json").write_text(json.dumps(dict(selected=str(base/"gone"),notes={},dirs=[str(binary.parent)])))
    if args.mode in ("direct","group","tray","exit","recovery","external"):
        web.bind(("127.0.0.1",0))
        web.listen()
        with socket.socket() as smtp:
            smtp.bind(("127.0.0.1",0))
            ports = (web.getsockname()[1],smtp.getsockname()[1])
            (owner/"mailpit.conf").write_text(f"MP_UI_BIND_ADDR=127.0.0.1:{web.getsockname()[1]}\n"
                                              f"MP_SMTP_BIND_ADDR=127.0.0.1:{smtp.getsockname()[1]}\n")
    if args.mode=="external":
        web.close()
        folder = base/"External data"
        folder.mkdir()
        with (owner/"mailpit.conf").open("a") as conf:
            conf.write(f"MP_DATABASE={folder}/inbox\nMP_LOG_FILE={folder}/capture.out\n")
    if args.mode=="handoff":
        with socket.socket() as smtp:
            web.bind(("127.0.0.1",0))
            smtp.bind(("127.0.0.1",0))
            ports = (web.getsockname()[1],smtp.getsockname()[1])
        web.close()
    if args.mode=="recovery":
        web.close()
        with (owner/"mailpit.conf").open("a") as conf:
            conf.write("MP_DATABASE=data/inbox.sqlite\n")
    with live_window("App.tsx",home,env=env,startup_timeout=900,reject_log=frozen,background=args.mode not in ("tray","logs","files","reveal")) as step:
        if args.mode == "exit":
            web.close()
            unexpected(step,ports)
        elif args.mode in ("group","tray"):
            web.close()
            consumer(step,ports)
        elif args.mode in ("logs","files","reveal"):
            files(step,base,owner,shot,args.mode)
        elif args.mode in ("brew","upgrade"):
            brew(step)
        elif args.mode == "commands":
            commands(step)
        elif args.mode == "direct":
            direct(step,web)
        else:
            {"external":external,"handoff":handoff,"recovery":recovery,"install":install,"common":common,"frames":frames}[args.mode](step)
