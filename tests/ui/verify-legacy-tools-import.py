"""Import a disposable backup written by the original tool store through AppKit."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

HERE = Path(__file__).resolve().parent
HOST = "nsh-app-flyenv-native-macos-host"


def press(test_id):
    return f'await app.waitFor("id:{test_id}")\nawait app.press("id:{test_id}")\n'


def choose(step, helper, source):
    rows = [line.split(None, 2) for line in subprocess.check_output(
        ["/bin/ps", "-axo", "pid=,ppid=,command="], text=True).splitlines() if len(line.split(None, 2)) == 3]
    runners = {pid for pid, parent, args in rows if parent == str(os.getpid())
               and Path(args.split()[0]).name == "nsh" and args.split()[1:3] == ["run", "App.tsx"]}
    [pid] = [pid for pid, parent, args in rows if parent in runners
             and f"/{HOST} --dev-server " in args and "--app-id com.flyenv.native.poc" in args]
    with subprocess.Popen([helper, pid, HOST, "import-private-legacy-tools", source]) as panel:
        step(press("tools-import-choose"))
        assert panel.wait(timeout=25) == 0
    step('await app.waitFor("id:tools-import-preview")\n')


def verify(base, original, screenshots):
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    flags = home / "module-visibility.json"
    values = json.loads(flags.read_text())
    values["showItem"].update({"tools": True, "node": False})
    flags.write_text(json.dumps(values))
    (home / "settings.json").write_text('{"locale":"en","theme":"light","accent":"#409eff"}\n')
    preferences = home / "tools/app.tools.json"
    source = base / "app.tools.json"
    helper = base / "panel"
    subprocess.run(["node", HERE.parent / "parity/verify-original-custom-tools.cjs", original, source], check=True)
    subprocess.run(["/usr/bin/swiftc", HERE / "packaged-application.swift", "-o", helper], check=True, timeout=120)
    backup = source.read_bytes()
    expected = json.loads(backup)
    env = application_environment(base, base / "fnm", base / "nvm")
    enter = 'await app.scroll("id:sidebar",3000)\n' + press("nav-tools")
    close = press("tools-import-close") + 'await app.waitUntil(() => !app.shows("id:tools-import-dialog"))\n'
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=False) as step:
        step(enter + 'await app.setViewport(1200, 800)\n' + press("tools-import"))
        previous = preferences.read_bytes()
        choose(step, helper, source)
        step('await app.waitUntil(() => app.texts().includes("Updated notes"))\n'
             'await app.waitUntil(() => app.texts().includes("Favorites to add · 4"))\n')
        if screenshots:
            step(f'await app.screenshot({json.dumps(str(screenshots / "preview-en-1200-light.png"))})\n')
        step(close)
        assert preferences.read_bytes() == previous
        assert source.read_bytes() == backup

        step(press("tools-import"))
        choose(step, helper, source)
        step(press("tools-import-apply") + 'await app.waitFor("id:tools-import-complete")\n' + close)
        assert json.loads(preferences.read_text()) == expected
        assert source.read_bytes() == backup
        first_link = "tools-featured-" + expected["like"][0]
        step(f'await app.waitFor("id:{first_link}")\nawait app.waitFor("id:tools-featured-url-parse")\n'
             'expect(app.count("id:tools-featured-UrlParse")).toBe(0)\n')
        step(press("tools-import"))
        choose(step, helper, source)
        step('await app.waitUntil(() => app.texts().includes("There are no new tools or favorites to import."))\n'
             'expect(app.count("id:tools-import-apply")).toBe(0)\n' + close)

    with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
        step(enter + f'await app.waitFor("id:{first_link}")\nawait app.waitFor("id:tools-featured-url-parse")\n')
    assert json.loads(preferences.read_text()) == expected
    assert source.read_bytes() == backup
    print("macOS AppKit picker, preview, cancel, import, repeat and relaunch passed.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", type=Path, default=HERE.parents[2] / "FlyEnv")
    parser.add_argument("--screenshots-dir", type=Path)
    args = parser.parse_args()
    if args.screenshots_dir:
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-legacy-tools-window-", dir="/tmp") as temporary:
        verify(Path(temporary).resolve(), args.original.resolve(), args.screenshots_dir)
