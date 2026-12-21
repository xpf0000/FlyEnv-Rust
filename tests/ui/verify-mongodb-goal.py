"""Four production pages against the isolated MongoDB renderer profiles."""
import argparse
import json
import os
from pathlib import Path
import shutil
import tempfile
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("output", type=Path)
parser.add_argument("width", type=int, choices=[800, 1200])
parser.add_argument("--only", choices=["service", "config", "log", "port"])
args = parser.parse_args()
args.output.mkdir(parents=True, exist_ok=True)
zh = args.width == 800
bins = [Path("/opt/homebrew/opt/mongodb-community@" + v + "/bin/mongod").resolve(strict=True)
        for v in ["7.0", "8.2"]]
first, second = [quote(str(b), safe="") for b in bins]


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:30000}})\n'


def press(name):
    return wait(name) + f'await app.press("id:{name}")\n'


def shot(tab):
    path = args.output.resolve() / f"mongodb-{args.width}-{tab}.png"
    return f'await app.wait(450)\nawait app.screenshot({json.dumps(str(path))})\n'


with tempfile.TemporaryDirectory(prefix="flyenv-mongo-", dir="/tmp") as tmp:
    base = Path(tmp).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    file = home / "module-visibility.json"
    prefs = json.loads(file.read_text())
    prefs["showItem"].update(node=False, mongodb=True)
    file.write_text(json.dumps(prefs))
    (home / "settings.json").write_text(json.dumps(dict(locale="zh-CN" if zh else "en",
        theme="dark" if zh else "light", accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    (base / "isolated-test").touch()
    (base / "Cellar").mkdir()
    for name in ["brew", "port"]:
        shutil.copyfile(root / "tests/fixtures/mongodb-catalog" / name, base / name)
        (base / name).chmod(0o700)
    env["PATH"] = os.pathsep.join([str(base), *(str(b.parent) for b in bins), env["PATH"]])
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(press("nav-mongodb") + wait("mongodb-tabs") + ('await app.setViewport(800,600)\n' if zh else '') +
             press("tab-service") + wait("select-" + second) + press("select-" + first) +
             f'await app.waitUntil(()=>app.accessibility("id:select-{first}")?.selected===true)')
        if args.only in (None, "service"):
            step(f'expect(app.layout("id:select-{second}").y < app.layout("id:select-{first}").y).toBe(true)\n'
                 + 'expect(app.count("id:mongodb-dbgate-open")).toBe(0)\n' + wait("service-alias-heading") + shot("service"))
            print("service PASS", flush=True)
        if args.only in (None, "config"):
            step(press("tab-config") + wait("mongodb-config-editor") + wait("config-default")
                 + 'expect(app.count("id:config-check")).toBe(0)\n' + shot("config"))
            cfg = home / "mongodb/mongodb-7.0.conf"
            assert str(home / "mongodb/data-7.0") in cfg.read_text()
            print("config PASS", flush=True)
        if args.only in (None, "log"):
            log = home / "mongodb/mongodb-7.0.log"
            log.write_text("Waiting for connections\n")
            step(press("tab-logs") + wait("mongodb-log") +
                 'await app.waitUntil(()=>app.texts().some(t=>t.includes("Waiting for connections")))\n'
                 + shot("log") + 'expect(app.count("id:mongodb-log-files")).toBe(0)\n')
            if not zh:
                step('app.onDialog(()=>"Cancel")\n' + press("log-clear"))
                assert log.read_text() == "Waiting for connections\n"
                step('app.onDialog(()=>"Confirm")\n' + press("log-clear") + 'await app.wait(500)')
                assert log.read_bytes() == b""
            print("log PASS", flush=True)
        if args.only in (None, "port"):
            step(press("tab-versions") + wait("tab-brew") + wait("tab-port")
                 + 'expect(app.layout("id:version-source").height).toBe(24)\n'
                 + 'expect(app.layout("id:tab-brew").height).toBe(22)\n'
                 + 'expect(app.layout("id:tab-port").height).toBe(22)\n'
                 + press("tab-port") + wait("change-port-mongodb")
                 + 'await app.waitFor("text:6.0.7")\n' + shot("port"))
            print("port PASS", flush=True)
