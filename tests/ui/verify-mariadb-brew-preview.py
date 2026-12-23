"""Read-only local repro with current mariadb@12.3, outdated mariadb and linked mysql."""
import json
import os
from pathlib import Path
import runpy
import sys
import tempfile

from native_window import live_window
from node_window import show_node_navigation

ui = runpy.run_path(str(Path(__file__).with_name("verify-ruby-perl.py")))
press, wait = ui["press"], ui["wait"]
out = Path(sys.argv[1]).resolve()
out.mkdir(exist_ok=True, parents=True)


def shot(name):
    return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(out / (name + ".png")))})\n'


with tempfile.TemporaryDirectory() as tmp:
    home = Path(tmp).resolve()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    prefs = json.loads(visibility.read_text())
    prefs["showItem"].update(mariadb=True, node=False, mongodb=False)
    visibility.write_text(json.dumps(prefs))
    (home / "settings.json").write_text('{"locale":"zh-CN","theme":"light","accent":"#409eff"}')
    env = dict(os.environ, HOMEBREW_NO_AUTO_UPDATE="1", HOMEBREW_NO_ANALYTICS="1")
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(press("nav-mariadb") + wait("mariadb-tabs") + press("tab-versions") + press("tab-brew")
              + wait("upgrade-brew-mariadb") + wait("change-brew-mariadb%4012.3")
              + 'expect(app.count("id:upgrade-brew-mariadb%4012.3")).toBe(0)\n' + shot("mariadb-versions"))
        steps(press("upgrade-brew-mariadb") + wait("brew-link-conflict")
              + 'expect(app.texts().some(t => t.includes("homebrew/core/mysql "))).toBe(true)\n'
              + shot("mariadb-conflict") + press("brew-upgrade-cancel")
              + 'expect(app.count("id:brew-task-terminal")).toBe(0)\n')
