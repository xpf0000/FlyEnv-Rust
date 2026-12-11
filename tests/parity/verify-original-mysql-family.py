"""Run installed MySQL/MariaDB with isolated Unix profile, initialization, SQL and shutdown."""
import argparse
from contextlib import contextmanager
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import time


def verify(bin, management_original=None, restore_from=None):
    bin = bin.resolve(strict=True)
    family = "mariadb" if bin.name == "mariadbd" else "mysql"
    prefix = bin.parent.parent
    client = bin.with_name("mariadb" if family == "mariadb" else "mysql")
    version = subprocess.check_output([bin, "--no-defaults", "--version"], text=True).split("Ver ")[1].split()[0].split("-")[0]
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-sql-") as tmp:
        root = Path(tmp).resolve()
        data = root / ("data-" + ".".join(version.split(".")[:2]))
        data.mkdir(mode=0o700)
        env = {"PATH": "/usr/bin:/bin", "HOME": tmp, "TMPDIR": tmp, "LC_ALL": "C"}
        with socket.socket() as listen:
            listen.bind(("127.0.0.1", 0))
            port = listen.getsockname()[1]
        sock = root / "db.sock"
        conf = root / ("my-" + ".".join(version.split(".")[:2]) + ".cnf")
        conf.write_text(f"[mysqld]\nbind-address=127.0.0.1\nport={port}\nsql-mode=NO_ENGINE_SUBSTITUTION\nsocket={sock}\ndatadir={data}\n")
        defaults = f"--defaults-file={conf}"
        args = [defaults, f"--basedir={prefix}", f"--datadir={data}", f"--pid-file={root/'db.pid'}",
                f"--socket={sock}", f"--log-error={root/'error.log'}", "--innodb-buffer-pool-size=32M"]
        if prefix.parts[:3] == ("/", "opt", "local"):
            args.append(f"--lc-messages-dir=/opt/local/share/{prefix.name}")
        if family == "mariadb":
            create = [bin.with_name("mariadb-install-db"), "--no-defaults", f"--basedir={prefix}", f"--datadir={data}",
                      "--auth-root-authentication-method=normal", "--skip-test-db"]
        else:
            args += ["--loose-mysqlx=0"]
            create = [bin, *args, "--initialize-insecure"]
        result = subprocess.run(create, env=env, cwd=tmp, capture_output=True, timeout=75)
        if result.returncode:
            raise RuntimeError(result.stderr.decode()[-1000:] + (root/"error.log").read_text()[-1000:] if (root/"error.log").exists() else result.stdout.decode()[-1000:])
        def sql(query, *, password=False, tcp=False, database=None):
            auth = root / "client.cnf"
            auth.write_text("[client]\nuser=root\n" + ("password=root\n" if password else ""))
            auth.chmod(0o600)
            transport = ["--protocol=tcp", "-h", "127.0.0.1", "-P", str(port)] if tcp else ["--protocol=socket", f"--socket={sock}"]
            target = [database] if database else []
            return subprocess.run([client, f"--defaults-file={auth}", *transport, "-BN", "--connect-timeout=2",
                                   "--default-character-set=utf8mb4", *target],
                                  env=env, cwd=tmp, input=query, capture_output=True, text=True, timeout=5)
        @contextmanager
        def running(*opts, password):
            child = subprocess.Popen([bin, *args, *opts], cwd=tmp, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            try:
                until=time.monotonic()+15
                while child.poll() is None and time.monotonic()<until:
                    if sql("SELECT 1",password=password).returncode==0: break
                    time.sleep(.06)
                else: raise RuntimeError((root/"error.log").read_text()[-1400:])
                assert int((root/"db.pid").read_text())==child.pid
                yield
            finally:
                if child.poll() is None:
                    child.terminate()
                    child.wait(timeout=18)
        with running("--skip-networking",password=False):
            assert sql("ALTER USER 'root'@'localhost' IDENTIFIED BY 'root'").returncode==0
        if restore_from:
            with running("--skip-networking", password=True):
                assert sql("CREATE DATABASE v1_restore_fixture CHARACTER SET utf8mb4", password=True).returncode == 0
                result = sql(restore_from.read_text(), password=True, database="v1_restore_fixture")
                if result.returncode:
                    raise RuntimeError(f"restore failed: {result.stderr.splitlines()[0].partition(':')[0]}")
                restored = sql("SELECT HEX(value) FROM v1_restore_fixture.fixture", password=True)
                assert restored.stdout.strip() == "雪🙂".encode().hex().upper()
            print(f"{family} {version}: original dump restored byte-for-byte into a separate fresh instance", flush=True)
            return
        with running(password=True):
            assert sql("SELECT 1").returncode!=0
            resp=sql("SELECT VERSION(), @@port, @@datadir; CREATE DATABASE isolated; CREATE TABLE isolated.t(i INT); INSERT INTO isolated.t VALUES(7)",password=True,tcp=True)
            assert resp.returncode==0,resp.stderr
            assert str(data) in resp.stdout and str(port) in resp.stdout and version in resp.stdout
            if management_original:
                node = shutil.which("node")
                if not node:
                    raise RuntimeError("Node.js is required for the original management fixture")
                runner = Path(__file__).with_name("verify-original-mysql-management.cjs").resolve()
                subprocess.run([node, runner, management_original, family, bin, version, root, str(port)],
                               env=env, cwd=tmp, check=True, timeout=40)
        with running(password=True):
            assert sql("SELECT i FROM isolated.t",password=True).stdout.strip()=="7"
        print(f"{family} {version}: authenticated TCP, private socket, persisted row, graceful exit", flush=True)
        if management_original:
            dump, = (root / "backup files").glob("v1_account_fixture-backup-*.sql")
            verify(bin, restore_from=dump)


if __name__ == "__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("servers",nargs="+",type=Path)
    parser.add_argument("--management-original", type=lambda value: Path(value).resolve(),
                        help="also run the pinned original fork's account and backup workflows")
    args = parser.parse_args()
    for engine in args.servers: verify(engine, args.management_original)
