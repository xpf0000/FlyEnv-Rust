"""Exercise the pinned FlyEnv template and real macOS engines using only private data."""
import argparse
from contextlib import contextmanager
import http.client
import json
import os
from pathlib import Path
import secrets
import socket
import subprocess
import tempfile
import time


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--original-checkout", type=Path, required=True)
parser.add_argument("--current", type=Path, required=True)
parser.add_argument("--older", type=Path, required=True)
args = parser.parse_args()
template = subprocess.check_output([
    "git", "-C", args.original_checkout, "show", "c39c72d:static/tmpl/macOS/meilisearch.toml"
], text=True)
policy = '(version 1)(allow default)(deny network-outbound)(allow network-outbound (remote ip "localhost:*"))'


def free_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def api(port, path, *, body=None, key=None):
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=2)
    headers = {"Authorization": f"Bearer {key}"} if key else {}
    if body is not None:
        headers["Content-Type"] = "application/json"
    try:
        conn.request("POST" if body is not None else "GET", path,
                     json.dumps(body) if body is not None else None, headers)
        response = conn.getresponse()
        data = response.read()
        return response.status, json.loads(data) if data else None
    finally:
        conn.close()


def config(port, mode, key=None):
    text = f'db_path = "./data.ms"\nenv = "{mode}"\nhttp_addr = "127.0.0.1:{port}"\nno_analytics = true\n'
    return text + (f"master_key = {json.dumps(key)}\n" if key else "")


@contextmanager
def start(root, binary, cwd, port, text, extra_env=None):
    cwd.mkdir(mode=0o700, parents=True, exist_ok=True)
    selected = root / "meilisearch.toml"
    selected.write_text(text)
    env = {"HOME": str(root), "TMPDIR": str(root), "PATH": "/usr/bin:/bin", "MEILI_NO_ANALYTICS": "true",
           **(extra_env or {})}
    with tempfile.TemporaryFile(dir=root) as output:
        child = subprocess.Popen(
            ["/usr/bin/sandbox-exec", "-p", policy, binary.resolve(), "--config-file-path", selected],
            cwd=cwd, env=env, stdin=subprocess.DEVNULL, stdout=output, stderr=output,
        )
        try:
            ready = False
            deadline = time.monotonic() + 12
            while child.poll() is None and time.monotonic() < deadline:
                try:
                    if api(port, "/health") == (200, {"status": "available"}):
                        listener = subprocess.run(["/usr/sbin/lsof", "-a", "-p", str(child.pid),
                            f"-iTCP:{port}", "-sTCP:LISTEN", "-nP", "-Fn"], capture_output=True, text=True)
                        ready = f"n127.0.0.1:{port}" in listener.stdout.splitlines()
                        if ready:
                            break
                except (OSError, http.client.HTTPException):
                    pass
                time.sleep(0.08)
            yield child, ready
        finally:
            if child.poll() is None:
                child.terminate()
            try:
                child.wait(timeout=10)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait()


def document(port, key, add):
    if add:
        code, task = api(port, "/indexes/review/documents?primaryKey=id", key=key,
                         body=[{"id": 1, "title": "Fjord review"}])
        assert code == 202
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline:
            code, result = api(port, f"/tasks/{task['taskUid']}", key=key)
            assert code == 200 and result["status"] not in ("failed", "canceled")
            if result["status"] == "succeeded":
                break
            time.sleep(0.08)
        assert result["status"] == "succeeded"
    code, result = api(port, "/indexes/review/search", key=key, body={"q": "Fjord"})
    assert code == 200 and [row["id"] for row in result["hits"]] == [1]


os.umask(0o077)
with tempfile.TemporaryDirectory(prefix="flyenv-meili-parity-") as private:
    root = Path(private).resolve()
    port = free_port()
    with start(root, args.current, root / "development", port,
               template.replace("localhost:7700", f"127.0.0.1:{port}")) as (_, ready):
        assert ready and api(port, "/indexes")[0] == 200
    for invalid in (None, "short"):
        with start(root, args.current, root / "invalid", port, config(port, "production", invalid)) as (child, ready):
            assert not ready and child.poll() not in (None, 0)
    key = secrets.token_urlsafe(32)
    settings = config(port, "production", key)
    for binary, folder in ((args.current, "current"), (args.older, "older")):
        for add in (True, False):
            with start(root, binary, root / folder, port, settings) as (child, ready):
                assert ready and api(port, "/indexes")[0] == 401
                code, version = api(port, "/version", key=key)
                assert code == 200
                document(port, key, add)
                print(folder, version["pkgVersion"], "PID", child.pid, "created" if add else "reopened")
        # Keep the original --config-file-path invocation. Neither 1.24.0 nor
        # 1.51.0 consumes these two import options from a TOML alone.
        with start(root, binary, root / folder, port, settings) as (_, ready):
            assert ready
            for kind in ("dump", "snapshot"):
                code, task = api(port, f"/{kind}s", key=key, body={})
                assert code == 202
                deadline = time.monotonic() + 20
                while time.monotonic() < deadline:
                    code, result = api(port, f"/tasks/{task['taskUid']}", key=key)
                    if code == 200 and result["status"] == "succeeded":
                        break
                    time.sleep(.1)
                assert result["status"] == "succeeded"
        for kind in ("dump", "snapshot"):
            exported = next((root / folder / (kind + "s")).iterdir())
            text = settings + f'import_{kind} = {json.dumps(str(exported))}\n'
            with start(root, binary, root / f"{folder}-{kind}", port, text) as (_, ready):
                assert ready and api(port, "/indexes", key=key)[1]["results"] == []
                print(version["pkgVersion"], "TOML import_" + kind, "accepted with zero indexes")
    copy = root / "disposable-upgrade"
    subprocess.run(["/bin/cp", "-cR", root / "older", copy], check=True)
    marker = (copy / "data.ms/VERSION").read_bytes()
    with start(root, args.current, copy, port, settings) as (child, ready):
        assert not ready and child.poll() not in (None, 0)
    assert (copy / "data.ms/VERSION").read_bytes() == marker
    with start(root, args.older, root / "older", port, settings) as (_, ready):
        assert ready
        document(port, key, False)
    file_port = free_port()
    while file_port == port:
        file_port = free_port()
    with start(root, args.current, root / "environment", port, config(file_port, "development"), {
        "MEILI_HTTP_ADDR": f"127.0.0.1:{port}", "MEILI_ENV": "production", "MEILI_MASTER_KEY": key,
    }) as (_, ready):
        assert ready and api(port, "/indexes")[0] == 401 and api(port, "/version", key=key)[0] == 200
print("Pinned template, real ownership, authentication, persisted search and incompatible data verified.")
