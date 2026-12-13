"""Run the original Temporal launch shapes with official macOS release binaries."""

import argparse
from contextlib import ExitStack, contextmanager
from dataclasses import dataclass
from http.client import HTTPConnection
import ipaddress
import json
from pathlib import Path
import re
import signal
import socket
import sqlite3
import subprocess
import sys
from tempfile import TemporaryDirectory
import time


TEMPLATES = Path(__file__).resolve().parents[2] / "docs/v1/evidence/macos/original/temporal"
LOOPBACK = "127.0.0.1"
WORKFLOW_TYPE = "FlyEnvTemporalProbe"
TASK_QUEUE = "flyenv-private-probe"


@dataclass(frozen=True)
class DevPorts:
    grpc: int
    http: int
    ui: int
    metrics: int


@dataclass(frozen=True)
class ServerPorts:
    grpc: int
    http: int
    ui: int
    matching: int
    history: int
    frontend_membership: int
    matching_membership: int
    history_membership: int
    worker_membership: int
    pprof: int


def private_ports(count):
    with ExitStack() as stack:
        sockets = [stack.enter_context(socket.socket()) for _ in range(count)]
        for listener in sockets:
            listener.bind((LOOPBACK, 0))
        return [listener.getsockname()[1] for listener in sockets]


def private_environment(home):
    return {
        "HOME": str(home),
        "TMPDIR": str(home),
        "XDG_CONFIG_HOME": str(home),
        "PATH": "/usr/bin:/bin",
        "LC_ALL": "C",
    }


def process_tail(path):
    with path.open("rb") as stream:
        stream.seek(max(0, path.stat().st_size - 4096))
        return stream.read().decode(errors="replace")


@contextmanager
def child(label, command, home, logs):
    stdout = logs / f"{label}.out.log"
    stderr = logs / f"{label}.err.log"
    with stdout.open("wb") as output, stderr.open("wb") as errors:
        process = subprocess.Popen(
            command, cwd=home, env=private_environment(home), stdin=subprocess.DEVNULL,
            stdout=output, stderr=errors, start_new_session=True,
        )
        try:
            yield process
        except Exception:
            print(f"{label} stdout tail:\n{process_tail(stdout)}", file=sys.stderr)
            print(f"{label} stderr tail:\n{process_tail(stderr)}", file=sys.stderr)
            raise
        finally:
            if process.poll() is None:
                process.send_signal(signal.SIGINT)
                try:
                    process.wait(timeout=20)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(timeout=5)
                    raise
            print(f"{label} process {process.pid} exited with {process.returncode}", flush=True)


def request(port, path):
    connection = HTTPConnection(LOOPBACK, port, timeout=3)
    try:
        connection.request("GET", path)
        with connection.getresponse() as response:
            if response.status != 200:
                raise OSError(f"GET {path} returned HTTP {response.status}")
            return response.headers.get_content_type(), response.read(1024 * 1024)
    finally:
        connection.close()


def listeners(process):
    result = subprocess.run(
        ["/usr/sbin/lsof", "-anP", "-p", str(process.pid), "-iTCP", "-sTCP:LISTEN", "-Fn"],
        text=True, capture_output=True, timeout=3,
    )
    if result.returncode not in (0, 1):
        raise RuntimeError(result.stderr.strip())
    endpoints = [line[1:] for line in result.stdout.splitlines() if line.startswith("n")]
    ports = set()
    for endpoint in endpoints:
        host, _, port = endpoint.rpartition(":")
        if host == "*" or not ipaddress.ip_address(host.strip("[]")).is_loopback:
            raise AssertionError(f"Process {process.pid} opened a non-loopback listener {endpoint}")
        ports.add(int(port))
    return ports


def wait(process, description, read, timeout=30):
    until = time.monotonic() + timeout
    last_error = None
    while time.monotonic() < until:
        if process.poll() is not None:
            raise RuntimeError(f"{description} process exited with {process.returncode}")
        try:
            return read()
        except (OSError, ValueError, subprocess.CalledProcessError, subprocess.TimeoutExpired) as error:
            last_error = error
        time.sleep(0.25)
    raise TimeoutError(f"{description}: {last_error}")


def call(cli, root, grpc, *args):
    result = subprocess.run(
        [cli, *args, "--address", f"{LOOPBACK}:{grpc}"],
        cwd=root, env=private_environment(root), capture_output=True, text=True, timeout=8,
    )
    if result.returncode:
        print(result.stderr.strip(), file=sys.stderr)
        result.check_returncode()
    return result.stdout


