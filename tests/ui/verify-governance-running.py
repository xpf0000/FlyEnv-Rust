"""Compare renderer and native running rows with official servers, including stop and reopen."""
import argparse
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from governance_window import PROFILES, SIZES, checked_owner, key, live_fixture, press, stopped, wait
from native_window import live_window
from panel_button import panel_button

WEB = {"consul", "rnacos", "temporal", "temporal-cli"}


def capture(base, module, releases, dest, size, restart):
    width, language, theme = size
    name = f"native-{module}-{width}-{language}-{theme}"
    home, run, env, bins, ports = live_fixture(base, module, size, releases)
    selected, other = map(key, bins)
    start = "service-start-" + selected
    stop = "service-stop-" + selected
    toggle = "switch-" + module

    def checked(active):
        if width == 800:
            return ""
        return f'await app.waitUntil(()=>String(app.accessibility("id:{toggle}")?.checked)==="{str(active).lower()}")\n'

    def web(active):
        code = ''.join(f'expect(!!app.accessibility("id:{owner}-web")).toBe({str(active and module == owner).lower()})\n'
                       for owner in WEB)
        if active and module in WEB:
            code += panel_button(module + "-web") + f'console.log("Web button",app.layout("id:{module}-web"))\n'
        return code

    def shot(state):
        return f'await app.wait(450)\nawait app.screenshot({json.dumps(str(dest / (name+"-"+state+".png")))})\n'

    print("Starting", name, ports, flush=True)
    with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
        step(f'await app.setViewport({width},{600 if width == 800 else 800})\n' + press("nav-" + module)
             + wait("tab-static") + press("tab-service") + wait("service-version-" + other)
             + wait(start) + checked(False) + web(False)
             + f'await app.waitUntil(()=>app.enabled("id:{start}"))\n' + press(start)
             + wait(stop, 60000) + f'await app.waitUntil(()=>app.enabled("id:{stop}"),{{timeout:20000}})\n'
             + checked(True) + web(True)
             + f'expect(app.accessibility("id:select-{selected}")?.selected).toBe(true)\n'
             + f'expect(!!app.accessibility("id:service-stop-{other}")).toBe(false)\n'
             + 'await app.hover("id:tab-service")\n' + shot("running"))
        pid = checked_owner(run, module, bins[0], ports)
        if module == "consul":
            step(wait("consul-choose") + wait("consul-data")
                 + 'expect(app.accessibility("id:consul-data").label.endsWith("/server/consul/consul-2-data")).toBe(true)\n')
        if restart and width == 1200:
            step(press("service-restart-" + selected)
                 + f'await app.waitUntil(()=>app.count("id:{stop}")>0 && app.enabled("id:{stop}"),{{timeout:45000}})\n'
                 + checked(True) + web(True) + shot("restarted"))
            current = checked_owner(run, module, bins[0], ports)
            assert current != pid
            pid = current
        step(press(toggle if width == 1200 else stop) + wait(start, 65000)
             + checked(False) + web(False) + 'await app.waitUntil(()=>!app.count("id:consul-choose"))\n')
        stopped(run, module, pid, ports)
        assert json.loads((home / "user.json").read_text())["server"][module]["current"]["bin"] == str(bins[0])
        print(name, "PID", pid, "released", ports, flush=True)
    if restart and width == 1200:
        with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
            step(press("nav-" + module) + wait(start) + checked(False)
                 + f'expect(app.accessibility("id:select-{selected}")?.selected).toBe(true)\n')


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--releases", type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--module", action="append", choices=PROFILES)
    parser.add_argument("--width", type=int, action="append")
    parser.add_argument("--restart", action="store_true")
    args = parser.parse_args()
    shots = args.screenshots_dir.resolve()
    shots.mkdir(parents=True, exist_ok=True)
    for display in SIZES:
        if args.width and display[0] not in args.width:
            continue
        for flag in args.module or PROFILES:
            with TemporaryDirectory(prefix="flyenv-profile-") as temp:
                capture(Path(temp).resolve(), flag, args.releases.resolve(strict=True), shots, display, args.restart)
