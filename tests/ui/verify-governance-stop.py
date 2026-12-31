"""Verify a retained live service after stop timeout, then release it on an explicit retry."""
import argparse
import json
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory
import time

from governance_window import PROFILES, SIZES, checked_owner, key, live_fixture, press, stopped, wait
from migration_probes import top_error
from native_window import live_window

# Reuse the same validated SIGSTOP/SIGCONT pair as Search Engines. It checks
# the start time, effective uid and private distribution before either signal.
guard = runpy.run_path(str(Path(__file__).with_name("verify-search-stop.py")))


def verify(base, module, releases, dest):
    timeout = 60 if module == "consul" else 10
    home, run, env, bins, ports = live_fixture(base, module, SIZES[0], releases, groups=True)
    row, other = map(key, bins)
    switch = "switch-" + module
    start, stop = "service-start-" + row, "service-stop-" + row
    enter = press("nav-" + module) + press("tab-service")

    def shot(state):
        path = dest / f"{module}-stop-{state}.png"
        return f'await app.wait(260)\nawait app.screenshot({json.dumps(str(path))})\n'

    def ready(widget):
        return wait(widget, 55000) + f'await app.waitUntil(()=>app.enabled("id:{widget}"),{{timeout:20000}})\n'

    def checked(on):
        return f'await app.waitUntil(()=>String(app.accessibility("id:{switch}")?.checked)==="{str(on).lower()}")\n'

    def running():
        return (ready(stop) + ready("service-restart-" + row) + checked(True)
                + f'await app.waitUntil(()=>app.accessibility("id:select-{row}")?.selected===true)\n'
                + (wait(module + "-web") if module != "etcd" else ""))

    with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
        step(enter + ready(start) + checked(False) + press(start) + running())
        pid = checked_owner(run, module, bins[0], ports)
        born = guard["process_key"](pid, base)
        print(module, "suspending private owner", pid, born, ports, flush=True)
        with guard["suspended"](pid, base):
            issued = time.monotonic()
            # Version changes must not dispatch the replacement on a stop failure.
            request = "service-start-" + other if module in ("consul", "rnacos") else stop
            step(press(request) + f'await app.waitUntil(()=>!app.enabled("id:{switch}"))\n'
                 + checked(False) + f'await app.waitUntil(()=>!app.shows("id:{module}-web"))\n'
                 + shot("pending"))
            time.sleep(max(0, issued + timeout - 6 - time.monotonic()))
            step(top_error("Operation failed", window_width=1200) + ready(switch) + running()
                 + shot("timeout") + press("message-close"))
            assert time.monotonic() - issued >= timeout
            step(press("nav-startup-group") + wait("group-add") + enter + running() + shot("returned"))
            assert json.loads((home / "user.json").read_text())["server"][module]["current"]["bin"] == str(bins[0])
            assert checked_owner(run, module, bins[0], ports) == pid
            assert guard["process_key"](pid, base) == born
            print(module, timeout, "s retained PID, start time, ports, selection and switch", flush=True)
            retry = press(switch) + f'await app.waitUntil(()=>!app.enabled("id:{switch}"))\n'
            # On macOS both Temporal executables can discard SIGINT sent
            # during SIGSTOP. They must be resumed before the second click.
            if not module.startswith("temporal"):
                step(retry)
        if module.startswith("temporal"):
            assert guard["process_key"](pid, base) == born
            step(ready(stop) + retry)
        stopped(run, module, pid, ports)
        step(ready(start) + ready(switch) + checked(False)
             + 'expect(app.count("id:message-error")).toBe(0)\n' + shot("retried"))
        print(module, "retry released", pid, ports, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--releases", type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--module", action="append", choices=PROFILES)
    args = parser.parse_args()
    shots = args.screenshots_dir.resolve()
    shots.mkdir(parents=True, exist_ok=True)
    for flag in args.module or PROFILES:
        with TemporaryDirectory(prefix="flyenv-profile-") as temp:
            verify(Path(temp).resolve(), flag, args.releases.resolve(strict=True), shots)
