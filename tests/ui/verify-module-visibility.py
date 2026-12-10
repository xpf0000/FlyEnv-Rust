"""Verify normal Settings, native navigation and ownership of a hidden Nginx service."""
import argparse
import fcntl
import http.client
import json
import os
from pathlib import Path
import shutil
import socket
import tempfile
import time
from urllib.parse import quote

from native_window import live_window

root = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", required=True, type=Path)
screens = parser.parse_args().screenshots_dir.resolve()
screens.mkdir(parents=True, exist_ok=True)
binary = shutil.which("nginx")
if not binary:
    raise SystemExit("nginx must be on PATH")

settings = 'await app.press("id:nav-settings")\nawait app.press("id:tab-module")\nawait app.waitFor("id:visible-hosts")\n'
with tempfile.TemporaryDirectory(prefix="flyenv-visibility-") as tmp:
    home = Path(tmp).resolve()
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    prefs = home / "module-visibility.json"
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    config = home / "nginx/common/conf/nginx.conf"
    contents = (root / "crates/modules/nginx/src/nginx.conf").read_text().replace(":18088", f":{port}")
    pidfile = home / "nginx/common/logs/nginx.pid"
    suffixes = list({quote(binary, safe=""), quote(str(Path(binary).resolve()), safe="")})
    (home / "nginx-preferences.json").write_text(json.dumps({"dirs": [], "notes": {}, "selected": str(Path(binary).resolve())}))
    row = "const suffixes=" + json.dumps(suffixes) + """
await app.waitUntil(()=>suffixes.some(s=>app.shows("id:service-start-"+s)),{timeout:15000})
const s=suffixes.find(s=>app.shows("id:service-start-"+s))
"""
    def live_pid():
        before = pidfile.read_text()
        conn = http.client.HTTPConnection("127.0.0.1", port, timeout=2)
        try:
            conn.request("GET", "/settings-visibility")
            response = conn.getresponse()
            assert response.status == 200 and response.read().strip() == b"FlyEnv Native PoC"
        finally:
            conn.close()
        assert pidfile.read_text() == before
        return int(before)

    def show_item():
        return json.loads(prefs.read_text())["showItem"]

    with live_window("App.tsx", home) as steps:
        steps(row)
        config.write_text(contents)
        steps(row + 'await app.press("id:service-start-"+s)\nawait app.waitFor("id:service-stop-"+s)')
        pid = live_pid()
        steps(settings + """
await app.press("id:visible-hosts")
await app.waitUntil(()=>app.accessibility("id:visible-hosts").checked==="false")
expect(app.accessibility("id:visibility-group-site").checked).toBe("true")
await app.press("id:visibility-group-site")
await app.waitUntil(()=>app.accessibility("id:visible-mkcert").checked==="false")
""")
        assert show_item()["hosts"] is False and show_item()["mkcert"] is False
        # Check a partially selected group and restore all its entries with one click.
        steps('await app.press("id:visibility-group-site")\nawait app.waitUntil(()=>app.accessibility("id:visible-hosts").checked==="true")\n'
              + 'await app.screenshot(' + json.dumps(str(screens / "settings-modules-wide.png")) + ')')
        assert show_item()["hosts"] and show_item()["mkcert"]
        with (home / "module-visibility.lock").open("r+") as held:
            fcntl.flock(held, fcntl.LOCK_EX)
            steps('await app.press("id:visible-hosts")\nawait app.waitUntil(()=>app.texts().some(v=>v.toLowerCase().includes("lock")))\n'
                  'expect(app.accessibility("id:visible-hosts").checked).toBe("true")')
            assert show_item()["hosts"]
        steps('await app.press("id:visible-hosts")\nawait app.waitUntil(()=>app.accessibility("id:visible-hosts").checked==="false")')
        assert not show_item()["hosts"]
        hide = 'await app.scroll("id:visible-hosts", 820)\nawait app.waitFor("id:visible-nginx")\nawait app.press("id:visible-nginx")\nawait app.waitUntil(()=>app.accessibility("id:visible-nginx").checked==="false")\n'
        steps(hide)
        assert show_item()["nginx"] is False and live_pid() == pid
        steps('await app.press("id:visible-nginx")\nawait app.waitUntil(()=>app.accessibility("id:visible-nginx").checked==="true")\n'
              'await app.press("id:nav-nginx")\nawait app.waitUntil(()=>app.texts().includes("Stop") || '
              + json.dumps(suffixes) + '.some(s=>app.shows("id:service-stop-"+s)))')
        assert live_pid() == pid
        steps(settings + hide + 'expect(app.count("id:nav-nginx")).toBe(0)')
        assert live_pid() == pid
        print(f"Same owned PID {pid} and HTTP 200 before hide, while hidden, after showing and at exit", flush=True)
        steps('app.onDialog(()=>"Confirm")\nawait app.press("id:sidebar-exit")', expect_exit=True)
        deadline = time.monotonic() + 8
        while time.monotonic() < deadline and pidfile.exists():
            time.sleep(.05)
        assert not pidfile.exists(), "Product exit did not retire the hidden service"
        with socket.socket() as sock:
            assert sock.connect_ex(("127.0.0.1", port)) != 0
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            pass
        else:
            raise AssertionError("Nginx PID remained after application shutdown")

    appearance = home / "settings.json"
    appearance.write_text(json.dumps({"locale":"zh-CN","theme":"dark","accent":"#409eff"}))
    with live_window("App.tsx", home) as steps:
        steps(settings + 'await app.scroll("id:visible-hosts",820)\nawait app.waitFor("id:visible-nginx")\nexpect(app.accessibility("id:visible-nginx").checked).toBe("false")\n'
              'expect(app.count("id:nav-nginx")).toBe(0)\n'
              'await app.setViewport(860,640)\nawait app.scroll("id:visible-nginx",-1200)\nawait app.screenshot(' + json.dumps(str(screens / "settings-modules-narrow.png")) + ')')
    print("Settings partial/full group writes, cold restart, hidden service and exit verified", flush=True)
