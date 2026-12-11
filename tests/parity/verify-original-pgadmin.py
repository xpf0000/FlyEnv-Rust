"""Run the pinned pgAdmin desktop bootstrap with disposable software and database roots on macOS."""
import argparse
import base64
import csv
import ctypes
import hashlib
import http.client
import json
import os
from pathlib import Path
import socket
import sqlite3
import subprocess
import tempfile
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--original", type=Path, required=True)
parser.add_argument("--python", type=Path, required=True)
parser.add_argument("--site-packages", type=Path, required=True)
parser.add_argument("--postgres-bin", type=Path, required=True)
parser.add_argument("--replay-incomplete", action="store_true",
                    help="Replay initial setup after losing only the FlyEnv completion marker")
args = parser.parse_args()
original = args.original.resolve(strict=True)
packages = args.site_packages.resolve(strict=True)
pg = args.postgres_bin.resolve(strict=True)
clonefile = ctypes.CDLL(None, use_errno=True).clonefile


def run(command, **kwargs):
    return subprocess.run(command, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          timeout=100, check=True, text=True, **kwargs).stdout.strip()


def ports():
    sockets = [socket.socket() for _ in range(3)]
    try:
        for sock in sockets:
            sock.bind(("127.0.0.1", 0))
        return [sock.getsockname()[1] for sock in sockets]
    finally:
        for sock in sockets:
            sock.close()


def wait(probe, process):
    deadline = time.monotonic() + 60
    while time.monotonic() < deadline and process.poll() is None:
        try:
            if probe():
                return
        except (OSError, http.client.HTTPException, subprocess.CalledProcessError):
            pass
        time.sleep(.15)
    raise RuntimeError("The private process did not become ready")


