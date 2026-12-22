"""Verify the normal Apache page with two already-installed servers and private high ports."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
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
parser.add_argument("--original-fixtures", type=Path, help="Capture the same rows and document bytes for the pinned renderer")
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


def selected(key):
    return f'await app.waitUntil(() => app.accessibility("id:select-{key}")?.selected === true)\n'


def enabled(widget):
    return wait(widget) + f'await app.waitUntil(() => app.enabled("id:{widget}"))\n'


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
    mirror = args.original_fixtures
    if mirror:
        mirror.mkdir(parents=True, exist_ok=True)
        rows = []
        for binary in bins:
            banner = subprocess.check_output([binary, "-v"], text=True)
            version = banner.split("Apache/", 1)[1].split()[0]
            rows.append({"bin": str(binary), "path": str(binary.parent.parent),
                         "version": version, "typeFlag": "apache", "enable": True,
                         "inPath": Path(shutil.which("httpd", path=env["PATH"])).resolve() == binary})
        (mirror / "profiles.json").write_text(json.dumps({"rows": rows, "path": env["PATH"].split(os.pathsep)}))
    with live_window("App.tsx", home, env=env, startup_timeout=600) as steps:
        steps(button("nav-apache") + wait("apache-tabs") + button("tab-service"))
        for i, binary in enumerate(bins):
            cell = "id:environment-" + quote(str(binary), safe="")
            label = "Directory in PATH · First match" if i == 0 else "Directory in PATH"
            steps(f'await app.waitUntil(() => app.accessibility({json.dumps(cell)})?.label === {json.dumps(label)})\n')
        for binary in bins:
            key = quote(str(binary), safe="")
            steps(button("select-" + key) + selected(key) + button("service-start-" + key)
                  + enabled("service-stop-" + key) + button("service-stop-" + key) + enabled("service-start-" + key))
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
            if index == 0:
                other = quote(str(bins[1]), safe="")
                steps(button("select-" + other)
                      + f'await app.waitUntil(() => app.accessibility("id:select-{other}")?.selected === true)\n'
                      + wait("service-stop-" + key) + shot("apache-cross-selection.png")
                      + button("tab-config") + wait("apache-config-editor")
                      + 'await app.waitUntil(() => app.texts().includes("Timeout 120"))\n')
                config = home / "apache/common/conf"
                if mirror:
                    for i, executable in enumerate(bins):
                        digest = hashlib.md5(os.fsencode(executable)).hexdigest()
                        (mirror / f"apache-{i}.conf").write_bytes((config / f"{digest}.conf").read_bytes())
                assert "FlyEnv Apache" in subprocess.check_output(
                    ["/usr/bin/curl", "--noproxy", "*", "-fsS", "--max-time", "3", f"http://127.0.0.1:{number}/"], text=True)
                steps(button("tab-service") + button("select-" + key)
                      + f'await app.waitUntil(() => app.accessibility("id:select-{key}")?.selected === true)\n'
                      + button("tab-config") + wait("apache-config-editor")
                      + f'await app.waitUntil(() => app.texts().includes("Listen 127.0.0.1:{number}"))\n'
                      + shot("apache-config.png"))
            resource=f"apache-workflow-{index}"
            code = subprocess.check_output(["/usr/bin/curl","--noproxy","*","-s","-o","/dev/null","-w","%{http_code}","--max-time","3",f"http://127.0.0.1:{number}/{resource}"], text=True)
            assert code == "404"
            steps(button("tab-error") + wait("apache-error-log")
                  + 'await app.waitUntil(() => app.texts().some(s => s.includes("configured -- resuming normal operations")))\n'
                  + (shot("apache-error-log.png") if index == 0 else "")
                  + button("tab-access") + wait("apache-access-log")
                  + f'await app.waitUntil(() => app.texts().some(s => s.includes("{resource}")))\n'
                  + (shot("apache-access-log.png") if index == 0 else "")
                  + button("tab-service"))
            if index == 0 and mirror:
                for kind in ("error", "access"):
                    (mirror / f"apache-{kind}.log").write_bytes((home / f"apache/common/logs/{kind}_log").read_bytes())
            owned = list((home / "apache/runtime").glob("run-*/httpd.pid"))
            assert len(owned) == 1
            pid = int(owned[0].read_text().strip())
            os.kill(pid, 0)
            if index == 0:
                other = quote(str(bins[1]), safe="")
                with socket.socket() as occupied:
                    occupied.bind(("127.0.0.1", 0))
                    occupied.listen()
                    candidate_port = occupied.getsockname()[1]
                    candidate_config = json.dumps(f"Listen 127.0.0.1:{candidate_port}\nLogLevel info\n")
                    steps(button("select-" + other) + selected(other) + button("tab-config")
                          + wait("apache-config-editor")
                          + 'await app.paste("id:apache-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                          + f'await app.paste("id:apache-config-editor",{{text:{candidate_config}}})\n'
                          + 'await app.keyboard.press("mod+s")\nawait app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")))\n'
                          + button("notice-close") + button("tab-service") + button("select-" + key) + selected(key)
                          + enabled("service-start-" + other)
                          + button("service-start-" + other)
                          + 'await app.waitUntil(()=>app.texts().some(line=>line.includes("Cannot bind")))\n'
                          + button("notice-close") + selected(key))
                    assert int(owned[0].read_text().strip()) == pid
                    assert "FlyEnv Apache" in subprocess.check_output(
                        ["/usr/bin/curl", "--noproxy", "*", "-fsS", "--max-time", "3", f"http://127.0.0.1:{number}/"], text=True)
                steps(button("service-start-" + other)
                      + enabled("service-stop-" + other)
                      + selected(other) + shot("apache-switched-service.png"))
                assert "FlyEnv Apache" in subprocess.check_output(
                    ["/usr/bin/curl", "--noproxy", "*", "-fsS", "--max-time", "3", f"http://127.0.0.1:{candidate_port}/"], text=True)
                switched = list((home / "apache/runtime").glob("run-*/httpd.pid"))
                assert len(switched) == 1
                new_pid = int(switched[0].read_text().strip())
                assert new_pid != pid
                assert json.loads((home / "apache/preferences.json").read_text())["selected"] == str(bins[1])
                print(f"Normal row switched {number}/{pid} to {candidate_port}/{new_pid} after releasing the occupied port.", flush=True)
                steps(button("service-stop-" + other)
                      + enabled("service-start-" + other))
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
