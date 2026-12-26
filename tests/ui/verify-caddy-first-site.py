"""A new Site can start Caddy without first opening its service page."""
import argparse
from http.client import HTTPConnection
import json
from pathlib import Path
import socket
import subprocess
import tempfile
import time

from native_window import live_window
from node_window import application_environment
from site_window import show_site_navigation


def click(key):
    return f'await app.waitFor("id:{key}")\nawait app.press("id:{key}")\n'


def fill(key, value):
    return f'await app.clear("id:{key}")\nawait app.paste("id:{key}",{{text:{json.dumps(str(value))}}})\n'


def port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--caddy", type=Path, required=True)
parser.add_argument("--conflict", action="store_true")
args = parser.parse_args()
binary = args.caddy.resolve(strict=True)
with tempfile.TemporaryDirectory(prefix="caddy-first-") as temp, socket.socket() as held:
    base = Path(temp).resolve()
    home = base / "app"
    owner = home / "caddy"
    owner.mkdir(parents=True)
    show_site_navigation(home)
    visibility = home / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update(hosts=True, caddy=True, node=False)
    visibility.write_text(json.dumps(flags))
    env = application_environment(base, base / "fnm", base / "nvm")
    env["HOME"] = str(base)
    project = base / "static site"
    project.mkdir()
    (project / "index.html").write_text("cold site")
    (owner / "initialized").touch()
    (owner / "preferences.json").write_text(json.dumps(dict(selected="", notes={}, dirs=[str(binary.parent)])))
    (owner / "Caddyfile").write_text("{\n admin off\n auto_https off\n skip_install_trust\n}\n"
                                     f"http://127.0.0.1:{port()} {{\n bind 127.0.0.1\n respond OK\n}}\n")
    held.bind(("127.0.0.1", 0))
    held.listen()
    target = held.getsockname()[1] if args.conflict else port()
    frozen = ("rebuilt App.tsx", "connected, build 2", "hot reload", "Rust code changed")
    with live_window("App.tsx", home, env=env, startup_timeout=300, reject_log=frozen) as step:
        step('await app.waitFor("id:sidebar")\nawait app.scroll("id:sidebar",-6000)\nawait app.wait(350)\n' + click("nav-hosts") + click("site-add") + fill("site-name", "chosen.test") +
             fill("site-root", project) + fill("site-http-port", port()) + click("site-extra-web") +
             fill("site-caddy-http-port", target) +
             'if (!app.count("id:site-runtime >> text:Static site")) { await app.press("id:site-runtime"); '
             'await app.press("text:Static site") }\napp.onDialog(()=>"Confirm")\n' +
             click("site-save") + 'await app.waitFor("text:chosen.test")\nawait app.wait(2300)\n'
             'console.log("site result",app.texts().slice(-12))\n' +
             ('expect(app.texts().some(s=>s.includes("Cannot bind"))).toBe(true)' if args.conflict else ""))
        [saved] = json.loads((home / "hosts/host.json").read_text())
        assert saved["port"]["caddy"] == target
        if args.conflict:
            held.close()
            step(click("site-menu-" + str(saved["id"])) + click("site-edit-" + str(saved["id"])) + 'app.onDialog(()=>"Confirm")\n' + click("site-save") + 'await app.waitFor("text:chosen.test")\nawait app.wait(2000)')
            with socket.socket() as probe:
                assert probe.connect_ex(("127.0.0.1", target)) != 0
            print("Conflict retained the site. Editing did not start it.")
        else:
            for attempt in range(50):
                client = HTTPConnection("127.0.0.1", target, timeout=2)
                try:
                    client.request("GET", "/", headers={"Host": "chosen.test"})
                    response = client.getresponse()
                    assert (response.status, response.read()) == (200, b"cold site")
                    break
                except ConnectionRefusedError:
                    if attempt == 49:
                        raise
                    time.sleep(.2)
                finally:
                    client.close()
            pid = subprocess.check_output(["lsof", "-t", "-nP", f"-iTCP:{target}", "-sTCP:LISTEN"], text=True).strip()
            command = subprocess.check_output(["ps", "-p", pid, "-o", "command="], text=True)
            assert str(binary) in command
            print("First save started", binary, pid, target, "HTTP 200")
    with socket.socket() as check:
        assert check.connect_ex(("127.0.0.1", target)) != 0
