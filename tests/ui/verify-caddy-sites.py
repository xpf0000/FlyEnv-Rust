"""Open one normal Site window and start both owners with actual loopback vhosts."""
import argparse
from contextlib import ExitStack
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import socket
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--caddy", type=Path, required=True)
parser.add_argument("--frankenphp", type=Path, required=True)
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()
bins = {"caddy": args.caddy.resolve(strict=True), "frankenphp": args.frankenphp.resolve(strict=True)}


def click(id):
    return f'await app.press("id:{id}")\n'


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:30000}})\n'


def fill(id, value):
    return f'await app.clear("id:{id}")\nawait app.paste("id:{id}",{{text:{json.dumps(str(value))}}})\n'


def shot(name):
    if not args.screenshots_dir:
        return ""
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    return f'await app.screenshot({json.dumps(str((args.screenshots_dir / name).resolve()))})\n'


def response(port, path):
    connection = HTTPConnection("127.0.0.1", port, timeout=5)
    try:
        connection.request("GET", path, headers={"Host": "chosen.test"})
        answer = connection.getresponse()
        return answer.status, answer.read().decode()
    finally:
        connection.close()


with tempfile.TemporaryDirectory(prefix="flyenv-caddy-site-native-") as temp, ExitStack() as stack:
    base = Path(temp).resolve()
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    flags_path = home / "module-visibility.json"
    flags = json.loads(flags_path.read_text())
    flags["showItem"].update({"hosts": True, "caddy": True, "frankenphp": True, "node": False, "mongodb": False})
    flags_path.write_text(json.dumps(flags))
    env = application_environment(base, base / "fnm", base / "nvm")
    env["PATH"] = os.pathsep.join([*(str(bin.parent) for bin in bins.values()), env["PATH"]])
    project = base / "same local documents"
    project.mkdir()
    (project / "index.html").write_text("site fixture")
    (project / "example.php").write_text("<?php echo PHP_SAPI;")
    held = [stack.enter_context(socket.socket()) for _ in range(5)]
    for reservation in held:
        reservation.bind(("127.0.0.1", 0))
    nginx, caddy, frankenphp, caddy_home, franken_home = [reservation.getsockname()[1] for reservation in held]
    for reservation in held:
        reservation.close()

    foreign = stack.enter_context(socket.socket())
    foreign.bind(("127.0.0.1", 0))
    foreign.listen()
    foreign.setblocking(False)
    foreign_port = foreign.getsockname()[1]

    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(
            wait("nav-hosts") + click("nav-hosts") + wait("site-add") + click("site-add") +
            wait("site-name") + fill("site-name", "chosen.test") + fill("site-root", project) +
            fill("site-http-port", nginx) + click("site-extra-web") +
            fill("site-caddy-http-port", caddy) + fill("site-frankenphp-http-port", frankenphp) +
            shot("caddy-frankenphp-site-edit.png") + click("site-save") +
            'await app.waitFor("text:chosen.test")\n'
        )
        saved = json.loads((home / "hosts" / "host.json").read_text())[0]
        identity = saved["id"]
        assert saved["port"]["caddy"] == caddy
        assert saved["port"]["frankenphp"] == frankenphp
        for module, default_port, local_port in [("caddy", 8180, caddy_home), ("frankenphp", 8181, franken_home)]:
            row = quote(str(bins[module]), safe="")
            steps(
                click(f"nav-{module}") + wait(f"{module}-tabs") + click("tab-service") +
                wait(f"select-{row}") + click(f"select-{row}") +
                f'await app.waitUntil(()=>app.accessibility("id:select-{row}")?.selected===true)\n' +
                click("tab-config") + wait(f"{module}-config-editor")
            )
            editor = f"{module}-config-editor"
            new_config = (home / module / "Caddyfile.default").read_text().replace(f":{default_port}", f":{local_port}")
            steps(
                f'await app.paste("id:{editor}",{{text:" "}})\nawait app.keyboard.press("mod+a")\n'
                f'await app.paste("id:{editor}",{{text:{json.dumps(new_config)}}})\n'
                'await app.keyboard.press("mod+s")\nawait app.waitUntil(()=>app.texts().some(v=>v.startsWith("Saved")))\n' +
                click("notice-close") + click("tab-service") + click(f"service-start-{row}") + wait(f"service-stop-{row}") +
                f'await app.waitUntil(()=>app.enabled("id:service-stop-{row}"),{{timeout:30000}})\n'
            )
        assert response(caddy, "/") == (200, "site fixture")
        assert response(caddy, "/example.php")[0] == 404
        assert response(frankenphp, "/example.php") == (200, "frankenphp")
        steps(
            click("nav-hosts") + wait(f"site-caddy-http-{identity}") + wait(f"site-frankenphp-http-{identity}") +
            f'await app.waitUntil(()=>app.enabled("id:site-caddy-http-{identity}") && app.enabled("id:site-frankenphp-http-{identity}"))\n' +
            shot("caddy-frankenphp-site-running.png")
        )
        caddy_link = f"site-caddy-http-{identity}"
        franken_link = f"site-frankenphp-http-{identity}"
        steps(
            click(f"site-edit-{identity}") + wait("site-caddy-http-port") +
            fill("site-caddy-http-port", foreign_port) + click("site-save") +
            'await app.waitUntil(()=>app.texts().some(s=>s.includes("Caddy: Cannot bind")))\n' +
            f'await app.waitUntil(()=>!app.enabled("id:{caddy_link}") && app.enabled("id:{franken_link}"))\n' +
            shot("caddy-frankenphp-site-partial.png")
        )
        assert response(caddy, "/") == (200, "site fixture")
        assert response(frankenphp, "/example.php") == (200, "frankenphp")
        steps(click("site-refresh") +
              f'await app.waitUntil(()=>!app.enabled("id:{caddy_link}") && app.enabled("id:{franken_link}"))\n')
        assert json.loads((home / "hosts" / "host.json").read_text())[0]["port"]["caddy"] == foreign_port

        steps('app.onDialog(()=>"Confirm")\n' + click("sidebar-exit"), expect_exit=True)
    for port in [caddy, frankenphp, caddy_home, franken_home]:
        with socket.socket() as probe:
            assert probe.connect_ex(("127.0.0.1", port)) != 0
    print(f"Normal Site registered Caddy {caddy} and FrankenPHP {frankenphp}, and quit reclaimed both owners.")

    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(wait("nav-hosts") + click("nav-hosts") + wait(caddy_link) +
              f'expect(app.enabled("id:{caddy_link}")).toBe(false)\n' +
              f'expect(app.enabled("id:{franken_link}")).toBe(false)\n')
    try:
        connected, _ = foreign.accept()
    except BlockingIOError:
        pass
    else:
        connected.close()
        raise AssertionError("The site workflow contacted the independently owned listener")
    print("The conflicting Caddy link stayed disabled through refresh and reopen. FrankenPHP stayed reachable.")
