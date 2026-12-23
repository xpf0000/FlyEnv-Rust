"""Smoke-test the unchanged LogView fallback using a stopped, disposable PostgreSQL profile."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation
from postgresql_fixture import prepare_cluster

binary = Path(sys.argv[1]).resolve(strict=True)
major = subprocess.check_output([binary, "--version"], text=True).split()[2].split(".")[0]
with tempfile.TemporaryDirectory(prefix="flyenv-log-default-") as tmp:
    root = Path(tmp).resolve()
    home = root / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update({"postgresql": True, "node": False})
    visibility.write_text(json.dumps(settings))
    env = application_environment(root, root / "fnm", root / "nvm")
    env["PATH"] = os.pathsep.join([str(binary.parent), env["PATH"]])
    profile = home / "postgresql" / f"postgresql{major}"
    with live_window("App.tsx", home, env=env) as step:
        row = quote(str(binary), safe="")
        step(f'''await app.waitFor("id:nav-postgresql")
await app.press("id:nav-postgresql")
await app.waitFor("id:postgresql-tabs")
await app.press("id:tab-service")
await app.waitFor("id:select-{row}")
await app.press("id:select-{row}")
await app.waitUntil(()=>app.texts().some(s=>s.includes({json.dumps(str(profile))})))''')
        prepare_cluster(binary, profile)
        log = profile / "pg.log"
        log.write_text("default-log-fixture\n")
        step('''await app.press("id:tab-logs")
await app.waitUntil(()=>app.texts().some(s=>s.includes("default-log-fixture")))
app.onDialog(()=>"Cancel")
await app.press("id:log-clear")
await app.waitUntil(()=>app.enabled("id:log-clear"))
expect(app.count("id:notice-close")).toBe(0)''')
        assert log.read_text() == "default-log-fixture\n"
        step('''app.onDialog(()=>"Confirm")
await app.press("id:log-clear")
await app.waitFor("text:Log cleared")
expect(app.count("id:notice-close")).toBe(1)
expect(app.texts().includes("Success")).toBe(false)
await app.press("id:notice-close")''')
        assert log.read_bytes() == b"" and not (profile / "postmaster.pid").exists()
        print("Default clear notification retained, cancel preserved the log, no server started.")
