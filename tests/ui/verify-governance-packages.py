"""Exercise package manager terminals with private executable fixtures. No system changes."""
import argparse
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import time

from governance_window import PROFILES, catalog, controlled_managers, key, press, profile, use_desktop_json, wait
from native_window import live_window
from search_window import verify_system_copy

PACKAGES = {
    "consul": ("hashicorp/tap/consul", "2.1.1", "hashicorp/tap"),
    "etcd": ("etcd", "3.7.4", ""),
    "rnacos": ("r-nacos/r-nacos/r-nacos", "0.8.6", "r-nacos/r-nacos"),
}
TERMINAL = wait("brew-task-terminal")
DONE = 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:25000})\n'
DISMISS = press("brew-task-end") + 'await app.waitUntil(()=>!app.count("id:brew-task-terminal"))\n'


def private_managers(base, module):
    home, _, env = profile(base, module)
    use_desktop_json(home)
    catalog(home, module, PROFILES[module][0])
    folder = controlled_managers(base, env)
    return home, env, folder


def verify(base, module, shots):
    home, env, folder = private_managers(base, module)
    name, version, tap = PACKAGES[module]
    full = name if tap else "homebrew/core/" + name
    calls = folder / "calls"
    marker = folder / ("brew-" + name.split("/")[-1])
    target = "change-brew-" + key(name)

    def shot(state):
        file = shots / f"{module}-manager-{state}.png"
        return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(file))})\n'

    def state(label):
        return (wait(target) + f'await app.waitUntil(()=>app.accessibility("id:{target}")?.label==="{label}"'
                f' && app.enabled("id:{target}"),{{timeout:20000}})\n')

    def copy(step, action):
        verify_system_copy(step, press("copy-catalog-brew-" + key(name) + "-" + version) + wait("message-success"),
                           f"brew {action} {name}")
        step(press("message-close"))

    with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
        try:
            step(press("nav-" + module) + wait("tab-static"))
            if tap:
                if module == "consul":
                    (folder / "hold-info").touch()
                step('app.onDialog(()=>"Cancel")\n' + press("tab-brew") + wait("catalog-add-tap")
                     + f'await app.waitUntil(()=>JSON.stringify(app.dialogs()).includes("brew tap {tap}"))\n'
                     + 'await app.wait(500)\n' + shot("missing") + f'expect(app.count("id:{target}")).toBe(0)\n')
                assert "brew tap " + tap not in calls.read_text()
                if module == "consul":
                    assert (folder / "reading-info").exists()
                    (folder / "hold-info").unlink()
                    step(state("Install") + 'const n=app.dialogs().length\n'
                         + press("tab-static") + press("tab-brew") + wait("catalog-add-tap")
                         + 'await app.wait(600)\nexpect(app.dialogs().length).toBe(n)\n')
                    assert json.loads((home / "user.json").read_text())["setup"]["consulBrewInitiated"] is True
                else:
                    assert "info --json --formula r-nacos" not in calls.read_text()
                step('app.onDialog(()=>"Confirm")\n' + press("catalog-add-tap") + wait("terminal-hide")
                     + press("terminal-hide") + 'await app.waitUntil(()=>!app.count("id:catalog-add-tap"))\n')
                assert calls.read_text().splitlines().count("brew tap " + tap) == 1
            else:
                step(press("tab-brew"))
            step(state("Install") + shot("install"))
            copy(step, "install")
            (folder / "pause").touch()
            step('const n=app.dialogs().length\n' + press(target) + TERMINAL
                 + 'expect(app.dialogs().length).toBe(n)\n' + press("tab-service") + wait("service-controls-heading")
                 + press("tab-versions") + TERMINAL + shot("reattached"))
            until = time.monotonic() + 4
            while not (folder / "waiting").exists():
                assert time.monotonic() < until, calls.read_text()
                time.sleep(.05)
            assert not marker.exists()
            (folder / "pause").unlink()
            step(DONE + shot("complete") + DISMISS + state("Uninstall"))
            assert marker.exists()
            copy(step, "uninstall")
            step('app.onDialog(()=>"Cancel")\n' + press(target) + 'await app.wait(400)\n')
            assert marker.exists() and "uninstall --formula" not in calls.read_text()
            step('app.onDialog(()=>"Confirm")\n' + press(target) + TERMINAL + DONE + DISMISS + state("Install"))
            assert not marker.exists()
            commands = calls.read_text().splitlines()
            for action in ["install", "uninstall"]:
                assert commands.count(f"brew {action} --formula --verbose {full}") == 1
            assert f"brew info --json=v2 --formula {full}" in commands
            assert not any(line.startswith("brew search") for line in commands)
            if not tap:
                assert not any(line.startswith("brew tap") for line in commands)
            if module == "consul":
                step(press("tab-port") + wait("change-port-consul") + shot("port"))
                verify_system_copy(step, press("copy-catalog-port-consul-1.22.7"),
                                   "sudo port clean -v consul\nsudo port install -v consul")
                # The isolated port driver requires no privilege escalation. A clean
                # install starts the terminal directly, as in the renderer.
                step('const n=app.dialogs().length\n' + press("change-port-consul") + TERMINAL
                     + 'expect(app.dialogs().length).toBe(n)\n' + DONE + DISMISS + wait("change-port-consul"))
                commands = calls.read_text().splitlines()
                assert commands.count("port clean -v consul") == commands.count("port install -v consul") == 1
                begin = commands.index("port clean -v consul")
                end = commands.index("port install -v consul")
                assert begin < end and any(line.startswith("port search") for line in commands[end + 1:])
                assert (folder / "port-consul").exists()
                step('expect(app.accessibility("id:change-port-consul").label).toBe("Install")\n')
            print(module, "source order, copy, installation, reattachment, uninstall cancel and confirm passed", flush=True)
        finally:
            if calls.exists():
                (shots / f"{module}-manager.txt").write_text(calls.read_text())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--module", action="append", choices=PACKAGES)
    args = parser.parse_args()
    dest = args.screenshots_dir.resolve()
    dest.mkdir(parents=True, exist_ok=True)
    for flag in args.module or PACKAGES:
        with TemporaryDirectory(prefix="flyenv-profile-") as temp:
            verify(Path(temp).resolve(), flag, dest)