with tempfile.TemporaryDirectory(prefix="flyenv-pgadmin-evidence-", dir="/tmp") as folder:
    root = Path(folder).resolve()
    python = root / "venv/bin/python"
    run([args.python, "-m", "venv", "--without-pip", python.parents[1]])
    local = Path(run([python, "-c", "import sysconfig; print(sysconfig.get_path('purelib'))"]))
    dist, = packages.glob("pgadmin4-*.dist-info")
    package = local / "pgadmin4"
    # Clone only the distribution's hashed release files. Exclude local settings and application data.
    with (dist / "RECORD").open(newline="") as records:
        for name, checksum, _ in csv.reader(records):
            rel = Path(name)
            if not rel.parts or rel.parts[0] not in {"pgadmin4", dist.name} or ".." in rel.parts:
                continue
            if not checksum.startswith("sha256=") or rel.name in {"config_local.py", "config_system.py", "config_distro.py", "direct_url.json"}:
                continue
            if rel.suffix in {".db", ".pyc"} or "__pycache__" in rel.parts:
                continue
            src, dest = packages / rel, local / rel
            if src.is_symlink() or src.resolve() != src:
                raise RuntimeError("Unexpected link in pgAdmin distribution")
            digest = base64.urlsafe_b64encode(hashlib.sha256(src.read_bytes()).digest()).decode().rstrip("=")
            if digest != checksum.split("=", 1)[1]:
                raise RuntimeError(f"Modified distribution file: {rel}")
            dest.parent.mkdir(parents=True, exist_ok=True)
            if clonefile(os.fsencode(src), os.fsencode(dest), 0):
                raise OSError(ctypes.get_errno(), f"Could not clone {rel.name}")
    # Existing dependencies are read-only. The application package and any rewritten config are in the fresh venv.
    (local / "pgadmin_dependencies.pth").write_text(str(packages) + "\n")
    home = root / "home"
    home.mkdir()
    env = dict(HOME=str(home), TMPDIR=folder, PATH="/usr/bin:/bin", LC_ALL="C", LANG="C",
               PYTHONDONTWRITEBYTECODE="1", PYTHONNOUSERSITE="1", PGCONNECT_TIMEOUT="2")
    installed = run([python, "-c", "from importlib.metadata import distribution; print(distribution('pgadmin4').locate_file('pgadmin4'))"], env=env)
    assert Path(installed) == package
    ui, first, second = ports()
    for name in ["data", "log", "pgsocket"]:
        (root / name).mkdir(mode=0o700)
    for filename, source in [
        ("pgAdmin", "src/fork/module/Postgresql/pgAdmin.ts"),
        ("PgAdminPython", "src/render/components/PostgreSql/PgAdminPython.ts")
    ]:
        content = run(["git", "-C", original, "show", f"c39c72d:{source}"])
        (root / f"{filename}.ts").write_text(content)
    (root / "export.ts").write_bytes(Path(__file__).with_name("original-pgadmin-contract.ts.fixture").read_bytes())
    texts = json.loads(run([original / "node_modules/.bin/tsx", "--tsconfig", original / "tsconfig.json", root / "export.ts",
                            root / "data", root / "log", str(ui), str(first)]))
    (package / "config_local.py").write_text(texts.pop("config"))
    for name, content in texts.items():
        (root / name).write_text(content)
    original_root = packages.parent.parent.parent.parent
    policy = ('(version 1)(allow default)(deny network-outbound)(allow network-outbound (remote ip "localhost:*"))'
              f'(deny file-read* (subpath {json.dumps(str(original_root / "data"))}) (subpath {json.dumps(str(original_root / "log"))})'
              f' (subpath {json.dumps(str(packages / "pgadmin4"))}))(deny file-write* (subpath {json.dumps(str(original_root))}))')
    scoped = ["/usr/bin/sandbox-exec", "-p", policy]
    def py(*arguments):
        return run([*scoped, python, *arguments], cwd=package, env=env)
    py(package / "setup.py", "setup-db")
    py(root / "bootstrap", package)
    py(package / "setup.py", "load-servers", root / "servers")
    py(root / "bootstrap", package, str(first))
    py(root / "verify", package, str(first))
    identity = json.loads(py(root / "identity", package, str(first)))
    sid = str(identity["serverId"])
    uid = str(identity["userId"])
    db = root / "data/pgadmin4.db"
    # Test only synthetic bytes in our own freshly initialized SQLite database.
    marker = b"synthetic-preservation-marker"
    with sqlite3.connect(db) as sql:
        sql.execute("UPDATE server SET password=?, save_password=1 WHERE id=? AND user_id=?", (marker, sid, uid))
    py(root / "reconcile", package, uid, sid, str(second))
    with sqlite3.connect(db) as sql:
        row = sql.execute("SELECT port,password,save_password FROM server WHERE id=? AND user_id=?", (sid,uid)).fetchone()
        assert row == (second, marker, 1)
    run([pg / "initdb", "-D", root / "pg", "-U", "root", "--locale=C", "--auth-local=trust", "--auth-host=scram-sha-256"], env=env)
    with (root / "postgres.log").open("wb") as pglog, (root / "web.log").open("wb") as weblog:
        postgres = subprocess.Popen([pg / "postgres", "-D", root / "pg", "-k", root / "pgsocket",
                                     "-p", str(second), "-h", "127.0.0.1"], env=env, stdout=pglog, stderr=pglog)
        try:
            def psql(host):
                return [pg / "psql","-XAtw","-h",host,"-p",str(second),"-U","root","-d","postgres","-c","SELECT 42"]
            try:
                wait(lambda: run(psql(root / "pgsocket"),env=env) == "42", postgres)
            except RuntimeError:
                print((root / "postgres.log").read_text()[-2400:])
                raise
            tcp = subprocess.run(psql("127.0.0.1"),env=env,capture_output=True,text=True)
            assert tcp.returncode and "no password supplied" in tcp.stderr
            panel = subprocess.Popen([*scoped,python,package/"pgAdmin4.py"],cwd=package,env=env,stdout=weblog,stderr=weblog)
            try:
                # The desktop session uses normal HTTP redirects and cookies, restricted to this private listener.
                from http.cookiejar import CookieJar
                from urllib.parse import urlsplit
                from urllib.request import build_opener, HTTPCookieProcessor, HTTPRedirectHandler, ProxyHandler

                class DesktopRedirect(HTTPRedirectHandler):
                    def redirect_request(self, req, fp, code, msg, headers, newurl):
                        dest = urlsplit(newurl)
                        if (dest.scheme, dest.hostname, dest.port) != ("http", "127.0.0.1", ui):
                            raise RuntimeError("External pgAdmin redirect")
                        return super().redirect_request(req, fp, code, msg, headers, newurl)

                opener = build_opener(ProxyHandler({}), DesktopRedirect(), HTTPCookieProcessor(CookieJar()))
                def browser_request():
                    with opener.open(f"http://127.0.0.1:{ui}/", timeout=3) as response:
                        page = response.read().decode(errors="ignore").lower()
                        landing = urlsplit(response.url).path
                        return response.status == 200 and landing.rstrip("/") == "/browser" and "pgadmin" in page
                wait(browser_request,panel)
                print(f"{run([pg / 'postgres', '-V'])}, {dist.name} desktop HTTP 200 on {ui}, panel PID {panel.pid}, PostgreSQL PID {postgres.pid}. "
                      f"Reconciled registered localhost port {first} → {second} and retained the synthetic credential.")
            finally:
                panel.terminate()
                panel.wait(timeout=15)
            assert run(psql(root / "pgsocket"),env=env)=="42"
            print("Panel stop retained the database. Socket SQL returned 42; TCP SCRAM required its own password.")
        finally:
            postgres.terminate()
            postgres.wait(timeout=15)

    if args.replay_incomplete:
        # Keep the private SQLite, but repeat the original firstStart branch after losing its completion files.
        registration = json.loads((root / "servers").read_text())
        registration["Servers"]["1"]["Port"] = second
        (root / "servers").write_text(json.dumps(registration))
        py(package / "setup.py", "setup-db")
        py(root / "bootstrap", package)
        py(package / "setup.py", "load-servers", root / "servers")
        py(root / "bootstrap", package, str(second))
        with sqlite3.connect(db) as sql:
            rows = sql.execute("SELECT id, password, save_password FROM server WHERE user_id=?", (uid,)).fetchall()
            original = next((row for row in rows if str(row[0]) == sid), None)
            assert len(rows) == 2 and original == (int(sid), None, 0)
            print("Incomplete-marker replay. Matching account registrations:", len(rows),
                  "original registration retained its synthetic credentials:", original == (int(sid), marker, 1))
