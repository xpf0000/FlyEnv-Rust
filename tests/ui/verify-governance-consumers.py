"""Check groups, configuration restart, visibility and the AppKit tray against real services."""
import argparse
import json
from pathlib import Path
import runpy
import socket
import subprocess
from tempfile import TemporaryDirectory

from governance_window import CONFIG, PROFILES, SIZES, checked_owner, key, live_fixture, press, stopped, wait
from native_window import foreground_host, live_window

UI = Path(__file__).resolve().parent
shared = runpy.run_path(str(UI / "verify-search-consumers.py"))


def ready(widget):
    return (f'await app.waitUntil(()=>app.count("id:{widget}")===1 && app.enabled("id:{widget}"),'
            '{timeout:45000})\n')


def switch_state(module, active=True):
    return (f'await app.waitUntil(()=>app.enabled("id:switch-{module}") && '
            f'String(app.accessibility("id:switch-{module}")?.checked)==="{str(active).lower()}",{{timeout:45000}})\n')


def start_group(step, module, binary, home, shot):
    step(press("nav-startup-group") + press("group-add") + wait("group-name")
         + 'await app.type("id:group-name","Service Governance")\n'
         + press("group-next") + wait("group-editor-body") + 'await app.wait(900)\n'
         + 'await app.scroll("id:group-editor-body",420)\n' + wait("group-module-" + module) + shot("available")
         + press("group-module-" + module) + press("group-candidate-" + module + "-" + key(binary))
         + press("group-next") + press("group-save") + 'await app.wait(600)\n')
    [saved] = json.loads((home / "startup-group/flyenv-startup-groups.json").read_text())["groups"]
    [item] = saved["items"]
    assert item["versionBin"] == str(binary) and item["module"] == module
    step(press("group-run-" + saved["id"]) + 'await app.waitFor("text:Started",{timeout:45000})\n'
         + switch_state(module) + shot("group"))
    return saved["id"]


def choose_directory(step, binary, home, run, pid, shot, base):
    def current():
        cmd = subprocess.check_output(["/bin/ps", "-ww", "-p", str(pid), "-o", "command="], text=True)
        assert str(run / "server/consul/consul-2-data") in cmd and str(folder) not in cmd

    driver = base / "driver"
    subprocess.run(["/usr/bin/swiftc", UI / "packaged-application.swift", "-o", driver], check=True, timeout=120)
    drive = [driver, *foreground_host()]
    # Consul binds only an empty directory. Verify the exact private path in
    # the panel and the registry. A witness file would make it nonempty.
    folder = base / ("FlyEnv-Positive-Consul-" + base.name)
    folder.mkdir(mode=0o700)
    prefs = home / "consul/storage.json"
    for action, dest in [("cancel-open-panel", base), ("choose-private-folder", folder), ("cancel-open-panel", base)]:
        choices = json.loads(prefs.read_text())["choices"]
        step(ready("consul-choose") + press("consul-choose"))
        subprocess.run([*drive, action, dest], timeout=90, check=True)
        if dest == folder:
            choices[str(binary)] = str(folder)
            step('await app.waitUntil(()=>app.accessibility("id:consul-data")?.label==='
                 + json.dumps(str(folder)) + ')\n' + shot("chosen-directory"))
        step(ready("consul-choose"))
        assert json.loads(prefs.read_text())["choices"] == choices and not list(folder.iterdir())
        current()
    return folder


def saved_restart(step, module, run, binary, ports, pid, shot):
    editor = module + "-config-editor"
    path = run / "server" / module / CONFIG[module][0]
    original = path.read_text()
    revision = path.stat().st_mtime_ns
    updated = list(ports)
    index = 1 if module.startswith("temporal") else 0
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        updated[index] = sock.getsockname()[1]
    old, new = str(ports[index]), str(updated[index])
    control = "service-stop-" + key(binary)
    step(ready(control) + press("tab-config") + wait(editor)
         + f'await app.waitUntil(()=>app.value("id:{editor}").includes("{old}"))\n'
         + 'await app.keyboard.press("mod+s")\nawait app.wait(1250)\n')
    assert path.stat().st_mtime_ns == revision and checked_owner(run, module, binary, ports) == pid
    step(f'const editor="id:{editor}"\nconst next=app.value(editor).split("{old}").join("{new}")\n'
         + 'await app.paste(editor,{text:" "})\nawait app.keyboard.press("mod+a")\n'
         + 'await app.paste(editor,{text:next})\nawait app.keyboard.press("mod+s")\n'
         + 'await app.waitUntil(()=>app.texts().includes("Success"))\n' + press("tab-service")
         + f'await app.waitUntil(()=>!app.enabled("id:switch-{module}"))\n'
         + f'expect(app.count("id:{module}-web")).toBe(0)\n')
    assert path.read_text() == original.replace(old, new)
    shared["released"](pid, [ports[index]])
    step(switch_state(module) + ready(control) + shot("saved-restart"))
    next_pid = checked_owner(run, module, binary, updated)
    assert next_pid != pid
    print(module, "unchanged save skipped, changed save restarted", pid, ports, "to", next_pid, updated, flush=True)
    return next_pid, updated


