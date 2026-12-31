"""FrankenPHP AppKit flows against disposable roots and two read-only executable paths."""
import argparse
import hashlib
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import re
import shutil
import signal
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from migration_probes import download_frames, no_service_footer, top_error
from native_window import live_window, root
from node_window import application_environment, show_node_navigation


def wait(key):
    return f'await app.waitFor("id:{key}",{{timeout:25000}})\n'


def press(key):
    return wait(key) + f'await app.press("id:{key}")\n'


def shot(name):
    return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(shots / (name + ".png")))})\n'


def selected(key):
    return f'await app.waitUntil(()=>app.accessibility("id:select-{key}")?.selected===true)\n'


def running(key):
    return (wait("service-stop-" + key)
            + f'await app.waitUntil(()=>app.enabled("id:service-stop-{key}"),{{timeout:25000}})\n'
            + no_service_footer("Stopped"))


def listener():
    return subprocess.run(["/usr/sbin/lsof", "-a", f"-tiTCP:{port}", "-sTCP:LISTEN"],
                          capture_output=True, text=True, timeout=5).stdout.strip()


def verify_cwd(pid, index):
    cwd = subprocess.check_output(["/usr/sbin/lsof", "-a", "-p", pid, "-d", "cwd", "-Fn"], text=True)
    assert "n" + str(bins[index].parent) in cwd.splitlines(), cwd


def default_start():
    assert not config.exists()
    index = int(args.alternate)
    key, idle = (other, first) if args.alternate else (first, other)
    started = time.monotonic()
    step(press("service-start-" + key) + 'await app.wait(200)\n'
         + f'expect(app.enabled("id:service-start-{idle}")).toBe(false)\n' + shot("service-starting") + running(key) + selected(key))
    elapsed = time.monotonic() - started
    assert elapsed >= 2
    [receipt] = (module / "runtime").glob("run-*/launched.pid")
    pid = receipt.read_text().strip()
    assert pid.isdecimal() and receipt.with_name("engine.pid").read_text().strip() == pid
    verify_cwd(pid, index)
    cmd = subprocess.check_output(["ps", "-p", pid, "-o", "command="], text=True)
    assert str(bins[index]) in cmd and str(receipt.parent / "caddy.json") in cmd
    check = subprocess.run(["/usr/sbin/lsof", "-a", "-p", pid, "-iTCP", "-sTCP:LISTEN"], capture_output=True)
    assert check.returncode == 1 and not check.stdout
    print(f"empty-site service started after {elapsed:.2f}s, PID {pid}, binary cwd, no TCP listeners", flush=True)
    os.kill(int(pid), signal.SIGTERM)
    step(top_error("FrankenPHP", window_width=1200) + shot("exit") + press("message-close")
         + 'await app.wait(3300)\nexpect(app.count("id:message-error")).toBe(0)\n' + wait("service-start-" + key))


def verify_owner(index, prefix=""):
    pid = listener()
    assert pid.isdecimal() and str(bins[index]) in subprocess.check_output(
        ["ps", "-p", pid, "-o", "command="], text=True)
    verify_cwd(pid, index)
    conn = HTTPConnection("127.0.0.1", port, timeout=8)
    try:
        conn.request("GET", "/probe.php")
        response = conn.getresponse()
        assert response.status == 200
        assert response.read().decode() == f"{prefix}frankenphp:{profiles[index][1]}"
    finally:
        conn.close()
    print("HTTP", port, "PID", pid, "FrankenPHP/PHP/Caddy", *profiles[index], flush=True)
    return pid


