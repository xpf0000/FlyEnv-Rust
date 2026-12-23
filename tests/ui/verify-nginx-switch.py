"""Exercise direct row starts with two independent Nginx installations."""
import argparse
import json
import os
from pathlib import Path
import shutil
import socket
import threading
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--failure", choices=["timeout", "start"])
failure = parser.parse_args().failure

with tempfile.TemporaryDirectory(prefix="flyenv-nginx-switch-") as tmp:
    root = Path(tmp).resolve()
    home = root / "app"
    home.mkdir()
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    prefs = home / "nginx-preferences.json"
    dirs = root / "custom"
    a, b = [dirs / name / "sbin/nginx" for name in ("one", "two")]
    for binary in (a, b):
        binary.parent.mkdir(parents=True)
        shutil.copy2(shutil.which("nginx"), binary)
    prefs.write_text(json.dumps({"dirs": [str(dirs)], "notes": {}, "selected": str(a)}))
    pidfile = home / "nginx/common/logs/nginx.pid"
    def row(binary):
        return quote(str(binary), safe="")
    def owner(binary):
        pid = int(pidfile.read_text())
        command = subprocess.check_output(["ps", "-p", str(pid), "-o", "command="], text=True)
        assert str(binary) in command, command
        assert json.loads(prefs.read_text())["selected"] == str(binary)
        return pid
    with socket.socket() as reserved, socket.socket() as upstream, live_window("App.tsx", home) as steps:
        steps('await app.waitFor("id:tab-service")')
        reserved.bind(("127.0.0.1", 0))
        port = reserved.getsockname()[1]
        upstream.bind(("127.0.0.1", 0))
        upstream.listen()
        upstream.settimeout(5)
        conf = home / "nginx/common/conf/nginx.conf"
        conf.write_text(conf.read_text().replace("http {", f"""http {{
    server {{
        listen 127.0.0.1:{port};
        location / {{ proxy_pass http://127.0.0.1:{upstream.getsockname()[1]}; }}
    }}"""))
        reserved.close()
        steps(f'''await app.press("id:tab-service")
await app.waitFor("id:service-start-{row(a)}")
await app.press("id:service-start-{row(a)}")
await app.waitFor("id:service-stop-{row(a)}", {{timeout:10000}})
await app.waitUntil(() => app.enabled("id:service-stop-{row(a)}"))''')
        first = owner(a)
        # Keep graceful shutdown pending across a status poll.
        downstream = socket.create_connection(("127.0.0.1", port), timeout=5)
        downstream.sendall(b"GET / HTTP/1.0\r\nHost: localhost\r\n\r\n")
        held, _ = upstream.accept()
        if failure == "start":
            original = conf.read_text()
            conf.write_text("flyenv_unknown_directive on;\n" + original)
        release = threading.Timer(12 if failure == "timeout" else 4, held.close)
        release.start()
        try:
            steps(f'''expect(app.enabled("id:service-start-{row(b)}")).toBe(true)
await app.press("id:service-start-{row(b)}")''')
            if failure:
                reason = "Waiting for active Nginx" if failure == "timeout" else "flyenv_unknown_directive"
                steps(f'''await app.waitUntil(() => app.texts().some(t => t.includes("{reason}")), {{timeout:14000}})''')
                if failure == "timeout":
                    assert owner(a) == first
                else:
                    assert json.loads(prefs.read_text())["selected"] == str(b)
                    conf.write_text(original)
            else:
                steps(f'''await app.waitFor("id:service-stop-{row(b)}", {{timeout:10000}})
await app.waitUntil(() => app.enabled("id:service-stop-{row(b)}"))''')
        finally:
            release.cancel()
            held.close()
            release.join()
            downstream.close()
        if failure:
            steps(f'''await app.waitUntil(() => app.enabled("id:service-start-{row(b)}"))''')
            if failure == "timeout":
                assert not pidfile.exists()
                assert json.loads(prefs.read_text())["selected"] == str(a)
            steps(f'''await app.press("id:service-start-{row(b)}")
await app.waitFor("id:service-stop-{row(b)}", {{timeout:10000}})
await app.waitUntil(() => app.enabled("id:service-stop-{row(b)}"))''')
        assert owner(b) != first
        try:
            os.kill(first, 0)
        except ProcessLookupError:
            pass
        else:
            raise AssertionError("Previous master survived the switch")
        steps(f'''await app.press("id:service-stop-{row(b)}")
await app.waitFor("id:service-start-{row(b)}", {{timeout:10000}})
await app.waitUntil(() => app.enabled("id:service-start-{row(b)}"))''')
        assert not pidfile.exists()
    with live_window("App.tsx", home) as steps:
        steps(f'''await app.waitFor("id:select-{row(b)}")
await app.waitUntil(() => app.accessibility("id:select-{row(b)}").selected === true)''')
