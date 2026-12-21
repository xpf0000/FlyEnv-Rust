"""Exercise online private pgAdmin installation and the system browser. Opens one loopback tab."""
import argparse
import json
import os
from pathlib import Path
import sqlite3
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--pg-ctl", type=Path, required=True)
parser.add_argument("--screenshots-dir", type=Path, required=True)
args = parser.parse_args()
binary = args.pg_ctl.resolve(strict=True)
row = quote(str(binary), safe="")
major = subprocess.check_output([binary, "--version"], text=True).split()[2].split(".")[0]
args.screenshots_dir.mkdir(exist_ok=True, parents=True)
with tempfile.TemporaryDirectory(prefix="flyenv-pgadmin-window-") as temp:
    root = Path(temp).resolve()
    data = root / "app"
    data.mkdir()
    show_node_navigation(data)
    visibility = data / "module-visibility.json"
    saved = json.loads(visibility.read_text())
    saved["showItem"].update({"postgresql": True, "node": False})
    visibility.write_text(json.dumps(saved))
    env = application_environment(root, root / "fnm", root / "nvm")
    # Keep the Homebrew symlink in PATH, without inserting its canonical parent.
    env["PATH"] = os.pathsep.join([str(binary.parent), "/opt/homebrew/opt/python@3.12/libexec/bin", env["PATH"]])
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    with live_window("App.tsx", data, env=env, startup_timeout=900, reject_log=('rebuilt App.tsx',)) as steps:
        steps('await app.waitFor("id:nav-postgresql")\nawait app.press("id:nav-postgresql")\n'
              'await app.waitFor("id:postgresql-tabs")\nawait app.press("id:tab-service")\n'
              f'await app.waitFor("id:select-{row}")\nawait app.press("id:select-{row}")\n'
              f'await app.waitUntil(()=>app.accessibility("id:select-{row}")?.selected===true)\n'
              f'await app.press("id:details-{row}")\nawait app.press("id:postgresql-profile-{row}")\n'
              'await app.waitUntil(()=>app.enabled("id:postgresql-initialize"))\n'
              'expect(app.count("id:postgresql-pgadmin-open")).toBe(0)\n'
              'app.onDialog(()=>"Confirm")\nawait app.press("id:postgresql-initialize")\n'
              'await app.waitUntil(()=>app.texts().includes("Data directory is ready"), {timeout:90000})\nawait app.press("id:postgresql-profile-close")')
        conf = data / "postgresql" / f"postgresql{major}" / "postgresql.conf"
        with conf.open("a") as file:
            file.write(f"\nport = {port}\nlisten_addresses = '127.0.0.1'\n")
        panel = data / "postgresql" / "pgadmin4"

        def shot(name):
            return f'await app.screenshot({json.dumps(str(args.screenshots_dir.resolve() / (name + ".png")))})\n'

        steps(f'await app.press("id:service-start-{row}")\n'
              'await app.waitFor("id:postgresql-pgadmin-open",{timeout:30000})\n'
              'await app.press("id:postgresql-pgadmin-open")\n'
              'await app.waitUntil(()=>app.texts().some(t=>t.includes("Installing pgAdmin")) || '
              'app.enabled("id:postgresql-pgadmin-open"), {timeout:60000})\n' +
              shot("installing") +
              'expect(app.enabled("id:postgresql-pgadmin-open")).toBe(false)')
        deadline = time.monotonic() + 780
        # Each attached script has a 100s budget. Let the product own the longer pip operation.
        while time.monotonic() < deadline and not list(panel.glob("run-*/pid")):
            time.sleep(5)
            if (list(panel.glob("packages/venv-*")) and not (panel / "deployment").exists()):
                continue
            if list(panel.glob("run-*/pid")):
                break
            steps('if(app.enabled("id:postgresql-pgadmin-open")){\n' +
                  shot("failure") + 'throw Error(JSON.stringify(app.texts().slice(-12)))\n}')
        steps('await app.waitUntil(()=>app.enabled("id:postgresql-pgadmin-open"), {timeout:60000})\n' +
              shot("running") + f'await app.press("id:details-{row}")\nawait app.press("id:postgresql-diagnostics-{row}")\n'
              'await app.waitFor("id:postgresql-pgadmin-stop")\n' + shot("diagnostics"))
        pid = int(next(panel.glob("run-*/pid")).read_text())
        os.kill(pid, 0)
        with sqlite3.connect((panel / "data/pgadmin4.db").as_uri() + "?mode=ro", uri=True) as db:
            assert db.execute("select host,port,username from server where name='FlyEnv PostgreSQL'").fetchall() == [
                ("127.0.0.1", port, "root")]
        db.close()
        print(f"pgAdmin PID {pid}, desktop registration confirmed on port {port}", flush=True)
        # pgAdmin need not log CSS/JS requests. Check the browser title and URL separately.
        listener = subprocess.check_output(["/usr/sbin/lsof", "-nPa", "-p", str(pid), "-iTCP",
                                            "-sTCP:LISTEN", "-Fn"], text=True)
        address, = [line[1:] for line in listener.splitlines() if line.startswith("n")]
        assert address.startswith("127.0.0.1:") and 5050 <= int(address.split(":")[1]) <= 5070
        print(f"Inspect default browser for pgAdmin 4 at http://{address}/browser/ within 30s", flush=True)
        time.sleep(30)
        steps('await app.press("id:postgresql-pgadmin-stop")\n'
              'await app.waitUntil(()=>!app.count("id:postgresql-pgadmin-stop"),{timeout:15000})\nawait app.press("id:postgresql-diagnostics-close")')
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            pass
        else:
            raise AssertionError("pgAdmin still running")
        receipt = (conf.parent / "postmaster.pid").read_text().splitlines()
        assert int(receipt[3]) == port
        result = subprocess.check_output([binary.with_name("psql"), "-XAtw", "-h", receipt[4], "-p", str(port),
                                          "-U", "root", "-d", "postgres", "-c", "SELECT 42"],
                                         env={"HOME": str(root), "LC_ALL": "C"}, text=True, timeout=10)
        assert result.strip() == "42"
        steps(f'await app.press("id:service-stop-{row}")\n'
              f'await app.waitUntil(()=>app.count("id:service-start-{row}")>0 && app.enabled("id:service-start-{row}"))\n'
              'expect(app.count("id:postgresql-pgadmin-open")).toBe(0)')
        with socket.socket() as sock:
            assert sock.connect_ex(("127.0.0.1", port)) != 0
        print(f"Panel stopped, SQL returned 42 and PostgreSQL port {port} reclaimed")
