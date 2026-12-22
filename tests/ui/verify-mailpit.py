"""Verify local SMTP capture and both real Mailpit executables in the native application."""
import argparse
from email.message import EmailMessage
from http.client import HTTPConnection
import json
from pathlib import Path
import smtplib
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from mailpit_window import enter, frozen
from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--mailpit", nargs=2, type=Path, required=True)
parser.add_argument("--screenshots-dir", type=Path)
parser.add_argument("--persistent-only", action="store_true")
args = parser.parse_args()
bins = [p.resolve(strict=True) for p in args.mailpit]
rows = [quote(str(p), safe="") for p in bins]
if args.screenshots_dir:
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)


def shot(filename):
    return "" if not args.screenshots_dir else '\nawait app.screenshot(' + json.dumps(str((args.screenshots_dir/filename).resolve())) + ')'


def receive(port):
    with smtplib.SMTP("127.0.0.1", port, timeout=4) as client:
        msg = EmailMessage()
        msg["From"] = "sender@fixture.invalid"
        msg["To"] = "receiver@fixture.invalid"
        msg["Subject"] = "Native local fixture"
        msg.set_content("Local Mailpit test message")
        assert client.send_message(msg) == {}


def get(port, suffix):
    client = HTTPConnection("127.0.0.1", port, timeout=3)
    try:
        client.request("GET", "/capture/" + suffix)
        res = client.getresponse()
        assert res.status == 200
        return res.read()
    finally:
        client.close()


def pid(port):
    result = subprocess.check_output(["/usr/sbin/lsof", "-a", "-tiTCP:" + str(port), "-sTCP:LISTEN"], text=True)
    return int(result.strip())


def save(contents):
    return ('await app.waitFor("id:mailpit-config-editor")\n'
            'await app.paste("id:mailpit-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
            'await app.paste("id:mailpit-config-editor",{text:' + json.dumps(contents) + '})\n'
            'await app.keyboard.press("mod+s")\nawait app.waitUntil(()=>app.texts().some(v=>v.startsWith("Saved")))\n'
            'await app.press("id:notice-close")\n')


def act(i, start):
    action, terminal = ("start", "stop") if start else ("stop", "start")
    return (f'await app.waitFor("id:service-{action}-{rows[i]}",{{timeout:30000}})\n'
            f'await app.press("id:service-{action}-{rows[i]}")\n'
            f'await app.waitFor("id:service-{terminal}-{rows[i]}",{{timeout:30000}})\n'
            f'await app.waitUntil(()=>app.enabled("id:service-{terminal}-{rows[i]}"),{{timeout:30000}})\n')


