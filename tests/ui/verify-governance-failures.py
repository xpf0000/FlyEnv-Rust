"""Exercise real start failures, exit after readiness, and a fresh generation in the five pages."""
import argparse
import json
import os
from pathlib import Path
import runpy
import signal
import socket
from tempfile import TemporaryDirectory

from governance_window import PROFILES, checked_owner, key, live_fixture, press, stopped, wait
from migration_probes import no_service_footer, top_error
from native_window import live_window


guard = runpy.run_path(str(Path(__file__).with_name("verify-search-stop.py")))["process_key"]


def verify(base, module, releases, dest, language):
    zh = language == "zh"
    home, run, env, bins, ports = live_fixture(base, module, (1200, language, "dark" if zh else "light"), releases)
    binary = bins[0]
    start = "service-start-" + key(binary)
    stop = "service-stop-" + key(binary)
    toggle = "switch-" + module

    def ready(name):
        return wait(name, 60000) + f'await app.waitUntil(()=>app.enabled("id:{name}"),{{timeout:30000}})\n'

    def shot(state):
        image = dest / f"{module}-{language}-{state}.png"
        return f'await app.screenshot({json.dumps(str(image))})\n'

    def checked(state):
        return f'await app.waitUntil(()=>String(app.accessibility("id:{toggle}")?.checked)==="{str(state).lower()}")\n'

    no_error = ('expect(app.count("id:message-error")).toBe(0)\n'
                'expect(app.count("id:notice-close")).toBe(0)\n')
    show = top_error("操作失败" if zh else "Operation failed", window_width=1200)
    with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
        step(press("nav-" + module) + press("tab-service") + ready(start) + checked(False))
        with socket.socket() as listener:
            listener.bind(("127.0.0.1", ports[0]))
            listener.listen()
            step(press(start) + show + 'await app.hover("id:message-error")\nawait app.wait(3300)\n'
                 + show + checked(False) + shot("first-failure") + press("message-close")
                 + 'await app.wait(1600)\n' + no_error + ready(start))
            step(press(start) + show + shot("second-failure") + f'await app.hover("id:nav-{module}")\n'
                 + 'await app.waitUntil(()=>!app.count("id:message-error"),{timeout:12000})\n'
                 + 'await app.wait(1800)\n' + checked(False) + no_error + ready(start))
            assert not (run / "server/pid" / (module + ".pid")).exists()
            with socket.create_connection(listener.getsockname(), timeout=2) as probe:
                listener.settimeout(2)
                connection, peer = listener.accept()
                with connection:
                    assert peer == probe.getsockname()
        print(module, language, "two occupied-port failures, owner retained, hover/manual/auto-close", flush=True)
        step(press(start) + ready(stop) + checked(True) + no_error)
        pid = checked_owner(run, module, binary, ports)
        birth = guard(pid, base)
        # Require the exact private process, both registries and every listener.
        if checked_owner(run, module, binary, ports) != pid or guard(pid, base) != birth:
            raise RuntimeError("The private service identity changed")
        os.kill(pid, signal.SIGTERM)
        # ServiceStart removes the early-exit listener on successful startup.
        # The running row must reset without adding a persistent exit-code footer.
        step(ready(start) + checked(False) + 'await app.wait(1500)\n' + shot("after-exit")
             + no_error + no_service_footer("已停止" if zh else "Stopped")
             + 'expect(app.texts().some(s=>s.includes(" exited ("))).toBe(false)\n')
        stopped(run, module, pid, ports)
        step(press(start) + ready(stop) + checked(True) + no_error)
        again = checked_owner(run, module, binary, ports)
        assert again != pid
        step(press(stop) + ready(start) + checked(False) + no_error)
        stopped(run, module, again, ports)
        print(module, language, "exit after readiness", pid, "recovered", again, "released", ports, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--releases", type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--module", action="append", choices=PROFILES)
    parser.add_argument("--lang", choices=("en", "zh"), default="en")
    args = parser.parse_args()
    out = args.screenshots_dir.resolve()
    out.mkdir(parents=True, exist_ok=True)
    for name in args.module or PROFILES:
        with TemporaryDirectory(prefix="flyenv-profile-") as temp:
            verify(Path(temp).resolve(), name, args.releases.resolve(strict=True), out, args.lang)
