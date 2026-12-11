"""Check the pinned FlyEnv config and two installed Typesense engines without outbound traffic."""
import argparse
from contextlib import ExitStack, contextmanager
from http.client import HTTPConnection, HTTPException
import json
import os
from pathlib import Path
import re
import secrets
import signal
import socket
import subprocess
import tempfile
import time

POLICY = '(version 1)(allow default)(deny network-outbound)(allow network-outbound (remote ip "localhost:*"))'
SANDBOX = ["/usr/bin/sandbox-exec", "-p", POLICY]


def request(port, path, key=None, body=None):
    conn = HTTPConnection("127.0.0.1", port, timeout=2)
    try:
        headers = {"Content-Type": "application/json"}
        if key:
            headers["X-TYPESENSE-API-KEY"] = key
        conn.request("GET" if body is None else "POST", path, headers=headers,
                     body=json.dumps(body) if body is not None else None)
        response = conn.getresponse()
        return response.status, json.loads(response.read())
    finally:
        conn.close()


def listeners(pid):
    output = subprocess.run(["/usr/sbin/lsof", "-nP", "-a", "-p", str(pid), "-iTCP", "-sTCP:LISTEN", "-Fn"],
                            capture_output=True, text=True)
    return {line[1:] for line in output.stdout.splitlines() if line.startswith("n")}


@contextmanager
def launch(binary, layout, env, ports, key):
    api, peer = ports
    config = layout / "typesense-server.ini"
    log_dir = layout / "log"
    with (layout / "startup.log").open("ab") as log:
        child = subprocess.Popen([*SANDBOX, binary, f"--config={config}", f"--log-dir={log_dir}"], cwd=layout,
                                 env=env, stdin=subprocess.DEVNULL, stdout=log, stderr=log)
        try:
            deadline = time.monotonic() + 40
            while time.monotonic() < deadline:
                if child.poll() is not None:
                    raise RuntimeError(f"Typesense exited with {child.returncode}")
                try:
                    if request(api, "/health") == (200, {"ok": True}):
                        bound = listeners(child.pid)
                        assert bound == {f"127.0.0.1:{p}" for p in (api, peer)}, bound
                        if request(api, "/collections", key)[0] == 200:
                            break
                except (OSError, HTTPException):
                    pass
                time.sleep(.15)
            else:
                raise TimeoutError("Typesense /health and protected collections")
            yield child.pid
        finally:
            if child.poll() is None:
                child.send_signal(signal.SIGINT)
                try:
                    child.wait(timeout=25)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait()
                    raise
    assert child.returncode == 0, child.returncode
    assert not listeners(child.pid)


