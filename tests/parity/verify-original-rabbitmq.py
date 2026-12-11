"""Run an installed macOS RabbitMQ release twice with private EPMD and storage."""
import argparse
import base64
from contextlib import ExitStack, contextmanager
import http.client
import json
import os
from pathlib import Path
import secrets
import shutil
import signal
import socket
import subprocess
import tempfile
import time


@contextmanager
def process(argv, root, env, log):
    with (root / log).open("ab") as out:
        child = subprocess.Popen(argv, cwd=root, env=env, stdin=subprocess.DEVNULL,
                                 stdout=out, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            yield child
        finally:
            if child.poll() is None:
                os.killpg(child.pid, signal.SIGTERM)
                try:
                    child.wait(timeout=20)
                except subprocess.TimeoutExpired:
                    os.killpg(child.pid, signal.SIGKILL)
                    child.wait(timeout=10)


def ports():
    with ExitStack() as stack:
        listeners = [stack.enter_context(socket.socket()) for _ in range(4)]
        for listener in listeners:
            listener.bind(("127.0.0.1", 0))
        return [listener.getsockname()[1] for listener in listeners]


def listeners(pid):
    result = subprocess.run(["/usr/sbin/lsof", "-nP", "-a", "-p", str(pid), "-iTCP",
                             "-sTCP:LISTEN", "-Fn"], capture_output=True, text=True)
    return {line[1:] for line in result.stdout.splitlines() if line.startswith("n")}


def api(port, password, method, path, body=None, *, starting=False):
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=4)
    auth = base64.b64encode(f"fixture:{password}".encode()).decode()
    try:
        conn.request(method, "/api/" + path, headers={"Authorization": "Basic " + auth,
                     "Content-Type": "application/json"}, body=json.dumps(body) if body else None)
        response = conn.getresponse()
        if starting and response.status in (500, 503):
            return None
        assert 200 <= response.status < 300, (method, path, response.status)
        data = response.read()
        return json.loads(data) if data else None
    finally:
        conn.close()


def wait(child, ready, label):
    deadline = time.monotonic() + 55
    while time.monotonic() < deadline:
        if child.poll() is not None:
            raise RuntimeError(f"{label} exited with {child.returncode}")
        try:
            result = ready()
            if result:
                return result
        except (ConnectionError, FileNotFoundError, http.client.HTTPException, socket.timeout):
            pass
        time.sleep(.15)
    raise TimeoutError(label)


