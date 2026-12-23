"""Read-only registration regression for the shared Composition.ts change."""
import json
from pathlib import Path
import tempfile

from native_window import live_window, root
from node_window import application_environment


def wait(key):
    return f'await app.waitFor("id:{key}",{{timeout:15000}})\n'


def press(key):
    return wait(key) + f'await app.press("id:{key}")\n'


entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
with tempfile.TemporaryDirectory(prefix="franken-composition-") as tmp:
    base = Path(tmp).resolve()
    home = base / "app"
    home.mkdir()
    flags = {r["id"].split(".", 1)[1]: False for r in entries if r["id"].startswith("module.")}
    flags.update(frankenphp=True, mysql=True, mariadb=True)
    (home / "module-visibility.json").write_text(json.dumps(dict(showItem=flags, onboardingVersion=1)))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base))
    with live_window("App.tsx", home, env=env, startup_timeout=300,
                     reject_log=("rebuilt App.tsx", "connected, build 2", "hot reload", "Rust code changed")) as step:
        step(wait("nav-frankenphp") + wait("nav-mysql") + wait("nav-mariadb")
             + 'expect(app.layout("id:nav-mariadb").y < app.layout("id:nav-mysql").y).toBe(true)\n'
             + wait("switch-mariadb") + wait("switch-frankenphp") + press("nav-mariadb") + wait("mariadb-tabs")
             + ''.join(wait("tab-" + name) for name in ("service", "versions", "config", "error-log", "slow-log")))
        print("MariaDB before MySQL, five MariaDB tabs")
        step(press("nav-frankenphp") + wait("frankenphp-tabs") + wait("tab-logs")
             + 'expect(app.count("id:tab-slow-log")).toBe(0)\n'
             + wait("switch-mariadb") + wait("switch-frankenphp") + press("nav-mariadb") + wait("mariadb-tabs") + wait("tab-slow-log")
             + 'expect(app.count("id:tab-logs")).toBe(0)\n')
        print("FrankenPHP logs and MariaDB slow-log stayed separate on return")
