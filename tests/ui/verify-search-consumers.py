"""Run search services through Startup Groups, the sidebar toggle and an isolated AppKit tray."""
import argparse
import json
import os
from pathlib import Path
import runpy
import secrets
import socket
import subprocess
import sys
import tempfile
import time
from urllib.parse import quote

from native_window import live_window, foreground_host
from node_window import application_environment
from search_window import show_search_navigation


UI = Path(__file__).resolve().parent
OPENSEARCH = runpy.run_path(str(UI / "verify-opensearch-plugin.py"))
FIXTURE = UI.parent / "parity/elasticsearch-auth-fixture.py"


def wait(widget):
    return f'await app.waitFor("id:{widget}",{{timeout:25000}})\n'


def press(widget):
    return wait(widget) + f'await app.press("id:{widget}")\n'


def choose_ports():
    with socket.socket() as web, socket.socket() as peer:
        for sock in web, peer:
            sock.bind(("127.0.0.1", 0))
        return web.getsockname()[1], peer.getsockname()[1]


def prepare(module, source, base):
    if module == "opensearch":
        wrapper = OPENSEARCH["seed"](base, graceful_stop=True)
        home, env = OPENSEARCH["profile"](base, module, "en", "light")
        return home, env, wrapper / "bin/opensearch", ()
    binary = source.resolve(strict=True)
    home = base / "state"
    owner = home / module
    owner.mkdir(parents=True, mode=0o700)
    # This synthetic profile represents an existing, managed installation.
    (owner / "initialized").touch()
    show_search_navigation(home, module)
    (home / "settings.json").write_text(json.dumps(dict(locale="en", theme="light", accent="#409eff")))
    web, peer = choose_ports()
    ports = (web,)
    if module == "elasticsearch":
        workspace = base / "distribution"
        workspace.mkdir()
        status = json.loads(subprocess.check_output([sys.executable, "-B", FIXTURE, "prepare",
                                                     binary.parent.parent, workspace]))
        binary = workspace / "0/bin/elasticsearch"
        ports = status["http"], status["transport"]
    elif module == "meilisearch":
        (owner / "meilisearch.toml").write_text(f'http_addr = "127.0.0.1:{web}"\nno_analytics = true\n')
    elif module == "typesense":
        (owner / "typesense-server.ini").write_text(
            f"[server]\napi-key = {secrets.token_hex(20)}\ndata-dir = data\napi-port = {web}\n"
            f"peering-port = {peer}\nthread-pool-size = 2\n")
        ports = web, peer
    else:
        (owner / "zincsearch.env").write_text(
            f"ZINC_FIRST_ADMIN_USER=admin\nZINC_FIRST_ADMIN_PASSWORD={secrets.token_hex(20)}\n"
            f"ZINC_SERVER_ADDRESS=127.0.0.1\nZINC_SERVER_PORT={web}\nZINC_DATA_PATH={owner / 'data'}\n"
            "ZINC_TELEMETRY=false\nZINC_SENTRY=false\nZINC_PROFILER=false\n")
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base))
    env["PATH"] = str(binary.parent) + os.pathsep + env["PATH"]
    (owner / "preferences.json").write_text(json.dumps(dict(selected=str(binary), notes={}, dirs=[str(binary.parent)])))
    return home, env, binary, ports


def group(step, module, binary, home, shot):
    suffix = quote(str(binary), safe="")
    step(press("nav-startup-group") + press("group-add") + wait("group-name")
         + 'await app.type("id:group-name","Local search")\n'
         + press("group-next") + wait("group-editor-body") + 'await app.wait(900)\n'
         + 'await app.scroll("id:group-editor-body",420)\nawait app.wait(700)\n' + shot("available")
         + press("group-module-" + module) + press("group-candidate-" + module + "-" + suffix)
         + press("group-next") + press("group-save") + "await app.wait(600)\n")
    [saved] = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"]
    [item] = saved["items"]
    assert item["versionBin"] == str(binary) and item["module"] == module
    step(press("group-run-" + saved["id"]) + 'await app.waitFor("text:Started",{timeout:25000})\n' + shot("group"))
    return saved["id"]


def listener(port):
    result = subprocess.run(["/usr/sbin/lsof", "-a", "-tiTCP:" + str(port), "-sTCP:LISTEN"],
                            capture_output=True, text=True)
    assert result.returncode in (0, 1)
    return {int(value) for value in result.stdout.splitlines()}