with tempfile.TemporaryDirectory(prefix="flyenv-mailpit-window-") as temp:
    base = Path(temp).resolve()
    home = base/"app"
    home.mkdir()
    show_node_navigation(home)
    visibility = home/"module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update({"mailpit": True, "node": False})
    visibility.write_text(json.dumps(flags))
    env = application_environment(base, base/"fnm", base/"nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base))
    owner = home / "mailpit"
    owner.mkdir()
    (owner / "initialized").touch()
    (owner / "preferences.json").write_text(json.dumps(dict(selected="", notes={}, dirs=[str(p.parent) for p in bins])))
    with socket.socket() as web, socket.socket() as mail:
        web.bind(("127.0.0.1",0))
        mail.bind(("127.0.0.1",0))
        ui, smtp = web.getsockname()[1], mail.getsockname()[1]
    messages = lambda: json.loads(get(ui, "api/v1/messages"))["messages"]
    with live_window("App.tsx", home, env=env, startup_timeout=900, reject_log=frozen) as steps:
        steps(enter + f'await app.waitFor("id:select-{rows[1]}",{{timeout:15000}})\n'
              + shot("first.png"))
        assert json.loads((owner / "preferences.json").read_text())["selected"] == str(bins[1])
        steps(f'await app.waitUntil(()=>app.accessibility("id:select-{rows[1]}")?.selected===true,{{timeout:30000}})\n'
              + f'\nawait app.waitFor("id:select-{rows[0]}")\nawait app.press("id:select-{rows[0]}")\n'
              f'await app.waitUntil(()=>app.accessibility("id:select-{rows[0]}")?.selected===true)\n'
              'await app.press("id:tab-config")\nawait app.waitFor("id:mailpit-config-editor")')
        config = home/"mailpit/mailpit.conf"
        text = config.read_text().replace("0.0.0.0:", "127.0.0.1:").replace(":8025", f":{ui}").replace(":1025", f":{smtp}").replace("MP_WEBROOT=/","MP_WEBROOT=/capture/")
        steps(save(text) + 'await app.press("id:config-check")\n'
              'await app.waitUntil(()=>app.texts().some(v=>v.includes("Configuration check passed")))\n'
              'await app.press("id:notice-close")\nawait app.press("id:tab-service")\n' + act(0, True)
              + 'await app.waitFor("id:mailpit-open-inbox")\n' + shot("mailpit-service.png"))
        a = pid(ui)
        assert a == pid(smtp) and b"mailpit" in get(ui, "").lower()
        if not args.persistent_only:
            receive(smtp)
            assert messages()[0]["Subject"] == "Native local fixture"
            steps(act(0, False) + act(0, True))
            assert not messages()
        steps('await app.press("id:tab-config")\n' + save(text + '\nMP_DATABASE=data/inbox.sqlite\n') + shot("mailpit-config.png"))
        deadline = time.monotonic()+15
        while time.monotonic() < deadline:
            if (owner/"data/inbox.sqlite").is_file():
                try:
                    restarted = pid(ui)
                    if restarted != a and pid(smtp) == restarted and get(ui, "readyz") is not None:
                        break
                except (OSError, subprocess.CalledProcessError):
                    pass
            time.sleep(.1)
        else:
            raise TimeoutError("Saved SQLite and both listeners did not become ready")
        print("Saved restart", restarted, flush=True)
        receive(smtp)
        message = messages()[0]["ID"]
        assert "Local Mailpit test message" in json.loads(get(ui, "api/v1/message/" + message))["Text"]
        steps('await app.press("id:tab-service")\n' + act(1,True)
              + 'await app.waitFor("id:mailpit-open-inbox")\nawait app.press("id:tab-logs")\n'
                'await app.waitFor("id:mailpit-log")\nawait app.waitUntil(()=>app.enabled("id:log-clear"))\n'
                'await app.keyboard.press("mod+f")\nawait app.waitFor("id:log-search")\n'
              + f'await app.paste("id:log-search",{{text:"{ui}"}})\n'
                'await app.keyboard.press("enter")\nawait app.press("id:log-tools-close")\n'
              + f'await app.waitUntil(()=>app.texts().join("").includes("{ui}"))' + shot("mailpit-log.png"))
        b = pid(ui)
        assert b not in (a, restarted) and b == pid(smtp) and messages()[0]["ID"] == message
        steps('await app.press("id:tab-service")\n' + act(1,False))
    with live_window("App.tsx", home, env=env, startup_timeout=900, reject_log=frozen) as steps:
        steps(enter + f'await app.waitFor("id:select-{rows[1]}")\n'
              f'await app.waitUntil(()=>app.accessibility("id:select-{rows[1]}")?.selected===true)\n' + act(1, True))
        c = pid(ui)
        assert c == pid(smtp) and c != b and messages()[0]["ID"]==message
        steps(act(1,False))
    for port in (ui, smtp):
        with socket.socket() as check:
            assert check.connect_ex(("127.0.0.1",port)) != 0
    print(f"Mailpit Web http://127.0.0.1:{ui}/capture/, SMTP {smtp}, exact owners {a}, {b}, {c}; local SMTP body and persistent inbox verified.")
