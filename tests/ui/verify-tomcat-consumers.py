"""Tomcat sidebar and named group against two isolated Catalina bases."""
import argparse
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation


def press(key):
    return (f'await app.waitUntil(()=>app.count("id:{key}")>0 && app.enabled("id:{key}"),{{timeout:16000}})\n'
            f'await app.press("id:{key}")\n')


def check_running_icon(path):
    # Same 1200x800 light fixture as the Vue reference. Only Tomcat runs.
    # Ignore the row's vertical position, the switch and all text.
    raw = subprocess.check_output(["magick", str(path), "-resize", "2400x1600",
                                   "-crop", "78x1440+50+160", "+repage", "-depth", "8", "rgb:-"])
    if len(raw) != 78 * 1440 * 3:
        raise AssertionError("Expected the full 1200x800 window")
    points = [(i % 78, i // 78) for i, (r, g, b) in enumerate(zip(raw[::3], raw[1::3], raw[2::3]))
              if g > 115 and g > r + 35 and g > b + 22]
    if not points:
        raise AssertionError("Missing running Tomcat icon")
    xs, ys = zip(*points)
    width, height = max(xs) - min(xs) + 1, max(ys) - min(ys) + 1
    print(f"Tomcat running icon at 2x: {width}x{height}")
    # aside.vue uses 30pt with 5pt padding. Vue paints 40x29 at 2x.
    if abs(width - 40) > 2 or abs(height - 29) > 2:
        raise AssertionError(f"Expected 40x29 ±2px, got {width}x{height}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--distributions", nargs=2, type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--tray", action="store_true", help="Hide the main window and stop the selected JVM through its tray switch")
    parser.add_argument("--tray-start", action="store_true")
    parser.add_argument("--group-retry", action="store_true")
    parser.add_argument("--failure", action="store_true")
    parser.add_argument("--navigation", action="store_true")
    parser.add_argument("--transition", action="store_true")
    parser.add_argument("--retry-config", action="store_true")
    parser.add_argument("--config", action="store_true")
    args = parser.parse_args()
    args.tray = args.tray or args.tray_start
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
        if args.tray:
            inventory = Path(__file__).resolve().parents[2] / "docs/v1/INVENTORY.json"
            for item in json.loads(inventory.read_text())["entries"]:
                if item["id"].startswith("module.") and item["id"] != "module.tomcat":
                    settings["showItem"][item["id"].split(".", 1)[1]] = False
            helper = base / "tray.swift"
            helper.write_text(Path(__file__).with_name("mongodb-tray.swift").read_text().replace(
                "tray-service-mongodb", "tray-service-tomcat"))
            if args.tray_start:
                # A switch leaves the tray visible. Reuse the open panel on the second press.
                helper.write_text(helper.read_text().replace(
                    '_ = AXUIElementPerformAction(button, "AXPress" as CFString)',
                    'let open = (value(app, "AXWindows") as? [AXUIElement] ?? []).contains { window in\n'
                    '    find(window, { value($0, "AXIdentifier") as? String == target }) != nil\n'
                    '}\nif !open { _ = AXUIElementPerformAction(button, "AXPress" as CFString) }'))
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
            return int(pid)

        def stopped(i):
            with socket.socket() as client:
                assert client.connect_ex(("127.0.0.1", ports[i])) != 0

        with live_window("App.tsx", home, env=env, startup_timeout=900, background=not (args.tray or args.navigation),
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
            if args.navigation:
                def capture(name):
                    path = out / f"tomcat-nav-{name}.png"
                    return f'await app.wait(450)\nawait app.screenshot({json.dumps(str(path))})\n'

                stop = "service-stop-" + keys[1]
                step(press("service-start-" + keys[1])
                     + f'await app.waitFor("id:{stop}",{{timeout:35000}})\n')
                try:
                    step('await app.waitUntil(()=>String(app.accessibility("id:switch-tomcat")?.checked)==="true")\n'
                         + capture("running"))
                    pid = check(1)
                    check_running_icon(out / "tomcat-nav-running.png")
                    key = keys[1]
                    step(press("details-" + key)
                         + f'await app.waitFor("id:command-path-{key}")\n'
                         + f'expect(app.layout("id:command-path-{key}").y<app.layout("id:command-alias-{key}").y).toBe(true)\n'
                         + f'expect(app.count("id:command-open-{key}")).toBe(0)\n'
                         + 'expect(app.count("id:service-close-detail")).toBe(0)\n'
                         + capture("commands") + 'await app.keyboard.press("escape")\n'
                         + f'await app.waitUntil(()=>!app.count("id:command-path-{key}"))\n')
                    step('await app.hover("id:tab-server")\n' + capture("hover"))
                    for name, expected in [("versions", "tab-static"), ("server", "tomcat-server-xml"),
                                           ("web", "tomcat-web-xml"), ("logs", "log-clear")]:
                        step(press("tab-" + name)
                             + f'await app.waitFor("id:{expected}",{{timeout:20000}})\n'
                             + f'expect(app.accessibility("id:tab-{name}")?.selected).toBe(true)\n'
                             + capture(name))
                    step(press("tab-service") + f'await app.waitFor("id:{stop}")\n'
                         + 'await app.keyboard.press("tab")\n' + capture("keyboard"))
                    assert check(1) == pid
                finally:
                    step(press("tab-service") + press(stop)
                         + f'await app.waitFor("id:service-start-{keys[1]}",{{timeout:35000}})')
                    stopped(1)
                return
            if args.transition:
                start = "service-start-" + keys[1]
                stop = "service-stop-" + keys[1]
                other = "service-start-" + keys[0]
                busy = ('await app.waitUntil(()=>!app.enabled("id:switch-tomcat"))\n'
                        f'expect(app.enabled("id:{other}")).toBe(false)\n')
                def shot(name):
                    return f'await app.screenshot({json.dumps(str(out / ("tomcat-" + name + ".png")))})\n'
                def blocked(key):
                    return (f'try {{ await app.press("id:{key}") }} '
                            'catch(e) { if(!String(e).includes("is disabled")) throw e }\n')

                step(press(start) + busy + f'expect(app.enabled("id:{start}")).toBe(false)\n'
                     + blocked(start) + shot("starting")
                     + f'await app.waitFor("id:{stop}",{{timeout:30000}})')
                pid = check(1)
                # Only pause the verified private JVM. Always resume it, even on assertion failure.
                os.kill(pid, signal.SIGSTOP)
                try:
                    # While stopping, the row swaps its stop ID for the disabled start spinner.
                    step(press(stop) + busy
                         + f'if(app.count("id:{stop}")) {{ expect(app.enabled("id:{stop}")).toBe(false)\n'
                         + blocked(stop) + '} else {\n'
                         + f'expect(app.enabled("id:{start}")).toBe(false)\n' + blocked(start) + '}\n'
                         + shot("stopping")
                         + 'await app.waitUntil(()=>app.enabled("id:switch-tomcat"),{timeout:23000})\n'
                         + 'await app.wait(1200)\n'
                         + 'expect(String(app.accessibility("id:switch-tomcat")?.checked)).toBe("true")\n'
                         + shot("stop-timeout") + press("switch-tomcat") + busy)
                finally:
                    os.kill(pid, signal.SIGCONT)
                step(f'await app.waitUntil(()=>app.enabled("id:{start}") && '
                     'String(app.accessibility("id:switch-tomcat")?.checked)==="false",{timeout:20000})')
                stopped(1)
                output = root / "profiles/tomcat10/logs/catalina.out"
                assert output.read_text().count("Starting service [Catalina]") == 1
                step(press(start) + f'await app.waitFor("id:{stop}",{{timeout:30000}})')
                assert check(1) != pid
                step(press(stop) + f'await app.waitFor("id:{start}",{{timeout:30000}})')
                stopped(1)
                print("PASS busy controls, slow stop, timeout ownership and explicit retry")
                return
            if args.retry_config:
                start = "service-start-" + keys[1]
                stop = "service-stop-" + keys[1]
                step(press(start) + f'await app.waitFor("id:{stop}",{{timeout:30000}})')
                pid = check(1)
                conf = root / "profiles/tomcat10/conf"
                xml = conf / "server.xml"
                web = (conf / "web.xml").read_bytes()
                original = xml.read_text()
                step(press("tab-server") + 'await app.waitFor("id:tomcat-server-xml")\n'
                     'await app.waitUntil(()=>app.enabled("id:config-save"))')

                def save(text):
                    return ('await app.paste("id:tomcat-server-xml",{text:" "})\n'
                            'await app.keyboard.press("mod+a")\n'
                            f'await app.paste("id:tomcat-server-xml",{{text:{json.dumps(text)}}})\n'
                            + press("config-save") + 'await app.waitFor("id:notice-success")\n'
                            + press("notice-close") + 'await app.wait(120)\n')

                with socket.socket() as held:
                    held.bind(("127.0.0.1", 0))
                    held.listen()
                    conflict = held.getsockname()[1]
                    changed = original.replace(f'port="{ports[1]}"', f'port="{conflict}"')
                    assert original != changed
                    final = changed.replace("</Server>", "<!-- second change -->\n</Server>")
                    assert changed != final
                    step(save(changed) + save(final)
                         + 'await app.waitUntil(()=>app.count("id:notice-error")+app.count("id:message-error")===1,{timeout:16000})\n'
                         + 'const row=app.count("id:notice-error")?"notice":"message"\n'
                         + 'console.log("restart refusal",app.accessibility("id:"+row+"-error").label)\n'
                         + f'await app.screenshot({json.dumps(str(out / "tomcat-save-restart-refused.png"))})\n'
                         + 'await app.press("id:"+row+"-close")\nawait app.wait(1400)')
                    assert xml.read_text() == final and check(1) == pid
                    assert (conf / "web.xml").read_bytes() == web
                recovered = final.replace("second change", "retry after port freed")
                step(save(recovered))
                until = time.monotonic() + 35
                while time.monotonic() < until:
                    with socket.socket() as client:
                        if not client.connect_ex(("127.0.0.1", conflict)):
                            break
                    time.sleep(.1)
                stopped(1)
                ports[1] = conflict
                assert check(1) != pid and xml.read_text() == recovered
                step(press("tab-service") + press(stop) + f'await app.waitFor("id:{start}",{{timeout:30000}})')
                stopped(1)
                print("PASS consecutive edits, failed restart kept saved configuration and old JVM, retry")
                return
            if args.config:
                start = "service-start-" + keys[1]
                stop = "service-stop-" + keys[1]
                step(press(start) + f'await app.waitFor("id:{stop}",{{timeout:30000}})')
                pid = check(1)
                conf = root / "profiles/tomcat10/conf"
                xml = conf / "server.xml"
                web = (conf / "web.xml").read_bytes()
                before = xml.stat().st_mtime_ns
                step(press("tab-server") + 'await app.waitFor("id:tomcat-server-xml")\n'
                     'await app.waitUntil(()=>app.enabled("id:config-save"))\n'
                     'expect(app.enabled("id:config-default")).toBe(false)\n'
                     + press("config-save") + 'await app.wait(1600)\nexpect(app.count("id:notice-success")).toBe(0)')
                assert xml.stat().st_mtime_ns == before and check(1) == pid
                old = ports[1]
                with socket.socket() as free:
                    free.bind(("127.0.0.1", 0))
                    new = free.getsockname()[1]
                edited = xml.read_text().replace(f'port="{old}"', f'port="{new}"')
                assert edited != xml.read_text()
                step('await app.paste("id:tomcat-server-xml",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                     + f'await app.paste("id:tomcat-server-xml",{{text:{json.dumps(edited)}}})\n'
                     + press("config-save") + 'await app.waitFor("id:notice-success")\n'
                     'expect(app.count("id:notice-success")).toBe(1)\n'
                     + 'console.log("toast/next tab",JSON.stringify([app.layout("id:notice-success"),app.layout("id:tab-web")]))\n'
                     + press("notice-close") + 'await app.wait(250)\n' + press("tab-web")
                     + 'await app.waitFor("id:tomcat-web-xml",{timeout:15000})')
                assert xml.read_text() == edited and (conf / "web.xml").read_bytes() == web
                until = time.monotonic() + 35
                while time.monotonic() < until:
                    with socket.socket() as client:
                        if not client.connect_ex(("127.0.0.1", new)):
                            break
                    time.sleep(.1)
                stopped(1)
                ports[1] = new
                assert check(1) != pid
                step(press("tab-service") + press(stop) + f'await app.waitFor("id:{start}",{{timeout:30000}})')
                stopped(1)
                print("PASS unchanged save skipped, saved new connector, automatic restart across tabs, JSP and release")
                return
            if args.failure:
                start = "service-start-" + keys[1]
                stop = "service-stop-" + keys[1]
                with socket.socket() as occupied:
                    occupied.bind(("127.0.0.1", ports[1]))
                    occupied.listen()
                    step(press(start) +
                         'await app.waitUntil(()=>app.count("id:notice-error")+app.count("id:message-error")===1)\n'
                         'const row=app.count("id:notice-error")?"notice":"message"\n'
                         'console.log("occupied",row,app.accessibility("id:"+row+"-error").label)\n'
                         'expect(Math.abs(app.layout("id:"+row+"-error").y-16)<1).toBe(true)\n'
                         + f'await app.screenshot({json.dumps(str(out / "tomcat-occupied.png"))})\n'
                         + 'await app.press("id:"+row+"-close")\nawait app.wait(1500)\n'
                           'expect(app.count("id:notice-error")+app.count("id:message-error")).toBe(0)\n')
                    assert occupied.getsockname()[1] == ports[1]
                step(press(start) + f'await app.waitFor("id:{stop}",{{timeout:30000}})\n')
                pid = check(1)
                # check() matched both our distribution and the private profile on this listener.
                os.kill(pid, signal.SIGTERM)
                step(f'await app.waitFor("id:{start}",{{timeout:20000}})\n'
                     + 'expect(app.texts().some(t=>t.includes("Tomcat exited ("))).toBe(false)\n'
                     + 'console.log("exit",app.texts().slice(-8),app.count("id:message-error"),app.count("id:notice-error"))\n'
                     + f'await app.screenshot({json.dumps(str(out / "tomcat-exit-status.png"))})\n'
                     + 'await app.wait(4500)\nexpect(app.count("id:message-error")+app.count("id:notice-error")).toBe(0)')
                stopped(1)
                step(press(start) + f'await app.waitFor("id:{stop}",{{timeout:30000}})')
                assert check(1) != pid
                step(press(stop) + f'await app.waitFor("id:{start}",{{timeout:30000}})')
                stopped(1)
                print("PASS port conflict, retry, external JVM shutdown, retry and explicit stop")
                return
            if args.tray:
                rows = [line.split(None, 2) for line in subprocess.check_output(
                    ["ps", "-axo", "pid=,ppid=,command="], text=True).splitlines() if len(line.split(None, 2)) == 3]
                runner, = [p for p, parent, cmd in rows if parent == str(os.getpid()) and "nsh run App.tsx" in cmd]
                host, = [p for p, parent, cmd in rows if parent == runner and "/nsh-app-flyenv-native-macos-host --dev-server " in cmd]
                hide = ('const main=app.window("main")\nawait main.pressClose()\n'
                        'await app.waitUntil(()=>main.state()?.visible===false)')
                if args.tray_start:
                    step(hide)
                    subprocess.run(["swift", helper, host], check=True, timeout=45)
                    deadline = time.monotonic() + 30
                    while time.monotonic() < deadline:
                        with socket.socket() as client:
                            if client.connect_ex(("127.0.0.1", ports[1])) == 0:
                                break
                        time.sleep(0.25)
                    check(1)
                    stopped(0)
                else:
                    step(press("switch-tomcat") + f'await app.waitFor("id:service-stop-{keys[1]}",{{timeout:25000}})\n' + hide)
                    check(1)
                subprocess.run(["swift", helper, host], check=True, timeout=45)
                deadline = time.monotonic() + 20
                while time.monotonic() < deadline:
                    with socket.socket() as client:
                        if client.connect_ex(("127.0.0.1", ports[1])) != 0:
                            break
                    time.sleep(0.2)
                stopped(1)
                print("Hidden window Tomcat tray stop verified")
                return
            enter = top + press("nav-startup-group")
            step(enter + press("group-add") + 'await app.waitFor("id:group-name",{timeout:20000})\nawait app.type("id:group-name","Tomcat tests")\n' + press("group-next"))
            step(press("group-module-tomcat") + press("group-candidate-tomcat-" + keys[0])
                 + press("group-next") + press("group-save") + 'await app.waitFor("text:Tomcat tests")')
            group = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"][0]
            run = press("group-run-" + group["id"])
            started = 'await app.waitFor("text:Started",{timeout:23000})\n'
            stop = 'await app.waitFor("text:Stopped",{timeout:23000})\n'
            if args.group_retry:
                with socket.socket() as occupied:
                    occupied.bind(("127.0.0.1", ports[0]))
                    occupied.listen()
                    step(run + 'await app.waitUntil(()=>app.texts().some(v=>v.startsWith("Failed · ")),{timeout:30000})\n'
                         + f'await app.screenshot({json.dumps(str(out / "tomcat-group-failure.png"))})')
                    stopped(1)
                stopped(0)
                step(run + started)
                check(0, preferred=0)
                step(run + stop)
                stopped(0)
                print("PASS group failure, same row retry, stopped")
                return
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
