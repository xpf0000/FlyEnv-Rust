"""Replay a pinned-format PHP site through the normal Site editor without starting services."""
import argparse
from contextlib import ExitStack
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile

from native_window import live_window
from node_window import application_environment
from site_window import show_site_navigation


def press(id):
    return f'await app.press("id:{id}")\n'


def wait(id):
    return f'await app.waitFor("id:{id}")\n'


def fill(id, value):
    return f'await app.clear("id:{id}")\nawait app.paste("id:{id}",{{text:{json.dumps(str(value))}}})\n'


args = argparse.ArgumentParser(description=__doc__)
args.add_argument("--fpm", type=Path, required=True)
args.add_argument("--screenshots-dir", type=Path)
options = args.parse_args()
shot = ""
if options.screenshots_dir:
    options.screenshots_dir.mkdir(parents=True, exist_ok=True)
    image = options.screenshots_dir.resolve() / "legacy-site-runtime.png"
    shot = f'await app.screenshot({json.dumps(str(image))})\n'
fpm = options.fpm.resolve(strict=True)
banner = subprocess.check_output([fpm, "-n", "-v"], text=True)
version = next(line.split()[1] for line in banner.splitlines() if line.startswith("PHP "))
minor = int("".join(version.split(".")[:2]))
with tempfile.TemporaryDirectory(prefix="flyenv-legacy-site-") as temporary, ExitStack() as stack:
    base = Path(temporary).resolve()
    home = base / "app"
    home.mkdir()
    show_site_navigation(home)
    visible = home / "module-visibility.json"
    flags = json.loads(visible.read_text())
    flags["showItem"]["hosts"] = True
    visible.write_text(json.dumps(flags))
    env = application_environment(base, base / "fnm", base / "nvm")
    env["PATH"] = os.pathsep.join([str(fpm.parent), env["PATH"]])
    project = base / "documents"
    project.mkdir()
    ports = [stack.enter_context(socket.socket()) for _ in range(4)]
    for sock in ports:
        sock.bind(("127.0.0.1", 0))
    nginx, old, new, own = [sock.getsockname()[1] for sock in ports]
    for sock in ports:
        sock.close()
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(wait("nav-hosts") + press("nav-hosts") + wait("site-add") +
              'app.onDialog(()=>"Confirm")\n' + press("sidebar-exit"), expect_exit=True)
    stored = home / "hosts" / "host.json"
    stored.write_text(json.dumps([{
        "id": 231, "name": "legacy.test", "type": "php", "alias": "", "root": str(project),
        "port": {"nginx": nginx, "caddy": old}, "useSSL": False,
        "phpVersion": minor, "phpVersionFull": version, "mark": "preserve"
    }]))
    initial = stored.read_bytes()
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(wait("nav-hosts") + press("nav-hosts") + wait("site-menu-231"))
        assert stored.read_bytes() == initial
        steps(press("site-menu-231") + press("site-edit-231") + wait("site-legacy-php") +
              'await app.waitUntil(()=>app.texts().some(s=>s.includes("Inherited PHP")&&s.includes(' + json.dumps(str(fpm)) + ')))\n' +
              f'expect(app.value("id:site-frankenphp-http-port")).toBe("{old}")\n' +
              fill("site-caddy-http-port", new) +
              f'expect(app.value("id:site-frankenphp-http-port")).toBe("{new}")\n' +
              fill("site-frankenphp-http-port", own) + fill("site-caddy-http-port", old) +
              f'expect(app.value("id:site-frankenphp-http-port")).toBe("{own}")\n' +
              'app.onDialog(()=>"Confirm")\n' + press("site-cancel"))
        assert stored.read_bytes() == initial
        steps(press("site-menu-231") + press("site-edit-231") + wait("site-caddy-http-port") + fill("site-caddy-http-port", new) +
              press("site-save") + 'await app.waitUntil(()=>app.count("id:site-save")===0)\n')
        row = json.loads(stored.read_text())[0]
        assert row["port"]["caddy"] == new and "frankenphp" not in row["port"]
        assert row["phpVersion"] == minor and row["mark"] == "preserve"
        steps(press("site-menu-231") + press("site-edit-231") + wait("site-runtime") +
              shot +
              press("site-runtime") + 'await app.press("text:Static site")\n' + press("site-save") +
              'await app.waitUntil(()=>app.count("id:site-save")===0)\n')
        row = json.loads(stored.read_text())[0]
        assert "phpVersion" not in row and "phpVersionFull" not in row and row["phpBin"] is None
        assert row["mark"] == "preserve"
        steps('app.onDialog(()=>"Confirm")\n' + press("sidebar-exit"), expect_exit=True)
    print(f"Original PHP {minor} ({version}) resolved in the normal editor, and the inherited port followed {old} → {new}.")
