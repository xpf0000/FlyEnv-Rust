"""Verify the application journal from a normal background macOS window and private Redis."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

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
    show_node_navigation(data)
    settings = data / "module-visibility.json"
    visibility = json.loads(settings.read_text())
    visibility["showItem"].update({"node": False, "redis": True})
    settings.write_text(json.dumps(visibility))
    env = application_environment(base, base/"fnm", base/"nvm")
    env["PATH"] = os.pathsep.join([str(binary.parent), env["PATH"]])
    journal = data / "app.log"
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]

    with live_window("App.tsx", data, env=env) as steps:
        steps(open_log + 'expect(app.enabled("id:log-clear")).toBe(false)\n'
              'expect(app.enabled("id:log-reveal")).toBe(false)\n'
              'expect(app.count("id:log-refresh")).toBe(0)\n' + press("app-log-close"))
        assert not journal.exists()
        steps(press("nav-redis") + wait("redis-tabs") + press("tab-service")
              + wait("select-" + suffix) + press("select-" + suffix) + press("tab-config")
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
              + open_log + contains(started) + contains("redis stop: stopped") + capture("app-log-narrow.png"))
        rotated = data / "app.log.previous"
        journal.rename(rotated)
        journal.write_text("Restored history\n")
        steps(contains("Restored history") + 'await app.waitUntil(()=>!app.texts().some(s=>s.includes("redis stop: stopped")))\n'
              + press("log-clear") + 'await app.waitUntil(()=>!app.texts().some(s=>s.includes("Restored history")))\n')
        assert journal.read_bytes() == b""
        assert started in rotated.read_text()
        journal.write_text("Next writer\n")
        steps(contains("Next writer") + press("app-log-close"))
    print(f"Read the actual Redis PID {pid} on port {port}, reopened both events, cleared only the replacement and followed the new line.")
