"""Check the normal pgAdmin toolbar while preserving an existing, unclaimed pgAdmin installation."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--pg-ctl", type=Path, required=True)
parser.add_argument("--screenshots-dir", type=Path, required=True)
args = parser.parse_args()
binary = args.pg_ctl.resolve(strict=True)
row = quote(str(binary), safe="")
major = subprocess.check_output([binary, "--version"], text=True).split()[-1].split(".")[0]
args.screenshots_dir.mkdir(exist_ok=True, parents=True)
with tempfile.TemporaryDirectory(prefix="flyenv-pgadmin-window-") as temp:
    root = Path(temp).resolve()
    data = root / "app"
    data.mkdir()
    (data / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    env = application_environment(root, root / "fnm", root / "nvm")
    env["PATH"] = os.pathsep.join([str(binary.parent), env["PATH"]])
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    with live_window("App.tsx", data, env=env, startup_timeout=900) as steps:
        steps('await app.waitFor("id:nav-postgresql")\nawait app.press("id:nav-postgresql")\n'
              'await app.waitFor("id:postgresql-tabs")\nawait app.press("id:tab-service")\n'
              f'await app.waitFor("id:select-{row}")\nawait app.press("id:select-{row}")\n'
              'expect(app.count("id:postgresql-pgadmin-open")).toBe(0)\n'
              'app.onDialog(()=>"Confirm")\nawait app.press("id:postgresql-initialize")\n'
              'await app.waitUntil(()=>app.texts().includes("Data directory is ready"), {timeout:90000})')
        conf = data / "postgresql" / f"postgresql{major}" / "postgresql.conf"
        with conf.open("a") as file:
            file.write(f"\nport = {port}\nlisten_addresses = '127.0.0.1'\n")
        # This private old-folder fixture triggers the normal error before installation or browser handoff.
        panel = data / "postgresql" / "pgadmin4"
        panel.mkdir(exist_ok=True)
        (panel / "desktop-mode").write_text("1")
        shot = json.dumps(str(args.screenshots_dir.resolve() / "pgadmin-service.png"))
        steps(f'await app.press("id:service-start-{row}")\nawait app.waitFor("id:postgresql-pgadmin-open",{{timeout:30000}})\n'
              f'await app.screenshot({shot})\nawait app.press("id:postgresql-pgadmin-open")\n'
              'await app.waitUntil(()=>app.texts().some(s=>s.includes("Legacy pgAdmin deployment preserved")), {timeout:45000})\n'
              'expect(app.enabled("id:postgresql-pgadmin-open")).toBe(true)')
        assert (panel / "desktop-mode").read_text() == "1" and not (panel / "deployment").exists()
        receipt = (conf.parent / "postmaster.pid").read_text().splitlines()
        assert int(receipt[3]) == port
        result = subprocess.check_output([binary.with_name("psql"), "-XAtw", "-h", receipt[4], "-p", str(port),
                                          "-U", "root", "-d", "postgres", "-c", "SELECT 42"], text=True)
        assert result.strip() == "42"
        steps(f'await app.press("id:notice-close")\nawait app.press("id:service-stop-{row}")\n'
              'await app.waitUntil(()=>app.count("id:postgresql-pgadmin-open")===0)')
    print("Verified running-only pgAdmin action, preserved legacy registration, failure recovery and owned SQL.")
