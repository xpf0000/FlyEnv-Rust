"""Check project selection in startup groups and the macOS classic tray."""
import argparse
import json
import os
from pathlib import Path
import shlex
import socket
import subprocess
import sys
import tempfile
import time

from native_window import foreground_host, live_window
from node_window import application_environment, show_node_navigation

LABELS = {
    "node": "NodeJS", "python": "Python", "java": "Java", "golang": "Go", "flutter": "Flutter",
    "bun": "Bun", "deno": "Deno", "dotnet": ".NET", "ruby": "Ruby", "perl": "Perl",
    "erlang": "Erlang", "rust": "Rust", "zig": "Zig", "roadrunner": "RoadRunner", "swoole-cli": "Swoole CLI",
}
LISTENER = """
import json, os, socket, sys, time
started = time.monotonic()
with socket.socket() as server:
    server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    server.bind(("127.0.0.1", int(sys.argv[1])))
    server.listen(4)
    server.settimeout(1)
    while time.monotonic() - started < 90:
        try:
            conn, _ = server.accept()
        except TimeoutError:
            continue
        with conn:
            conn.sendall(json.dumps([os.getpid(), os.getcwd(), os.environ.get("FLYENV_MODULE")]).encode())
"""


def setup(base, data, module):
    project = base / ("project " + module)
    project.mkdir()
    (project / "listener.py").write_text(LISTENER)
    with socket.socket() as sock:
        sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    owner = data / module
    owner.mkdir()
    (owner / "initialized").touch()
    # The executable is deliberately identical in every project. The tray
    # must select by module and registration, even before a page is opened.
    entry = dict(id="tray", path=str(project), comment="tray fixture", isService=True, binBin="", binPath="",
                 binVersion="", projectPort=port, additionalProjectPorts=[], runFile="", isSudo=False,
                 commandType="command", runCommand=f"exec {shlex.quote(sys.executable)} -I listener.py {port}",
                 configPath=[], logPath=[], pidPath="", runInTerminal=False, envVarType="specify",
                 envVar="FLYENV_MODULE=" + module, envFile="", launchPreset="custom")
    (owner / "projects.json").write_text(json.dumps([entry]))
    return project, port


def check(server):
    try:
        with socket.create_connection(("127.0.0.1", server), timeout=1) as client:
            with client.makefile() as stream:
                return json.load(stream)
    except ConnectionRefusedError:
        return None


def wait_for(predicate, description):
    until = time.monotonic() + 20
    while time.monotonic() < until:
        result = predicate()
        if result:
            return result
        time.sleep(.1)
    raise RuntimeError(description)


def group(step, base, endpoints, shots, negative):
    def press(name):
        return (f'await app.waitUntil(()=>!!app.count("id:{name}") && app.enabled("id:{name}"),{{timeout:23000}})\n'
                f'await app.press("id:{name}")\n')

    def stable(checked):
        return ('await app.waitUntil(()=>app.enabled("id:group-run-traygroup") && '
                f'String(app.accessibility("id:group-run-traygroup").checked)==="{checked}",{{timeout:23000}})\n')

    expected = list(endpoints)[3:] if negative else list(endpoints)
    step('await app.waitFor("id:sidebar")\nawait app.wait(450)\nawait app.scroll("id:sidebar",-6000)\nawait app.wait(350)\n'
         + press("nav-startup-group"))
    step(press("group-run-traygroup"))
    step(stable("true"))
    if negative:
        step('expect(app.texts().filter(s=>s==="Configuration invalid").length).toBeGreaterThan(2)')
    running = {}
    for module, (folder, port) in endpoints.items():
        if module not in expected:
            assert check(port) is None
            continue
        pid, cwd, tag = wait_for(lambda: check(port), "group did not start " + module)
        assert (cwd, tag) == (str(folder), module)
        running[module] = pid
    if shots:
        shots.mkdir(parents=True, exist_ok=True)
        file = shots / f"startup-{base.name}-{'stale' if negative else 'active'}.png"
        step(f'await app.screenshot({json.dumps(str(file))})\n')
    step(press("sidebar-group"))
    step(stable("false"))
    for module, pid in running.items():
        wait_for(lambda: check(endpoints[module][1]) is None and subprocess.run(
            ["/bin/ps", "-p", str(pid)], capture_output=True).returncode != 0, "group did not stop " + module)
    print("startup members", expected, "started by group and stopped from header, stale members skipped", negative, flush=True)