def exercise(original, broker, erl, root):
    epmd_port, amqp, dist, management = ports()
    home = root / "home"
    token = secrets.token_hex(8)
    name = f"flyenv_{token}@localhost"
    password = secrets.token_hex(24)
    for sub in ("home", "tmp", "config", "expanded", "rabbitmq"):
        (root / sub).mkdir(mode=0o700)
    cookie = home / ".erlang.cookie"
    cookie.write_text(secrets.token_hex(24))
    cookie.chmod(0o400)
    conf = root / "config/rabbitmq.conf"
    conf.write_text(f"""listeners.tcp.1 = 127.0.0.1:{amqp}
distribution.listener.interface = 127.0.0.1
distribution.listener.port_range.min = {dist}
distribution.listener.port_range.max = {dist}
management.tcp.ip = 127.0.0.1
management.tcp.port = {management}
default_user = fixture
default_pass = {password}
disk_free_limit.absolute = 16MB
raft.wal_max_size_bytes = 2097152
quorum_queue.wal_max_size_bytes = 2097152
""")
    conf.chmod(0o600)
    env_file = root / "probe-env.conf"
    env_file.touch()
    env = {"PATH": f"{erl}:{broker.parent}:/usr/bin:/bin", "HOME": str(home),
           "LANG": "en_US.UTF-8", "TMPDIR": str(root / "tmp"), "ERL_EPMD_ADDRESS": "127.0.0.1",
           "ERL_EPMD_PORT": str(epmd_port), "ERL_CRASH_DUMP": str(root / "tmp/crash.dump"),
           "ERL_CRASH_DUMP_SECONDS": "0", "RABBITMQ_CONF_ENV_FILE": str(env_file),
           "RABBITMQ_CONFIG_FILE": str(conf), "RABBITMQ_ADVANCED_CONFIG_FILE": str(root / "config/advanced.config"),
           "RABBITMQ_DIST_PORT": str(dist),
           "RABBITMQ_PLUGINS_EXPAND_DIR": str(root / "expanded"), "RABBITMQ_CTL_ERL_ARGS": "+S 1:1 +A 1",
           "RABBITMQ_SERVER_ADDITIONAL_ERL_ARGS": "+S 2:2 +A 2", "RABBITMQ_NODE_PORT": str(amqp)}
    epmd_args = [erl / "epmd", "-address", "127.0.0.1", "-port", str(epmd_port)]
    with process(epmd_args, root, env, "epmd.log") as epmd:
        bound = wait(epmd, lambda: listeners(epmd.pid), "private epmd")
        assert f"127.0.0.1:{epmd_port}" in bound and all(
            host in {f"127.0.0.1:{epmd_port}", f"[::1]:{epmd_port}"} for host in bound), bound
        version = subprocess.check_output([broker.parent / "rabbitmqctl", "version"],
                                          cwd=root, env=env, text=True, timeout=25).strip()
        original_env = {**os.environ, "HOME": str(home), "TMPDIR": str(root / "tmp")}
        script = Path(__file__).with_name("original-rabbitmq-config.mjs").resolve()
        subprocess.run([original / "node_modules/.bin/tsx", "--tsconfig", original / "tsconfig.json",
                        script, original, root, broker, version], env=original_env, cwd=original,
                       check=True, timeout=30)
        major = version.split(".")[0]
        layout = root / "rabbitmq"
        env_file = layout / f"rabbitmq-{major}.conf"
        env_file.write_text(env_file.read_text().replace("NODENAME=rabbit@localhost", f"NODENAME={name}"))
        pidfile = layout / f"mnesia-{major}" / (name + ".pid")
        env["RABBITMQ_CONF_ENV_FILE"] = str(env_file)
        env["RABBITMQ_PID_FILE"] = str(pidfile)
        pids = []
        for iteration in range(2):
            with process([broker], root, env, "launcher.log") as child:
                def ready():
                    if not pidfile.exists():
                        return None
                    pid = int(pidfile.read_text().strip())
                    if os.getpgid(pid) != child.pid:
                        raise RuntimeError("PID file does not belong to this launch")
                    addrs = listeners(pid)
                    if f"127.0.0.1:{management}" not in addrs:
                        return None
                    assert addrs == {f"127.0.0.1:{port}" for port in (amqp, dist, management)}, addrs
                    overview = api(management, password, "GET", "overview", starting=True)
                    if overview is None:
                        return None
                    assert overview["node"] == name and overview["rabbitmq_version"] == version
                    return pid

                pid = wait(child, ready, "RabbitMQ")
                pids.append(pid)
                with socket.create_connection(("127.0.0.1", amqp), timeout=4) as stream:
                    stream.sendall(b"AMQP\x00\x00\x09\x01")
                    assert stream.recv(1) == b"\x01"
                queue = "queues/%2F/flyenv-proof"
                if iteration == 0:
                    api(management, password, "PUT", queue, {"durable": True, "arguments": {"x-queue-type": "classic"}})
                    sent = api(management, password, "POST", "exchanges/%2F/amq.default/publish",
                               {"properties": {"delivery_mode": 2}, "routing_key": "flyenv-proof",
                                "payload": token, "payload_encoding": "string"})
                    assert sent["routed"]
                else:
                    assert api(management, password, "GET", queue)["durable"]
                    received = api(management, password, "POST", queue + "/get",
                                   {"count": 1, "ackmode": "ack_requeue_false", "encoding": "auto"})
                    assert [row["payload"] for row in received] == [token]
                stop = subprocess.run([broker.parent / "rabbitmqctl", "-n", name, "shutdown"],
                                      cwd=root, env=env, capture_output=True, timeout=30)
                assert stop.returncode == 0, f"node shutdown failed with {stop.returncode}"
                assert child.wait(timeout=20) == 0
                assert not listeners(pid) and epmd.poll() is None
        assert pids[0] != pids[1]
        assert (layout / f"log-{major}" / (name + ".log")).stat().st_size > 0
        print(f"RabbitMQ {version} PIDs {pids}, private epmd {epmd_port}, AMQP {amqp}, "
              f"distribution {dist}, management {management}; durable message restored.")
    assert not listeners(epmd.pid)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", type=Path, required=True)
    parser.add_argument("--server", type=Path, required=True)
    parser.add_argument("--erl-bin", type=Path, required=True)
    args = parser.parse_args()
    if not Path("/usr/sbin/lsof").is_file():
        raise SystemExit("macOS lsof required")
    with tempfile.TemporaryDirectory(prefix="flyenv-rabbitmq-proof-") as directory:
        root = Path(directory).resolve()
        if shutil.disk_usage(root).free < 64 * 1024 * 1024:
            raise SystemExit("at least 64 MiB of scratch space is required")
        exercise(args.original.resolve(strict=True), args.server.resolve(strict=True), args.erl_bin.resolve(strict=True), root)