def stop_tray():
    processes = subprocess.check_output(["ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in processes.splitlines() if len(line.split(None, 2)) == 3]
    [runner] = [p for p, parent, cmd in rows if parent == str(os.getpid()) and "nsh run App.tsx" in cmd]
    [host] = [p for p, parent, cmd in rows if parent == runner and "/nsh-app-flyenv-native-macos-host --dev-server " in cmd]
    helper = base / "tray.swift"
    helper.write_text(Path(__file__).with_name("mongodb-tray.swift").read_text().replace(
        "tray-service-mongodb", "tray-service-frankenphp"))
    step('const main=app.window("main")\nawait main.pressClose()\nawait app.waitUntil(()=>main.state()?.visible===false)')
    subprocess.run(["swift", helper, host], check=True, timeout=40)
    for _ in range(100):
        if not listener():
            return
        time.sleep(.12)
    raise AssertionError("Tray stop failed")


def logs(index):
    version, php, _ = profiles[index]
    step(press("tab-logs") + wait("frankenphp-out-log"))
    for channel in ("out", "error"):
        marker = f"native-{channel}-{php}"
        log = module / f"frankenphp-{version}-start-{channel}.log"
        assert marker in log.read_text()
        step((press("tab-error") if channel == "error" else "") + wait(f"frankenphp-{channel}-log")
             + 'await app.waitUntil(()=>app.enabled("id:log-clear"))\n'
             'await app.keyboard.press("mod+f")\n' + wait("log-search")
             + f'await app.paste("id:log-search",{{text:"{marker}"}})\n'
             'await app.keyboard.press("enter")\n' + press("log-tools-close")
             + f'await app.waitUntil(()=>app.texts().join("").includes("{marker}"))\n'
             + shot(version + "-" + channel))
    step(press("tab-service"))
    print("output/error", version, "matched", flush=True)


def rotate(version, cancel="Cancel", confirm="Confirm"):
    log = module / f"frankenphp-{version}-start-out.log"
    step(press("tab-logs") + wait("frankenphp-out-log") + 'await app.waitUntil(()=>app.enabled("id:log-clear"))\n')
    before = log.read_bytes()
    old = log.with_suffix(".old")
    log.rename(old)
    log.write_text("rotated-日志\n")
    step(press("log-refresh") + 'await app.waitUntil(()=>app.texts().join("").includes("rotated-日志"))\n'
         f'app.onDialog(()=>{json.dumps(cancel)})\n' + press("log-clear") + 'await app.wait(450)\n')
    assert log.read_text() == "rotated-日志\n"
    step(f'app.onDialog(()=>{json.dumps(confirm)})\n' + press("log-clear") + 'await app.wait(600)\n')
    assert log.read_bytes() == b"" and old.read_bytes() == before
    print("rotation, cancel, clear and old bytes verified", flush=True)


def startup_logs():
    """Observe real PHP startup output, without populating either stream in the driver."""
    version = profiles[0][0]
    out = module / f"frankenphp-{version}-start-out.log"
    err = module / f"frankenphp-{version}-start-error.log"
    # Recreate the old Native template on a private port. Keep all other settings fixed.
    template = f"""{{
 admin off
 auto_https off
 skip_install_trust
 frankenphp {{
  num_threads 2
  # php_ini memory_limit 256M
  # max_requests 500
 }}
 storage file_system {{
  root "{module}/storage"
 }}
 log {{
  output file "{module}/frankenphp.log" {{
   roll_size 100mb
   roll_keep 5
   roll_keep_for 720h
  }}
 }}
}}
http://127.0.0.1:{port} {{
 bind 127.0.0.1
 root * "{www}"
 php_server
 log
}}
"""
    assert not config.exists() and not out.exists() and not err.exists()
    for case, content in [("two", template), ("default", template.replace("  num_threads 2", "  # num_threads 2"))]:
        config.write_text(content)
        before = out.read_bytes() if out.exists() else b""
        step(press("service-start-" + first) + running(first) + selected(first)
             + 'await app.setViewport(1448,948)\n' + press("tab-logs") + wait("frankenphp-out-log")
             + 'await app.waitUntil(()=>app.enabled("id:log-clear"))\n')
        data = out.read_bytes()
        assert data.startswith(before) and err.is_file() and listener()
        print(case, version, "out", len(data), "err", err.stat().st_size,
              "session warnings", data.count(b"session.sid_"), flush=True)
        # Only assert messages actually enabled by this binary's PHP configuration.
        for directive in ("session.sid_length", "session.sid_bits_per_character"):
            if directive.encode() in data:
                step(f'await app.waitUntil(()=>app.texts().join("").includes("{directive}"))\n')
        if case == "default" and not data[len(before):]:
            raise AssertionError("No new stdout to verify. Use a PHP build and INI with startup output.")
        step(shot(case) + press("tab-service") + press("service-stop-" + first) + wait("service-start-" + first))
        assert not listener() and config.read_text() == content


def log_card():
    out = module / f"frankenphp-{profiles[0][0]}-start-out.log"
    error = module / f"frankenphp-{profiles[0][0]}-start-error.log"
    error.write_text("error-only-错误\n")
    (module / f"frankenphp-{profiles[1][0]}-start-out.log").write_text("different-version\n")
    (module / "frankenphp.log").write_text("runtime-only\n")
    step('await app.setViewport(1440,948)\n' + press("tab-logs") + wait("frankenphp-out-log")
         + 'await app.waitUntil(()=>app.texts().join("").includes("当前无日志"))\n'
         + 'expect(app.enabled("id:log-clear")).toBe(false)\n' + shot("missing"))
    # Keep other sources nonempty while the selected channel is empty.
    out.touch()
    step('await app.waitUntil(()=>app.enabled("id:log-find"))\n'
         'expect(app.texts().includes("当前无日志")).toBe(false)\n'
         'expect(app.texts().some(t=>/different-version|error-only|runtime-only/.test(t))).toBe(false)\n'
         + shot("initial"))
    out.write_text("<br />\n<b>Deprecated</b>: PHP Startup: session.sid_length INI setting is deprecated in <b>Unknown</b> on line <b>0</b><br />\n" * 240)
    step('''await app.waitUntil(()=>app.texts().join("").includes("session.sid_length"))
const panel = app.layout("id:log-panel")
const group = app.layout("id:frankenphp-log-channels")
expect(app.texts().join("").includes("different-version")).toBe(false)
expect(app.texts().join("").includes("error-only")).toBe(false)
expect(app.texts().join("").includes("runtime-only")).toBe(false)
expect(Math.abs(group.x-panel.x-12)).toBeLessThan(2)
expect(Math.abs(group.y-panel.y-16)).toBeLessThan(2)
expect(group.height).toBe(32)
function checkRail() {
  const editor = app.layout("id:frankenphp-out-log")
  const rail = app.layout("id:log-overview")
  expect(Math.abs(rail.x - editor.x - editor.width)).toBeLessThan(2)
  const expected = 8 + Math.max(40, Math.min(120, Math.floor((rail.x + rail.width - editor.x - 96) / (16 * .56 + 1))))
  expect(Math.abs(rail.width - expected)).toBeLessThan(2)
  return rail.width
}
const wide = checkRail()
await app.setViewport(1100,800)
await app.waitUntil(()=>app.layout("id:log-overview").width < wide)
expect(checkRail()).toBeLessThan(wide)
await app.setViewport(1440,948)
await app.waitUntil(()=>app.layout("id:log-overview").width === wide)
''' + shot("out") + press("tab-error") + wait("frankenphp-error-log")
         + 'await app.waitUntil(()=>app.texts().join("").includes("error-only"))\n'
         + 'expect(app.texts().join("").includes("session.sid_length")).toBe(false)\n'
         + shot("error") + press("tab-out") + wait("frankenphp-out-log")
         + 'await app.waitUntil(()=>app.texts().join("").includes("session.sid_length"))\n')
    step(press("log-find") + wait("log-search")
         + 'await app.type("id:log-search","session.sid_length")\nawait app.waitFor("text:240 处匹配")\n')

    def append_batch(start):
        with out.open("a") as stream:
            stream.writelines(f"session.sid_length tail-{i}\n" for i in range(start, start + 40))

    append_batch(241)
    step('await app.waitFor("text:280 处匹配")\nawait app.waitFor("text:session.sid_length tail-280")\n'
         + shot("search-follow") + press("log-tools-close")
         + 'await app.press("id:log-overview",{position:{x:8,y:1}})\n'
           'await app.waitUntil(()=>!app.texts().includes("session.sid_length tail-280"))\n')
    append_batch(281)
    # 240 two-line entries, two batches of 40 and the trailing empty line.
    step('await app.waitUntil(()=>app.accessibility("id:log-overview").value.includes("共 561 行"))\n'
         'await app.wait(350)\n'
         'expect(app.accessibility("id:log-overview").value).toBe("第 1 行，共 561 行")\n'
         'expect(app.texts().includes("session.sid_length tail-320")).toBe(false)\n'
         'const rail=app.layout("id:log-overview")\n'
         'await app.press("id:log-overview",{position:{x:8,y:rail.height-8}})\n'
         'await app.waitFor("text:session.sid_length tail-320")\n')
    append_batch(321)
    step('await app.waitFor("text:session.sid_length tail-360")\n')
    rotate(profiles[0][0], "取消", "确定")
    assert error.read_text() == "error-only-错误\n"
    step('await app.waitUntil(()=>!app.texts().join("").includes("rotated-日志"))\n' + shot("cleared"))


def narrow():
    step(press("sidebar-fold") + shot("folded") + press("sidebar-fold")
         + 'await app.setViewport(800,800)\n' + wait("service-table-scroll") + shot("service-800")
         + ''.join(f'expect(app.texts().includes("{field}")).toBe(true)\n'
                   for profile in profiles for field in profile[1:])
         + 'const x=id=>app.layout("id:service-"+id+"-heading").x\n'
         + 'const actions=x("actions"), controls=x("controls"), alias=x("alias")\n'
         + 'await app.scroll("id:service-table-scroll",300)\n'
         + 'await app.waitUntil(()=>x("alias") < alias-20)\n'
         + 'expect(Math.abs(x("actions")-actions)).toBeLessThan(2)\n'
         + 'expect(Math.abs(x("controls")-controls)).toBeLessThan(2)\n' + shot("scrolled")
         + press("details-" + first) + wait("command-open-" + first)
         + wait("command-path-" + first) + wait("command-alias-" + first)
         + f'const y=action=>app.layout("id:command-"+action+"-{first}").y\n'
         + 'expect(y("open")<y("path") && y("path")<y("alias")).toBe(true)\n'
         + 'expect(app.count("id:service-close-detail")).toBe(0)\n' + shot("menu")
         + 'await app.keyboard.press("escape")\n'
         + f'await app.waitUntil(()=>!app.count("id:command-open-{first}"))\n'
         + wait("service-start-" + first)
         + 'await app.setViewport(1200,800)\n')
    print("800 px retained components, scrolled with pinned controls and dismissed ordered Open/PATH/Alias menu", flush=True)


def group():
    step('await app.scroll("id:sidebar",-5000)\nawait app.wait(350)\n'
         + press("nav-startup-group") + press("group-add") + wait("group-name")
         + 'await app.type("id:group-name","FrankenPHP")\n' + press("group-next")
         + press("group-module-frankenphp") + press("group-candidate-frankenphp-" + other)
         + press("group-next") + press("group-save") + 'await app.wait(600)')
    [item] = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"]
    step(press("group-run-" + item["id"]) + 'await app.waitFor("text:Started",{timeout:25000})\n'
         + shot("group") + enter + running(other) + selected(first))
    verify_owner(1)
    step(press("switch-frankenphp") + wait("service-start-" + other))
    assert not listener()


def static_install():
    cache = module / "cache"
    catalog = cache / "versions-mac-arm64.json"
    network = args.mode == "download"
    if network:
        step(press("tab-versions") + wait("static-catalog") + shot("static-live"))
        version = json.loads(catalog.read_text())[0]
    else:
        # Only the cached catalog and original download are fixtures.
        version = profiles[0][0]
        cache.mkdir(exist_ok=True)
        catalog.write_text(json.dumps([version]))
        shutil.copyfile(bins[0], cache / ("frankenphp-" + version))
        step(press("tab-versions") + wait("static-catalog") + shot("static-cache"))
    archive = cache / ("frankenphp-" + version)
    package = module / "packages" / archive.name
    binary = package / "frankenphp"
    key = "poc-" + version
    button = "package-" + version
    if network:
        step(press(button) + 'await app.waitUntil(()=>app.texts().includes("Downloading 0 B"))\n'
             + press("tab-service") + press("tab-versions") + press(button)
             + 'await app.waitUntil(()=>app.texts().includes("Cancelled"),{timeout:15000})\n' + shot("cancelled"))
        assert not package.exists() and not archive.exists()
        print("live catalog", version, "cross-tab cancellation without publication", flush=True)
    step(press(button) + (download_frames(shots, "Downloading") if network else ""))
    step('await app.waitUntil(()=>app.texts().includes("Uninstall"),{timeout:80000})\n' + shot(args.mode + "-installed"))
    assert binary.stat().st_mode & 0o777 == 0o755 and not binary.samefile(archive)
    with binary.open("rb") as installed, (archive if network else bins[0]).open("rb") as source:
        digest = hashlib.file_digest(installed, "sha256").hexdigest()
        assert digest == hashlib.file_digest(source, "sha256").hexdigest()
    receipt = (package / ".flyenv-install.json").read_bytes()
    assert "frankenphp-mac-arm64" in json.loads(receipt)["url"]
    step(press("tab-service") + wait("service-start-" + key)
         + f'expect(app.texts().includes({json.dumps(str(package))})).toBe(true)\n' + shot(args.mode + "-scan")
         + press("tab-versions") + press(button) + press("version-delete-force")
         + press("version-delete-back") + press("version-delete-cancel"))
    assert (package / ".flyenv-install.json").read_bytes() == receipt
    step(press(button) + press("version-delete-force")
         + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
         + press("version-delete-confirm")
         + 'await app.waitUntil(()=>!app.texts().includes("Uninstall"),{timeout:15000})\n' + shot(args.mode + "-removed")
         + press("tab-service") + wait("service-start-" + first)
         + f'expect(app.count("id:service-start-{key}")).toBe(0)\n')
    assert not package.exists() and archive.exists() and bins[0].is_file()
    assert config.read_text() == contents
    print(args.mode, version, "published 0755", digest, "scanned, cancelled then removed only receipt owner", flush=True)


def restart():
    step(press("service-start-" + first) + running(first))
    previous = verify_owner(0)
    step(press("tab-config") + wait("frankenphp-config-editor") + press("config-default")
         + 'await app.waitUntil(()=>app.enabled("id:config-save"))\n' + shot("restore-draft"))
    assert config.read_text() == contents and verify_owner(0) == previous
    new_root = base / "new-root"
    new_root.mkdir()
    (new_root / "probe.php").write_text("restarted-" + (www / "probe.php").read_text())
    edited = contents.replace(str(www), str(new_root))
    step('await app.paste("id:frankenphp-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
         'await app.paste("id:frankenphp-config-editor",{text:' + json.dumps(edited) + '})\n'
         'await app.keyboard.press("mod+s")\n' + wait("notice-success") + press("notice-close"))
    assert config.read_text() == edited and (module / "Caddyfile.default").read_text() == default
    for _ in range(100):
        if listener() not in ("", previous):
            break
        time.sleep(.15)
    else:
        raise AssertionError("new foreground listener missing after save")
    step(press("tab-service") + running(first) + shot("restart"))
    assert verify_owner(0, "restarted-") != previous
    print("restore draft left files and owner unchanged, saved root served by a new PID", flush=True)


def service():
    step(press("service-start-" + first) + top_error(str(port), window_width=1200) + shot("conflict")
         + 'await app.wait(4200)\nexpect(app.count("id:message-error")).toBe(0)\n')
    assert listener() == str(os.getpid())
    reserved.close()
    print("port conflict preserved owner, toast expired", flush=True)
    owners = []
    for index, key in enumerate((first, other)):
        step(press("service-start-" + key) + running(key) + selected(key) + shot(profiles[index][0] + "-running"))
        owners.append(verify_owner(index))
        logs(index)
    assert owners[0] != owners[1]
    step(press("service-stop-" + other) + wait("service-start-" + other))
    assert not listener()
    rotate(profiles[1][0])
    step(press("tab-versions") + wait("tab-static") + wait("tab-brew") + wait("catalog-homepage")
         + 'expect(app.count("id:tab-port")).toBe(0)\n' + shot("sources"))


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--frankenphp", nargs=2, type=Path, required=True)
parser.add_argument("--mode", choices=("service", "group", "tray", "static", "download", "default", "narrow", "startup-logs", "logs", "restart"), default="service")
parser.add_argument("--alternate", action="store_true", help="Use the second version for the default empty-site flow")
args = parser.parse_args()
shots = args.screenshots_dir.resolve()
shots.mkdir(parents=True, exist_ok=True)
frozen = ("rebuilt App.tsx", "connected, build 2", "hot reload", "Rust code changed")
enter = press("nav-frankenphp") + wait("frankenphp-tabs")
with tempfile.TemporaryDirectory(prefix="flyenv-franken-native-") as tmp, socket.socket() as reserved:
    base = Path(tmp).resolve()
    home = base / "app"
    home.mkdir()
    if args.mode in ("logs", "startup-logs"):
        (home / "settings.json").write_text(json.dumps(dict(locale="zh-CN", theme="light", accent="#409eff",
            editorConfig=dict(theme="auto", fontSize=16, lineHeight=2))))
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update({"node": False, "frankenphp": True, "startup-group": args.mode == "group"})
    if args.mode == "tray":
        for item in json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]:
            if item["id"].startswith("module.") and item["id"] != "module.frankenphp":
                flags["showItem"][item["id"].split(".", 1)[1]] = False
    visibility.write_text(json.dumps(flags))
    probe_env = {k: str(base) for k in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "TMPDIR", "PHPRC", "PHP_INI_SCAN_DIR")}
    profiles = {}
    for path in args.frankenphp:
        binary = path.resolve(strict=True)
        banner = subprocess.check_output([binary, "--version"], cwd=base, env=probe_env,
                                         stderr=subprocess.STDOUT, text=True, timeout=10)
        profiles[binary] = re.search(r"FrankenPHP v?([\d.]+).*? PHP v?([\d.]+) Caddy v?([\d.]+)", banner).groups()
    bins = sorted(profiles, key=lambda b: tuple(map(int, profiles[b][0].split("."))), reverse=True)
    profiles = [profiles[b] for b in bins]
    assert profiles[0][0] != profiles[1][0]
    first, other = (quote(str(b), safe="") for b in bins)
    env = application_environment(base, base / "fnm", base / "nvm")
    env["PATH"] = os.pathsep.join([*(str(b.parent) for b in reversed(bins)), env["PATH"]])
    reserved.bind(("127.0.0.1", 0))
    port = reserved.getsockname()[1]
    reserved.listen()
    module = home / "frankenphp"
    config = module / "Caddyfile"
    www = base / "web"
    www.mkdir()
    (www / "probe.php").write_text(
        "<?php file_put_contents('php://stdout', 'native-out-'.PHP_VERSION.PHP_EOL); "
        "file_put_contents('php://stderr', 'native-error-'.PHP_VERSION.PHP_EOL); echo PHP_SAPI.':'.PHP_VERSION;")
    with live_window("App.tsx", home, env=env, startup_timeout=600, background=args.mode != "tray",
                     reject_log=frozen) as step:
        try:
            step(enter + wait("service-start-" + first) + wait("service-start-" + other) + selected(first)
                 + no_service_footer("Stopped")
                 + "".join(f'expect(app.texts().includes("{field}")).toBe(true)\n'
                           for profile in profiles for field in profile[1:]))
            if args.mode == "service":
                step("".join(f'await app.setViewport({width},800)\n' + shot(f"service-{width}")
                             for width in (1200, 1440, 800)) + 'await app.setViewport(1200,800)\n')
            if args.mode == "startup-logs":
                reserved.close()
                startup_logs()
            elif args.mode == "logs":
                reserved.close()
                log_card()
            elif args.mode == "narrow":
                reserved.close()
                narrow()
            else:
                if args.mode == "default":
                    default_start()
                step(press("tab-config") + wait("frankenphp-config-editor")
                     + 'await app.waitUntil(()=>app.enabled("id:config-default"))\nexpect(app.count("id:config-check")).toBe(0)\n')
                default = (module / "Caddyfile.default").read_text()
                assert config.read_text() == default and "frankenphp" in default and ":8181" not in default
                contents = default + (f'\nhttp://127.0.0.1:{port} {{\n bind 127.0.0.1\n root * "{www}"\n php_server\n}}\n')
                if args.mode in ("restart", "tray"):
                    contents = contents.replace("# num_threads <num_threads>", "num_threads 2")
                    assert "num_threads 2" in contents
                step('await app.paste("id:frankenphp-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                     'await app.paste("id:frankenphp-config-editor",{text:' + json.dumps(contents) + '})\n'
                     'await app.keyboard.press("mod+s")\n' + wait("notice-success")
                     + 'expect(app.accessibility("id:notice-success").label).toContain("Saved")\n'
                     + press("notice-close") + shot("config-" + args.mode) + press("tab-service"))
                assert config.read_text() == contents and (module / "Caddyfile.default").read_text() == default
                print("first row selected by version, edited Caddyfile persisted", args.mode, flush=True)
                if args.mode == "service":
                    service()
                elif args.mode == "default":
                    reserved.close()
                    key = other if args.alternate else first
                    step(press("service-start-" + key) + running(key))
                    verify_owner(int(args.alternate))
                else:
                    reserved.close()
                    if args.mode in ("static", "download"):
                        static_install()
                    elif args.mode == "restart":
                        restart()
                    elif args.mode == "group":
                        group()
                    else:
                        step(press("switch-frankenphp") + running(first) + shot("sidebar"))
                        verify_owner(0)
                        stop_tray()
        except Exception:
            for log in module.glob("frankenphp*log"):
                print(log.name, log.read_text(errors="replace")[:500], flush=True)
            step(shot("failure-" + args.mode))
            raise
    assert not listener()
    if args.mode == "service":
        with live_window("App.tsx", home, env=env, startup_timeout=300, reject_log=frozen) as step:
            step(enter + selected(other) + press("service-start-" + other) + running(other))
            assert config.read_text() == contents
            verify_owner(1)
        assert not listener()
        print("reopened with saved row and config, shutdown reclaimed listener", flush=True)
    print(args.mode, "passed", flush=True)
