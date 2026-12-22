"""RustFS AppKit cold install, direct row control, error and common settings."""

import argparse
import json
import os
import runpy
import secrets
import signal
import socket
import subprocess
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.parse import quote

from mailpit_window import enter, frozen, paired_clients
from migration_probes import download_frames, no_service_footer, top_error
from native_window import live_window
from node_window import application_environment

enter = enter.replace("mailpit", "rustfs")


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:20000}})\n'


def press(id):
    return wait(id) + f'await app.press("id:{id}")\n'


def shot(name):
    return f"await app.wait(350)\nawait app.screenshot({json.dumps(str(shots / (name + '.png')))})\n"


def check_globe(path, width):
    # Retina light theme. Locate the hover fill in the toolbar, then measure its ink.
    left = 100 if width == 800 else 570
    rgb = subprocess.check_output([
        "magick", str(path), "-crop", f"450x90+{left}+170", "-depth", "8", "rgb:-",
    ])
    pixels = {(i % 450, i // 450): color for i, color in enumerate(zip(rgb[::3], rgb[1::3], rgb[2::3]))}
    fill = [point for point, color in pixels.items() if color == (234, 243, 255)]
    assert fill, (path, "missing hover background")
    xs, ys = zip(*fill)
    x, y = min(xs), min(ys)
    assert (max(xs) - x, max(ys) - y) == (63, 63), path
    ink = [(i, j) for i in range(64) for j in range(64) if pixels[x + i, y + j][0] < 100]
    assert ink, path
    for axis in zip(*ink, strict=True):
        # The 20 pt SVG paints a 30 px diameter at 2x, including its internal padding.
        assert 29 <= max(axis) - min(axis) + 1 <= 31, (path, "globe span", min(axis), max(axis))
        assert abs(min(axis) + max(axis) - 63) <= 2, (path, min(axis), max(axis))


def selected(name):
    return f'await app.waitUntil(()=>app.accessibility("id:tab-{name}")?.selected===true)\n'


def install(step):
    button = "package-" + args.version
    package = owner / "packages" / ("rustfs-" + args.version)
    step(
        enter
        + wait("tab-static")
        + selected("versions")
        + 'expect(app.count("id:tab-brew")).toBe(0)\n'
        + 'expect(app.count("id:tab-port")).toBe(0)\n'
        + wait(button)
        + shot("catalog")
    )
    step(
        press(button)
        + 'await app.waitUntil(()=>app.texts().includes("下载中 0 B"))\n'
        + press("tab-service")
        + press("tab-versions")
        + press(button)
        + 'await app.waitUntil(()=>app.texts().includes("已取消"),{timeout:15000})\n'
        + shot("cancelled")
    )
    assert not package.exists()
    print("cancelled across tabs, no publication", flush=True)
    step(press(button) + download_frames(shots))
    receipt = package / ".flyenv-install.json"
    deadline = time.monotonic() + 600
    while not receipt.exists() and time.monotonic() < deadline:
        time.sleep(0.15)
    assert receipt.exists()
    print("published", json.loads(receipt.read_text())["sha256"], flush=True)
    step(
        "await app.wait(1200)\n"
        + shot("installed")
        + press(button)
        + press("version-delete-force")
        + press("version-delete-back")
        + press("version-delete-cancel")
    )
    assert receipt.exists()
    step(
        press(button)
        + press("version-delete-force")
        + wait("version-delete-input")
        + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
        + press("version-delete-confirm")
        + shot("removed")
    )
    assert not package.exists()


def host_pid():
    processes = subprocess.check_output(["ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in processes.splitlines() if len(line.split(None, 2)) == 3]
    [runner] = [p for p, parent, cmd in rows if parent == str(os.getpid()) and "nsh run App.tsx" in cmd]
    [host] = [
        p
        for p, parent, cmd in rows
        if parent == runner and "/nsh-app-flyenv-native-macos-host --dev-server " in cmd
    ]
    return host


def tray_stop(step, base, ports, pid):
    host = host_pid()
    helper = base / "tray.swift"
    helper.write_text(
        Path(__file__)
        .with_name("mongodb-tray.swift")
        .read_text()
        .replace("tray-service-mongodb", "tray-service-rustfs")
    )
    step(
        'const main=app.window("main")\nawait main.pressClose()\nawait app.waitUntil(()=>main.state()?.visible===false)'
    )
    subprocess.run(["swift", helper, host], check=True, timeout=40)
    for _ in range(120):
        if all(not listener(port) for port in ports):
            print("tray stopped", pid, ports, flush=True)
            return
        time.sleep(0.1)
    raise AssertionError("RustFS still listening after Tray stop")


def listener(port):
    result = subprocess.run(
        ["/usr/sbin/lsof", "-a", "-tiTCP:" + str(port), "-sTCP:LISTEN"],
        text=True,
        capture_output=True,
        check=False,
    )
    return result.stdout.strip()


def consumer(step, ports):
    key = quote(str(binary), safe="")
    step(enter + wait("service-start-" + key))
    if args.mode == "group":
        step(
            'await app.scroll("id:sidebar",-5000)\nawait app.wait(350)\n'
            + press("nav-startup-group")
            + press("group-add")
            + wait("group-name")
            + 'await app.type("id:group-name","Mail")\n'
            + press("group-next")
            + press("group-module-rustfs")
            + press("group-candidate-rustfs-" + key)
            + press("group-next")
            + press("group-save")
            + "await app.wait(600)"
        )
        [group] = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"]
        step(
            press("group-run-" + group["id"])
            + 'await app.waitFor("text:Started",{timeout:20000})\n'
            + shot("group")
        )
        step(enter + shot("group-back"))
        step(wait("rustfs-web"))
    else:
        step(press("switch-rustfs") + wait("rustfs-web"))
    pid = listener(ports[0])
    assert pid.isdecimal() and pid == listener(ports[1])
    assert str(binary) in subprocess.check_output(["ps", "-p", pid, "-o", "command="], text=True)
    print(args.mode, pid, ports, flush=True)
    if args.mode == "group":
        step(press("switch-rustfs") + wait("service-start-" + key))
        assert not any(map(listener, ports))
    else:
        tray_stop(step, base, ports, pid)


def commands(step):
    key = quote(str(binary), safe="")
    step(enter + wait("select-" + key))
    step(
        f'await app.hover("id:note-cell-{key}")\n'
        + press("note-" + key)
        + wait("edit-note-" + key)
        + f'await app.type("id:edit-note-{key}","Local")\nawait app.keyboard.press("enter")\nawait app.wait(700)'
    )
    assert "Local" in (home / "rustfs/preferences.json").read_text()
    step('app.onDialog(()=>"Confirm")\n' + press("environment-" + key) + "await app.wait(1500)")
    managed = home / "command-env"
    assert (managed / "env/rustfs").resolve(strict=True) == binary.parent
    step(
        f'await app.hover("id:details-{key}")\n'
        + wait("command-alias-" + key)
        + f'expect(app.layout("id:command-path-{key}").y < app.layout("id:command-alias-{key}").y).toBe(true)\n'
        + shot("menu")
        + press("command-alias-" + key)
        + press("alias-add")
        + 'await app.type("id:alias-name","rfslocal")\n'
        + press("alias-save")
        + 'await app.waitUntil(()=>!app.count("id:alias-editor"))\n'
        + shot("alias")
    )
    profiles = managed / "profiles"
    assert "FlyEnv managed commands" in (profiles / ".zshrc").read_text()
    result = subprocess.check_output(
        ["/bin/zsh", "-lic", "whence -p rustfs; whence -p rfslocal; rfslocal --version"],
        cwd=home,
        env={"HOME": str(home), "ZDOTDIR": str(profiles), "PATH": "/usr/bin:/bin"},
        text=True,
        timeout=25,
    )
    selected, alias, *banner = result.strip().splitlines()
    assert Path(selected).resolve(strict=True) == binary
    assert Path(alias) == managed / "alias/rfslocal"
    assert "rustfs 1." in " ".join(banner)
    print("private login, PATH and alias matched")


def enabled(key):
    return wait(key) + f'await app.waitUntil(()=>app.enabled("id:{key}"))\n'


def files(step, base, instance, shot, mode):
    if mode != "picker":
        step(enter + press("tab-config") + wait("rustfs-config-editor"))
    config = instance / "rustfs.conf"
    version = subprocess.check_output([binary, "--version"], text=True).split()[1]
    log = instance / f"rustfs-{version}-start-out.log"
    if mode == "logs":
        log.write_text("old file\n")
        log.chmod(0o600)
        step(press("tab-logs") + wait("rustfs-log-editor") + "await app.wait(500)")
        old = log.with_suffix(".old")
        log.rename(old)
        log.write_text("rotated-日志\n")
        log.chmod(0o600)
        step(
            press("log-refresh")
            + "await app.wait(750)\n"
            + shot("rotated")
            + 'app.onDialog(()=>"Cancel")\n'
            + press("log-clear")
            + "await app.wait(500)"
        )
        assert log.read_text() == "rotated-日志\n"
        step('app.onDialog(()=>"Confirm")\n' + press("log-clear") + "await app.wait(600)")
        assert log.read_bytes() == b"" and old.read_text() == "old file\n"
        print("rotation, cancel and clear passed", flush=True)
    driver = base / "driver"
    swift = base / "panels.swift"
    source = Path(__file__).with_name("packaged-application.swift").read_text()
    source = (
        source.replace(
            'case "import-private-config" where',
            'case "cancel-open-panel" where file.lastPathComponent == "Input.conf", '
            '"cancel-save-panel" where file.lastPathComponent == "Input.conf", "import-private-config" where',
        )
        .replace("qd-delta-", "rustfs-ui-")
        .replace("Input.yaml", "Input.conf")
        .replace("Qdrant-Export", "RustFS-Export")
        .replace("old copy/config/config.yaml", str(config.relative_to(base)))
        .replace("app/qdrant/qdrant-1.18.3-start-out.log", str(log.relative_to(base)))
    )
    # Keep the verifier restricted to this process, directory and expected filenames.
    anchor = 'guard AXUIElementPerformAction(cancel, "AXPress" as CFString)'
    assert source.count(anchor) == 1
    source = (
        source.replace(
            'case "cancel-open-panel" where file.lastPathComponent == "Input.conf",',
            'case "cancel-open-panel" where file.lastPathComponent == "Input.conf", '
            '"export-rustfs-Cancel" where file.lastPathComponent == "RustFS-Export", '
            '"export-rustfs-Replace" where file.lastPathComponent == "RustFS-Export",',
        )
        .replace(
            anchor,
            """
        if ProcessInfo.processInfo.environment["RUSTFS_CHECK_FOLDER"] == "1" {
            let root = URL(fileURLWithPath: identifier).deletingLastPathComponent()
            let folder = action == "cancel-save-panel" ? root.appendingPathComponent("RustFS-Export") : root
            guard waitFor({ panelShowsFolder(panel, folder) }) else { exit(42) }
            print("Reopened in", folder.lastPathComponent)
        }
        """
            + anchor,
        )
        .replace(
            "let identifier = base64Picker ?",
            'let identifier = action.hasPrefix("export-rustfs-") ? String(action.dropFirst("export-rustfs-".count)) : base64Picker ?',
        )
        .replace('"nginx-custom.conf"', '"rustfs-custom.conf"')
        .replace(
            'if action == "decide-config-overwrite"',
            """
if action.hasPrefix("export-rustfs-") && qdrantFixture != nil {
    let result = exportPrivateConfig()
    if result == 0 { exit(decideConfigOverwrite()) }
    exit(result)
}
if action == "decide-config-overwrite" """,
        )
    )
    source = source.replace(
        "let end = Date().addingTimeInterval(12)", "let end = Date().addingTimeInterval(32)"
    )
    source = source.replace(
        "input = findElement(in: windows, matching: isFocusedInput)",
        """
        if let focused = attribute(app, "AXFocusedUIElement"), CFGetTypeID(focused) == AXUIElementGetTypeID() {
            let direct = unsafeBitCast(focused, to: AXUIElement.self)
            if isFocusedInput(direct) { input = direct; return true }
        }
        input = findElement(in: windows, matching: isFocusedInput)""",
    )
    # A single AX traversal of a Finder panel can take longer than the default six seconds.
    source = source.replace(
        "let deadline = Date().addingTimeInterval(6)", "let deadline = Date().addingTimeInterval(40)"
    )
    source = source.replace(
        "let navigation = navigatePanel(to: file, accepting: titles)",
        "let navigation = navigatePanel(to: file, accepting: titles)\n    Thread.sleep(forTimeInterval: 1.2)",
    )
    source = source.replace("flyenv-postgresql-goal-", "rustfs-ui-")
    swift.write_text(source)
    subprocess.run(["swiftc", swift, "-o", driver], check=True)
    drive = [driver, host_pid(), "nsh-app-flyenv-native-macos-host"]
    if mode == "picker":
        folder = base / "FlyEnv-Positive-Storage"
        folder.mkdir()
        step(enter + enabled("rustfs-edit-dir"))
        (base / "Input.conf").touch()
        before = config.read_bytes()
        for action in ["cancel-open-panel", "cancel-open-panel", "choose-private-folder"]:
            step(press("rustfs-edit-dir"))
            if action == "choose-private-folder":
                subprocess.run(drive + [action, folder], check=True, timeout=100)
            else:
                subprocess.run(drive + [action, base / "Input.conf"], check=True, timeout=60)
                assert not (owner / "storage.json").exists()
            assert config.read_bytes() == before
        step(rfs["caption"]("rustfs-data-dir", folder))
        assert json.loads((owner / "storage.json").read_text())[str(binary)] == {
            "path": str(folder),
            "dev": folder.stat().st_dev,
            "inode": folder.stat().st_ino,
        }
        row = quote(str(binary), safe="")
        step(press("service-start-" + row) + wait("rustfs-web"))
        pid = rfs["verify_running"](binary, folder, *ports, credentials)
        step(press("service-stop-" + row) + wait("service-start-" + row))
        print("System picker cancel twice, confirm, owned start and stop", pid)
        return
    if mode in ("logs", "reveal"):
        path, tab = (log, "logs") if mode == "logs" else (config, "config")
        (path.parent / ("FlyEnv-Finder-Witness-" + base.name)).touch()
        step(press("tab-" + tab) + enabled("log-reveal" if tab == "logs" else "config-reveal"))
        subprocess.run(drive + ["verify-finder-selection", path], check=True, timeout=75)
        return
    original = config.read_bytes()
    incoming = base / "Input.conf"
    imported = original.replace(b"us-east-1", b"ap-south-1")
    assert imported != original
    incoming.write_bytes(b"# imported\n" + imported)
    dest = base / "RustFS-Export"
    dest.mkdir()
    for action, panel, path in [("import", "open", incoming), ("export", "save", dest)]:
        for _ in range(2):
            step(press("config-" + action))
            subprocess.run(drive + ["cancel-" + panel + "-panel", incoming], check=True, timeout=55)
            step("await app.wait(500)")
            assert config.read_bytes() == original and not list(dest.iterdir())
        step(press("config-" + action))
        subprocess.run(drive + [action + "-private-config", path], check=True, timeout=150)
        step(enabled("config-save"))
        step(press("config-" + action))
        subprocess.run(
            drive + ["cancel-" + panel + "-panel", incoming],
            check=True,
            timeout=90,
            env=dict(os.environ, RUSTFS_CHECK_FOLDER="1"),
        )
        step("await app.wait(500)")
    [exported] = dest.iterdir()
    expected = incoming.read_bytes()
    assert exported.read_bytes() == expected
    assert incoming.read_bytes() == b"# imported\n" + imported
    assert config.read_bytes() == original
    assert exported.name == "rustfs-custom.conf"
    exported.write_bytes(b"protected")
    for decision in ("Cancel", "Replace"):
        step(press("config-export"))
        subprocess.run(drive + ["export-rustfs-" + decision, dest], check=True, timeout=90)
        if decision == "Cancel":
            subprocess.run(drive + ["cancel-save-panel", incoming], check=True, timeout=55)
        step("await app.wait(500)")
        assert exported.read_bytes() == (b"protected" if decision == "Cancel" else expected)
        assert config.read_bytes() == original
    step(press("config-save") + "await app.wait(750)")
    assert config.read_bytes() == expected


def unexpected(step, ports):
    key = quote(str(binary), safe="")
    start = "service-start-" + key

    def delay():
        until = time.monotonic() + 20
        while time.monotonic() < until:
            for file in (owner / "runtime").glob("rustfs-*/launched.pid"):
                value = file.read_text().strip()
                if not value.isdecimal():
                    continue
                command = subprocess.check_output(["ps", "-p", value, "-o", "command="], text=True).strip()
                if command != str(binary) + " server .":
                    continue
                os.kill(int(value), signal.SIGSTOP)
                try:
                    time.sleep(2)
                finally:
                    os.kill(int(value), signal.SIGCONT)
                return
            time.sleep(0.01)
        raise AssertionError("No RustFS launch receipt")

    step(enter + enabled(start))
    with ThreadPoolExecutor(1) as pool:
        delayed = pool.submit(delay)
        step(
            press(start)
            + f'expect(app.enabled("id:{start}")).toBe(false)\n'
            + shot("starting-service")
            + wait("rustfs-web")
        )
        delayed.result()
    pid = listener(ports[0])
    assert pid.isdecimal() and pid == listener(ports[1])
    work = next((owner / "runtime").glob("rustfs-*/launched.pid"))
    assert work.read_text().strip() == pid
    os.kill(int(pid), signal.SIGTERM)
    step(
        top_error("RustFS", window_width=1200)
        + shot("exited")
        + press("message-close")
        + 'await app.wait(3000)\nexpect(app.count("id:message-error")).toBe(0)\n'
        + press(start)
        + wait("rustfs-web")
    )
    new = listener(ports[0])
    assert new.isdecimal() and new != pid and new == listener(ports[1])
    step(press("service-stop-" + key) + wait(start))
    print("unexpected exit and restart", pid, new, flush=True)


def direct(step, web):
    key = quote(str(binary), safe="")
    start, stop = "service-start-" + key, "service-stop-" + key
    step(enter + wait(start) + selected("service") + no_service_footer("Stopped") + shot("direct"))
    assert json.loads((owner / "preferences.json").read_text())["selected"] == str(binary)
    step(
        press(start)
        + top_error(str(web.getsockname()[1]), window_width=1200)
        + shot("error")
        + press("message-close")
        + wait(start)
    )
    step(
        press(start)
        + top_error(str(web.getsockname()[1]))
        + "await app.wait(6500)\n"
        + 'expect(app.count("id:message-error")).toBe(0)\n'
    )
    web.close()
    step(press(start) + wait(stop) + wait("rustfs-web") + shot("running"))
    check_store(binary)
    step(press(stop) + wait(start))
    assert not any(map(listener, ports))
    print("occupied twice, manual and automatic dismissal, direct retry and stop", flush=True)


def frames(step):
    key = quote(str(binary), safe="")
    step(
        enter
        + wait("select-" + key)
        + selected("service")
        + "await app.setViewport(800,800)\n"
        + wait("service-table-scroll")
        + shot("compact")
        + 'const x = id=>app.layout("id:service-"+id+"-heading").x\n'
        + 'const a=x("actions"), c=x("controls"), offset=x("alias")\n'
        + 'await app.scroll("id:service-table-scroll",300)\n'
        + 'await app.waitUntil(()=>x("alias") < offset-20)\n'
        + 'expect(Math.abs(x("actions")-a)).toBeLessThan(2)\n'
        + 'expect(Math.abs(x("controls")-c)).toBeLessThan(2)\n'
        + shot("scroll")
        + press("details-" + key)
        + wait("service-close-detail")
        + shot("detail")
        + press("service-close-detail")
        + "await app.setViewport(1440,800)\n"
        + shot("wide")
        + press("sidebar-fold")
        + shot("folded")
        + press("sidebar-fold")
    )
    print("800 scroll, details and back, 1440 fold")


rfs = runpy.run_path(str(Path(__file__).with_name("verify-rustfs.py")))


def check_store(executable):
    pid = rfs["verify_running"](executable, owner / "data", *ports, credentials)
    print("verified pid, cwd, S3 and console", pid, ports, flush=True)


def switch(step):
    a, b = [quote(str(p), safe="") for p in (binary, other)]
    step(enter + wait("service-start-" + a) + wait("service-start-" + b) + shot("both"))

    def choice():
        return json.loads((owner / "preferences.json").read_text())["selected"]

    assert choice() == str(binary)
    step(press("service-start-" + a) + wait("rustfs-web"))
    check_store(binary)
    s3 = rfs["s3"]
    bucket = "/flyenv-rfs"
    assert s3(ports[0], bucket, "PUT", credentials=credentials)[0] == 200
    assert s3(ports[0], bucket + "/marker", "PUT", b"shared", credentials)[0] == 200
    step(
        press("service-stop-" + a)
        + wait("service-start-" + a)
        + press("service-start-" + b)
        + wait("service-stop-" + b)
        + wait("rustfs-web")
        + shot("peer")
    )
    check_store(other)
    assert s3(ports[0], bucket + "/marker", credentials=credentials)[2] == b"shared"
    assert choice() == str(other)
    print("shared object read after row B start, selected", choice(), flush=True)


def live_switch(step):
    # No preselected row. Probe the currently running peer before attempting a handoff.
    a, b = [quote(str(p), safe="") for p in (other, binary)]

    def selected_bin():
        return json.loads((owner / "preferences.json").read_text())["selected"]

    step(enter + enabled("service-start-" + a) + selected("service") + shot("first"))
    assert selected_bin() == str(other)
    step(press("service-start-" + a) + wait("rustfs-web"))
    check_store(other)
    original = listener(ports[0])
    saved = config.read_bytes()
    config.write_bytes(saved + b"RUSTFS_ADDRESS=bad:port\n")
    step(press("service-start-" + b) + top_error("RustFS") + press("message-close"))
    assert original == listener(ports[0]) and selected_bin() == str(other)
    config.write_bytes(saved)
    step(press("service-start-" + b) + wait("service-stop-" + b) + wait("rustfs-web") + shot("switched"))
    check_store(binary)
    assert selected_bin() == str(binary)
    print("empty preference, invalid config kept peer, live handoff", original, listener(ports[0]))


parser = argparse.ArgumentParser()
parser.add_argument(
    "mode",
    choices=[
        "group",
        "tray",
        "direct",
        "commands",
        "frames",
        "install",
        "exit",
        "switch",
        "logs",
        "files",
        "picker",
        "reveal",
        "common",
        "zhcommon",
        "widecommon",
        "invalid",
        "web",
        "icons",
        "controls",
        "live",
    ],
)
parser.add_argument("assets", type=Path, nargs="?")
parser.add_argument("shots", type=Path, nargs="?")
args = parser.parse_args()
args.version = "1.0.7"
fixture = args.mode == "controls"
if not fixture and not args.shots:
    parser.error("assets and shots are required for this mode")
with tempfile.TemporaryDirectory(prefix="rustfs-ui-", dir="/tmp") as tmp, socket.socket() as web:
    base = Path(tmp).resolve()
    shots = base if fixture else args.shots.resolve()
    shots.mkdir(parents=True, exist_ok=True)
    home = base / "app"
    owner = home / "rustfs"
    rfs["prepare"](home)
    visibility = home / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"]["startup-group"] = True
    if args.mode != "group":
        inventory = Path(__file__).resolve().parents[2] / "docs/v1/INVENTORY.json"
        for item in json.loads(inventory.read_text())["entries"]:
            if item["id"].startswith("module.") and item["id"] != "module.rustfs":
                flags["showItem"][item["id"].split(".", 1)[1]] = False
    visibility.write_text(json.dumps(flags))
    dark = args.mode in ("install", "frames", "zhcommon", "widecommon")
    (home / "settings.json").write_text(
        json.dumps(
            {"locale": "zh-CN" if dark or fixture or args.mode == "icons" else "en", "theme": "dark" if dark else "light", "accent": "#409eff"}
        )
    )
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base))
    if fixture:
        (owner / "preferences.json").write_text(json.dumps({"selected": "/fixture/rustfs", "notes": {}, "dirs": []}))
    elif args.mode != "install":
        binary = (args.assets / args.version / "rustfs").resolve(strict=True)
        other = (args.assets / "1.1.0-preview.1" / "rustfs").resolve(strict=args.mode != "icons")
        dirs = [str(binary.parent)]
        if args.mode == "invalid":
            bad = base / "invalid" / "rustfs"
            bad.parent.mkdir()
            bad.write_text("#!/bin/sh\necho rustfs 9.9.9\nexit 41\n")
            bad.chmod(0o700)
            dirs = [str(bad.parent), *dirs]

        if args.mode in ("switch", "group", "frames", "live"):
            dirs.append(str(other.parent))
        preferred = other if args.mode == "group" else binary if args.mode == "switch" else base / "gone"
        (owner / "preferences.json").write_text(
            json.dumps({"selected": "" if args.mode == "live" else str(preferred), "notes": {}, "dirs": dirs})
        )
        web.bind(("127.0.0.1", 0))
        web.listen()
        with socket.socket() as console:
            console.bind(("127.0.0.1", 0))
            ports = (web.getsockname()[1], console.getsockname()[1])
        credentials = ("fixture-" + secrets.token_hex(8), secrets.token_urlsafe(27))
        config = owner / "rustfs.conf"
        config.write_text(
            f"RUSTFS_ADDRESS=127.0.0.1:{ports[0]}\nRUSTFS_CONSOLE_ADDRESS=127.0.0.1:{ports[1]}\n"
            f"RUSTFS_ACCESS_KEY={credentials[0]}\nRUSTFS_SECRET_KEY={credentials[1]}\n"
        )
        config.chmod(0o600)
        if args.mode != "direct":
            web.close()
    if args.mode in ("files", "logs", "reveal", "common"):
        config.write_text(
            "# RustFS visual fixture, no real credentials\nRUSTFS_REGION=us-east-1\nCUSTOM=x=y\n"
        )
    if args.mode in ("common", "zhcommon", "widecommon"):
        config.write_text(
            runpy.run_path(
                str(Path(__file__).resolve().parents[1] / "parity/original-renderer/rustfs-probe.py")
            )["CONFIG"]
        )
    with live_window(
        "tests/ui/RustFSControlsProbe.tsx" if fixture else "App.tsx",
        home,
        env=env,
        startup_timeout=900,
        reject_log=frozen,
        background=args.mode not in ("tray", "logs", "files", "reveal", "picker"),
    ) as step:
        if args.mode in ("logs", "files", "reveal", "picker"):
            files(step, base, owner, shot, args.mode)
        elif args.mode in ("common", "zhcommon", "widecommon"):
            step(
                enter
                + rfs["config_page"]()
                + press("tab-common")
                + rfs["common_structure"]()
                + rfs["viewport"]({"common": 1200, "zhcommon": 800, "widecommon": 1440}[args.mode])
                + shot(
                    {"common": "common-1200", "zhcommon": "common-800", "widecommon": "widecommon"}[args.mode]
                )
            )
        elif fixture or args.mode == "icons":
            if fixture:
                step(enter + wait("rustfs-web"))
            else:
                key = quote(str(binary), safe="")
                step(enter + press("service-start-" + key) + wait("rustfs-web"))
            for width in (1451, 800):
                for tab, target in (("service", "rustfs-web"), ("versions", "catalog-homepage")):
                    step(
                        rfs["viewport"](width) + press("tab-" + tab) + enabled(target)
                        + f'await app.hover("id:{target}")\n'
                        + shot(f"{target}-{width}")
                        + f'const rect = app.layout("id:{target}")!\n'
                        + 'expect([rect.width, rect.height]).toEqual([32, 32])\n'
                    )
                    check_globe(shots / f"{target}-{width}.png", width)
                    print(target, width, "32×32, centered globe", flush=True)
            if not fixture:
                step(press("tab-service") + press("service-stop-" + key) + wait("service-start-" + key))
        elif args.mode == "web":
            key = quote(str(binary), safe="")
            step(enter + press("service-start-" + key) + wait("rustfs-web"))
            pid, host = listener(ports[1]), host_pid()
            assert pid.isdecimal() and pid == listener(ports[0])

            def peers():
                output = subprocess.run(
                    ["lsof", "-nP", "-iTCP:" + str(ports[1])], text=True, capture_output=True, check=True
                ).stdout
                return paired_clients(output, pid, ports[1], host)

            before = peers()

            def connected():
                deadline = time.monotonic() + 15
                while time.monotonic() < deadline:
                    fresh = peers() - before
                    if fresh:
                        return fresh
                    time.sleep(0.04)
                return set()

            with ThreadPoolExecutor(1) as pool:
                client = pool.submit(connected)
                step(press("rustfs-web"))
                opened = client.result()
            print("Console PID and new clients", pid, opened)
            subprocess.run(
                ["node", Path(__file__).with_name("rustfs-console.cjs"), f"http://127.0.0.1:{ports[1]}/"],
                check=True,
                timeout=45,
            )
            step(press("service-stop-" + key) + wait("service-start-" + key))
            assert opened and not any(map(listener, ports))
        elif args.mode == "invalid":
            key = quote(str(bad), safe="")
            step(
                enter
                + wait("open-invalid-" + key)
                + enabled("service-start-" + quote(str(binary), safe=""))
                + f'expect(app.count("id:service-start-{key}")).toBe(0)\n'
                + shot("invalid")
            )
            assert json.loads((owner / "preferences.json").read_text())["selected"] == str(binary)
        elif args.mode == "exit":
            unexpected(step, ports)
        elif args.mode in ("group", "tray"):
            consumer(step, ports)
            assert json.loads((owner / "preferences.json").read_text())["selected"] == str(
                other if args.mode == "group" else binary
            )
        elif args.mode == "direct":
            direct(step, web)
        else:
            {
                "live": live_switch,
                "switch": switch,
                "install": install,
                "frames": frames,
                "commands": commands,
            }[args.mode](step)
    if args.mode in ("live", "switch"):
        assert not any(map(listener, ports))