def registered_group(base, data, endpoints, env, shots):
    file = data / "startup-group/flyenv-startup-groups.json"
    file.parent.mkdir()
    (file.parent / "initialized").touch()
    items = [dict(type="language-project", module=m, projectPath=str(path), projectId="tray",
                  id="member-" + m) for m, (path, _) in endpoints.items()]
    draft = dict(id="traygroup", name="Private project group", continueOnFailure=True, items=items,
                 createdAt=1, updatedAt=1)
    file.write_text(json.dumps(dict(defaultStartupGroupId="traygroup", groups=[draft])))
    original = file.read_bytes()
    with live_window("App.tsx", data, env=env, startup_timeout=900) as step:
        group(step, base, endpoints, shots, False)
    assert file.read_bytes() == original
    if len(items) < 5:
        return
    # Keep the same directory but change the ID, keep the ID but change
    # its directory, and make a third project a non-service. None may start.
    moved = base / "changed path"
    moved.mkdir()
    (moved / "listener.py").write_text(LISTENER)
    for item, change in zip(items, [dict(id="other"), dict(path=str(moved)), dict(isService=False)]):
        document = data / item["module"] / "projects.json"
        rows = json.loads(document.read_text())
        rows[0].update(change)
        document.write_text(json.dumps(rows))
    with live_window("App.tsx", data, env=env, startup_timeout=900) as step:
        group(step, base, endpoints, shots, True)
    assert file.read_bytes() == original


def verify(base, helper, modules, shots):
    data = base / "app"
    data.mkdir(parents=True)
    show_node_navigation(data)
    visibility = data / "module-visibility.json"
    prefs = json.loads(visibility.read_text())
    prefs["showItem"] = {key: key in modules for key in set(prefs["showItem"]) | set(LABELS)}
    prefs["showItem"]["startup-group"] = helper is None
    visibility.write_text(json.dumps(prefs))
    (data / "settings.json").write_text(json.dumps(dict(locale="en", theme="light", accent="#409eff", trayStyle="classic")))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base), ZDOTDIR=str(base))
    endpoints = {module: setup(base, data, module) for module in modules}
    if helper is None:
        return registered_group(base, data, endpoints, env, shots)
    with live_window("App.tsx", data, env=env, startup_timeout=900, background=False) as step:
        host = foreground_host()
        step("".join(f'await app.waitUntil(()=>!!app.count("id:switch-{m}") && app.enabled("id:switch-{m}"),{{timeout:23000}})\n'
                     for m in modules) + 'const main=app.window("main")\nawait main.pressClose()\n'
             'await app.waitUntil(()=>main.state()?.visible===false)')
        running = {}
        for module, (folder, port) in endpoints.items():
            assert check(port) is None
            command = [helper, *host, "choose-classic-tray-command", LABELS[module]]
            subprocess.run(command, check=True, timeout=30)
            pid, cwd, tag = wait_for(lambda: check(port), "tray did not start " + module)
            assert (cwd, tag) == (str(folder), module), (module, cwd, tag)
            assert subprocess.check_output(["/usr/sbin/lsof", "-anP", f"-tiTCP:{port}", "-sTCP:LISTEN"],
                                           text=True).strip() == str(pid)
            running[module] = (command, pid)
        for module, (command, pid) in running.items():
            port = endpoints[module][1]
            assert check(port)[0] == pid
            subprocess.run(command, check=True, timeout=30)
            wait_for(lambda: check(port) is None and subprocess.run(
                ["/bin/ps", "-p", str(pid)], capture_output=True).returncode != 0, "tray did not stop " + module)
            assert host == foreground_host()
            print(module, "hidden main window, tray process, CWD, environment, listener and release verified", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--module", choices=list(LABELS), action="append")
    parser.add_argument("--groups", action="store_true", help="Run named startup groups instead of tray commands")
    parser.add_argument("--screenshots-dir", type=Path)
    args = parser.parse_args()
    selected = args.module or list(LABELS)
    with tempfile.TemporaryDirectory(prefix="flyenv-runtime-tray-", dir="/private/tmp") as temp:
        root = Path(temp).resolve()
        driver = None
        if not args.groups:
            driver = root / "tray"
            subprocess.run(["swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", driver],
                           check=True, timeout=120)
        for offset in range(0, len(selected), 5):
            verify(root / str(offset), driver, selected[offset:offset + 5], args.screenshots_dir)
