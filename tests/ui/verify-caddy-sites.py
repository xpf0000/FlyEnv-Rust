"""Open one normal Site window and start both owners with actual loopback vhosts."""
import argparse
import gzip
from contextlib import ExitStack
from http.client import HTTPConnection, HTTPResponse
import json
import os
from pathlib import Path
import socket
import ssl
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment
from site_window import show_site_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--caddy", type=Path, required=True)
parser.add_argument("--frankenphp", type=Path, required=True)
parser.add_argument("--screenshots-dir", type=Path)
parser.add_argument("--https", action="store_true", help="Exercise managed internal TLS through the same Site workflow")
args = parser.parse_args()
scheme = "https" if args.https else "http"
bins = {"caddy": args.caddy.resolve(strict=True), "frankenphp": args.frankenphp.resolve(strict=True)}


def click(id):
    return f'await app.press("id:{id}")\n'


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:16000}})\n'


def fill(id, value):
    return f'await app.clear("id:{id}")\nawait app.paste("id:{id}",{{text:{json.dumps(str(value))}}})\n'


def shot(name):
    if not args.screenshots_dir:
        return ""
    if args.https:
        name = name.removesuffix(".png") + "-tls.png"
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    return f'await app.screenshot({json.dumps(str((args.screenshots_dir / name).resolve()))})\n'


def response(port, path, engine, *, compressed=False):
    def result(answer):
        data = answer.read()
        if compressed:
            assert answer.getheader("Content-Encoding") == "gzip", (engine, answer.status)
            data = gzip.decompress(data)
        return answer.status, data.decode()

    accept = "gzip" if compressed else "identity"
    if args.https:
        ca = home / engine / ("ssl" if engine == "caddy" else "storage") / "pki" / "authorities" / "local" / "root.crt"
        context = ssl.create_default_context(cafile=ca)
        with socket.create_connection(("127.0.0.1", port), timeout=5) as connection:
            with context.wrap_socket(connection, server_hostname="chosen.test") as protected:
                protected.sendall(f"GET {path} HTTP/1.1\r\nHost: chosen.test\r\nAccept-Encoding: {accept}\r\nConnection: close\r\n\r\n".encode())
                answer = HTTPResponse(protected)
                answer.begin()
                return result(answer)

    connection = HTTPConnection("127.0.0.1", port, timeout=5)
    try:
        connection.request("GET", path, headers={"Host": "chosen.test", "Accept-Encoding": accept})
        answer = connection.getresponse()
        return result(answer)
    finally:
        connection.close()