def workflow_history(cli, root, grpc, workflow_id):
    result = json.loads(call(cli, root, grpc, "workflow", "show", "--workflow-id", workflow_id, "--output", "json"))
    events = result["events"]
    started = events[0]["workflowExecutionStartedEventAttributes"]
    assert started["workflowType"]["name"] == WORKFLOW_TYPE
    assert started["taskQueue"]["name"] == TASK_QUEUE
    return events


def verify_ui(process, port, label):
    def check():
        media, body = request(port, "/")
        assert media == "text/html" and b"<html" in body.lower(), (media, body[:100])
        assert b"/_app/" in body or b"sveltekit" in body.lower(), body[:120]
        media, body = request(port, "/api/v1/namespaces/default")
        assert media == "application/json", media
        namespace = json.loads(body)["namespaceInfo"]["name"]
        assert namespace == "default", namespace

    wait(process, label, check)
    print(f"{label} HTTP 200 browser HTML and JSON namespace default on loopback port {port}", flush=True)


def verify_listeners(process, expected, label):
    def ready():
        actual = listeners(process)
        if not expected <= actual:
            raise OSError(f"waiting for {sorted(expected - actual)}, found {sorted(actual)}")
        return actual

    actual = wait(process, label, ready)
    print(f"{label} pid {process.pid} loopback TCP {sorted(actual)}", flush=True)
    return actual


def verify_closed(ports):
    for port in ports:
        with socket.socket() as probe:
            probe.settimeout(0.2)
            assert probe.connect_ex((LOOPBACK, port)) != 0, f"Port still open: {port}"


def verify_database(path):
    assert path.is_file() and path.stat().st_size > 0, path
    with sqlite3.connect(path.as_uri() + "?mode=ro", uri=True) as db:
        assert db.execute("PRAGMA quick_check").fetchone() == ("ok",), path


def cli_config(path, ports):
    text = (TEMPLATES / "temporal-cli.conf").read_text()
    settings = {
        "port": ports.grpc,
        "http-port": ports.http,
        "ui-port": ports.ui,
        "db-filename": path,
    }
    for key, value in settings.items():
        text, replacements = re.subn(rf"(?m)^{key}=.*$", lambda _: f"{key}={value}", text)
        assert replacements == 1, key
    # start-dev otherwise picks this loopback metrics port internally.
    return text + f"metrics-port={ports.metrics}\n"


def cli_arguments(config):
    args = []
    for raw in config.splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        key, delimiter, value = line.partition("=")
        if delimiter and key.strip() and value.strip():
            args.append(f"--{key.strip()}={value.strip()}")
    return args


def server_config(data, ports):
    original = (TEMPLATES / "temporal-server.yaml").read_text()
    keys = {
        7233: ports.grpc, 7243: ports.http, 7234: ports.history, 7235: ports.matching,
        6933: ports.frontend_membership, 6935: ports.matching_membership,
        6934: ports.history_membership, 6939: ports.worker_membership, 7936: ports.pprof,
    }
    text = re.sub(r"(?<!\d)(7233|7243|7234|7235|6933|6935|6934|6939|7936)(?!\d)",
                  lambda match: str(keys[int(match[0])]), original)
    for name in ("default.db", "visibility.db"):
        text, replacements = re.subn(
            rf'(?m)^        databaseName: "[^"]+/{re.escape(name)}"$',
            lambda _: "        databaseName: " + json.dumps(str(data / name)),
            text,
        )
        assert replacements == 1, name
    # The original worker can auto-select a non-loopback interface. Bind it
    # explicitly for this probe and verify the resulting socket with lsof.
    worker = "  worker:\n    rpc:\n"
    assert text.count(worker) == 1
    return text.replace(worker, worker + "      bindOnLocalHost: true\n")


def ui_config(ports):
    original = (TEMPLATES / "temporal-ui.yaml").read_text()
    return original.replace(":7233", f":{ports.grpc}").replace(":8233", f":{ports.ui}").replace(
        "port: 8233", f"port: {ports.ui}",
    )


def start_workflow(cli, home, grpc, workflow_id):
    call(cli, home, grpc, "workflow", "start", "--type", WORKFLOW_TYPE,
         "--task-queue", TASK_QUEUE, "--workflow-id", workflow_id)
    before = workflow_history(cli, home, grpc, workflow_id)
    assert before, workflow_id
    return before