def owned(binary, ports):
    until = time.monotonic() + 120
    if not ports:
        pid = int((binary.parent.parent / "starts").read_text().splitlines()[-1])
    else:
        while True:
            pids = [listener(port) for port in ports]
            if all(pids) and len(set.union(*pids)) == 1:
                [pid] = pids[0]
                break
            assert time.monotonic() < until, (ports, pids)
            time.sleep(.5)
    command = subprocess.check_output(["/bin/ps", "-p", str(pid), "-o", "command="], text=True)
    path = binary.parent.parent if binary.name in ("opensearch", "elasticsearch") else binary
    assert str(path) in command
    return pid


def released(pid, ports):
    # The tray hides the window. Allow the same graceful drain as the service
    # controller, including a JVM that has closed both listeners but is flushing.
    until = time.monotonic() + 65
    while time.monotonic() < until:
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            if not any(listener(p) for p in ports):
                return
        time.sleep(.1)
    raise AssertionError(f"Still active after stop, PID {pid}, ports {ports}")


def check_directory(pid, path):
    cwd = subprocess.check_output(["/usr/sbin/lsof", "-a", "-p", str(pid), "-d", "cwd", "-Fn"], text=True)
    assert "n" + str(path) in cwd.splitlines(), cwd


def choose_directory(step, home, pid, binary, base, shot):
    driver = base / "directory"
    subprocess.run(["/usr/bin/swiftc", UI / "packaged-application.swift", "-o", driver], check=True, timeout=120)
    drive = [driver, *foreground_host()]
    settings = home / "meilisearch/storage.json"
    target = base / "FlyEnv-Positive-Search Index"
    target.mkdir(mode=0o700)
    hidden = target / ".runtime-search-directory"
    default = home / "meilisearch" / (subprocess.check_output([binary, "--version"], text=True).strip()
                                      .split()[-1].rsplit(".", 1)[0])
    check_directory(pid, default)
    for action, path in [("cancel-open-panel", base), ("choose-private-folder", target), ("cancel-open-panel", base)]:
        if action == "choose-private-folder":
            hidden.mkdir()
        step(press("meilisearch-choose"))
        subprocess.run([*drive, action, path], timeout=90, check=True)
        if action == "choose-private-folder":
            hidden.rmdir()
        step('await app.waitUntil(()=>app.enabled("id:meilisearch-choose"))\n')
        if action.startswith("choose"):
            step('await app.waitUntil(()=>app.accessibility("id:meilisearch-directory")?.label==='
                 + json.dumps(str(target)) + ')\n' + shot("directory"))
        elif not settings.exists():
            assert not list(target.iterdir())
            continue
        assert json.loads(settings.read_text())[str(binary)]["path"] == str(target)
    assert not list(target.iterdir())
    check_directory(pid, default)
    return target


def stop_by_tray(step, module, helper):
    pid, _ = foreground_host()
    helper.write_text((UI / "mongodb-tray.swift").read_text().replace("tray-service-mongodb", "tray-service-" + module))
    step('const main=app.window("main")\nawait main.pressClose()\nawait app.waitUntil(()=>main.state()?.visible===false)')
    subprocess.run(["swift", helper, pid], check=True, timeout=60)


