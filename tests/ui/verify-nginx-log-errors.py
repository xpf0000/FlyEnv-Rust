"""Actual read-only Nginx log failure, safe retry and unmounted tab isolation."""
from pathlib import Path
import tempfile
import sys
import json

from migration_probes import top_error
from file_toolbar import file_toolbar

from native_window import live_window

motion = "--motion" in sys.argv
if motion:
    sys.argv.remove("--motion")

with tempfile.TemporaryDirectory(prefix="flyenv-nginx-logs-") as tmp:
    home = Path(tmp).resolve()
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    with live_window("tests/ui/ToastMotionProbe.tsx" if motion else "App.tsx", home) as step:
        step('await app.setViewport(1200,800)\nawait app.waitFor("id:tab-accessLog")')
        logs = home / "nginx/common/logs"
        access, errors = logs / "access.log", logs / "error.log"
        step('''await app.press("id:tab-accessLog")
await app.waitUntil(()=>app.texts().some(t=>t==="No Logs"))
for (const id of ["log-clear","log-reveal","log-refresh"]) expect(app.enabled("id:"+id)).toBe(false)
''' + file_toolbar(log=True, disabled=True, right=1200 - 63))
        assert not access.exists()
        access.write_text("keep-this-access\n")
        errors.write_text("separate-error\n")
        inode = access.stat().st_ino
        access.chmod(0o400)
        step('''await app.waitUntil(()=>app.texts().some(t=>t.includes("keep-this-access")))
await app.paste("id:nginx-access-log", {text:"forbidden"})
expect(app.texts().some(t=>t.includes("forbidden"))).toBe(false)
app.onDialog(() => "Confirm")
await app.press("id:log-clear")
''' + top_error("Permission denied", window_width=1200) + '''await app.press("id:message-close")''')
        assert access.read_text() == "keep-this-access\n" and access.stat().st_ino == inode
        assert access.stat().st_mode & 0o777 == 0o400
        access.chmod(0o600)
        shot = f"await app.screenshot({json.dumps(str(Path(sys.argv[1]).resolve()))})" if len(sys.argv) > 1 else ""
        step(f'''app.onDialog(() => "Confirm")
await app.press("id:log-clear")
await app.waitFor("text:Success")
expect(app.count("id:notice-close")).toBe(1)
const close = app.layout("id:notice-close")
expect(close.y >= 16 && close.y < 58 && close.x > 600 && close.x < 720).toBe(true)
expect(app.texts().includes("Log cleared")).toBe(false)
{shot}
await app.waitUntil(()=>!app.count("id:notice-close"),{{timeout:5500}})''')
        if motion:
            step('''await app.waitFor("text:Toast motion verified",{timeout:2000})
await app.press("id:notice-close")''')
        step('''await app.press("id:tab-errorLog")
await app.waitUntil(()=>app.texts().some(t=>t.includes("separate-error")))
''' + file_toolbar(log=True, right=1200 - 63))
        assert access.read_bytes() == b"" and errors.read_text() == "separate-error\n"
        access.unlink()
        access.symlink_to(home / "outside")
        with errors.open("a") as file:
            file.write("new-error\n")
        step('''await app.waitUntil(()=>app.texts().some(t=>t.includes("new-error")))
await app.wait(1800)
expect(app.shows("id:notice-close")).toBe(false)
expect(app.texts().some(t=>t.includes("keep-this-access"))).toBe(false)''')
        assert access.is_symlink() and not (home / "outside").exists()
        print("Read-only clear failed safely. Retry cleared only access.log and only error.log remained visible.")
