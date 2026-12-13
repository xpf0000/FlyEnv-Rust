"""Exercise Erlang catalog confirmations and managed PTYs using private macOS manager fixtures."""
import argparse
import json
import os
from pathlib import Path
import runpy
import shlex
import shutil
from tempfile import TemporaryDirectory
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

ui = runpy.run_path(str(Path(__file__).with_name("verify-bun-deno.py")))
wait, press, action = (ui[key] for key in ("wait", "press", "action"))

# Standalone programs in a private prefix. Never fall through to another manager.
MANAGER = r'''#!/usr/bin/env python3
import json
import os
from pathlib import Path
import sys
import time

exe = Path(sys.argv[0])
base = exe.parent
if not (base / "erlang-test").exists() or exe.name not in ("brew", "port"):
    sys.exit(120)
args = sys.argv[1:]
command = " ".join([exe.name, *args])
with (base / "calls").open("a") as log:
    print(command, file=log)
name = "erlang@26"
keg = base / "Cellar" / name / "26.2.5"
binary = keg / "bin/erl"
receipt = keg / "INSTALL_RECEIPT.json"
row = dict(name=name, full_name=name, tap="homebrew/core", versions=dict(stable=keg.name),
           installed=[dict(version=keg.name)] if receipt.exists() else [], outdated=False)
if args[0] in ("install", "uninstall", "clean"):
    if not (os.isatty(0) and os.isatty(1) and os.getuid() != 0):
        sys.exit(121)
    with (base / "pty").open("a") as log:
        print(command, file=log)
    print("Private PTY", command, flush=True)
if command == "brew --prefix":
    print(base)
elif command == "brew --cellar":
    print(base / "Cellar")
elif args[0] == "shellenv":
    print(f'export HOMEBREW_CELLAR="{base}/Cellar";')
elif command == "brew search -q --formula /^erlang@[0-9.]+$/":
    print(name)
elif command == "brew info --json --formula erlang erlang@26":
    print(json.dumps([dict(full_name="erlang", versions=dict(stable="27.3.4"), installed=[]), row]))
elif command in ("brew info --json=v2 --formula homebrew/core/erlang@26",
                "brew info --json=v2 --installed --formula"):
    print(json.dumps(dict(formulae=[row])))
elif command == "brew outdated --json=v2 --formula homebrew/core/erlang@26":
    print(json.dumps(dict(formulae=[])))
elif command in ("brew install --formula --verbose homebrew/core/erlang@26",
                 "brew uninstall --formula --verbose homebrew/core/erlang@26"):
    for flag in ("NO_AUTO_UPDATE", "NO_ANALYTICS", "NO_INSTALL_CLEANUP"):
        assert os.environ["HOMEBREW_" + flag] == "1"
    if args[0] == "install":
        time.sleep(.8)
        binary.parent.mkdir(parents=True)
        receipt.write_text(json.dumps(dict(source=dict(tap="homebrew/core"))))
        binary.write_text('#!/bin/sh\n[ "$*" = "-version" ] || exit 1\necho "BEAM emulator version 14.2.5" >&2\n')
        binary.chmod(0o700)
    else:
        binary.unlink()
        binary.parent.rmdir()
        receipt.unlink()
        keg.rmdir()
elif command == "port search --name --line --regex ^erlang[0-9]*$":
    print("erlang\t27.3.4\tlang\tThe Erlang Programming Language")
    print("erlang26\t26.2.5\tlang\tUnrelated port")
elif command == "port clean -v erlang":
    if (base / "fail-clean").exists():
        sys.exit(23)
elif command in ("port install -v erlang", "port uninstall --follow-dependents -v erlang"):
    (base / "port-action").write_text(args[0])
else:
    sys.exit(2)
'''


def decision(command, confirm):
    # Check the complete pinned command *before* allowing the application to open a PTY.
    message = json.dumps("Run this package operation?\n" + command)
    reply = "Confirm" if confirm else "Cancel"
    return f'''let shown=null
app.onDialog(d=>{{
  shown=d.message
  return shown==={message} ? "{reply}" : "Cancel"
}})
'''


