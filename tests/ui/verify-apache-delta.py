"""Apache AppKit checks. The defaults probe uses a private distribution fixture."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import signal
import shlex
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from mailpit_window import enter, frozen
from migration_probes import no_service_footer, top_error
from native_window import live_window
from node_window import application_environment

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("mode", choices=["defaults", "export", "packages", "installed", "removed", "transition", "commands", "panels", "cancel", "logs", "frames", "direct", "common", "versions", "unexpected", "invalid", "valid"])
parser.add_argument("shots", type=Path, nargs="?")
parser.add_argument("--mirror", type=Path)
args = parser.parse_args()
if args.mode == "defaults" and args.mirror:
    parser.error("the isolated fixture is not renderer evidence")
if not args.shots and args.mode != "defaults":
    parser.error("a screenshot directory is required")
shots = args.shots.resolve() if args.shots else None
if shots:
    shots.mkdir(exist_ok=True, parents=True)
enter = enter.replace("mailpit", "apache")
bins = [] if args.mode == "defaults" else [Path(f).resolve(strict=True) for f in ("/opt/homebrew/bin/httpd", "/usr/sbin/httpd")]
keys = [quote(str(b), safe="") for b in bins]
if bins:
    start, stop = ("service-" + action + "-" + keys[0] for action in ("start", "stop"))


def wait(widget):
    return f'await app.waitFor("id:{widget}",{{timeout:25000}})\n'


def press(widget):
    return wait(widget) + f'await app.press("id:{widget}")\n'


def shot(name):
    if not shots:
        return ""
    return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(shots / (name + ".png")))})\n'


def first(step, index):
    step(enter + wait(start) + wait("service-start-" + keys[1])
         + 'await app.waitUntil(()=>app.accessibility("id:tab-service")?.selected===true)\n'
         + f'await app.waitUntil(()=>app.accessibility("id:select-{keys[index]}")?.selected===true)\n'
         + no_service_footer("Stopped"))
    assert json.loads((owner / "preferences.json").read_text())["selected"] == str(bins[index])
    print("automatic selection", bins[index], flush=True)


def host_pid():
    rows = subprocess.check_output(["ps", "-axo", "pid=,ppid=,command="], text=True).splitlines()
    processes = [row.split(None, 2) for row in rows if len(row.split(None, 2)) == 3]
    runners = {pid for pid, parent, cmd in processes if parent == str(os.getpid()) and "nsh run App.tsx" in cmd}
    [host] = [pid for pid, parent, cmd in processes if parent in runners and "/nsh-app-flyenv-native-macos-host --dev-server " in cmd]
    return host


def commands(step):
    binary = bins[0]
    key = quote(str(binary), safe="")

    step(
        f'await app.hover("id:note-cell-{key}")\n'
        + press("note-" + key)
        + wait("edit-note-" + key)
        + f'await app.type("id:edit-note-{key}","Local")\nawait app.keyboard.press("enter")\nawait app.wait(700)'
    )
    assert "Local" in (home / "apache/preferences.json").read_text()
    step('app.onDialog(()=>"Confirm")\n' + press("environment-" + key) + "await app.wait(1500)")
    managed = home / "command-env"
    assert (managed / "env/apache/bin/httpd").resolve(strict=True) == binary
    step(
        f'await app.hover("id:details-{key}")\n'
        + wait("command-alias-" + key)
        + f'expect(app.layout("id:command-path-{key}").y < app.layout("id:command-alias-{key}").y).toBe(true)\n'
        + shot("menu")
        + press("command-alias-" + key)
        + press("alias-add")
        + 'await app.type("id:alias-name","localhttpd")\n'
        + press("alias-save")
        + 'await app.waitUntil(()=>!app.count("id:alias-editor"))\n'
        + shot("alias")
    )
    profiles = managed / "profiles"
    assert "FlyEnv managed commands" in (profiles / ".zshrc").read_text()
    result = subprocess.check_output(
        ["/bin/zsh", "-lic", "whence -p httpd; whence -p localhttpd; localhttpd -v"],
        cwd=home,
        env={"HOME": str(home), "ZDOTDIR": str(profiles), "PATH": "/usr/bin:/bin"},
        text=True,
        timeout=25,
    )
    selected, alias, *banner = result.strip().splitlines()
    assert Path(selected).resolve(strict=True) == binary
    assert Path(alias) == managed / "alias/localhttpd"
    assert "Apache/2.4.66" in " ".join(banner)
    print("private login, PATH and alias matched")


def panels(step):
    path = config(step, 0)
    saved = path.read_text()
    driver = base / "driver"
    subprocess.run(["swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", driver], check=True)
    drive = [driver, host_pid(), "nsh-app-flyenv-native-macos-host"]
    source = input_dir / "Legacy.conf"
    legacy = 'ServerRoot "/legacy"\nListen 80\nTimeout 139\n<Directory />\nTimeout 7\n</Directory>\nIncludeOptional "/legacy/*.conf"\n'
    source.write_text(legacy)
    dest = base / "Apache-Export"
    dest.mkdir()

    def panel(action, command, target):
        step(press("config-" + action))
        subprocess.run(drive + [command, target], timeout=90, check=True)

    for action, dialog in ([("import", "open"), ("export", "save")] if args.mode == "cancel" else []):
        for _ in range(2):
            panel(action, "cancel-" + dialog + "-panel", base)
            step('await app.waitUntil(()=>app.enabled("id:config-import"))')
        print(action, "cancelled twice", flush=True)
    if args.mode == "cancel":
        return
    # A detached NSH file panel can dispatch the default action before the
    # next attached responder runs. Only claim the confirmed merge here.
    if args.mode == "export":
        step(press("tab-common") + wait("common-Timeout")
             + 'await app.paste("id:common-Timeout",{text:"1"})\nawait app.keyboard.press("mod+a")\n'
             + 'await app.paste("id:common-Timeout",{text:"139"})\n' + press("tab-code")
             + 'await app.waitUntil(()=>app.texts().includes("Timeout 139"))')
    else:
        ready = source.with_name("panel-ready")
        ready.unlink(missing_ok=True)
        step(press("config-import"))
        native = subprocess.Popen(drive + ["import-private-config", source])
        try:
            deadline = time.monotonic() + 140
            while not ready.exists() and native.poll() is None and time.monotonic() < deadline:
                time.sleep(.05)
            assert ready.exists(), "Open panel did not locate the private input"
            step('app.onDialog(()=>"Confirm")\n' +
                 'await app.waitUntil(()=>app.enabled("id:config-export"),{timeout:18000})\n' +
                 'console.log("dialog trace",JSON.stringify(app.dialogs()),app.texts().slice(-5))\n' +
                 'expect(JSON.stringify(app.dialogs()).includes("Timeout 139")).toBe(true)\n' +
                 'await app.waitUntil(()=>app.texts().includes("Timeout 139"))')
        finally:
            try:
                assert native.wait(timeout=45) == 0
            finally:
                if native.poll() is None:
                    native.terminate()
                    native.wait(timeout=5)
        assert source.read_text() == legacy and path.read_text() == saved
        print("Confirmed merge, original and saved bytes unchanged", flush=True)
    panel("export", "export-private-config", dest)
    step('await app.waitUntil(()=>app.enabled("id:config-save"))')
    [exported] = list(dest.glob("*.conf"))
    assert exported.read_text() == saved.replace("Timeout 120", "Timeout 139")
    assert source.read_text() == legacy and path.read_text() == saved
    step(press("config-default") + 'await app.waitUntil(()=>app.texts().includes("Timeout 120"))')
    print("export and default confirmed", flush=True)


def frames(step):
    step(shot("first-1200") + "await app.setViewport(1440,800)\n" + shot("first-1440")
         + press("sidebar-fold") + shot("folded") + press("sidebar-fold")
         + "await app.setViewport(800,800)\n" + wait("service-table-scroll") + shot("first-800")
         + 'const x=id=>app.layout("id:service-"+id+"-heading").x\n'
         + 'const a=x("actions"), c=x("controls"), offset=x("alias")\n'
         + 'await app.scroll("id:service-table-scroll",300)\n'
         + 'await app.waitUntil(()=>x("alias") < offset-20)\n'
         + 'expect(Math.abs(x("actions")-a)).toBeLessThan(2)\n'
         + 'expect(Math.abs(x("controls")-c)).toBeLessThan(2)\n' + shot("scroll")
         + press("details-" + keys[0]) + wait("service-close-detail") + shot("detail")
         + press("service-close-detail") + wait(start))
    # Red-channel threshold isolates the saturated blue Apache feather at 2x.
    # Locate the selected row dynamically because the sidebar also contains other modules.
    for width in (800, 1200, 1440):
        x = 4 if width == 800 else 48
        data = subprocess.check_output(["magick", str(shots / f"first-{width}.png"),
            "-crop", f"80x1600+{x}+0", "-depth", "8", "rgb:-"])
        pixels = [(i % 80, i // 80) for i, (r, g, b) in enumerate(zip(data[::3], data[1::3], data[2::3]))
                  if r < 115 and b > 200 and g < 180]
        bounds = [max(axis) - min(axis) + 1 for axis in zip(*pixels)]
        assert len(bounds) == 2 and all(31 <= extent <= 33 for extent in bounds), (width, bounds)
        print(width, "sidebar painted pixels", bounds, flush=True)
    print("1200, 1440, folded, 800, fixed columns, details and return", flush=True)


def default_fixture():
    # No installed binary, package manager, system config or listening socket is
    # needed. Fail once at -t, after first-start file creation but before binding.
    prefix = base / "Apache installation"
    binary = prefix / "bin/httpd"
    binary.parent.mkdir(parents=True)
    binary.write_text("""#!/bin/sh
