"""Verify the existing JDK and official Neo4j archive in an isolated macOS profile."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import signal
import socket
import subprocess
import tarfile
from tempfile import TemporaryDirectory
import time
from urllib.error import HTTPError
from urllib.request import ProxyHandler, Request, build_opener


def run(argv, *, root, env, timeout=30):
    result = subprocess.run(argv, cwd=root, env=env, capture_output=True, text=True, timeout=timeout)
    if result.returncode:
        raise RuntimeError(f"{Path(argv[0]).name} exited {result.returncode}")
    return result.stdout.strip(), result.stderr.strip()


def new_ports():
    with socket.socket() as http, socket.socket() as bolt:
        http.bind(("127.0.0.1", 0))
        bolt.bind(("127.0.0.1", 0))
        return http.getsockname()[1], bolt.getsockname()[1]


def listener(port):
    result = subprocess.run(
        ["/usr/sbin/lsof", "-nP", f"-i4TCP:{port}", "-sTCP:LISTEN", "-Fpn"],
        capture_output=True, text=True, timeout=5,
    )
    by_pid = {}
    for line in result.stdout.splitlines():
        if line.startswith("p"):
            pid = int(line[1:])
        if line.startswith("n"):
            by_pid[pid] = line[1:]
    if len(by_pid) == 1:
        pid, endpoint = next(iter(by_pid.items()))
        assert endpoint == f"127.0.0.1:{port}", endpoint
        return pid
    if by_pid:
        raise AssertionError(f"Multiple listeners on isolated port {port}")
    return None


def configure(source, target, values):
    content = source.read_text()
    keys = "|".join(re.escape(key) for key in values)
    content = re.sub(rf"(?m)^\s*(?:{keys})\s*=.*\n", "", content)
    overrides = "".join(f"{key}={value}\n" for key, value in values.items())
    target.write_text(content.rstrip() + "\n\n" + overrides)


def verify(archive, jdk, output):
    with archive.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    assert digest == "974b2233bcfe9e7527dbe9aa2e4e5bb648f84156af55d8e986b946dcbb07822b"
    jdk = jdk.resolve(strict=True)
    with TemporaryDirectory(prefix="neo4j-community-proof-") as temporary:
        root = Path(temporary).resolve()
        with tarfile.open(archive, "r:gz") as package:
            package.extractall(root, filter="data")
        install = root / "neo4j-community-5.26.35"
        cli = install / "bin/cypher-shell"
        cmd = install / "bin/neo4j"
        for name in ("bin/neo4j", "bin/neo4j-admin", "bin/cypher-shell", "conf/neo4j.conf", "LICENSE.txt"):
            assert (install / name).is_file(), name
        assert any((install / "lib").glob("neo4j-*.jar"))

        instance = root / "private profile"
        for name in ("conf", "data", "logs", "import", "plugins", "run", "home", "tmp"):
            (instance / name).mkdir(parents=True, mode=0o700)
        http, bolt = new_ports()
        values = {f"server.directories.{key}": str(instance / key)
                  for key in ("data", "logs", "import", "plugins", "run")}
        values.update({
            "server.default_listen_address": "127.0.0.1",
            "server.http.listen_address": f"127.0.0.1:{http}",
            "server.http.advertised_address": f"127.0.0.1:{http}",
            "server.bolt.listen_address": f"127.0.0.1:{bolt}",
            "server.bolt.advertised_address": f"127.0.0.1:{bolt}",
            "server.https.enabled": "false",
            "dbms.security.auth_enabled": "true",
            "server.memory.heap.initial_size": "512m",
            "server.memory.heap.max_size": "512m",
            "server.memory.pagecache.size": "256m",
        })
        configure(install / "conf/neo4j.conf", instance / "conf/neo4j.conf", values)
        env = {
            "JAVA_HOME": str(jdk), "NEO4J_HOME": str(install),
            "NEO4J_CONF": str(instance / "conf"),
            "NEO4J_PID_FILE": str(instance / "run/neo4j.pid"),
            "PATH": f"{jdk}/bin:{install}/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin",
            "HOME": str(instance / "home"), "TMPDIR": str(instance / "tmp"),
            "LANG": "en_US.UTF-8", "LC_ALL": "en_US.UTF-8",
        }
        java = jdk / "bin/java"
        _, banner = run([java, "-version"], root=install, env=env)
        assert re.search(r'version "21(?:[."])', banner), banner
        version, _ = run([cmd, "version"], root=install, env=env)
        assert "5.26.35" in version
        print("Archive SHA-256", digest, "JDK", banner.splitlines()[0], "Neo4j", version, flush=True)

        password = "Local-only-" + secrets.token_hex(12)
        run([install/"bin/neo4j-admin", "dbms", "set-initial-password", password], root=install, env=env)
        auth = {**env, "NEO4J_USERNAME": "neo4j", "NEO4J_PASSWORD": password}
        browser = f"http://127.0.0.1:{http}/"
        opener = build_opener(ProxyHandler({}))
        host_pids = []
        for phase in ("first", "reopen"):
            out = output/f"{phase}-console.out"
            err = output/f"{phase}-console.err"
            with out.open("wb") as stdout, err.open("wb") as stderr:
                process = subprocess.Popen([cmd, "console"], cwd=install, env=env,
                                           stdout=stdout, stderr=stderr, start_new_session=True)
            try:
                until = time.monotonic() + 70
                while time.monotonic() < until:
                    assert process.poll() is None, f"Console exited during {phase}; see {err}"
                    http_pid, bolt_pid = listener(http), listener(bolt)
                    if http_pid and http_pid == bolt_pid:
                        break
                    time.sleep(.4)
                else:
                    raise AssertionError(f"Missing two owned loopback listeners in {phase}")
                assert os.getpgid(http_pid) == process.pid
                command = subprocess.check_output(
                    ["/bin/ps", "-ww", "-p", str(http_pid), "-o", "command="], text=True)
                assert str(java) in command and str(install) in command and env["NEO4J_CONF"] in command
                with opener.open(browser, timeout=5) as response:
                    assert response.status == 200
                try:
                    opener.open(Request(browser + "db/neo4j/tx/commit",
                                        data=b'{"statements":[{"statement":"RETURN 1"}]}',
                                        headers={"Content-Type":"application/json"}), timeout=5)
                except HTTPError as denied:
                    assert denied.code == 401
                else:
                    raise AssertionError("Unauthenticated query unexpectedly succeeded")

                invocation = [cli, "-a", f"bolt://127.0.0.1:{bolt}", "--format", "plain"]
                if phase == "first":
                    run([*invocation, "CREATE (:FlyEnvProbe {value: 52635});"], root=install, env=auth)
                actual, _ = run([*invocation, "MATCH (n:FlyEnvProbe) RETURN n.value AS value;"],
                                root=install, env=auth)
                assert actual.splitlines() == ["value", "52635"], actual
                host_pids.append(http_pid)
                print(phase, "launcher", process.pid, "Java", http_pid, "HTTP", http,
                      "Bolt", bolt, "Cypher", actual.splitlines()[-1], flush=True)

                os.kill(http_pid, signal.SIGTERM)
                process.wait(timeout=55)
                until = time.monotonic() + 10
                while time.monotonic() < until and (listener(http) or listener(bolt)):
                    time.sleep(.15)
                assert listener(http) is None and listener(bolt) is None
                assert not subprocess.run(["/bin/ps", "-p", str(http_pid)],
                                          stdout=subprocess.DEVNULL).returncode == 0
            finally:
                if process.poll() is None:
                    os.killpg(process.pid, signal.SIGTERM)
                    try:
                        process.wait(timeout=15)
                    except subprocess.TimeoutExpired:
                        os.killpg(process.pid, signal.SIGKILL)
                        process.wait(timeout=5)
        assert host_pids[0] != host_pids[1]
        assert (instance / "data/databases/neo4j").is_dir()
        print("Both instances exited; private store reopened and persisted the graph row", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path, required=True)
    parser.add_argument("--jdk", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    options = parser.parse_args()
    options.output.mkdir(parents=True, exist_ok=True)
    verify(options.archive.resolve(), options.jdk, options.output.resolve())