def saved_restart(step, module, home, binary, ports, pid, shot):
    tab, editor = "config", module + "-config-editor"
    if module == "opensearch":
        path = binary.parent.parent / "config/opensearch.yml"
        old, new = "node.name: localhost", "node.name: local-search"
        editor = "opensearch-config-0"
        starts = binary.parent.parent / "starts"
        count = len(starts.read_text().splitlines())
        updated_ports = ports
    else:
        if module == "elasticsearch":
            path = binary.parent.parent / "config/elasticsearch.yml"
            tab, editor = "config-0", "elasticsearch-config-0"
            prefix = "http.port: "
        else:
            name, prefix = {
                "meilisearch": ("meilisearch.toml", "127.0.0.1:"),
                "typesense": ("typesense-server.ini", "api-port = "),
                "zincsearch": ("zincsearch.env", "ZINC_SERVER_PORT="),
            }[module]
            path = home / module / name
        updated_ports = (choose_ports()[0], *ports[1:])
        old, new = prefix + str(ports[0]), prefix + str(updated_ports[0])
    original = path.read_text()
    assert original.count(old) == 1
    revision = path.stat().st_mtime_ns
    control = "service-stop-" + quote(str(binary), safe="")
    ready = f'await app.waitUntil(()=>app.enabled("id:{control}"),{{timeout:20000}})\n'
    step(ready + press("tab-" + tab) + wait(editor)
         + f'await app.waitUntil(()=>app.value("id:{editor}").includes({json.dumps(old)}))\n'
         + 'await app.keyboard.press("mod+s")\nawait app.wait(1250)\n')
    assert path.stat().st_mtime_ns == revision and owned(binary, ports) == pid
    # Read through the actual editor, including the stored-secret placeholder.
    # Keep raw configuration and any transient credentials out of the script.
    step(f'const editor = "id:{editor}"\n'
         + f'const next = app.value(editor).replace({json.dumps(old)}, {json.dumps(new)})\n'
         + 'await app.paste(editor,{text:" "})\nawait app.keyboard.press("mod+a")\n'
         + 'await app.paste(editor,{text:next})\nawait app.keyboard.press("mod+s")\n'
         + 'await app.waitUntil(()=>app.texts().includes("Success"))\n' + press("tab-service")
         + f'const toggle="id:switch-{module}"\n'
         + 'await app.waitUntil(()=>!app.enabled(toggle) && String(app.accessibility(toggle)?.checked)==="false")\n'
         + 'for (const tool of ["meilisearch-open-web","zincsearch-web","opensearch-dashboard"]) {\n'
         + '  expect(app.shows("id:"+tool)).toBe(false)\n}\n')
    assert path.read_text() == original.replace(old, new)
    released(pid, ports[:1])
    step(wait(control) + ready + f'const toggle="id:switch-{module}"\n'
         + 'await app.waitUntil(()=>app.enabled(toggle) && String(app.accessibility(toggle)?.checked)==="true")\n'
         + shot("saved-restart"))
    replacement = owned(binary, updated_ports)
    assert replacement != pid
    if not ports:
        assert len(starts.read_text().splitlines()) == count + 1
    print(module, "unchanged save skipped, changed save restarted", pid, ports, "to", replacement,
          updated_ports, flush=True)
    return replacement, updated_ports


def visibility_cycle(step, module, home, binary, ports, shot):
    # A7.3 and module-visibility.md keep the existing owner under supervision.
    # Settings visibility is distinct from disabling the OpenSearch plugin.
    setting = "visible-" + module
    toggle = "switch-" + module
    prefs = home / "module-visibility.json"
    settings = (press("nav-settings") + press("tab-module") + wait("visible-hosts")
                + 'await app.scroll("id:visible-hosts",4800)\n' + wait(setting))
    hidden = (f'await app.waitUntil(()=>app.accessibility("id:{setting}").checked==="false")\n'
              + f'await app.waitUntil(()=>!app.shows("id:nav-{module}") && !app.shows("id:{toggle}"))\n')
    checked = f'await app.waitUntil(()=>app.accessibility("id:{toggle}")?.checked==="true",{{timeout:25000}})\n'
    step(settings + press(toggle) + checked + wait(setting))
    pid = owned(binary, ports)
    step(press(setting) + hidden + shot("hidden"))
    assert json.loads(prefs.read_text())["showItem"][module] is False
    assert owned(binary, ports) == pid
    step(press(setting) + checked + press("nav-" + module) + press("tab-service")
         + wait("service-stop-" + quote(str(binary), safe="")) + shot("restored"))
    assert json.loads(prefs.read_text())["showItem"][module] is True
    assert owned(binary, ports) == pid
    step(settings + press("visibility-group-searchEngine") + hidden + shot("category-hidden"))
    assert json.loads(prefs.read_text())["showItem"][module] is False
    assert owned(binary, ports) == pid
    if module == "opensearch":
        assert json.loads((home / "plugins.json").read_text())["plugins"][module]["enabled"] is True
    step('app.onDialog(()=>"Confirm")\n' + press("sidebar-exit"), expect_exit=True)
    released(pid, ports)
    print(module, "same supervised PID after hiding, restoring and hiding the category", pid, ports,
          "released on exit", flush=True)


