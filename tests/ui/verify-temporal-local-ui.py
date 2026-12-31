"""Exercise the Temporal panel button offline, using a private desktop RunPath."""
import argparse
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import re
import runpy
import shutil
import threading
from tempfile import TemporaryDirectory

from governance_window import SIZES, checked_owner, installed, key, live_fixture, press, stopped, wait
from migration_probes import top_error
from native_window import live_window

temporal = runpy.run_path(str(Path(__file__).with_name("verify-temporal.py")))


class Offline(BaseHTTPRequestHandler):
    def do_CONNECT(self):
        self.server.attempts.append(self.path)
        self.send_error(403, "rate limit exceeded")

    def log_message(self, *_):
        pass


@contextmanager
def offline():
    with ThreadingHTTPServer(("127.0.0.1", 0), Offline) as proxy:
        proxy.attempts = []
        threading.Thread(target=proxy.serve_forever, daemon=True).start()
        try:
            yield proxy
        finally:
            proxy.shutdown()


def apply_proxy(env, server):
    proxy = f"http://127.0.0.1:{server.server_port}"
    env.update(HTTPS_PROXY=proxy, https_proxy=proxy, NO_PROXY="localhost,127.0.0.1", no_proxy="localhost,127.0.0.1",
               CARGO_NET_OFFLINE="true")


def reject_invalid_helpers(step, ui, releases, server, failed):
    binary = ui / "ui-server"
    receipt = ui / ".flyenv-install.json"
    ui.mkdir()
    shutil.copy2(releases / "temporal-ui/version.txt", ui / "version.txt")
    binary.write_bytes(bytes(32))
    binary.chmod(0o755)
    server.attempts.clear()
    for expected in ["format or architecture", "missing field"]:
        step(press("temporal-web") + top_error(expected)
             + f'expect(app.texts().join("").includes({json.dumps(failed)})).toBe(false)\n'
             + press("message-close") + 'await app.waitUntil(()=>!app.count("id:message-error"))\n')
        assert not server.attempts, server.attempts
        if not receipt.exists():
            shutil.copy2(releases / "temporal-ui/ui-server", binary)
            receipt.write_text("{}")
    receipt.unlink()
    print("Invalid local architecture and receipt refused without network fallback", flush=True)


def verify(base, releases, server, lang, shots):
    size = SIZES[0] if lang == "en" else (1200, "zh", "light")
    home, run, env, bins, ports = live_fixture(base, "temporal", size, releases)
    installed(run, "temporal-cli", releases)
    apply_proxy(env, server)
    root = run / "server/temporal"
    ui = run / "app/temporal-ui"
    assert not ui.exists()
    config = (root / "config/temporal-ui.yaml").read_text()
    port = int(re.search(r"(?m)^port: (\d+)$", config)[1])
    start, stop = ("service-" + act + "-" + key(bins[0]) for act in ("start", "stop"))
    button = "temporal-web"
    panel = root / "temporal-ui.pid"
    failed = "文件下载失败" if lang == "zh" else "Download file failed!"

    def shot(name):
        if not shots:
            return ""
        return f'await app.screenshot({json.dumps(str(shots / (lang + "-" + name + ".png")))})\n'

    with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
        step(press("nav-temporal") + press("tab-service") + wait(start)
             + f'await app.waitUntil(()=>app.enabled("id:{start}"))\n' + press(start) + wait(stop, 60000)
             + f'await app.waitUntil(()=>app.enabled("id:{stop}"))\n' + wait(button))
        pid = checked_owner(run, "temporal", bins[0], ports)
        try:
            for attempt in [1, 2]:
                server.attempts.clear()
                step(press(button) + top_error(failed, window_width=1200)
                     + 'expect(app.enabled("id:temporal-web")).toBe(true)\n'
                     + 'expect(app.texts().join("").includes("api.github.com")).toBe(false)\n'
                     + shot("failed") + press("message-close")
                     + 'await app.waitUntil(()=>!app.count("id:message-error"))\n')
                assert server.attempts == ["api.github.com:443"], server.attempts
                assert not panel.exists() and checked_owner(run, "temporal", bins[0], ports) == pid
                print(lang, "missing UI", attempt, "one refused CONNECT, parent", pid, flush=True)
            reject_invalid_helpers(step, ui, releases, server, failed)
            assert not panel.exists() and checked_owner(run, "temporal", bins[0], ports) == pid
            old = None
            for attempt in [1, 2]:
                step(press(button) + 'await app.waitUntil(()=>app.enabled("id:temporal-web"),{timeout:50000})\n'
                     + 'expect(app.count("id:message-error")).toBe(0)\n' + shot("opened"))
                owner, active = temporal["owned_listeners"](ui / "ui-server", port)
                assert int(panel.read_text()) == owner and active == {port}
                assert old in (None, owner)
                old = owner
                temporal["verify_ui_api"](port)
                assert not server.attempts, server.attempts
                assert checked_owner(run, "temporal", bins[0], ports) == pid
                print(lang, "local UI", attempt, owner, port, "HTML + default namespace, no requests", flush=True)
        finally:
            step(press(stop) + wait(start, 60000))
            stopped(run, "temporal", pid, ports)
            assert not panel.exists()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--releases", type=Path, required=True)
    parser.add_argument("--lang", choices=("en", "zh"), default="zh")
    parser.add_argument("--screenshots-dir", type=Path)
    args = parser.parse_args()
    if args.screenshots_dir:
        args.screenshots_dir = args.screenshots_dir.resolve()
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-profile-") as temp, offline() as proxy:
        verify(Path(temp).resolve(), args.releases.resolve(strict=True), proxy, args.lang, args.screenshots_dir)
