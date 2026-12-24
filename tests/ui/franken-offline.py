"""Count failed CONNECT attempts without forwarding traffic or touching system proxy settings."""
import json
import os
import tempfile
import threading
import time
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from native_window import live_window, root
from node_window import application_environment, show_node_navigation


class Offline(BaseHTTPRequestHandler):
    def do_CONNECT(self):
        print("CONNECT",self.path,time.monotonic(),flush=True)
        attempts.append(self.path)
        self.send_error(503)

    def log_message(self, *_):
        pass


def press(key):
    return f'await app.waitFor("id:{key}")\nawait app.press("id:{key}")\n'


def shot(label):
    path = Path(sys.argv[1]).resolve() / (label + ".png")
    return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(path))})\n'


attempts = []
catalog = "api.one-env.com:443"
empty = ('await app.waitUntil(()=>app.enabled("id:catalog-refresh")&&app.texts().includes("No data"),{timeout:20000})\n'
         'expect(app.count("id:static-catalog")).toBe(0)\nexpect(app.count("id:message-error")).toBe(0)\n')
ready = 'await app.waitFor("id:package-1.10.1")\nawait app.waitUntil(()=>app.enabled("id:catalog-refresh"))\n'
with tempfile.TemporaryDirectory(prefix="franken-offline-") as temp, ThreadingHTTPServer(("127.0.0.1", 0), Offline) as server:
    base = Path(temp).resolve()
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    path = home / "module-visibility.json"
    flags = json.loads(path.read_text())
    for entry in json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]:
        if entry["id"].startswith("module."):
            flags["showItem"][entry["id"].split(".", 1)[1]] = entry["id"] == "module.frankenphp"
    path.write_text(json.dumps(flags))
    env = application_environment(base, base / "fnm", base / "nvm")
    proxy = f"http://127.0.0.1:{server.server_port}"
    env.update(HOME=str(base), HTTPS_PROXY=proxy, https_proxy=proxy, NO_PROXY="localhost,127.0.0.1",
               no_proxy="localhost,127.0.0.1", HOMEBREW_NO_AUTO_UPDATE="1", HOMEBREW_NO_ANALYTICS="1")
    threading.Thread(target=server.serve_forever, daemon=True).start()
    cache = home / "frankenphp/cache/versions-mac-arm64.json"
    try:
        with live_window("App.tsx", home, env=env, startup_timeout=300, background=True,
                         reject_log=("rebuilt App.tsx", "connected, build 2", "hot reload", "Rust code changed")) as step:
            step('await app.waitFor("id:nav-frankenphp")\nawait app.wait(400)\n')
            step(empty + shot("catalog-offline"))
            assert not cache.exists() and attempts.count(catalog) == 1, attempts
            cache.write_text(json.dumps(["1.10.1", "1.9.1"]))
            step(press("catalog-refresh") + ready + shot("catalog-offline-warm"))
            step(press("tab-service") + press("tab-versions") + ready + press("catalog-refresh") + ready)
            assert attempts.count(catalog) == 1, attempts
            expired = time.time() - 3601
            os.utime(cache, (expired, expired))
            step(press("catalog-refresh") + empty)
            assert attempts.count(catalog) == 2, attempts
            assert json.loads(cache.read_text()) == ["1.10.1", "1.9.1"]
            for channel in ("out", "error"):
                step(press("tab-logs" if channel == "out" else "tab-error")
                     + f'await app.waitFor("id:frankenphp-{channel}-log")\n'
                     + 'await app.waitUntil(()=>app.texts().join("").includes("No Logs"))\n'
                     + ''.join(f'expect(app.enabled("id:log-{key}")).toBe(false)\n'
                               for key in ("reveal", "refresh", "clear")) + shot("unselected-" + channel))
            assert not list((home / "frankenphp").glob("*-start-*.log"))
            assert not (home / "frankenphp/Caddyfile").exists()
    finally:
        server.shutdown()
        print("CONNECT attempts", attempts)