def exercise(base, module, source, output, alternate=None, restart=False, visibility_only=False):
    home, env, binary, ports = prepare(module, source, base)
    visibility = home / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"]["startup-group"] = True
    visibility.write_text(json.dumps(flags))
    suffix = quote(str(binary), safe="")
    enter = press("nav-" + module) + press("tab-service")
    switch = press("switch-" + module)
    prefs = home / module / "preferences.json"
    stopped, running = "service-start-" + suffix, "service-stop-" + suffix
    initial = suffix
    if alternate:
        alternate = alternate.resolve(strict=True)
        assert module == "meilisearch" and alternate != binary and alternate.name == "meilisearch"
        initial = quote(str(alternate), safe="")
        stored = json.loads(prefs.read_text())
        stored.update(selected=str(alternate), dirs=[str(binary.parent), str(alternate.parent)])
        prefs.write_text(json.dumps(stored))

    def shot(state):
        return 'await app.wait(320)\nawait app.screenshot(' + json.dumps(str(output / f"{module}-{state}.png")) + ')\n'

    with live_window("App.tsx", home, env=env, startup_timeout=1200, background=False) as step:
        step(enter + wait(stopped) + f'await app.waitUntil(()=>app.accessibility("id:select-{initial}")?.selected===true)\n'
             # Startup Group comes first. The next category uses mt-5, not
             # the 15pt inline override that only applies to the first.
             + wait("nav-startup-group")
             + f'expect(app.layout("id:nav-{module}").y - app.layout("id:nav-startup-group").y).toBe(109)\n')
        assert json.loads(prefs.read_text())["selected"] == str(alternate or binary)
        if visibility_only:
            return visibility_cycle(step, module, home, binary, ports, shot)
        group_id = group(step, module, binary, home, shot)
        step(enter + wait(running) + shot("started"))
        assert json.loads(prefs.read_text())["selected"] == str(binary)
        first = owned(binary, ports)
        if alternate:
            # A cold group start already replaced the other preference. Repeat
            # with the other binary running and verify real process replacement.
            step(switch + wait(stopped))
            released(first, ports)
            start_old = "service-start-" + initial
            step(f'await app.waitUntil(()=>app.enabled("id:{start_old}"))\n' + press(start_old)
                 + wait("service-stop-" + initial) + shot("other-running"))
            previous = owned(alternate, ports)
            assert json.loads(prefs.read_text())["selected"] == str(alternate)
            step(press("nav-startup-group") + wait("group-run-" + group_id)
                 + 'await app.wait(800)\n' + press("group-run-" + group_id)
                 + 'await app.waitFor("text:Started",{timeout:25000})\n' + shot("group-switched"))
            step(enter + wait(running)
                 + f'await app.waitUntil(()=>app.accessibility("id:select-{suffix}")?.selected===true)\n'
                 + shot("switched"))
            first = owned(binary, ports)
            assert first != previous and json.loads(prefs.read_text())["selected"] == str(binary)
            released(previous, ())
            print(module, "group selected target both cold and running", previous, first, flush=True)
        if module == "meilisearch":
            target = choose_directory(step, home, first, binary, base, shot)
        step(switch + wait(stopped))
        # Keep long JVM shutdowns outside the 30s attached step budget. A row
        # switching from pause to a disabled spinner is not a completed stop.
        released(first, ports)
        step(f'await app.waitUntil(()=>app.enabled("id:{stopped}"),{{timeout:15000}})\n')
        print(module, "group to sidebar", first, ports, "released", flush=True)
        step(switch + wait(running) + shot("sidebar"))
        second = owned(binary, ports)
        assert second != first
        if module == "meilisearch":
            check_directory(second, target)
            assert (target / "data.ms/VERSION").is_file()
            print("Meilisearch AppKit directory changes took effect on the next start only", flush=True)
        if restart:
            second, ports = saved_restart(step, module, home, binary, ports, second, shot)
            if module == "meilisearch":
                check_directory(second, target)
        stop_by_tray(step, module, base / "tray.swift")
        released(second, ports)
        assert json.loads(prefs.read_text())["selected"] == str(binary)
        print(module, "sidebar to tray", second, ports, "released, preferred executable preserved", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--module", choices=("meilisearch", "typesense", "zincsearch", "elasticsearch", "opensearch"),
                        required=True)
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--alternate", type=Path, help="Second Meilisearch binary for cold and running group switches")
    parser.add_argument("--saved-restart", action="store_true", help="Verify no-op and changed saves on the running service")
    parser.add_argument("--visibility", action="store_true", help="Exercise hiding a running service and exiting while hidden")
    args = parser.parse_args()
    if args.module != "opensearch" and not args.binary:
        parser.error("--binary must be a test distribution's executable")
    os.umask(0o077)
    shots = args.screenshots_dir.resolve()
    shots.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-runtime-files-", dir="/tmp") as temp:
        exercise(Path(temp).resolve(), args.module, args.binary, shots, args.alternate, args.saved_restart, args.visibility)
