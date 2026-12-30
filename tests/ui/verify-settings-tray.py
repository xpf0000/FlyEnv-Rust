"""Switch the live macOS tray from General. Requires existing Accessibility access."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window, root
from node_window import application_environment

host_name = "nsh-app-flyenv-native-macos-host"


def private_pid():
    table = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,comm="], text=True)
    rows = [parts for line in table.splitlines() if len(parts := line.split(None, 2)) == 3]
    runners = {pid for pid, parent, name in rows if parent == str(os.getpid()) and Path(name).name == "nsh"}
    [host] = [pid for pid, parent, name in rows
              if parent in runners and Path(name).resolve() == (root / "target/debug" / host_name).resolve()]
    return host


def expect_panel(steps):
    steps('await app.waitUntil(()=>app.window("tray").state()?.visible===true)\n'
          'await app.waitUntil(()=>app.window("tray").state()?.focused===true)\n'
          'expect(app.window("main").state()?.focused).toBe(false)\n'
          'expect(app.window("tray").state()?.contentBounds.size).toEqual({width:270,height:435})\n'
          'expect(app.windowIds()).toEqual(["main","tray"])\n')


def expect_main(steps):
    steps('await app.waitUntil(()=>app.window("main").state()?.visible===true)\n'
          'await app.waitUntil(()=>app.windowIds().length===1)\n'
          'expect(app.windowIds()).toEqual(["main"])\nexpect(app.dialogs().length).toBe(0)\n')


with tempfile.TemporaryDirectory(prefix="flyenv-live-general-tray-") as folder:
    base = Path(folder).resolve()
    home = base / "app"
    user = base / "user"
    home.mkdir()
    user.mkdir()
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(user), ZDOTDIR=str(user))
    driver = base / "tray"
    subprocess.run(["swiftc", "tests/ui/packaged-application.swift", "-o", driver], cwd=root, check=True)
    catalog = json.loads((root / "docs/v1/INVENTORY.json").read_bytes())
    hidden = {entry["id"].removeprefix("module."): False for entry in catalog["entries"]
              if entry["id"].startswith("module.")}
    assert "startup-group" in hidden and "redis" in hidden
    (home / "module-visibility.json").write_text(json.dumps({"showItem": hidden, "onboardingVersion": 1}))
    prefs = home / "settings.json"
    initial = {"locale": "en", "theme": "light", "accent": "#409eff", "trayStyle": "modern", "autoCheck": False}
    prefs.write_text(json.dumps(initial))
    with live_window("App.tsx", home, env=env, startup_timeout=1350, reject_log=("menu icon ",)) as steps:
        steps('await app.waitFor("id:nav-settings")\nawait app.press("id:nav-settings")\n'
              'await app.waitFor("id:settings-tray-style")\n'
              'await app.scroll("id:setup-base-scroll", 900)\nawait app.wait(700)\n'
              'expect(String(app.accessibility("id:settings-tray-modern")?.checked)).toBe("true")\n')
        pid = private_pid()

        def status_item(command):
            assert private_pid() == pid
            arguments = (["choose-classic-tray-command", "Show Main Window"] if command == "show" else
                         ["inspect-general-tray", command])
            subprocess.run([driver, pid, host_name, *arguments], cwd=root, timeout=20, check=True)

        def choose(style):
            steps(f'await app.press("id:settings-tray-{style}")\n'
                  f'await app.waitUntil(()=>String(app.accessibility("id:settings-tray-{style}")?.checked) === "true")\n'
                  'await app.wait(280)\n')
            assert json.loads(prefs.read_text()) == {**initial, "trayStyle": style}
            print("Selected and committed", style, flush=True)

        status_item("modern")
        expect_panel(steps)
        choose("classic")
        expect_main(steps)
        status_item("classic")
        before = prefs.stat()
        choose("classic")
        assert (before.st_ino, before.st_mtime_ns) == (prefs.stat().st_ino, prefs.stat().st_mtime_ns)
        steps('await app.window("main").pressClose()\n'
              'await app.waitUntil(()=>app.window("main").state()?.visible===false)\n')
        status_item("show")
        expect_main(steps)
        choose("modern")
        status_item("modern")
        expect_panel(steps)
        status_item("modern")  # A second click closes the same panel.
        expect_main(steps)
        choose("classic")
        status_item("classic")
        steps('await app.scroll("id:setup-base-scroll",-900)\nawait app.wait(600)\n'
              'await app.press("id:settings-language")\nawait app.wait(300)\n'
              'await app.keyboard.press("end")\nawait app.wait(300)\n'
              'await app.press("text:zh - 中文-简体")\nawait app.waitFor("text:语言")\n')
        status_item("classic-zh")
        assert json.loads(prefs.read_text()) == {**initial, "locale": "zh-CN", "trayStyle": "classic"}
        print("PASS same process Modern -> Classic -> Modern, retained preference, Show, panel toggle and live translation")

    # Drive only the focus change through a fixture. The popup and its
    # closeOnBlur handling are the same ones the status item uses in App.tsx.
    with live_window("tests/ui/TrayProbe.tsx", home, env=env, startup_timeout=1350) as steps:
        steps('await app.waitFor("id:open-tray")\nawait app.press("id:open-tray")\n')
        expect_panel(steps)
        steps('await app.press("id:focus-main")\n'
              'await app.waitUntil(()=>app.window("main").state()?.focused===true)\n')
        expect_main(steps)
        print("PASS Modern panel closed when AppKit reported focus returning to the main window")