def exercise(original, binary, root):
    env = {"HOME": str(root), "TMPDIR": str(root), "PATH": "/usr/bin:/bin", "LANG": "en_US.UTF-8"}
    version_probe = subprocess.run([*SANDBOX, binary, "--version"], cwd=root, env=env, capture_output=True,
                                   text=True, timeout=8)
    banner = re.search(r"(?m)^Typesense (\d+(?:\.\d+){1,4})\s*$", version_probe.stdout + version_probe.stderr)
    assert banner
    version = banner[1]
    script = Path(__file__).resolve().with_name("original-typesense-config.mjs")
    node_env = {**os.environ, **env, "PATH": os.environ["PATH"]}
    subprocess.run([*SANDBOX, original / "node_modules/.bin/tsx", "--tsconfig", original / "tsconfig.json",
                    script, original, root], env=node_env, cwd=original, check=True, timeout=30)
    layout = root / "typesense"
    data = layout / "private search data"
    logdir = layout / "log"
    for directory in [data, logdir]:
        directory.mkdir(mode=0o700)
    with ExitStack() as stack:
        held = [stack.enter_context(socket.socket()) for _ in range(2)]
        for s in held:
            s.bind(("127.0.0.1", 0))
        ports = [s.getsockname()[1] for s in held]
    api, peer = ports
    key = secrets.token_hex(24)
    conf = layout / "typesense-server.ini"
    text = (layout / "typesense-server.ini.default").read_text()
    conf.write_text(text.replace("api-key = xyz", f"api-key = {key}").replace("api-port = 8108", f"api-port = {api}")
                    .replace(str(layout / "data"), str(data)).replace("enable-cors = true", "enable-cors = false")
                    + f"api-address = 127.0.0.1\npeering-address = 127.0.0.1\npeering-port = {peer}\n"
                      "thread-pool-size = 2\n")
    conf.chmod(0o600)
    marker = "Fjord proof"
    pids = []
    for iteration in range(2):
        if iteration == 1:
            assert not (logdir / "typesense-access.log").exists()
            conf.write_text(conf.read_text() + "enable-access-logging = true\n")
        with launch(binary, layout, env, ports, key) as pid:
            pids.append(pid)
            for credential in (None, "invalid-fixture-key"):
                assert request(api, "/collections", credential)[0] == 401
            if iteration == 0:
                status, collection = request(api, "/collections", key,
                                             {"name": "fixture", "fields": [{"name": "title", "type": "string"}]})
                assert status == 201 and collection["name"] == "fixture", status
                status, record = request(api, "/collections/fixture/documents", key, {"id": "one", "title": marker})
                assert status == 201 and record["id"] == "one", status
            status, hits = request(api, "/collections/fixture/documents/search?q=Fjord&query_by=title", key)
            assert status == 200 and hits["found"] == 1 and hits["hits"][0]["document"]["title"] == marker
            status, info = request(api, "/debug", key)
            assert status == 200 and info["version"] == version, (status, info.get("version"))
    assert pids[0] != pids[1] and any(data.iterdir())
    assert (logdir / "typesense.log").stat().st_size
    access = [p for p in logdir.iterdir() if "access" in p.name and p.is_file()]
    assert any(b"/collections" in p.read_bytes() for p in access), [p.name for p in logdir.iterdir()]
    assert all(key.encode() not in p.read_bytes() for p in [layout / "startup.log", *logdir.iterdir()] if p.is_file())
    print(f"Typesense {version}, version exit {version_probe.returncode}; API/peering {api}/{peer}, "
          f"PIDs {pids}, index persisted, unauthorized 401, access files {[p.name for p in access]}.", flush=True)
    return version, layout, ports, key


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", type=Path, required=True)
    parser.add_argument("--server", nargs=2, type=Path, required=True)
    args = parser.parse_args()
    binaries = [f.resolve(strict=True) for f in args.server]
    with tempfile.TemporaryDirectory(prefix="flyenv-typesense-proof-") as tmp:
        base = Path(tmp).resolve()
        sources = []
        for i, binary in enumerate(binaries):
            root = base / f"release-{i}"
            root.mkdir(mode=0o700)
            sources.append(exercise(args.original.resolve(strict=True), binary, root))
        assert len({result[0] for result in sources}) == 2
        # The upstream default points both releases at one data directory. Check this
        # small index in each direction using independent stopped APFS copies.
        for i, (version, layout, ports, key) in enumerate(sources):
            other = 1 - i
            root = base / f"copy-{i}"
            root.mkdir(mode=0o700)
            copy = root / "typesense"
            subprocess.run(["/bin/cp", "-cR", layout, copy], check=True)
            conf = copy / "typesense-server.ini"
            prior_path = str(layout / "private search data")
            text = conf.read_text()
            assert f"data-dir = {prior_path}\n" in text
            conf.write_text(text.replace(f"data-dir = {prior_path}\n", f"data-dir = {copy / 'private search data'}\n"))
            env = {"HOME": str(root), "TMPDIR": str(root), "PATH": "/usr/bin:/bin", "LANG": "en_US.UTF-8"}
            with launch(binaries[other], copy, env, ports, key) as pid:
                status, info = request(ports[0], "/debug", key)
                assert status == 200 and info["version"] == sources[other][0]
                status, hits = request(ports[0], "/collections/fixture/documents/search?q=Fjord&query_by=title", key)
                assert status == 200 and hits["found"] == 1 and hits["hits"][0]["document"]["id"] == "one"
            print(f"Independent copy {version} -> {sources[other][0]} reopened one document under PID {pid}.")
