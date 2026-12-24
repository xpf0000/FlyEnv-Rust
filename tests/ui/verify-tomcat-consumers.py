"""Tomcat sidebar and named group against two isolated Catalina bases."""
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


def press(key):
    return (f'await app.waitUntil(()=>app.count("id:{key}")>0 && app.enabled("id:{key}"),{{timeout:16000}})\n'
            f'await app.press("id:{key}")\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--distributions", nargs=2, type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    out = args.screenshots_dir.resolve()
    out.mkdir(exist_ok=True, parents=True)
    bins = [root.resolve() / "bin/catalina.sh" for root in args.distributions]
    keys = [quote(str(path), safe="") for path in bins]
    top = 'await app.scroll("id:sidebar",-6000)\nawait app.wait(400)\n'
    down = 'await app.scroll("id:sidebar",520)\nawait app.wait(400)\n'
    with tempfile.TemporaryDirectory(prefix="flyenv-tomcat-group-") as temp:
        base = Path(temp).resolve()
        home = base / "app"
        home.mkdir()
        show_node_navigation(home)
        visibility = home / "module-visibility.json"
        settings = json.loads(visibility.read_text())
        settings["showItem"].update({"tomcat": True, "startup-group": True, "node": False})
        visibility.write_text(json.dumps(settings))
        env = application_environment(base, base / "fnm", base / "nvm")
        env["JAVA_HOME"] = os.environ["JAVA_HOME"]
        env["PATH"] = os.pathsep.join([*(str(path.parent) for path in bins), env["PATH"]])
        ports = []
        root = home / "tomcat"

        def check(i, preferred=1):
            selected = json.loads((root / "preferences.json").read_text())["selected"]
            print("Preferred", selected, flush=True)
            assert selected == str(bins[preferred])
            body = subprocess.check_output(["curl", "--noproxy", "*", "-fsS", "--max-time", "12",
                                            f"http://127.0.0.1:{ports[i]}/index.jsp"])
            assert body == f"Group {9+i}".encode(), body
            pid = subprocess.check_output(["/usr/sbin/lsof", "-nP", "-t", "-iTCP:" + str(ports[i]), "-sTCP:LISTEN"], text=True).strip()
            command = subprocess.check_output(["ps", "-p", pid, "-o", "command="], text=True)
            assert str(bins[i].parent.parent) in command and str(root) in command
            print("JSP", body, "PID", pid, "port", ports[i], flush=True)

        def stopped(i):
            with socket.socket() as client:
                assert client.connect_ex(("127.0.0.1", ports[i])) != 0

        with live_window("App.tsx", home, env=env, startup_timeout=900,
                         reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
            step(press("nav-tomcat") + press("tab-service") + 'await app.waitFor("id:tomcat-base-directory")')
            with socket.socket() as first, socket.socket() as second:
                for i, s in enumerate([first, second]):
                    s.bind(("127.0.0.1", 0))
                    ports.append(s.getsockname()[1])
                    profile = root / "profiles" / f"tomcat{9+i}"
                    step(press("select-" + keys[i]) +
                         f'await app.waitUntil(()=>app.accessibility("id:tomcat-base-directory")?.label.includes("tomcat{9+i}"))')
                    file = profile / "conf/server.xml"
                    data = file.read_text().replace('port="8080"', f'port="{ports[i]}"')
                    assert str(ports[i]) in data
                    file.write_text(data)
                    jsp = profile / "webapps/ROOT/index.jsp"
                    jsp.parent.mkdir()
                    jsp.write_text(f"Group <%= {9+i} %>")
            enter = top + press("nav-startup-group")
            step(enter + press("group-add") + 'await app.waitFor("id:group-name",{timeout:20000})\nawait app.type("id:group-name","Tomcat tests")\n' + press("group-next"))
            step(press("group-module-tomcat") + press("group-candidate-tomcat-" + keys[0])
                 + press("group-next") + press("group-save") + 'await app.waitFor("text:Tomcat tests")')
            group = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"][0]
            run = press("group-run-" + group["id"])
            started = 'await app.waitFor("text:Started",{timeout:23000})\n'
            stop = 'await app.waitFor("text:Stopped",{timeout:23000})\n'
            step(run + started + f'await app.screenshot({json.dumps(str(out / "tomcat-group.png"))})')
            check(0, preferred=0)
            step(run + stop)
            stopped(0)
            step(down + press("nav-tomcat") + press("tab-service") + press("select-" + keys[1])
                 + press("switch-tomcat") + f'await app.waitFor("id:service-stop-{keys[1]}",{{timeout:20000}})')
            check(1)
            step(enter + run + started)
            check(0, preferred=0)
            stopped(1)
            step(run + stop)
            stopped(0)
            print("Named Tomcat group cold start, sidebar and cross-version switch verified")


if __name__ == "__main__":
    main()
