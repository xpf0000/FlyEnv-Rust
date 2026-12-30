"""Hold a private search process across a real stop timeout, then retry from the sidebar."""
import argparse
from contextlib import contextmanager, nullcontext
import json
import os
from pathlib import Path
import platform
import runpy
import shutil
import signal
import subprocess
import tempfile
import time
from urllib.parse import quote

from migration_probes import top_error
from native_window import live_window

UI = Path(__file__).resolve().parent
SERVICE = runpy.run_path(str(UI / "verify-search-consumers.py"))
ENGINES = runpy.run_path(str(UI / "verify-search-engines.py"))
press, wait = SERVICE["press"], SERVICE["wait"]
DEFAULT_TIMEOUT = 10  # Base._stopTimeoutMs
LIVE_TOOLS = {"meilisearch": "meilisearch-open-web", "zincsearch": "zincsearch-web",
              "opensearch": "opensearch-dashboard"}


def process_key(pid, base):
    # Signals must be confined to this window's unique, disposable distribution.
    # Never target a process merely because it happens to have the requested port.
    raw = subprocess.check_output(["/bin/ps", "-ww", "-p", str(pid), "-o", "uid=,lstart=,command="], text=True)
    if int(raw.split()[0]) != os.getuid() or str(base) + "/" not in raw:
        raise RuntimeError("Expected the isolated test service")
    # PID plus the kernel's process birth time disambiguates PID reuse. Do
    # not put command lines, credentials, or the contents of the profile in logs.
    return " ".join(raw.split()[1:6])


@contextmanager
def suspended(pid, base):
    identity = process_key(pid, base)
    try:
        os.kill(pid, signal.SIGSTOP)
        yield
    finally:
        # Resume the same service even when an assertion or attached batch fails.
        try:
            if process_key(pid, base) != identity:
                raise RuntimeError("Service process changed during the test")
            os.kill(pid, signal.SIGCONT)
        except (ProcessLookupError, subprocess.CalledProcessError):
            # The test will report the missing owner. Never resume a new PID.
            pass


def prepare(base, module, source):
    if module == "opensearch":
        fixture = SERVICE["OPENSEARCH"]
        binary = fixture["seed"](base, defer_stop=True) / "bin/opensearch"
        home, env = fixture["profile"](base, module, "en", "light")
        ports = ()
    elif module != "elasticsearch":
        # Elasticsearch's auth fixture already clones its distribution.
        dist = base / "distribution"
        dist.mkdir()
        source = Path(shutil.copy2(source, dist / ENGINES["PROFILES"][module][1]))
    if module != "opensearch":
        home, env, binary, ports = SERVICE["prepare"](module, source, base)
    assert binary.resolve(strict=True).is_relative_to(base)
    visibility = home / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"]["startup-group"] = True
    visibility.write_text(json.dumps(flags))
    if module != "opensearch":
        prefs = home / module / "preferences.json"
        values = json.loads(prefs.read_text())
        values["selected"] = ""
        prefs.write_text(json.dumps(values))
        arch = "arm64" if platform.machine() == "arm64" else "amd64"
        ENGINES["put"](home / module / f"cache/versions-mac-{arch}.json", ENGINES["PROFILES"][module][0])
    return home, env, binary, ports


def verify(module, source, base, output):
    # Elasticsearch can wait 30s for outstanding batches during normal shutdown.
    timeout = 60 if module == "elasticsearch" else DEFAULT_TIMEOUT
    home, env, bin_path, ports = prepare(base, module, source)
    prefs = home / module / "preferences.json"
    row = quote(str(bin_path), safe="")
    start, stop, switch = "service-start-" + row, "service-stop-" + row, "switch-" + module
    enter = press("nav-" + module) + press("tab-service")
    selected = f'await app.waitUntil(()=>app.accessibility("id:select-{row}")?.selected===true)\n'

    def ready(widget):
        return wait(widget) + f'await app.waitUntil(()=>app.enabled("id:{widget}"),{{timeout:20000}})\n'

    def checked(on):
        value = str(on).lower()
        return f'await app.waitUntil(()=>String(app.accessibility("id:{switch}")?.checked)==="{value}")\n'

    def running():
        tools = wait(LIVE_TOOLS[module]) if module in LIVE_TOOLS else ""
        return ready(stop) + ready("service-restart-" + row) + checked(True) + selected + tools

    def shot(phase):
        file = output / f"{module}-{phase}.png"
        return 'await app.wait(300)\nawait app.screenshot(' + json.dumps(str(file)) + ')\n'

    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(enter + ready(start) + selected + checked(False))
        assert json.loads(prefs.read_text())["selected"] == str(bin_path)
        step(press(start))
        # The JVM can take longer to bind both listeners than one NSH batch.
        if ports:
            pid = SERVICE["owned"](bin_path, ports)
        step(running() + shot("started"))
        if not ports:
            pid = SERVICE["owned"](bin_path, ports)
        assert SERVICE["owned"](bin_path, ports) == pid
        born = process_key(pid, base)
        print(module, "started", pid, ports, "birth", born, flush=True)
        signals = bin_path.parent.parent / "signals"
        hold = suspended(pid, base) if ports else nullcontext()
        with hold:
            issued = time.monotonic()
            tool = LIVE_TOOLS.get(module)
            hidden = f'await app.waitUntil(()=>!app.shows("id:{tool}"))\n' if tool else ""
            step(press(stop) + f'await app.waitUntil(()=>!app.enabled("id:{switch}"))\n'
                 + checked(False) + hidden + shot("stopping"))
            # Keep the server's own stopping deadline outside the attached step budget.
            time.sleep(max(0, issued + timeout - 6 - time.monotonic()))
            step(top_error("Operation failed", window_width=1200) + ready(switch) + running()
                 + shot("timeout") + press("message-close"))
            assert time.monotonic() - issued >= timeout
            step(press("nav-startup-group") + wait("group-add") + enter + running()
                 + ready(switch) + shot("returned"))
            assert json.loads(prefs.read_text())["selected"] == str(bin_path)
            assert SERVICE["owned"](bin_path, ports) == pid
            assert process_key(pid, base) == born
            if not ports:
                assert signals.read_text().splitlines() == [str(pid)]
            print(module, "stop timeout retained owner", pid, ports, "birth", born, flush=True)
            if module != "zincsearch":
                busy = f'await app.waitUntil(()=>!app.enabled("id:{switch}"))\n' if ports else ""
                step(press(switch) + busy)
        if module == "zincsearch":
            # Resume before retrying. Sending the same signal twice to a
            # suspended Go process can coalesce the two requests.
            step(running() + press(stop))
        SERVICE["released"](pid, ports)
        if not ports:
            assert signals.read_text().splitlines() == [str(pid), str(pid)]
        step(ready(start) + ready(switch) + checked(False) + selected
             + 'expect(app.count("id:message-error")).toBe(0)\n' + shot("retried"))
        assert json.loads(prefs.read_text())["selected"] == str(bin_path)
        print(module, "retry released", pid, ports, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--module", choices=[*ENGINES["PROFILES"], "opensearch"], required=True)
    parser.add_argument("--binary", type=Path)
    args = parser.parse_args()
    if args.module != "opensearch" and not args.binary:
        parser.error("--binary must point to a test distribution")
    os.umask(0o077)
    dest = args.screenshots_dir.resolve()
    dest.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-search-stop-", dir="/tmp") as tmp:
        verify(args.module, args.binary, Path(tmp).resolve(), dest)
