"""Exercise the fixed FlyEnv Mailpit template with existing binaries and loopback mail only."""

import argparse
from contextlib import contextmanager
from email.message import EmailMessage
from http.client import HTTPConnection
import json
from pathlib import Path
import re
import smtplib
import socket
import subprocess
import tempfile
import time

REV = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"


def ports(count):
    sockets = []
    try:
        for _ in range(count):
            listener = socket.socket()
            listener.bind(("127.0.0.1", 0))
            sockets.append(listener)
        return [s.getsockname()[1] for s in sockets]
    finally:
        for s in sockets:
            s.close()


def fetch(port, path):
    conn = HTTPConnection("127.0.0.1", port, timeout=1)
    try:
        conn.request("GET", path)
        response = conn.getresponse()
        assert response.status == 200, (path, response.status)
        return response.read()
    finally:
        conn.close()


def listening(port):
    with socket.socket() as client:
        client.settimeout(.2)
        return client.connect_ex(("127.0.0.1", port)) == 0


def fields(template):
    # The upstream fork trims each active MP_ line, keeps all text after the
    # first equals and applies later assignments last. It does no shell expansion.
    return dict(line.strip().split("=", 1) for line in template.splitlines()
                if line.strip().startswith("MP_") and "=" in line)


@contextmanager
def session(binary, folder, env, ui, smtp):
    with (folder/"startup-out.log").open("ab") as out, (folder/"startup-error.log").open("ab") as err:
        child = subprocess.Popen([binary], cwd=folder, stdin=subprocess.DEVNULL, stdout=out, stderr=err, env=env)
        try:
            for _ in range(100):
                assert child.poll() is None, (child.returncode, (folder/"mailpit.log").read_text())
                try:
                    fetch(ui, "/readyz")
                    with smtplib.SMTP("127.0.0.1", smtp, timeout=1) as client:
                        assert client.ehlo()[0] == 250
                    break
                except OSError:
                    time.sleep(.05)
            else:
                raise AssertionError("HTTP and SMTP did not become ready")
            yield child.pid
        finally:
            child.terminate()
            try:
                child.wait(timeout=8)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait()
                raise
    assert child.returncode == 0
    assert not listening(ui) and not listening(smtp)


def verify(template, binaries):
    with tempfile.TemporaryDirectory(prefix="flyenv-mailpit-parity-") as temp:
        folder = Path(temp).resolve()
        ui, smtp, pop3 = ports(3)
        db = folder/"mailpit.sqlite"
        log = folder/"mailpit.log"
        env = fields(template.replace("##LOG_FILE##", str(log)))
        env.update(HOME=str(folder), TMPDIR=str(folder), PATH="/usr/bin:/bin", LC_ALL="C",
                   MP_UI_BIND_ADDR=f"127.0.0.1:{ui}", MP_SMTP_BIND_ADDR=f"127.0.0.1:{smtp}",
                   MP_POP3_BIND_ADDR=f"127.0.0.1:{pop3}", MP_SMTP_DISABLE_RDNS="true",
                   MP_BLOCK_REMOTE_CSS_AND_FONTS="true", MP_DISABLE_VERSION_CHECK="true",
                   MP_DATABASE=str(db), MP_LABEL="isolated=fixture")
        previous = []
        for i, binary in enumerate(binaries):
            output = subprocess.check_output([binary, "version", "--no-release-check"], cwd=folder, env=env, text=True, timeout=5)
            version = re.search(r"\bv([\d.]+) ",output)[1]
            with session(binary, folder, env, ui, smtp) as pid:
                assert b"mailpit" in fetch(ui, "/").lower()
                assert not listening(pop3), "POP3 enabled without a configured auth file"
                messages = lambda: json.loads(fetch(ui, "/api/v1/messages"))["messages"]
                assert [item["ID"] for item in messages()] == list(reversed(previous))
                subject = f"Local fixture {version}"
                marker = f"private-body-{i}"
                mail = EmailMessage()
                mail["From"] = "sender@fixture.invalid"
                mail["To"] = "recipient@fixture.invalid"
                mail["Subject"] = subject
                mail.set_content(marker)
                with smtplib.SMTP("127.0.0.1", smtp, timeout=3) as client:
                    assert client.send_message(mail) == {}
                for _ in range(40):
                    items = messages()
                    if items and items[0]["Subject"] == subject:
                        break
                    time.sleep(.05)
                assert len(items) == len(previous) + 1 and items[0]["Subject"] == subject, items
                identity = items[0]["ID"]
                detail = json.loads(fetch(ui, "/api/v1/message/" + identity))
                assert marker in detail["Text"]
                assert detail["To"][0]["Address"] == "recipient@fixture.invalid"
                previous.append(identity)
            assert db.is_file() and log.is_file() and str(ui) in log.read_text()
            print(f"{version}: pid {pid}, Web UI {ui}, SMTP {smtp}, POP3 disabled, {len(previous)} stored, body verified, exit 0")
            for setting in ("MP_UI_BIND_ADDR", "MP_SMTP_BIND_ADDR"):
                with socket.socket() as occupied:
                    occupied.bind(("127.0.0.1", 0))
                    occupied.listen()
                    addr = occupied.getsockname()[1]
                    result = subprocess.run([binary], cwd=folder, env={**env, setting: f"127.0.0.1:{addr}"},
                                            stdin=subprocess.DEVNULL, capture_output=True, timeout=6)
                    assert result.returncode != 0, (setting, result.returncode)
                    assert not listening(ui) and not listening(smtp)
                    print(f"{version}: occupied {setting} exited {result.returncode}")
        # The original default omits MP_DATABASE. Restart with both listeners
        # intact must expose an empty temporary inbox while the chosen DB survives.
        ephemeral = {k:v for k,v in env.items() if k != "MP_DATABASE"}
        with session(binaries[-1], folder, ephemeral, ui, smtp):
            assert json.loads(fetch(ui, "/api/v1/messages"))["total"] == 0
            message = EmailMessage()
            message["From"] = "sender@fixture.invalid"
            message["To"] = "recipient@fixture.invalid"
            message["Subject"] = "Ephemeral fixture"
            message.set_content("this capture belongs only to the temporary inbox")
            with smtplib.SMTP("127.0.0.1", smtp, timeout=3) as client:
                assert client.send_message(message) == {}
            assert json.loads(fetch(ui, "/api/v1/messages"))["total"] == 1
        with session(binaries[-1], folder, ephemeral, ui, smtp):
            assert json.loads(fetch(ui, "/api/v1/messages"))["total"] == 0
        with session(binaries[-1], folder, env, ui, smtp):
            assert [item["ID"] for item in json.loads(fetch(ui, "/api/v1/messages"))["messages"]] == list(reversed(previous))
        print("Default ephemeral message disappeared on restart; selected SQLite inbox reopened with the same two IDs.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", type=Path, required=True)
    parser.add_argument("mailpit", type=Path, nargs=2)
    args = parser.parse_args()
    tmpl = subprocess.check_output(["git", "-C", args.original, "show",
                                    f"{REV}:static/tmpl/macOS/mailpit.conf"], text=True)
    verify(tmpl, [p.resolve(strict=True) for p in args.mailpit])
