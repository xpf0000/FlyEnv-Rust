"""Verify site registration, TLS and independent removal in the normal Host and Nginx pages."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--nginx", type=Path, required=True)
parser.add_argument("--httpd", type=Path, help="Also serve and verify the same registrations with this Apache installation")
parser.add_argument("--openssl", type=Path, required=True)
parser.add_argument("--generate-certificate", action="store_true")
parser.add_argument("--screenshots-dir", type=Path)
parser.add_argument("--original-fixture", type=Path, help="Export the two test site rows for the pinned original renderer")
args = parser.parse_args()
binary = args.nginx.resolve(strict=True)
target = quote(str(binary), safe="")
httpd = args.httpd.resolve(strict=True) if args.httpd else None
apache_target = quote(str(httpd), safe="") if httpd else None


def port():
    with socket.socket() as state:
        state.bind(("127.0.0.1", 0))
        return state.getsockname()[1]


def click(id):
    return f'await app.press("id:{id}")\n'


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:30000}})\n'


def field(id, value):
    return (f'await app.clear("id:{id}")\nawait app.type("id:{id}",{json.dumps(str(value))})\n'
            f'expect(app.value("id:{id}")).toBe({json.dumps(str(value))})\n')


def text(value):
    return f'await app.waitFor({json.dumps("text:" + value)},{{timeout:30000}})\n'


def screenshot(name):
    if not args.screenshots_dir:
        return ""
    if args.generate_certificate:
        name = name.removesuffix(".png") + "-generated.png"
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    return "await app.screenshot(" + json.dumps(str((args.screenshots_dir / name).resolve())) + ")\n"


with tempfile.TemporaryDirectory(prefix="flyenv-ui-sites-") as temp:
    base = Path(temp).resolve()
    state = base / "app"
    state.mkdir()
    show_node_navigation(state)
    flags = state / "module-visibility.json"
    config = json.loads(flags.read_text())
    config["showItem"].update({"hosts": True, "nginx": True, "apache": bool(httpd), "node": False, "mongodb": False})
    flags.write_text(json.dumps(config))
    env = application_environment(base, base / "fnm", base / "nvm")
    env["PATH"] = os.pathsep.join([str(binary.parent), *([str(httpd.parent)] if httpd else []), env["PATH"]])
    project = base / "shared site directory"
    project.mkdir()
    (project / "index.html").write_text("proof from private site directory")
    crt = base / "cert.pem"
    key = base / "key.pem"
    if not args.generate_certificate:
        subprocess.run([args.openssl, "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1",
                        "-subj", "/CN=first.test", "-addext", "subjectAltName=DNS:first.test,DNS:renamed.test,DNS:alias.test",
                        "-keyout", key, "-out", crt], env=env, check=True, capture_output=True)
    first, second, secure, apache_http, apache_tls, apache_base = (port() for _ in range(6))
    assert len({first, second, secure, apache_http, apache_tls, apache_base}) == 6

    def request(name, number, certificate=None):
        scheme = "https" if certificate else "http"
        command = ["/usr/bin/curl", "-q", "--noproxy", "*", "-fsS", "--max-time", "6",
                   "--resolve", f"{name}:{number}:127.0.0.1"]
        if certificate:
            command += ["--cacert", str(certificate)]
        return subprocess.check_output(command + [f"{scheme}://{name}:{number}/"], text=True)

    def new_site(steps, name, port, tls=False):
        fill = click("site-add") + wait("site-name") + 'await app.wait(420)\n'
        if tls:
            fill += screenshot("host-add.png")
        fill += field("site-name", name)
        fill += field("site-root", project) + field("site-http-port", port)
        if httpd:
            fill += click("site-extra-web") + wait("site-apache-http-port") + field("site-apache-http-port", apache_http)
        if tls:
            fill += click("site-tls") + wait("site-https-port") + field("site-https-port", secure)
            if httpd:
                fill += field("site-apache-https-port", apache_tls)
            if args.generate_certificate:
                fill += click("site-auto-tls")
                fill += 'await app.scroll("id:site-auto-tls", 120)\n'
                fill += wait("site-copy-local-authority")
                fill += 'expect(app.count("id:site-key")).toBe(0)\n'
                fill += click("site-check-trust") + text("Save a site with a generated certificate first.")
                fill += screenshot("host-certificate.png")
            else:
                fill += 'await app.scroll("id:site-tls", 120)\n'
                fill += field("site-certificate", crt) + field("site-key", key)
        fill += ('if (!app.count("id:site-runtime >> text:Static site")) { await app.press("id:site-runtime"); '
                 'await app.press("text:Static site") }\napp.onDialog(()=>"Confirm")\n')
        steps(fill + click("site-save") + text(name)
              + 'await app.waitUntil(()=>app.count("id:site-save")===0,{timeout:10000})\n')

    def records():
        return json.loads((state / "hosts/host.json").read_text())

    with live_window("App.tsx", state, env=env, startup_timeout=900) as steps:
        steps(wait("sidebar") + 'await app.scroll("id:sidebar",-6000)\nawait app.wait(350)\n'
              + wait("nav-hosts") + click("nav-hosts") + text("No sites"))
        new_site(steps, "first.test", first, True)
        saved = records()[0]
        first_id = saved["id"]
        initial_leaf = None
        if args.generate_certificate:
            assert saved["autoSSL"] is True
            initial_leaf = Path(saved["ssl"]["cert"])
            key = Path(saved["ssl"]["key"])
            crt = state / "hosts/certificates/authority/FlyEnv-Root-CA.crt"
            assert initial_leaf.is_file() and crt.is_file()
            assert key.stat().st_mode & 0o077 == 0
        nginx_conf = state / "nginx/common/conf/nginx.conf"
        assert "include flyenv-sites.conf;" in nginx_conf.read_text()
        assert "127.0.0.1:18088" not in nginx_conf.read_text()
        steps(wait("nav-nginx") + click("nav-nginx") + wait("nginx-tabs") + click("tab-service")
              + wait("select-" + target) + click("select-" + target)
              + wait("service-start-" + target) + click("service-start-" + target) + wait("service-stop-" + target))
        assert request("first.test", first) == "proof from private site directory"
        assert request("first.test", secure, crt) == "proof from private site directory"
        if httpd:
            settings = f"Listen 127.0.0.1:{apache_base}\nLogLevel info\n"
            steps(click("nav-apache") + wait("apache-tabs") + click("tab-service")
                  + wait("select-" + apache_target) + click("select-" + apache_target)
                  + click("service-start-" + apache_target) + wait("service-stop-" + apache_target)
                  + click("service-stop-" + apache_target) + wait("service-start-" + apache_target)
                  + click("tab-config") + wait("apache-config-editor")
                  + 'await app.paste("id:apache-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                  + f'await app.paste("id:apache-config-editor",{{text:{json.dumps(settings)}}})\n'
                  + 'await app.keyboard.press("mod+s")\nawait app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")))\n'
                  + click("notice-close") + click("tab-service") + wait("service-start-" + apache_target)
                  + click("service-start-" + apache_target) + wait("service-stop-" + apache_target))
            assert request("first.test", apache_http) == "proof from private site directory"
            assert request("first.test", apache_tls, crt) == "proof from private site directory"
        steps(click("nav-hosts") + wait("site-row-" + first_id))
        new_site(steps, "second.test", second)
        second_id = next(row["id"] for row in records() if row["name"] == "second.test")
        assert request("second.test", second) == "proof from private site directory"
        before_edit = records()
        check_trust = (('await app.scroll("id:site-auto-tls", 170)\n' + click("site-check-trust")
                        + text("macOS does not trust this root certificate.") + screenshot("host-trust.png"))
                       if args.generate_certificate else "")
        steps(click("site-edit-" + first_id) + wait("site-name") + field("site-name", "renamed.test")
              + field("site-alias", "alias.test") + (f'expect(app.value("id:site-apache-http-port")).toBe("{apache_http}")\n'
                 + f'expect(app.value("id:site-apache-https-port")).toBe("{apache_tls}")\n' if httpd else "")
              + 'await app.keyboard.press("Tab")\nawait app.wait(160)\n'
              + screenshot("apache-host-edit.png" if httpd else "host-edit.png")
              + (('await app.scroll("id:site-edit-scroll", 799)\nawait app.wait(550)\n'
                  + screenshot("apache-host-ports.png") + 'await app.scroll("id:site-edit-scroll", 1200)\nawait app.wait(550)\n'
                  + screenshot("apache-host-rewrite.png") + 'await app.scroll("id:site-edit-scroll", -5000)\nawait app.wait(550)\n')
                 if httpd and args.screenshots_dir else "") + check_trust
              + click("site-save") + text("renamed.test"))
        assert request("alias.test", secure, crt) == "proof from private site directory"
        if httpd:
            assert request("alias.test", apache_tls, crt) == "proof from private site directory"
            assert request("second.test", apache_http) == "proof from private site directory"
        renamed = next(row for row in records() if row["name"] == "renamed.test")
        assert renamed["id"] == first_id
        if initial_leaf:
            assert Path(renamed["ssl"]["cert"]) != initial_leaf and initial_leaf.is_file()
        if args.original_fixture:
            args.original_fixture.parent.mkdir(exist_ok=True, parents=True)
            args.original_fixture.write_text(json.dumps({"before": before_edit, "saved": records()}, indent=2))
        steps(screenshot("apache-host-sites.png" if httpd else "host-sites.png") + 'app.onDialog(()=>"Cancel")\n' + click("site-remove-" + first_id))
        assert request("alias.test", secure, crt) == "proof from private site directory"
        steps('app.onDialog(()=>"Confirm")\n' + click("site-remove-" + first_id)
              + 'await app.waitUntil(()=>app.count("id:site-row-' + first_id + '")===0,{timeout:30000})\n'
              + wait("site-row-" + second_id))
        assert [(row["name"], row["id"]) for row in records()] == [("second.test", second_id)]
        assert (project / "index.html").exists() and crt.exists() and key.exists()
        with socket.socket() as peer:
            assert peer.connect_ex(("127.0.0.1", first)) != 0
        assert request("second.test", second) == "proof from private site directory"
        if httpd:
            assert request("second.test", apache_http) == "proof from private site directory"
            logs = state / "apache/common/logs"
            for suffix in ("access_log", "error_log"):
                assert not (logs / f"{first_id}-{suffix}").exists()
                assert (logs / f"{second_id}-{suffix}").is_file()
            with socket.socket() as peer:
                assert peer.connect_ex(("127.0.0.1", apache_tls)) != 0
        steps('app.onDialog(()=>"Confirm")\n' + click("sidebar-exit"), expect_exit=True)
    for number in ([second, apache_http, apache_base] if httpd else [second]):
        with socket.socket() as peer:
            assert peer.connect_ex(("127.0.0.1", number)) != 0
    if httpd:
        print(f"Verified the same directory on Apache HTTP {apache_http}, named TLS {apache_tls}, edit, removal and owned shutdown.")
    print(f"Verified real host HTTP {first}/{second}, certificate-verified TLS {secure}, stable IDs and isolated shutdown.")
