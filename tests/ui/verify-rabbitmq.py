"""Exercise RabbitMQ through the registered AppKit window and a private durable queue."""
import argparse
import base64
from contextlib import ExitStack
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation


def owner(port):
    proc = subprocess.run(["/usr/sbin/lsof", "-a", "-tiTCP:" + str(port), "-sTCP:LISTEN"],
                          capture_output=True, text=True)
    return proc.stdout.strip()


def api(port, method, path, value=None):
    auth = base64.b64encode(b"guest:guest").decode()
    deadline = time.monotonic() + 12
    while True:
        conn = HTTPConnection("127.0.0.1", port, timeout=3)
        try:
            conn.request(method, "/api/" + path, json.dumps(value) if value else None,
                         headers={"Authorization": "Basic " + auth, "Content-Type": "application/json"})
            resp = conn.getresponse()
            data = resp.read()
            if 200 <= resp.status < 300:
                return json.loads(data) if data else None
            assert resp.status in (500, 503), (path, resp.status)
        except (ConnectionError, TimeoutError):
            pass
        finally:
            conn.close()
        if time.monotonic() > deadline:
            raise RuntimeError(f"RabbitMQ management unavailable for {path}")
        time.sleep(.15)


def save(text):
    return ('await app.waitFor("id:rabbitmq-config-editor")\n'
            'await app.paste("id:rabbitmq-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
            'await app.paste("id:rabbitmq-config-editor",{text:' + json.dumps(text) + '})\n'
            'await app.keyboard.press("mod+s")\nawait app.waitUntil(()=>app.texts().some(t=>t.startsWith("Saved")))\n'
            'await app.press("id:notice-close")\n')


def act(row, action, next_action):
    return (f'await app.waitFor("id:service-{action}-{row}",{{timeout:45000}})\n'
            f'await app.press("id:service-{action}-{row}")\n'
            f'await app.waitFor("id:service-{next_action}-{row}",{{timeout:45000}})\n'
            f'await app.waitUntil(()=>app.enabled("id:service-{next_action}-{row}"),{{timeout:45000}})\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rabbitmq", type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path)
    args = parser.parse_args()
    server = args.rabbitmq.resolve(strict=True)
    row = quote(str(server), safe="")
    if args.screenshots_dir:
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)

    def shot(name):
        if not args.screenshots_dir:
            return ""
        return '\nawait app.screenshot(' + json.dumps(str((args.screenshots_dir / name).resolve())) + ')\n'

    with tempfile.TemporaryDirectory(prefix="flyenv-rabbitmq-window-") as tmp:
        base = Path(tmp).resolve()
        home = base / "app"
        home.mkdir()
        show_node_navigation(home)
        visibility = home / "module-visibility.json"
        flags = json.loads(visibility.read_text())
        flags["showItem"].update({"rabbitmq": True, "node": False})
        visibility.write_text(json.dumps(flags))
        env = application_environment(base, base / "fnm", base / "nvm")
        env["PATH"] = os.pathsep.join([str(server.parent), env["PATH"]])
        with ExitStack() as held:
            sockets = [held.enter_context(socket.socket()) for _ in range(4)]
            for s in sockets:
                s.bind(("127.0.0.1", 0))
            epmd, amqp, dist, web = [s.getsockname()[1] for s in sockets]
        foreign = owner(4369)
        with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
            steps('await app.waitFor("id:nav-rabbitmq")\nawait app.press("id:nav-rabbitmq")\n'
                  'await app.waitFor("id:rabbitmq-tabs")\nawait app.press("id:tab-service")\n'
                  f'await app.waitFor("id:select-{row}",{{timeout:45000}})\nawait app.press("id:select-{row}")\n'
                  f'await app.waitUntil(()=>app.accessibility("id:select-{row}")?.selected===true)\n'
                  'await app.press("id:tab-config")\nawait app.waitFor("id:rabbitmq-config-editor")')
            [config] = [f for f in (home / "rabbitmq").glob("rabbitmq-[0-9]*.conf") if "-default" not in f.name]
            text = config.read_text().replace("=14369", f"={epmd}").replace("=25672", f"={dist}").replace(
                "=15672", f"={web}").replace("=5672", f"={amqp}")
            steps(save(text) + shot("rabbitmq-config.png") + 'await app.press("id:tab-service")\n'
                  + act(row, "start", "stop") + 'await app.waitFor("id:rabbitmq-management")\n' + shot("rabbitmq-service.png"))
            a = owner(amqp)
            assert a and a == owner(dist) == owner(web) and owner(epmd) != a and owner(epmd)
            overview = api(web, "GET", "overview")
            assert overview["node"] == "rabbit@localhost"
            queue = "queues/%2F/flyenv-native"
            api(web, "PUT", queue, {"durable": True, "arguments": {"x-queue-type": "classic"}})
            assert api(web, "POST", "exchanges/%2F/amq.default/publish",
                       {"properties": {"delivery_mode": 2}, "routing_key": "flyenv-native",
                        "payload": "native message", "payload_encoding": "string"})["routed"]
            steps('await app.press("id:tab-logs")\nawait app.waitFor("id:rabbitmq-error-log")\n' + shot("rabbitmq-log.png")
                  + 'await app.press("id:tab-versions")\nawait app.waitUntil(()=>app.texts().some(t=>t.includes("Homebrew")))\n'
                  + 'await app.press("id:tab-service")\n' + act(row, "stop", "start") + act(row, "start", "stop"))
            b = owner(amqp)
            assert b and b != a and b == owner(web) == owner(dist)
            payload = api(web, "POST", queue + "/get", {"count": 1, "ackmode": "ack_requeue_false", "encoding": "auto"})
            assert [m["payload"] for m in payload] == ["native message"]
            steps(act(row, "stop", "start"))
        assert all(not owner(port) for port in [epmd, amqp, dist, web]) and owner(4369) == foreign
        print(f"RabbitMQ {overview['rabbitmq_version']} private EPMD/AMQP/dist/management {epmd}/{amqp}/{dist}/{web}; "
              f"broker {a} -> {b}, durable payload restored, four ports released; system epmd {foreign!r} unchanged.")


if __name__ == "__main__":
    main()
