"""Read-only Homebrew check. Use an isolated XDG_CONFIG_HOME prepared by the caller."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation


def wait(key):
    return f'await app.waitFor("id:{key}",{{timeout:30000}})\n'


def press(key):
    return wait(key) + f'await app.press("id:{key}")\n'


def shot(name):
    path = Path(sys.argv[1]).resolve() / (name + ".png")
    return 'await app.wait(400)\nawait app.screenshot(' + json.dumps(str(path)) + ')\n'


with tempfile.TemporaryDirectory(prefix="franken-brew-window-") as temp:
    base = Path(temp).resolve()
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    path = home / "module-visibility.json"
    flags = json.loads(path.read_text())
    flags["showItem"].update(frankenphp=True, node=False)
    path.write_text(json.dumps(flags))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), XDG_CONFIG_HOME=os.environ["XDG_CONFIG_HOME"],
               HOMEBREW_NO_AUTO_UPDATE="1", HOMEBREW_NO_ANALYTICS="1")
    [item] = json.loads(subprocess.check_output(
        ["/opt/homebrew/bin/brew", "info", "--json", "--formula", "frankenphp"], env=env))
    assert item["full_name"] == "dunglas/frankenphp/frankenphp" and not item["installed"]
    version = item["versions"]["stable"]
    button = "change-brew-dunglas%2Ffrankenphp%2Ffrankenphp"
    with live_window("App.tsx", home, env=env, startup_timeout=300, background=True,
                     reject_log=("rebuilt App.tsx", "connected, build 2", "hot reload", "Rust code changed")) as step:
        step(press("nav-frankenphp") + wait("static-catalog") + shot("empty-initial")
             + press("tab-logs") + wait("frankenphp-out-log")
             + 'await app.waitUntil(()=>app.texts().join("").includes("No Logs"))\n'
             + 'expect(app.enabled("id:log-clear")).toBe(false)\n' + shot("empty-logs"))
        assert not (home / "frankenphp/Caddyfile").exists()
        step(press("tab-versions") + press("tab-brew") + wait(button)
             + 'expect(app.texts().includes(' + json.dumps(version) + ')).toBe(true)\n'
             + 'expect(app.count("id:tab-port")).toBe(0)\n' + shot("brew-live"))
        print("Real Homebrew", item["full_name"], version, "uninstalled")