case "$1" in
    -v) echo 'Server version: Apache/2.4.999 (Unix)' ;;
    -V) echo ' -D SERVER_CONFIG_FILE="conf/distribution.conf"' ;;
    -l) echo 'event.c
mod_authz_core.c
mod_unixd.c
mod_log_config.c
mod_dir.c' ;;
    -d) for arg do
            if [ "$arg" = -t ]; then
                [ -f "${0%/*}/save-enabled" ] && exit 0
                echo 'isolated configuration check' >&2
                exit 1
            fi
        done
        exit 70 ;;
    *) exit 71 ;;
esac
""")
    binary.chmod(0o700)
    (owner / "initialized").touch()
    (owner / "preferences.json").write_text(json.dumps(dict(selected=str(binary), notes={}, dirs=[str(binary.parent)])))
    return binary


def fixture_start(step, row, path):
    # The first failure must not publish an invented fallback or even a
    # differently named file. Then retry with the previously missing source.
    start_row = press("service-start-" + row)
    step(start_row + top_error(None) + press("message-close"))
    assert not list(path.parent.iterdir()), "missing distribution must not create a configuration"
    source = bins[0].parent.parent / "conf/distribution.conf"
    source.parent.mkdir()
    data = (f"# untouched {base.name} = 甲乙\n"
            '# LoadModule rewrite_module modules/rewrite.so\n#ServerName www.example.test\n'
            'Listen 8080\nUser _www\nGroup _www\nDocumentRoot "/vendor root"\n'
            'ErrorLog "vendor/error"\nCustomLog "vendor/access" common\n'
            'CustomLog "vendor/other" combined\n<Directory "/vendor root">\n'
            '    Timeout 7\n    Require all denied\n</Directory>\nInclude conf/extra.conf\n').encode()
    source.write_bytes(data)
    step(start_row + top_error("isolated configuration check") + press("message-close"))
    assert source.read_bytes() == data, "installation changed before the original comparison"
    assert {p.name for p in path.parent.iterdir()} == {path.name, path.with_suffix(".default.conf").name}
    (bins[0].parent / "save-enabled").touch()
    return source, data


def config(step, index):
    path = owner / "common/conf" / (hashlib.md5(os.fsencode(bins[index])).hexdigest() + ".conf")
    step(press("tab-config") + wait("apache-config-editor")
         + 'await app.waitUntil(()=>app.texts().includes("No config file found, please reselect the version"))\n'
         + 'expect(app.enabled("id:config-default")).toBe(false)\n'
         + 'expect(app.enabled("id:config-save")).toBe(false)\n' + shot("before-start"))
    assert not path.exists() and not path.with_suffix(".default.conf").exists()
    row = keys[index]
    if args.mode == "defaults":
        assert not list(path.parent.iterdir()), "opening the page created files before first start"
        step(press("tab-service"))
        source, data = fixture_start(step, row, path)
    else:
        step(press("tab-service") + press("service-start-" + row) + wait("service-stop-" + row)
             + press("service-stop-" + row) + wait("service-start-" + row))
    compare = ["node", Path(__file__).parents[1] / "parity/apache-default.cjs", home, bins[index]]
    subprocess.run(compare, check=True)
    if args.mode == "defaults":
        # Both copies can agree yet be wrong. Change only an untouched comment,
        # keeping all directives valid and both file sizes identical.
        backup = path.with_suffix(".default.conf")
        original = path.read_bytes()
        changed = original.replace(b"# untouched ", b"# rewritten ", 1)
        assert changed != original and len(changed) == len(original)
        try:
            for file in (backup, path):
                file.write_bytes(changed)
                result = subprocess.run(compare, env=dict(os.environ, NODE_OPTIONS="--unhandled-rejections=warn"),
                                        text=True, capture_output=True)
                assert result.returncode == 1 and "AssertionError" in result.stderr and str(file) in result.stderr, result
                print("rejected modified", file.name, flush=True)
        finally:
            path.write_bytes(original)
            backup.write_bytes(original)
        assert source.read_bytes() == data
    step(press("tab-config") + wait("apache-config-editor")
         + 'await app.waitUntil(()=>app.texts().includes("Timeout 120") && app.enabled("id:config-default"))\n')
    return path


def common(step):
    path = config(step, 0)
    before = path.read_text()
    default = path.with_suffix(".default.conf")
    assert default.read_text() == before and "DocumentRoot" in before
    if args.mirror:
        # Only first-use and Common are byte-paired. The other file and logs exercise
        # the renderer's path mapping with explicitly synthetic, distinct contents.
        args.mirror.mkdir(exist_ok=True, parents=True)
        rows = []
        for i, binary in enumerate(bins):
            banner = subprocess.check_output([binary, "-v"], text=True)
            rows.append(dict(bin=str(binary), path=str(binary.parent.parent),
                             version=banner.split("Apache/")[1].split()[0],
                             enable=True, typeFlag="apache", inPath=i == 0))
        (args.mirror / "profiles.json").write_text(json.dumps(dict(rows=rows, path=env["PATH"].split(os.pathsep))))
        (args.mirror / "apache-0.conf").write_bytes(path.read_bytes())
        (args.mirror / "apache-1.conf").write_text("# FlyEnv private Apache configuration\nListen 127.0.0.1:18089\nLogLevel warn\n")
        for kind in ("error", "access"):
            (args.mirror / f"apache-{kind}.log").write_text(f"Apache {kind} fixture\n")
    step(shot("raw") + press("tab-common") + wait("common-Timeout")
         + 'await app.waitUntil(()=>app.value("id:common-Timeout")==="120")\n'
         + ''.join(wait("common-" + key) for key in ["KeepAlive", "KeepAliveTimeout", "MaxKeepAliveRequests", "LimitRequestBody"])
         + ''.join(f"await app.setViewport({w},800)\n" + shot(f"common-{w}") for w in (1200, 800, 1440)))
    step('await app.paste("id:common-Timeout",{text:"1"})\nawait app.keyboard.press("mod+a")\n'
         'await app.paste("id:common-Timeout",{text:"137"})\n'
         + press("config-save") + press("notice-close") + press("tab-code") + shot("edited"))
    assert path.read_text() == before.replace("Timeout 120", "Timeout 137")
    stamp = path.stat().st_mtime_ns
    step(press("config-save") + 'await app.wait(500)\n')
    assert path.stat().st_mtime_ns == stamp
    assert default.read_text() == before
    # Confirm the button reads the current disk copy, not the text cached at mount.
    default.write_text(before.replace("Timeout 120", "Timeout 123"))
    step(press("config-default") + 'await app.waitUntil(()=>app.texts().includes("Timeout 123"))\n')
    assert path.read_text() == before.replace("Timeout 120", "Timeout 137"), "restore must only change the draft"
    default.write_text(before)
    step(press("config-default") + 'await app.waitUntil(()=>app.texts().includes("Timeout 120"))\n' + shot("restored"))
    assert path.read_text() == before.replace("Timeout 120", "Timeout 137")
    step(press("config-save") + press("notice-close"))
    assert path.read_text() == default.read_text() == before
    print("Timeout 120 -> 137, repeat unchanged, default draft restored before explicit save", flush=True)


def stopped(pid):
    for _ in range(100):
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            with socket.socket() as check:
                if check.connect_ex(("127.0.0.1", 18089)) != 0:
                    return
        time.sleep(.1)
    raise AssertionError("PID or port not released")


def direct(step, occupied):
    if args.mode == "direct":
        step(press(start) + top_error("18089", window_width=1200) + shot("occupied") + press("message-close")
             + wait(start) + 'await app.wait(1300)\nexpect(app.count("id:message-error")).toBe(0)\n')
        step(press(start) + top_error("18089") + "await app.wait(6500)\n"
             + 'expect(app.count("id:message-error")).toBe(0)\n')
        print("occupied twice, manual and automatic dismissal", flush=True)
    occupied.close()
    step(press(start) + wait(stop) + no_service_footer("Stopped") + shot("running" if args.mode == "direct" else "before-exit"))
    [pidfile] = (owner / "runtime").glob("run-*/httpd.pid")
    pid = int(pidfile.read_text().strip())
    process = subprocess.check_output(["ps", "-p", str(pid), "-o", "command="], text=True)
    assert str(bins[0]) in process and str(owner) in process, process
    assert "FlyEnv Apache" in subprocess.check_output(
        ["/usr/bin/curl", "--noproxy", "*", "-fsS", "--max-time", "3", "http://127.0.0.1:18089/"], text=True)
    print("httpd", process.strip(), "PID", pid, "HTTP 200", flush=True)
    if args.mode == "unexpected":
        os.kill(pid, signal.SIGTERM)
        step(top_error("Apache") + shot("unexpected") + press("message-close") + wait(start)
             + 'await app.wait(3000)\nexpect(app.count("id:message-error")).toBe(0)\n')
    else:
        step(press(stop) + wait(start))
    stopped(pid)
    print("PID and port released", flush=True)


with tempfile.TemporaryDirectory(prefix="flyenv-apache-delta-", dir="/tmp" if args.mode in ("panels", "export", "cancel") else None) as temporary, socket.socket() as web:
    base = Path(temporary).resolve()
    home = base / "state"
    owner = home / "apache"
    owner.mkdir(parents=True)
    (home / "module-visibility.json").write_text(json.dumps({"showItem": {"apache": True}, "onboardingVersion": 1}))
    (home / "settings.json").write_text(json.dumps({"locale": "en", "theme": "light", "accent": "#409eff"}))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base))
    if args.mode == "defaults":
        bins.append(default_fixture())
        keys.append(quote(str(bins[0]), safe=""))
    if args.mode == "packages":
        import shutil
        manager = base / "private managers"
        manager.mkdir()
        (manager / "isolated-test").touch()
        (manager / "Cellar").mkdir()
        (manager / "pause").touch()
        for name in ("brew", "port"):
            exe = manager / name
            shutil.copyfile(Path(__file__).resolve().parents[1] / "fixtures/server-catalog/manager.py", exe)
            exe.chmod(0o700)
        env["PATH"] = str(manager) + os.pathsep + env["PATH"]
    if args.mode == "transition":
        candidate = base / "delayed/bin/httpd"
        candidate.parent.mkdir(parents=True)
        (candidate.parent.parent / "modules").symlink_to(bins[0].parent.parent / "lib/httpd/modules")
        candidate.write_text('#!/bin/sh\nfor arg do\nif [ "$arg" = FOREGROUND ]; then\n'
                             f'echo once >> "{base}/launched"\nsleep 3\nfi\ndone\nexec "{bins[0]}" "$@"\n')
        candidate.chmod(0o700)
        (owner / "initialized").touch()
        (owner / "preferences.json").write_text(json.dumps(dict(selected=str(candidate), notes={}, dirs=[str(candidate.parent)])))
        key = quote(str(candidate), safe="")
        delayed_start, delayed_stop = "service-start-" + key, "service-stop-" + key
    if args.mode in ("invalid", "valid"):
        (owner / "initialized").touch()
        preferred = bins[1] if args.mode == "valid" else base / "gone"
        (owner / "preferences.json").write_text(json.dumps({"selected": str(preferred), "notes": {}, "dirs": []}))
    if args.mode == "direct":
        web.bind(("127.0.0.1", 18089))
        web.listen()
    with live_window("App.tsx", home, env=env, startup_timeout=900, reject_log=frozen, background=args.mode not in ("panels", "cancel", "export")) as step:
        index = int(args.mode == "valid")
        if args.mode == "transition":
            step(enter + wait(delayed_start) + press(delayed_start) + 'await app.waitFor("label:Loading…")\n'
                 + f'expect(app.enabled("id:{delayed_start}")).toBe(false)\n'
                 + f'expect(app.enabled("id:{start}")).toBe(false)\n'
                 + no_service_footer("Stopped") + shot("starting") + press("tab-error") + press("tab-service")
                 + wait(delayed_stop) + no_service_footer("Stopped"))
            assert (base / "launched").read_text().splitlines() == ["once"]
            assert "FlyEnv Apache" in subprocess.check_output(
                ["/usr/bin/curl", "--noproxy", "*", "-fsS", "--max-time", "3", "http://127.0.0.1:18089/"], text=True)
            [pidfile] = (owner / "runtime").glob("run-*/httpd.pid")
            pid = int(pidfile.read_text())
            step(press(delayed_stop) + wait(delayed_start))
            stopped(pid)
            print("delayed launch once, HTTP 200, port and PID released", pid)
            raise SystemExit(0)
        if args.mode == "defaults":
            step(enter + wait("service-start-" + keys[0])
                 + f'await app.waitUntil(()=>app.accessibility("id:select-{keys[0]}")?.selected===true)\n')
        else:
            first(step, index)
        if args.mode == "packages":
            target = "change-brew-httpd"
            step(press("tab-versions") + wait(target))
            calls = manager / "calls"
            assert "brew info --json --formula httpd" in calls.read_text()
            # Never press an install control unless the isolated provider row is present.
            done = 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:18000})\n'
            step('expect(app.texts().includes("2.4.65")).toBe(true)\n'
                 + 'expect(app.accessibility("id:change-brew-httpd").label).toBe("Install")\n'
                 + press(target) + wait("brew-task-terminal") + press("tab-service")
                 + press("tab-versions") + wait("brew-task-terminal") + shot("brew-reattached"))
            (manager / "pause").unlink()
            step(done + press("brew-task-end") + wait(target))
            marker = manager / "brew-httpd"
            assert marker.exists() and "brew install --formula --verbose homebrew/core/httpd" in calls.read_text()
            step('app.onDialog(()=>"Cancel")\n' + press(target) + 'await app.wait(500)')
            assert marker.exists() and "brew uninstall" not in calls.read_text()
            expected = shlex.quote(str(manager / "brew")) + " uninstall --formula --verbose homebrew/core/httpd"
            step('app.onDialog(d=>JSON.stringify(d).includes('+json.dumps(expected)+')?"Confirm":"Cancel")\n'
                 + press(target) + done + press("brew-task-end") + wait(target))
            assert not marker.exists() and "brew uninstall --formula --verbose homebrew/core/httpd" in calls.read_text()
            print("AppKit fixture PTY reattach, install, cancel uninstall, uninstall, refresh", flush=True)
        elif args.mode in ("installed", "removed"):
            installed = args.mode == "installed"
            macports = Path("/opt/local/sbin/httpd")
            assert macports.exists() == installed
            action = "Uninstall" if installed else "Install"
            row = quote(str(macports.resolve()), safe="")
            step(press("tab-versions") + press("tab-port") + wait("change-port-apache2")
                 + f'await app.waitUntil(()=>app.accessibility("id:change-port-apache2")?.label==="{action}")\n'
                 + shot("port-" + args.mode) + 'app.onDialog(()=>"Cancel")\n' + press("change-port-apache2")
                 + 'expect(app.count("id:terminal-hide")).toBe(0)\n' + press("tab-service")
                 + f'expect(app.count("id:service-start-{row}")).toBe({int(installed)})\n')
            assert macports.exists() == installed
            print("MacPorts action", action, "cancelled and service discovery checked", flush=True)
            if installed:
                step(press("service-start-" + row) + wait("service-stop-" + row) + shot("port-running"))
                [pidfile] = (owner / "runtime").glob("run-*/httpd.pid")
                pid = int(pidfile.read_text())
                command = subprocess.check_output(["ps", "-p", str(pid), "-o", "command="], text=True)
                assert str(macports.resolve()) in command and str(owner) in command
                assert "FlyEnv Apache" in subprocess.check_output(
                    ["/usr/bin/curl", "--noproxy", "*", "-fsS", "--max-time", "3", "http://127.0.0.1:18089/"], text=True)
                step(press("service-stop-" + row) + wait("service-start-" + row))
                stopped(pid)
                print("MacPorts HTTP and cleanup", pid)
        elif args.mode == "commands":
            commands(step)
        elif args.mode == "logs":
            for kind in ("access", "error"):
                log = owner / "common/logs" / (kind + "_log")
                log.write_text("first-" + kind)
                step(press("tab-" + kind) + wait("apache-" + kind + "-log")
                     + f'await app.waitUntil(()=>app.texts().includes("first-{kind}"))')
                old = log.with_suffix(".old")
                log.rename(old)
                log.write_text("轮转-" + kind)
                step(press("log-refresh") + f'await app.waitUntil(()=>app.texts().includes("轮转-{kind}"))\n'
                     + shot("rotated-" + kind) + 'app.onDialog(()=>"Cancel")\n' + press("log-clear") + 'await app.wait(500)')
                assert log.read_text() == "轮转-" + kind
                step('app.onDialog(()=>"Confirm")\n' + press("log-clear") + 'await app.wait(700)')
                assert not log.read_bytes() and old.read_text() == "first-" + kind
                print(kind, "rotated, cancelled and cleared", flush=True)
        elif args.mode in ("panels", "cancel", "export"):
            with tempfile.TemporaryDirectory(prefix="flyenv-apache-delta-", dir="/tmp") as directory:
                input_dir = Path(directory).resolve()
                panels(step)
        elif args.mode == "frames":
            frames(step)
        elif args.mode in ("common", "defaults"):
            common(step)
        elif args.mode == "versions":
            step(press("tab-versions") + wait("tab-brew") + wait("tab-port")
                 + 'expect(app.count("id:tab-static")).toBe(0)\nawait app.wait(1800)\n'
                 + shot("brew-loading") + wait("change-brew-httpd") + shot("brew")
                 + press("tab-port") + wait("change-port-apache2") + shot("port")
                 + press("tab-service") + wait(start))
        elif args.mode in ("invalid", "valid"):
            config(step, index)
            step(press("tab-error") + wait("apache-error-log") + press("tab-access") + wait("apache-access-log"))
        else:
            direct(step, web)
