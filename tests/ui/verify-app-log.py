"""Verify the application journal from a normal background macOS window and private Redis."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
from urllib.parse import quote

from file_toolbar import file_toolbar
from native_window import live_window, root
from node_window import application_environment

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--redis", required=True, type=Path)
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()
binary = args.redis.resolve(strict=True)
major = subprocess.check_output([binary, "-v"], text=True).split("v=")[1].split(".")[0]
suffix = quote(str(binary), safe="")
if args.screenshots_dir:
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)

def press(name):
    return f'await app.press({json.dumps("id:" + name)})\n'

def wait(name):
    return f'await app.waitFor({json.dumps("id:" + name)},{{timeout:20000}})\n'

def contains(text):
    return f'await app.waitUntil(()=>app.texts().some(s=>s.includes({json.dumps(text)})),{{timeout:25000}})\n'

def capture(name):
    if not args.screenshots_dir:
        return ""
    return f'await app.screenshot({json.dumps(str((args.screenshots_dir / name).resolve()))})\n'

open_log = wait("sidebar-app-log") + press("sidebar-app-log") + wait("app-log-editor")
with tempfile.TemporaryDirectory(prefix="flyenv-app-log-ui-") as tmp:
    base = Path(tmp).resolve()
    data = base / "data"
    data.mkdir()
    inventory = json.loads((root / "docs/v1/INVENTORY.json").read_text())
    visible = {e["id"].split(".", 1)[1]: e["id"] == "module.redis"
               for e in inventory["entries"] if e["id"].startswith("module.")}
    (data / "module-visibility.json").write_text(json.dumps(dict(showItem=visible, onboardingVersion=1)))
    env = application_environment(base, base/"fnm", base/"nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base))
    env["PATH"] = os.pathsep.join([str(binary.parent), env["PATH"]])
    journal = data / "app.log"
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]

    with live_window("App.tsx", data, env=env) as steps:
        steps(open_log + 'expect(app.enabled("id:log-clear")).toBe(false)\n'
              'expect(app.enabled("id:log-reveal")).toBe(false)\n'
              + file_toolbar(log=True, disabled=True) + press("app-log-close"))
        assert not journal.exists()
        steps(press("nav-redis") + wait("redis-tabs")
              + 'await app.waitUntil(()=>app.accessibility("id:tab-versions")?.selected===true,{timeout:20000})\n'
              + press("tab-service") + wait("select-" + suffix) + press("select-" + suffix) + press("tab-config")
              + wait("redis-config-editor"))
        config = data / "redis" / f"redis-{major}.conf"
        old = config.read_text()
        assert "\nport 6379\n" in old
        config.write_text(old.replace("\nport 6379\n", f"\nport {port}\n", 1))
        steps(press("tab-service") + wait("service-start-" + suffix) + press("service-start-" + suffix)
              + wait("service-stop-" + suffix))
        pid = int((data/"redis"/"redis.pid").read_text())
        healthy = subprocess.check_output(["redis-cli", "-h", "127.0.0.1", "-p", str(port), "INFO", "server"], text=True)
        assert f"process_id:{pid}\n" in healthy
        started = f"[info] : redis start: running (PID {pid})"
        assert started in journal.read_text()
        if args.screenshots_dir:
            (args.screenshots_dir / "app-log-wide.log").write_bytes(journal.read_bytes())
        steps(open_log + contains(started) + 'expect(app.enabled("id:log-reveal")).toBe(true)\n'
              + capture("app-log-wide.png") + press("app-log-close") + press("service-stop-" + suffix)
              + wait("service-start-" + suffix))
        assert "[info] : redis stop: stopped" in journal.read_text()
        assert not (data/"redis"/"redis.pid").exists()
    with live_window("App.tsx", data, env=env) as steps:
        if args.screenshots_dir:
            (args.screenshots_dir / "app-log-narrow.log").write_bytes(journal.read_bytes())
        steps('await app.setViewport(860,640)\nawait app.setColorScheme("dark")\n'
              + open_log + contains(started) + contains("redis stop: stopped") + file_toolbar(log=True, right=860 - 21)
              + capture("app-log-narrow.png") + press("log-find") + wait("log-search")
              + 'await app.type("id:log-search", "redis stop: stopped")\nawait app.waitFor("text:1 matches")\n'
              + 'expect(app.shows("text:Replace all")).toBe(false)\n')
        rotated = data / "app.log.previous"
        journal.rename(rotated)
        journal.write_text("Restored history\n")
        steps(press("log-refresh") + contains("Restored history") + 'await app.waitFor("text:0 matches")\n'
              + press("log-tools-close") + 'await app.waitUntil(()=>!app.texts().some(s=>s.includes("redis stop: stopped")))\n'
              + press("log-clear") + 'await app.waitUntil(()=>!app.texts().some(s=>s.includes("Restored history")))\n')
        assert journal.read_bytes() == b""
        assert started in rotated.read_text()
        journal.write_text("Next writer\n")
        steps(contains("Next writer") + press("app-log-close"))
    print(f"Read the actual Redis PID {pid} on port {port}, reopened both events, cleared only the replacement and followed the new line.")