def verify(base, shots):
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update(node=False, erlang=True)
    visibility.write_text(json.dumps(settings))
    (home / "settings.json").write_text(json.dumps(dict(locale="en", theme="light", accent="#409eff")))
    user = base / "user"
    user.mkdir()
    env = application_environment(base, base / "fnm", base / "nvm")
    managers = base / "private managers"
    cellar = managers / "Cellar"
    cellar.mkdir(parents=True)
    (managers / "erlang-test").touch()
    env.update(PATH=str(managers) + os.pathsep + env["PATH"], HOME=str(user), ZDOTDIR=str(user),
               CFFIXED_USER_HOME=str(user), HOMEBREW_CELLAR=str(cellar), HOMEBREW_CACHE=str(base / "cache"))
    for name in ("brew", "port"):
        path = managers / name
        path.write_text(MANAGER)
        path.chmod(0o700)
        assert shutil.which(name, path=env["PATH"]) == str(path)
    pty = managers / "pty"
    calls = managers / "calls"
    runtime = cellar / "erlang@26/26.2.5/bin/erl"
    selected = "select-" + quote(str(runtime), safe="")
    brew = "change-brew-erlang%4026"
    port = "change-port-erlang"
    # The original Erlang portinfo checks this launcher, independently of package receipts.
    system = Path("/opt/local/lib/erlang/bin/erl")
    identity = system.stat() if system.exists() else None
    verb = "uninstall --follow-dependents" if identity else "install"
    port_label = "Uninstall" if identity else "Install"

    def shot(state):
        return f'await app.screenshot({json.dumps(str(shots / ("erlang-" + state + ".png")))})\n'

    def request(button, command, confirm=True):
        expected = json.dumps("Run this package operation?\n" + command)
        return (decision(command, confirm) + press(button)
                + 'await app.waitUntil(()=>shown!==null)\n' + f'expect(shown).toBe({expected})\n')

    def finish(button, expected, code, screenshot):
        return (press("terminal-hide") + action(button, expected)
                + 'await app.waitUntil(()=>app.texts().some(s=>s.includes('
                + json.dumps(f"Package command exited with code {code}.") + ')),{timeout:30000})\n'
                + shot(screenshot) + 'if(app.count("id:notice-close")) await app.press("id:notice-close")\n')

    def cancel(button, command, expected):
        before = pty.read_bytes() if pty.exists() else b""
        steps(request(button, command, False) + action(button, expected)
              + 'expect(app.count("id:terminal-hide")).toBe(0)\n')
        assert (pty.read_bytes() if pty.exists() else b"") == before

    def refreshed(after, query):
        records = calls.read_text().splitlines()
        assert query in records[len(records) - records[::-1].index(after):], records

    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(press("nav-erlang") + wait("erlang-tabs")
              + 'expect(app.texts().some(text=>text.includes("missing field"))).toBe(false)\n'
              + press("tab-service") + wait("service-refresh")
              + press("tab-versions") + wait("tab-brew") + wait("tab-port")
              + 'expect(app.count("id:tab-static")).toBe(0)\n' + wait("copy-catalog-brew-erlang-27.3.4")
              + wait("copy-catalog-brew-erlang%4026-26.2.5") + action(brew, "Install"))
        expected_pty = []
        for operation, next_action in (("install", "Uninstall"), ("uninstall", "Install")):
            args = operation + " --formula --verbose homebrew/core/erlang@26"
            command = shlex.quote(str(managers / "brew")) + " " + args
            if operation == "install":
                cancel(brew, command, "Install")
                assert not runtime.exists()
            steps(request(brew, command) + wait("terminal-surface") + shot("brew-pty-" + operation)
                  + finish(brew, next_action, 0, "brew-" + operation))
            expected_pty.append("brew " + args)
            assert pty.read_text().splitlines() == expected_pty
            refreshed(expected_pty[-1], "brew info --json --formula erlang erlang@26")
            assert runtime.is_file() == (operation == "install")
            installed = (wait(selected) + f'expect(app.accessibility("id:{selected}").label.includes("14.2.5")).toBe(true)\n'
                         if operation == "install" else f'expect(app.count("id:{selected}")).toBe(0)\n')
            steps(press("tab-service") + wait("service-refresh") + installed + shot("service-" + operation)
                  + press("tab-versions") + action(brew, next_action))

        prefix = shlex.quote(str(managers / "port"))
        command = f"{prefix} clean -v erlang\n{prefix} {verb} -v erlang"
        steps(press("tab-port") + action(port, port_label) + wait("copy-catalog-port-erlang-27.3.4")
              + 'expect(app.count("id:change-port-erlang26")).toBe(0)\n'
              + f'expect(app.count("id:port-installed-erlang")).toBe({int(bool(identity))})\n')
        cancel(port, command, port_label)
        failure = managers / "fail-clean"
        failure.touch()
        steps(request(port, command) + finish(port, port_label, 23, "port-clean-failed"))
        expected_pty.append("port clean -v erlang")
        assert pty.read_text().splitlines() == expected_pty and not (managers / "port-action").exists()
        refreshed(expected_pty[-1], "port search --name --line --regex ^erlang[0-9]*$")
        failure.unlink()
        steps(request(port, command) + finish(port, port_label, 0, "port-retry"))
        expected_pty.extend(["port clean -v erlang", f"port {verb} -v erlang"])
        assert pty.read_text().splitlines() == expected_pty
        assert (managers / "port-action").read_text() == verb.split()[0]
        refreshed(expected_pty[-1], "port search --name --line --regex ^erlang[0-9]*$")
    assert (system.stat() if system.exists() else None) == identity
    assert "port installed" not in calls.read_text()
    print("Erlang private PTYs, catalog and installed refresh, cancel, clean failure and retry passed:", expected_pty)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    output = parser.parse_args().screenshots_dir.resolve()
    output.mkdir(exist_ok=True, parents=True)
    with TemporaryDirectory(prefix="flyenv-erlang-catalog-", dir="/tmp") as tmp:
        verify(Path(tmp).resolve(), output)
