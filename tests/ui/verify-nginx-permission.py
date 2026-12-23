"""Verify a real startup error reaches the service page without replacing the log."""
import json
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
    with live_window("App.tsx", home) as steps:
        steps(f'''await app.waitFor("id:tab-service")
await app.press("id:tab-service")
await app.waitFor("id:service-start-{row}")''')
        logs = home / "nginx/common/logs"
        log = logs / "access.log"
        log.write_text("keep this log")
        inode = log.stat().st_ino
        log.chmod(0o400)
        shot = f"await app.screenshot({json.dumps(str(Path(sys.argv[1]).resolve()))})" if len(sys.argv) > 1 else ""
        steps(f'''await app.press("id:service-start-{row}")
await app.waitFor("id:notice-close")
await app.waitUntil(() => app.texts().some(t => t.includes("access.log") && t.includes("Permission denied")))
{shot}''')
        # nginx -t may create an empty PID file before testing access.log.
        pid = logs / "nginx.pid"
        assert not pid.exists() or not pid.read_bytes(), pid.read_bytes()
        assert log.stat().st_ino == inode and log.read_text() == "keep this log"
        assert not list(logs.glob("*.previous-*"))
        log.chmod(0o600)
        steps(f'''await app.press("id:notice-close")
await app.press("id:service-start-{row}")
await app.waitFor("id:service-stop-{row}")
await app.waitUntil(() => app.enabled("id:service-stop-{row}"))
await app.press("id:service-stop-{row}")
await app.waitFor("id:service-start-{row}")''')
        assert not (logs / "nginx.pid").exists()
