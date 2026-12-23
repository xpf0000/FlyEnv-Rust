"""Exercise the macOS installation menu on a disposable split-stream binary."""
import json
import os
from pathlib import Path
import select
import subprocess
import sys
import tempfile
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment, show_node_navigation


def wait(key):
    return f'await app.waitFor("id:{key}",{{timeout:18000}})\n'


def press(key):
    return wait(key) + f'await app.press("id:{key}")\n'


def host_pid():
    output = subprocess.check_output(["ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in output.splitlines() if len(line.split(None, 2)) == 3]
    [runner] = [p for p, parent, cmd in rows if parent == str(os.getpid()) and "nsh run App.tsx" in cmd]
    [host] = [p for p, parent, cmd in rows if parent == runner and "/nsh-app-flyenv-native-macos-host --dev-server " in cmd]
    return host


with tempfile.TemporaryDirectory(prefix="franken-open-", dir="/tmp") as temp:
    base = Path(temp).resolve()
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    path = home / "module-visibility.json"
    flags = json.loads(path.read_text())
    flags["showItem"].update(frankenphp=True, node=False)
    path.write_text(json.dumps(flags))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base))
    good = base / ("FlyEnv-Positive-replacement-" + base.name)
    failed = base / "broken version"
    for directory, body in [(good, "printf 'FrankenPHP v1.10.1 PHP 8.4.16 Caddy v2.10'\nprintf '.2 h1:fixture\\n' >&2"),
                            (failed, "echo incomplete >&2\nexit 9")]:
        directory.mkdir()
        binary = directory / "frankenphp"
        binary.write_text('#!/bin/sh\ntest "$1" = --version || exit 1\n' + body + '\n')
        binary.chmod(0o755)
    (good / ("FlyEnv-Finder-Witness-" + base.name)).touch()
    env["PATH"] = os.pathsep.join([str(good), str(failed), env["PATH"]])
    source = (root / "tests/ui/packaged-application.swift").read_text()
    anchor = '    case "verify-finder-selection":'
    assert source.count(anchor) == 1
    source = source.replace(anchor, '''    case "watch-finder-installation":
        return isPrivateFixture(base, prefix: "franken-open-") ? base : nil
''' + anchor).replace('guard isPrivateFixture(fixture), folder.lastPathComponent',
                       'guard isPrivateFixture(fixture, prefix: "franken-open-"), folder.lastPathComponent')
    swift = base / "finder.swift"
    swift.write_text(source)
    subprocess.run(["swiftc", swift, "-o", base / "driver"], check=True)
    key = quote(str(good / "frankenphp"), safe="")
    invalid = quote(str(failed / "frankenphp"), safe="")
    shot = str(Path(sys.argv[1]).resolve() / "split-and-invalid.png")
    with live_window("App.tsx", home, env=env, startup_timeout=300, background=True,
                     reject_log=("rebuilt App.tsx", "connected, build 2", "hot reload", "Rust code changed")) as step:
        step(press("nav-frankenphp") + wait("service-start-" + key) + wait("open-invalid-" + invalid)
             + f'expect(app.count("id:service-start-{invalid}")).toBe(0)\n'
             + 'expect(app.texts().includes("2.10.2")).toBe(true)\n'
             + f'await app.screenshot({json.dumps(shot)})\n')
        with subprocess.Popen([base / "driver", host_pid(), "nsh-app-flyenv-native-macos-host",
                               "watch-finder-installation", good], stdout=subprocess.PIPE, text=True) as observer:
            try:
                assert select.select([observer.stdout], [], [], 45)[0]
                assert observer.stdout.readline().strip() == "Ready to observe Finder"
                step(press("details-" + key) + press("command-open-" + key))
                result, _ = observer.communicate(timeout=40)
                print(result)
                assert observer.returncode == 0
            finally:
                if observer.poll() is None:
                    observer.terminate()