with tempfile.TemporaryDirectory(prefix="flyenv-caddy-site-native-") as temp, ExitStack() as stack:
    base = Path(temp).resolve()
    home = base / "app"
    home.mkdir()
    # Exercise manual starts with an existing read-only project. The first-site
    # auto-start path is exercised separately in verify-caddy-first-site.py.
    (home / "hosts").mkdir()
    (home / "hosts/initialized").touch()
    (home / "hosts/host.json").write_text(json.dumps([dict(id="other", type="node")]))
    show_site_navigation(home)
    flags_path = home / "module-visibility.json"
    flags = json.loads(flags_path.read_text())
    flags["showItem"].update({"hosts": True, "caddy": True, "frankenphp": True, "node": False, "mongodb": False})
    flags_path.write_text(json.dumps(flags))
    env = application_environment(base, base / "fnm", base / "nvm")
    env["PATH"] = os.pathsep.join([*(str(bin.parent) for bin in bins.values()), env["PATH"]])
    project = base / "same local documents"
    project.mkdir()
    (project / "index.html").write_text("site fixture")
    payload = "site compression test " * 350
    (project / "large.html").write_text(payload)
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

    field = f"site-caddy-{scheme}-port"
    franken_field = f"site-frankenphp-{scheme}-port"
    reveal_tls = 'await app.scroll("id:site-tls",125)\nawait app.wait(400)\n' if args.https else ""
    stored_suffix = "_ssl" if args.https else ""
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(
            wait("sidebar") + 'await app.scroll("id:sidebar",-6000)\nawait app.wait(350)\n' +
            wait("nav-hosts") + click("nav-hosts") + wait("site-add") + 'await app.waitUntil(()=>app.enabled("id:site-add"))\n')
        steps(click("site-add") +
            wait("site-name") + fill("site-name", "chosen.test") + fill("site-root", project) +
            ('if (!app.count("id:site-runtime >> text:Static site")) { await app.press("id:site-runtime"); '
                 'await app.waitFor("text:Static site"); await app.press("text:Static site") }\napp.onDialog(()=>"Confirm")\n') +
            fill("site-http-port", nginx))
        steps(click("site-extra-web") + wait("site-frankenphp-http-port"))
        if args.https:
            steps('await app.clear("id:site-caddy-http-port")\nawait app.clear("id:site-frankenphp-http-port")\n'
                  'await app.keyboard.press("Tab")\nawait app.wait(500)\n' + wait("site-tls"))
            steps(click("site-tls") + wait(field) + 'await app.clear("id:site-https-port")\n' + reveal_tls)
        steps(
            'app.onDialog(()=>"Confirm")\n' +
            fill(field, caddy) + fill(franken_field, frankenphp) +
            shot("caddy-frankenphp-site-edit.png") + click("site-save") +
            'await app.waitFor("text:chosen.test")\n'
        )
        [saved] = [row for row in json.loads((home / "hosts" / "host.json").read_text()) if row["id"] != "other"]
        identity = saved["id"]
        if args.https:
            assert not saved["port"].get("caddy") and not saved["port"].get("frankenphp")
        assert saved["port"]["caddy" + stored_suffix] == caddy
        assert saved["port"]["frankenphp" + stored_suffix] == frankenphp
        for module, local_port in [("caddy", caddy_home), ("frankenphp", franken_home)]:
            row = quote(str(bins[module]), safe="")
            steps(
                click(f"nav-{module}") + wait(f"{module}-tabs") + click("tab-service") +
                wait(f"select-{row}") + click(f"select-{row}") +
                f'await app.waitUntil(()=>app.accessibility("id:select-{row}")?.selected===true)\n' +
                click("tab-config") + wait(f"{module}-config-editor")
            )
            editor = f"{module}-config-editor"
            default = (home / module / "Caddyfile.default").read_text()
            new_config = default + f"\nhttp://127.0.0.1:{local_port} {{\n bind 127.0.0.1\n respond ready\n}}\n"
            steps(
                f'await app.paste("id:{editor}",{{text:" "}})\nawait app.keyboard.press("mod+a")\n'
                f'await app.paste("id:{editor}",{{text:{json.dumps(new_config)}}})\n'
                'await app.keyboard.press("mod+s")\nawait app.waitUntil(()=>app.texts().some(v=>v.startsWith("Saved")))\n' +
                click("notice-close") + click("tab-service") + wait(f"service-start-{row}") +
                f'await app.waitUntil(()=>app.enabled("id:service-start-{row}"))\n'
            )
            # Allow the instance to settle independently of the configuration
            # save. An attached NSH step has a total limit of 30 seconds.
            steps(click(f"service-start-{row}") +
                  f'await app.waitUntil(()=>app.count("id:notice-error")>0 || (app.count("id:service-stop-{row}")>0 && '
                  f'app.enabled("id:service-stop-{row}")),{{timeout:23000}})\n'
                  'expect(app.count("id:notice-error")).toBe(0)\n')
        assert response(caddy, "/", "caddy") == (200, "site fixture")
        assert response(caddy, "/example.php", "caddy")[0] == 404
        assert response(frankenphp, "/example.php", "frankenphp") == (200, "frankenphp")
        menu = wait("site-menu-" + identity) + click("site-menu-" + identity)
        links = menu + wait("site-links-" + identity) + click("site-links-" + identity)
        close = click("site-links-close") + 'await app.waitUntil(()=>!app.count("id:site-links-dialog"))\n'
        steps(click("nav-hosts") + wait("site-menu-" + identity))
        for engine, port in [("caddy", caddy), ("frankenphp", frankenphp)]:
            entry = f"site-config-{engine}-{identity}"
            document = home / "hosts/vhost" / engine / f"{identity}.conf"
            original = document.read_text()
            edited = original.replace("encode zstd br gzip", "encode gzip").replace("encode zstd gzip", "encode gzip")
            assert edited != original and ("file_server" if engine == "caddy" else "php_server") in edited
            steps(menu + wait(entry) + click(entry) + wait("site-vhost-editor") +
                  f'expect(app.value("id:site-vhost-editor")).toBe({json.dumps(original)})\n'
                  'await app.paste("id:site-vhost-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                  f'await app.paste("id:site-vhost-editor",{{text:{json.dumps(edited)}}})\n'
                  'await app.waitUntil(()=>app.enabled("id:config-save"))\n' + click("config-save")
                  + 'await app.waitUntil(()=>app.enabled("id:site-vhost-close") && app.enabled("id:config-save"),{timeout:18000})\n'
                  + wait("notice-success") + click("notice-close")
                  + 'await app.waitUntil(()=>!app.count("id:notice-success"))\n'
                  + 'expect(app.count("id:site-vhost-editor")).toBe(1)\n'
                  + shot("host-vhost-" + engine + ".png") + click("site-vhost-close")
                  + 'await app.waitUntil(()=>!app.count("id:site-vhost-editor"))\n')
            assert document.read_text() == edited
            assert response(port, "/large.html", engine, compressed=True) == (200, payload)
        steps(
            links + wait(f"site-caddy-{scheme}-{identity}") + wait(f"site-frankenphp-{scheme}-{identity}") +
            f'await app.waitUntil(()=>app.enabled("id:site-caddy-{scheme}-{identity}") && app.enabled("id:site-frankenphp-{scheme}-{identity}"))\n' +
            shot("caddy-frankenphp-site-running.png")
        )
        caddy_link = f"site-caddy-{scheme}-{identity}"
        franken_link = f"site-frankenphp-{scheme}-{identity}"
        steps(
            close + menu + click(f"site-edit-{identity}") + wait(field) + reveal_tls +
            fill(field, foreign_port) + click("site-save") +
            'await app.waitUntil(()=>app.texts().some(s=>s.includes("Caddy: Cannot bind")))\n' +
            links + wait(caddy_link) + f'await app.waitUntil(()=>!app.enabled("id:{caddy_link}") && app.enabled("id:{franken_link}"))\n' +
            shot("caddy-frankenphp-site-partial.png")
        )
        assert response(caddy, "/", "caddy") == (200, "site fixture")
        assert response(frankenphp, "/example.php", "frankenphp") == (200, "frankenphp")
        steps(close + click("site-refresh") + 'await app.waitUntil(()=>app.enabled("id:site-refresh"))\n' +
              links + wait(caddy_link) + f'await app.waitUntil(()=>!app.enabled("id:{caddy_link}") && app.enabled("id:{franken_link}"))\n')
        [updated] = [row for row in json.loads((home / "hosts" / "host.json").read_text()) if row["id"] == identity]
        assert updated["port"]["caddy" + stored_suffix] == foreign_port

        steps(close + 'app.onDialog(()=>"Confirm")\n' + click("sidebar-exit"), expect_exit=True)
    for port in [caddy, frankenphp, caddy_home, franken_home]:
        with socket.socket() as probe:
            assert probe.connect_ex(("127.0.0.1", port)) != 0
    print(f"Normal Site {scheme.upper()} registered Caddy {caddy} and FrankenPHP {frankenphp}, and quit reclaimed both owners.")

    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(wait("sidebar") + 'await app.scroll("id:sidebar",-6000)\nawait app.wait(350)\n' +
            wait("nav-hosts") + click("nav-hosts") + links + wait(caddy_link) +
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
