"""Verify a real startup error reaches the service page without replacing the log."""
import json
import os
import signal
import subprocess
from migration_probes import top_error, no_service_footer
from pathlib import Path
import shutil
import sys
import tempfile
from urllib.parse import quote

from native_window import live_window

with tempfile.TemporaryDirectory(prefix="flyenv-nginx-log-") as tmp:
    home = Path(tmp).resolve()
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    binary = home / "custom/sbin/nginx"
    binary.parent.mkdir(parents=True)
    shutil.copy2(shutil.which("nginx"), binary)
    (home / "nginx-preferences.json").write_text(json.dumps({
        "dirs": [str(binary.parent)], "notes": {}, "selected": str(binary)
    }))
    row = quote(str(binary), safe="")
    with live_window("App.tsx", home, reject_log=("rebuilt App.tsx", "Rust code changed")) as steps:
        steps(f'''await app.setViewport(1200,800)
await app.waitFor("id:tab-service")
await app.press("id:tab-service")
await app.waitFor("id:service-start-{row}")''')
        logs = home / "nginx/common/logs"
        log = logs / "access.log"
        log.write_text("keep this log")
        inode = log.stat().st_ino
        log.chmod(0o400)
        shot = f"await app.screenshot({json.dumps(str(Path(sys.argv[1]).resolve()))})" if len(sys.argv) > 1 else ""
        steps(f'''await app.press("id:service-start-{row}")
{top_error("Permission denied", window_width=1200)}
{no_service_footer("Stopped")}
expect(app.accessibility("id:message-error").label).toContain("access.log")
{shot}''')
        # nginx -t may create an empty PID file before testing access.log.
        pid = logs / "nginx.pid"
        assert not pid.exists() or not pid.read_bytes(), pid.read_bytes()
        assert log.stat().st_ino == inode and log.read_text() == "keep this log"
        assert not list(logs.glob("*.previous-*"))
        steps(f'''await app.press("id:message-close")
await app.wait(2200)
expect(app.count("id:message-error")).toBe(0)
await app.press("id:service-start-{row}")
{top_error("Permission denied", window_width=1200)}
await app.hover("id:nav-nginx")
await app.wait(6000)
expect(app.count("id:message-error")).toBe(0)''')
        log.chmod(0o600)
        start = f'''await app.press("id:service-start-{row}")
await app.waitFor("id:service-stop-{row}")
await app.waitUntil(() => app.enabled("id:service-stop-{row}"))
{no_service_footer("Stopped")}'''
        steps(start)
        owner = int(pid.read_text())
        command = subprocess.check_output(["ps", "-p", str(owner), "-o", "command="], text=True)
        assert str(binary) in command and str(home / "nginx/common") in command
        os.kill(owner, signal.SIGTERM)
        steps(top_error("Nginx exited unexpectedly", window_width=1200) +
              'await app.press("id:message-close")\nawait app.wait(3300)\n'
              'expect(app.count("id:message-error")).toBe(0)')
        steps(start + f'''await app.press("id:service-stop-{row}")
await app.waitFor("id:service-start-{row}")''')
        assert not (logs / "nginx.pid").exists()