def check_visibility(step, module, home, run, binary, ports, shot):
    setting = "visible-" + module
    settings = (press("nav-settings") + press("tab-module") + wait("visible-hosts")
                + 'await app.scroll("id:visible-hosts",4800)\n' + wait(setting))
    hidden = (f'await app.waitUntil(()=>String(app.accessibility("id:{setting}")?.checked)==="false")\n'
              + f'await app.waitUntil(()=>!app.count("id:nav-{module}") && !app.count("id:switch-{module}"))\n')

    def visible():
        return json.loads((home / "user.json").read_text())["setup"]["common"]["showItem"][module]

    step(settings + switch_state(module, False) + press("switch-" + module) + switch_state(module) + wait(setting))
    pid = checked_owner(run, module, binary, ports)
    step(press(setting) + hidden + shot("hidden"))
    assert not visible() and checked_owner(run, module, binary, ports) == pid
    step(press(setting) + wait("switch-" + module) + switch_state(module) + press("nav-" + module)
         + press("tab-service") + ready("service-stop-" + key(binary)) + shot("restored"))
    assert visible() and checked_owner(run, module, binary, ports) == pid
    step(settings + press("visibility-group-serviceGovernance") + hidden + shot("category-hidden"))
    assert not visible() and checked_owner(run, module, binary, ports) == pid
    step('app.onDialog(()=>"Confirm")\n' + press("sidebar-exit"), expect_exit=True)
    stopped(run, module, pid, ports)
    print(module, "same supervised PID after hiding, restoring and hiding category, exit released", pid, flush=True)


def exercise(base, module, releases, output, visibility, external):
    home, run, env, bins, ports = live_fixture(base, module, SIZES[0], releases, groups=True, switch=True)
    binary, alternate = bins
    start = "service-start-" + key(binary)
    stop = "service-stop-" + key(binary)
    enter = press("nav-" + module) + press("tab-service")
    toggle = press("switch-" + module)

    def shot(state):
        return 'await app.wait(350)\nawait app.screenshot(' + json.dumps(str(output / f"{module}-{state}.png")) + ')\n'

    def selected():
        return json.loads((home / "user.json").read_text())["server"][module]["current"]["bin"]

    with live_window("App.tsx", home, env=env, startup_timeout=1800, background=visibility,
                     private_profile=True) as step:
        step(enter + ready(start) + wait("nav-startup-group") + switch_state(module, False))
        assert selected() == str(binary)
        if visibility:
            return check_visibility(step, module, home, run, binary, ports, shot)
        identity = start_group(step, module, binary, home, shot)
        step(enter + ready(stop) + shot("started"))
        first = checked_owner(run, module, binary, ports)
        assert selected() == str(binary)
        directory = choose_directory(step, binary, home, run, first, shot, external) if module == "consul" else None
        step(toggle + wait(start) + switch_state(module, False))
        stopped(run, module, first, ports)
        print(module, "group to sidebar", first, "released", flush=True)
        previous = "service-start-" + key(alternate)
        step(ready(previous) + press(previous) + ready("service-stop-" + key(alternate)) + shot("other-running"))
        second = checked_owner(run, module, alternate, ports)
        assert selected() == str(alternate)
        if directory:
            assert not list(directory.iterdir())
        step(press("nav-startup-group") + ready("group-run-" + identity) + 'await app.wait(800)\n'
             + press("group-run-" + identity) + 'await app.waitFor("text:Started",{timeout:45000})\n' + shot("switched")
             + enter + ready(stop) + switch_state(module))
        active = checked_owner(run, module, binary, ports)
        assert active != second and selected() == str(binary)
        shared["released"](second, [])
        if directory:
            assert (directory / "node-id").is_file()
        print(module, "group selected target while other version was running", second, active, flush=True)
        active, ports = saved_restart(step, module, run, binary, ports, active, shot)
        shared["stop_by_tray"](step, module, base / "tray.swift")
        stopped(run, module, active, ports)
        assert selected() == str(binary)
        print(module, "tray released PID and ports", active, ports, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--releases", type=Path, required=True)
    parser.add_argument("--module", action="append", choices=PROFILES)
    parser.add_argument("--visibility", action="store_true")
    args = parser.parse_args()
    shots = args.screenshots_dir.resolve()
    shots.mkdir(parents=True, exist_ok=True)
    for flag in args.module or PROFILES:
        with TemporaryDirectory(prefix="flyenv-profile-") as temp, TemporaryDirectory(prefix="flyenv-runtime-files-", dir="/tmp") as ext:
            exercise(Path(temp).resolve(), flag, args.releases.resolve(strict=True), shots, args.visibility,
                     Path(ext).resolve())
