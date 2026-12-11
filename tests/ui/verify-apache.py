"""Verify the normal Apache page with two already-installed servers and private high ports."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--httpd", type=Path, action="append", required=True)
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()
bins = [path.resolve(strict=True) for path in args.httpd]
assert len(set(bins)) == 2
if args.screenshots_dir:
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)


def shot(name):
    if not args.screenshots_dir:
        return ""
    return f'await app.screenshot({json.dumps(str((args.screenshots_dir / name).resolve()))})\n'


def button(widget):
    return f'await app.waitFor("id:{widget}",{{timeout:25000}})\nawait app.press("id:{widget}")\n'


def wait(widget):
    return f'await app.waitFor("id:{widget}",{{timeout:25000}})\n'


def port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


with tempfile.TemporaryDirectory(prefix="flyenv-apache-native-") as temporary:
    base = Path(temporary).resolve()
    home = base / "state"
    home.mkdir()
    show_node_navigation(home)
    flags = home / "module-visibility.json"
    settings = json.loads(flags.read_text())
    settings["showItem"].update({"apache": True, "node": False})
    flags.write_text(json.dumps(settings))
    env = application_environment(base, base / "fnm", base / "nvm")
    env["PATH"] = os.pathsep.join([*(str(b.parent) for b in bins), env["PATH"]])
    with live_window("App.tsx", home, env=env, startup_timeout=600) as steps:
        steps(button("nav-apache") + wait("apache-tabs") + button("tab-service"))
        for index, binary in enumerate(bins):
            key = quote(str(binary), safe="")
            number = port()
            contents = f"Listen 127.0.0.1:{number}\nLogLevel info\n"
            steps(button("select-" + key)
                  + f'await app.waitUntil(() => app.accessibility("id:select-{key}")?.selected === true)\n'
                  + button("tab-config") + wait("apache-config-editor")
                  + 'await app.paste("id:apache-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                  + f'await app.paste("id:apache-config-editor",{{text:{json.dumps(contents)}}})\n'
                  + 'await app.keyboard.press("mod+s")\nawait app.waitUntil(() => app.texts().some(s => s.startsWith("Saved")))\n'
                  + button("notice-close") + button("tab-service") + button("service-start-" + key)
                  + wait("service-stop-" + key) + (shot("apache-service.png") if index == 0 else ""))
            assert "FlyEnv Apache" in subprocess.check_output(["/usr/bin/curl","--noproxy","*","-fsS","--max-time","3",f"http://127.0.0.1:{number}/"], text=True)
            resource=f"apache-workflow-{index}"
            code = subprocess.check_output(["/usr/bin/curl","--noproxy","*","-s","-o","/dev/null","-w","%{http_code}","--max-time","3",f"http://127.0.0.1:{number}/{resource}"], text=True)
            assert code == "404"
            steps(button("tab-error") + wait("apache-error-log")
                  + 'await app.waitUntil(() => app.texts().some(s => s.includes("configured -- resuming normal operations")))\n'
                  + button("tab-access") + wait("apache-access-log")
                  + f'await app.waitUntil(() => app.texts().some(s => s.includes("{resource}")))\n'
                  + (shot("apache-access-log.png") if index == 0 else "")
                  + button("tab-service"))
            owned = list((home / "apache/runtime").glob("run-*/httpd.pid"))
            assert len(owned) == 1
            pid = int(owned[0].read_text().strip())
            os.kill(pid, 0)
            if index == 0:
                steps(button("service-stop-" + key) + wait("service-start-" + key))
            else:
                steps('app.onDialog(() => "Confirm")\n' + button("sidebar-exit"), expect_exit=True)
            until = time.monotonic() + 10
            while time.monotonic() < until:
                try:
                    os.kill(pid, 0)
                    gone = False
                except ProcessLookupError:
                    gone = True
                with socket.socket() as listener:
                    if gone and listener.connect_ex(("127.0.0.1",number)) != 0:
                        break
                time.sleep(.05)
            else:
                raise AssertionError("Owned Apache PID or private listener is still active")
            print(f"Verified {binary.name} at {binary} on private HTTP port {number}, access/error logs and shutdown of PID {pid}.", flush=True)