def verify(cli, server, ui, home, logs):
    ports = private_ports(14)
    dev = DevPorts(*ports[:4])
    standalone = ServerPorts(*ports[4:])
    dev_root = home / "dev"
    server_root = home / "server"
    for root in (dev_root, server_root):
        (root / "data").mkdir(parents=True)
    cfg = server_root / "config"
    cfg.mkdir()
    dev_db = dev_root / "data" / "dev.db"
    dev_conf = cli_config(dev_db, dev)
    dev_path = dev_root / "development.conf"
    dev_path.write_text(dev_conf)
    server_yaml = cfg / "temporal-v1.32.3.yaml"
    server_yaml.write_text(server_config(server_root / "data", standalone))
    (cfg / "temporal-ui.yaml").write_text(ui_config(standalone))
    dev_cmd = [cli, "server", "start-dev", *cli_arguments(dev_path.read_text())]
    server_cmd = [server, "--config-file", server_yaml, "start"]
    ui_cmd = [ui, "-r", server_root, "-c", "config", "-e", "temporal-ui", "start"]
    dev_id, server_id = "flyenv-dev-reopen", "flyenv-standalone-reopen"
    expected_server = set(vars(standalone).values()) - {standalone.ui}
    with child("cli-initial", dev_cmd, dev_root, logs) as dev_proc:
        dev_ports = verify_listeners(dev_proc, set(vars(dev).values()), "CLI")
        wait(dev_proc, "CLI default namespace", lambda: call(
            cli, dev_root, dev.grpc, "operator", "namespace", "describe", "--namespace", "default",
        ))
        verify_ui(dev_proc, dev.ui, "CLI integrated UI")
        dev_before = start_workflow(cli, dev_root, dev.grpc, dev_id)
        with child("server-initial", server_cmd, server_root, logs) as server_proc:
            server_ports = verify_listeners(server_proc, expected_server, "Standalone Server")
            wait(server_proc, "standalone default namespace creation", lambda: call(
                cli, server_root, standalone.grpc, "operator", "namespace", "create", "--namespace", "default",
            ))
            with child("ui-initial", ui_cmd, server_root, logs) as ui_proc:
                verify_listeners(ui_proc, {standalone.ui}, "Standalone UI")
                verify_ui(ui_proc, standalone.ui, "Standalone UI")
                server_before = start_workflow(cli, server_root, standalone.grpc, server_id)
                assert len(workflow_history(cli, dev_root, dev.grpc, dev_id)) >= len(dev_before)
                print("Both Temporal services responded independently over disjoint loopback ports.", flush=True)
    verify_closed(dev_ports | server_ports | {standalone.ui})

    verify_database(dev_db)
    for name in ("default.db", "visibility.db"):
        verify_database(server_root / "data" / name)
    with child("cli-reopen", dev_cmd, dev_root, logs) as dev_proc:
        dev_ports = verify_listeners(dev_proc, set(vars(dev).values()), "CLI reopened")
        after = wait(dev_proc, "CLI workflow history", lambda: workflow_history(cli, dev_root, dev.grpc, dev_id))
        assert after[0] == dev_before[0]
    verify_closed(dev_ports)
    with child("server-reopen", server_cmd, server_root, logs) as server_proc:
        server_ports = verify_listeners(server_proc, expected_server, "Server reopened")
        with child("ui-reopen", ui_cmd, server_root, logs) as ui_proc:
            verify_listeners(ui_proc, {standalone.ui}, "Standalone UI reopened")
            verify_ui(ui_proc, standalone.ui, "Standalone UI reopened")
            after = wait(server_proc, "Standalone workflow history", lambda: workflow_history(
                cli, server_root, standalone.grpc, server_id,
            ))
            assert after[0] == server_before[0]
    verify_closed(server_ports | {standalone.ui})
    print("Verified both persisted SQLite workflow histories after a real process restart.", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True)
    parser.add_argument("--server", type=Path, required=True)
    parser.add_argument("--ui", type=Path, required=True)
    parser.add_argument("--logs-dir", type=Path, required=True)
    options = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("This upstream proof checks owned listening sockets on macOS.")
    binaries = [path.resolve(strict=True) for path in (options.cli, options.server, options.ui)]
    if any(not path.is_file() for path in binaries):
        parser.error("Pass the three previously verified official executables.")
    logs = options.logs_dir.resolve()
    logs.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-temporal-upstream-") as directory:
        verify(*binaries, Path(directory).resolve(), logs)
