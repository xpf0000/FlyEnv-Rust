"""Verify site registration, TLS and independent removal in the normal Host and Nginx pages."""
import argparse
from contextlib import ExitStack
import io
import json
import os
from pathlib import Path
import pwd
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote
import zipfile

from native_window import live_window
from node_window import application_environment
from site_window import show_site_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--nginx", type=Path, required=True)
parser.add_argument("--httpd", type=Path, help="Also serve and verify the same registrations with this Apache installation")
parser.add_argument("--openssl", type=Path, required=True)
parser.add_argument("--generate-certificate", action="store_true")
parser.add_argument("--screenshots-dir", type=Path)
parser.add_argument("--original-fixture", type=Path, help="Export the two test site rows for the pinned original renderer")
parser.add_argument("--legacy-nginx", type=Path, metavar="FLYENV", help="Use the earlier macOS Nginx archive in this FlyEnv Git checkout and a disposable desktop HOME")
parser.add_argument("--default-ports", action="store_true",
                    help="Opt in to temporary IPv4 wildcard listeners on 80 and 443 with --legacy-nginx")
args = parser.parse_args()
if args.default_ports and (not args.legacy_nginx or args.httpd):
    parser.error("--default-ports requires --legacy-nginx without --httpd")
binary = args.nginx.resolve(strict=True)
target = quote(str(binary), safe="")
httpd = args.httpd.resolve(strict=True) if args.httpd else None
apache_target = quote(str(httpd), safe="") if httpd else None


def available_ports(count):
    with ExitStack() as sockets:
        ports = [sockets.enter_context(socket.socket()) for _ in range(count)]
        for state in ports:
            state.bind(("127.0.0.1", 0))
        return [state.getsockname()[1] for state in ports]


def click(id):
    return f'await app.press("id:{id}")\n'


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:30000}})\n'


def row_command(row, action):
    command = f"site-{action}-{row}"
    return click("site-menu-" + row) + wait(command) + click(command)


def field(id, value):
    return (f'await app.clear("id:{id}")\nawait app.paste("id:{id}",{{text:{json.dumps(str(value))}}})\n'
            f'expect(app.value("id:{id}")).toBe({json.dumps(str(value))})\n')


def port_field(id, value):
    if args.default_ports:
        return f'expect(app.value("id:{id}")).toBe("{value}")\n'
    return field(id, value)


def navigation(name, down=False):
    axis = 360 if down else -360
    return (f'for(let i=0;i<6 && !app.count("id:nav-{name}");i++) {{await app.scroll("id:sidebar",{axis}); await app.wait(450)}}\n'
            + wait("nav-" + name) + click("nav-" + name))


def registered(name):
    return f'await app.waitUntil(()=>app.texts().join("").includes("://{name}"),{{timeout:15000}})\n'


def text(value):
    return f'await app.waitFor({json.dumps("text:" + value)},{{timeout:30000}})\n'


def screenshot(name):
    if not args.screenshots_dir:
        return ""
    if args.generate_certificate:
        name = name.removesuffix(".png") + "-generated.png"
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    return "await app.screenshot(" + json.dumps(str((args.screenshots_dir / name).resolve())) + ")\n"


def legacy_nginx(original, server, existing):
    # Use the installed archive's inputs, independent of the current Rust defaults.
    def archive(revision):
        payload = subprocess.check_output([
            "git", "-C", original, "show", revision + ":static/zip/macOS/nginx-common.zip",
        ])
        return zipfile.ZipFile(io.BytesIO(payload))

    assets = Path(__file__).resolve().parents[2] / "crates/modules/nginx/src/macos"
    with archive("c39c72dfa6bbfcd61c65fae29231b99460e8bc7c") as z:
        assert z.read("common/conf/nginx.conf") == (assets / "nginx.conf.in").read_bytes()
    conf = server / "nginx/common/conf"
    conf.mkdir(parents=True)
    wildcard = server / "vhost/nginx"
    wildcard.mkdir(parents=True)
    with archive("ade8411fd35ce9d79fbcea4e7594f8c6e6e8cf40") as z:
        raw = z.read("common/conf/nginx.conf")
        assert raw == (assets / "nginx-legacy.conf.in").read_bytes()
        text = raw.decode()
        (conf / "mime.types").write_bytes(z.read("common/conf/mime.types"))
    default = text.replace("#PREFIX#", str(server / "nginx")).replace("#VHostPath#", str(wildcard))
    (conf / "nginx.conf.default").write_text(default)
    # Electron Nginx._fixConf replaces both user lines and adds all five paths.
    user = pwd.getpwuid(os.geteuid()).pw_name
    paths = "".join(f"    {key}_temp_path run/{key}_temp;\n"
                    for key in ("client_body", "proxy", "fastcgi", "uwsgi", "scgi"))
    assert default.startswith("user root owner;\n#user  nobody;\n")
    started = f"user {user};\n" + default.split("\n", 2)[2].replace("http {\n", "http {\n" + paths, 1)
    (conf / "nginx.conf").write_text(started)
    external = wildcard / "1234.conf"
    address = "80" if args.default_ports else f"127.0.0.1:{existing}"
    external.write_text(f'server {{ listen {address}; server_name existing.test; return 200 "existing"; }}\n')
    return started, default, external, external.read_bytes()


with tempfile.TemporaryDirectory(prefix="flyenv-profile-" if args.legacy_nginx else "flyenv-ui-sites-") as temp:
    base = Path(temp).resolve()
    state = base / ("Library/Application Support/FlyEnv-Native-PoC" if args.legacy_nginx else "app")
    state.mkdir(parents=True)
    show_site_navigation(state, nginx=True, apache=bool(httpd))
    env = application_environment(base, base / "fnm", base / "nvm")
    first, second, secure, apache_http, apache_tls, apache_base, existing = available_ports(7)
    if args.default_ports:
        first = second = existing = 80
        secure = 443
        for number in (first, secure):
            with socket.socket() as probe:
                probe.bind(("0.0.0.0", number))
    server = state
    if args.legacy_nginx:
        env.update(HOME=str(base), ZDOTDIR=str(base), LC_ALL="en_US.UTF-8")
        env.pop("FLYENV_DATA_ROOT")
        server = base / "Library/PhpWebStudy/server"
        started, backup, external, original_bytes = legacy_nginx(args.legacy_nginx, server, existing)
    env["PATH"] = os.pathsep.join([str(binary.parent), *([str(httpd.parent)] if httpd else []), env["PATH"]])
    project = base / "shared site directory"
    project.mkdir()
    (project / "index.html").write_text("proof from private site directory")
    crt = base / "cert.pem"
    key = base / "key.pem"

    def issue_test_pair():
        subprocess.run([args.openssl, "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1",
                        "-subj", "/CN=first.test", "-addext", "subjectAltName=DNS:first.test,DNS:renamed.test,DNS:alias.test",
                        "-keyout", key, "-out", crt], env=env, check=True, capture_output=True)

    if not args.generate_certificate:
        issue_test_pair()

    def request(name, number, certificate=None):
        scheme = "https" if certificate else "http"
        command = ["/usr/bin/curl", "-q", "--noproxy", "*", "-fsS", "--max-time", "6",
                   "--resolve", f"{name}:{number}:127.0.0.1"]
        if certificate:
            command += ["--cacert", str(certificate)]
        return subprocess.check_output(command + [f"{scheme}://{name}:{number}/"], text=True)

    def new_site(steps, name, port, tls=False, conflict=False):
        fill = click("site-add") + wait("site-name") + 'await app.wait(420)\n'
        if tls:
            fill += screenshot("host-add.png")
        fill += field("site-name", name)
        fill += field("site-root", project) + port_field("site-http-port", port)
        if httpd:
            fill += click("site-extra-web") + wait("site-apache-http-port") + field("site-apache-http-port", apache_http)
        if tls:
            steps(fill)
            fill = click("site-tls") + wait("site-https-port") + port_field("site-https-port", secure)
            if httpd:
                fill += field("site-apache-https-port", apache_tls)
            if args.generate_certificate:
                fill += click("site-auto-tls")
                fill += 'await app.scroll("id:site-auto-tls", 120)\n'
                fill += click("site-ssl-tips") + wait("site-copy-local-authority")
                fill += 'expect(app.count("id:site-key")).toBe(0)\n'
                fill += click("site-check-trust") + text("Save a site with a generated certificate first.")
                fill += screenshot("host-certificate.png") + 'await app.keyboard.press("Escape")\nawait app.wait(350)\n'
            else:
                fill += 'await app.scroll("id:site-tls", 120)\n'
                fill += field("site-certificate", crt) + field("site-key", key)
        fill += ('if (!app.count("id:site-runtime >> text:Static site")) { await app.press("id:site-runtime"); '
                 'await app.press("text:Static site") }\n'
                 'let confirmations=0; app.onDialog(()=>++confirmations===1?"Confirm":"Cancel")\n')
        steps(fill + click("site-save") + registered(name)
              + 'await app.waitUntil(()=>app.count("id:site-save")===0,{timeout:10000})\n'
              + screenshot("host-registered-" + name + ".png")
              + 'expect(app.texts().some(s=>s.includes("Saved. Start Nginx")||s.includes("Saved. Stopped web servers"))).toBe(false)\n'
              + f'expect(app.count("id:site-apply")).toBe({int(conflict)})\n'
              + 'expect(confirmations).toBe(1)\n'
              + 'expect(app.texts().some(s=>s.includes("Add include flyenv-sites.conf"))).toBe(false)\n')

    def records():
        return json.loads((state / "hosts/host.json").read_text())

    def ipv4_listeners(pid):
        output = subprocess.check_output(["/usr/sbin/lsof", "-nP", "-a", "-p", str(pid), "-i4TCP",
                                          "-sTCP:LISTEN", "-Fn"], text=True).splitlines()
        return {line[1:] for line in output if line.startswith("n")}

    def verify_master(*ports):
        pid = (server / "nginx/common/logs/nginx.pid").read_text().strip()
        listeners = ipv4_listeners(pid)
        assert listeners == {f"*:{p}" for p in ports}, listeners
        print("PASS Nginx master", pid, "IPv4 wildcard", ports, flush=True)
        return pid

    def attach_to_running_nginx(steps, main):
        # Initially only the old wildcard owns 80. An unrelated process holds
        # 443. A failed publish must not displace either listener.
        steps(navigation("nginx", True) + wait("nginx-tabs") + click("tab-service")
              + wait("select-" + target) + click("select-" + target)
              + wait("service-start-" + target) + click("service-start-" + target)
              + wait("service-stop-" + target) + navigation("hosts") + wait("site-table-empty"))
        pid = verify_master(80)
        assert request("existing.test", existing) == "existing"
        with socket.socket() as occupied:
            occupied.bind(("0.0.0.0", secure))
            occupied.listen()
            new_site(steps, "first.test", first, tls=True, conflict=True)
            steps('expect(app.texts().some(s=>s.includes("Site port 443"))).toBe(true)\n')
            before = records()
            assert len(before) == 1 and before[0]["name"] == "first.test"
            assert "*:443" in ipv4_listeners(os.getpid())
            assert verify_master(80) == pid and request("existing.test", existing) == "existing"
            assert main.read_text() == started and not main.with_name("flyenv-sites.conf").exists()
        steps(click("site-apply") + 'await app.waitUntil(()=>!app.count("id:site-apply"),{timeout:20000})\n')
        assert records() == before
        verify_master(80, 443)
        print("PASS external 443 conflict, old master preserved, same registration applied on retry", flush=True)

    with live_window("App.tsx", state, env=env, startup_timeout=900, private_profile=bool(args.legacy_nginx),
                     reject_log=("rebuilt App.tsx", "Rust code changed")) as steps:
        steps(wait("sidebar") + 'await app.wait(850)\n' + navigation("hosts") + wait("site-table-empty"))
        nginx_conf = server / "nginx/common/conf/nginx.conf"
        if args.default_ports:
            attach_to_running_nginx(steps, nginx_conf)
        else:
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
        assert nginx_conf.read_text().count("include flyenv-sites.conf;") == 1
        if args.legacy_nginx:
            assert nginx_conf.read_text().replace("    include flyenv-sites.conf;\n", "") == started
            assert nginx_conf.with_suffix(".conf.default").read_text() == backup
        assert "127.0.0.1:18088" not in nginx_conf.read_text()
        # In the cold case the first registration starts the first visible engine.
        for _ in range(80):
            with socket.socket() as probe:
                if probe.connect_ex(("127.0.0.1", first)) == 0:
                    break
            time.sleep(0.2)
        else:
            raise AssertionError("first site did not start Nginx")
        assert request("first.test", first) == "proof from private site directory"
        assert request("first.test", secure, crt) == "proof from private site directory"
        if args.legacy_nginx:
            assert request("existing.test", existing) == "existing"
            steps(wait("site-row-" + first_id)
                  + 'expect(app.texts().some(s=>s.includes("Start Nginx to validate"))).toBe(false)\n'
                  + 'expect(app.count("id:site-apply")).toBe(0)\n'
                  + screenshot("host-ready-first.png"))
        with socket.socket() as probe:
            assert probe.connect_ex(("127.0.0.1", apache_http)) != 0
        steps(navigation("nginx", True) + wait("nginx-tabs") + click("tab-service")
              + wait("service-stop-" + target) + click("service-stop-" + target)
              + wait("select-" + target) + click("select-" + target)
              + wait("service-start-" + target) + click("service-start-" + target) + wait("service-stop-" + target))
        assert request("first.test", first) == "proof from private site directory"
        assert request("first.test", secure, crt) == "proof from private site directory"
        if httpd:
            settings = f"Listen 127.0.0.1:{apache_base}\nLogLevel info\n"
            steps(navigation("apache") + wait("apache-tabs") + click("tab-service")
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
        steps(navigation("hosts") + wait("site-row-" + first_id))
        new_site(steps, "second.test", second)
        second_id = next(row["id"] for row in records() if row["name"] == "second.test")
        assert request("second.test", second) == "proof from private site directory"
        if args.default_ports:
            verify_master(80, 443)
            assert request("existing.test", existing) == "existing"
        before_edit = records()
        check_trust = (('await app.scroll("id:site-edit-scroll",app.layout("id:site-auto-tls").y-379)\nawait app.wait(650)\n'
                        + click("site-ssl-tips") + click("site-check-trust")
                        + text("macOS does not trust this root certificate.")
                        + 'await app.waitUntil(()=>app.texts().some(s=>s==="The System keychain does not contain this certificate." || '
                          's==="The System keychain contains a different certificate with the same name."))\n'
                        + 'await app.wait(450)\n'
                        + screenshot("host-trust.png") + 'await app.keyboard.press("Escape")\nawait app.wait(350)\n')
                       if args.generate_certificate else "")
        steps(row_command(first_id, "edit") + wait("site-name") + field("site-name", "renamed.test")
              + field("site-alias", "alias.test") + (f'expect(app.value("id:site-apache-http-port")).toBe("{apache_http}")\n'
                 + f'expect(app.value("id:site-apache-https-port")).toBe("{apache_tls}")\n' if httpd else "")
              + 'await app.keyboard.press("Tab")\nawait app.wait(160)\n'
              + screenshot("apache-host-edit.png" if httpd else "host-edit.png")
              + (('await app.scroll("id:site-edit-scroll", 799)\nawait app.wait(550)\n'
                  + screenshot("apache-host-ports.png") + 'await app.scroll("id:site-edit-scroll", 1200)\nawait app.wait(550)\n'
                  + screenshot("apache-host-rewrite.png") + 'await app.scroll("id:site-edit-scroll", -5000)\nawait app.wait(550)\n')
                 if httpd and args.screenshots_dir else ""))
        if check_trust:
            steps(check_trust)
        steps(click("site-save") + registered("renamed.test"))
        assert request("alias.test", secure, crt) == "proof from private site directory"
        if httpd:
            assert request("alias.test", apache_tls, crt) == "proof from private site directory"
            assert request("second.test", apache_http) == "proof from private site directory"
        renamed = next(row for row in records() if row["name"] == "renamed.test")
        assert renamed["id"] == first_id
        if not args.generate_certificate:
            # The ordinary six-command Site menu has no manual Web apply
            # button. An unchanged edit must still pick up a replaced pair.
            previous = crt.read_bytes()
            issue_test_pair()
            assert crt.read_bytes() != previous
            steps(row_command(first_id, "edit")
                  + wait("site-save") + 'expect(app.enabled("id:site-save")).toBe(true)\n'
                  + click("site-save") + 'await app.waitUntil(()=>!app.count("id:site-save"),{timeout:20000})\n'
                  + 'expect(app.count("id:site-apply")).toBe(0)\n')
            assert next(row for row in records() if row["id"] == first_id) == renamed
            for number in ([secure, apache_tls] if httpd else [secure]):
                assert request("alias.test", number, crt) == "proof from private site directory"
                peer = subprocess.run([args.openssl, "s_client", "-connect", f"127.0.0.1:{number}",
                                       "-servername", "alias.test", "-CAfile", crt, "-verify_return_error"],
                                      input=b"", capture_output=True, timeout=10, check=True)
                assert crt.read_bytes().strip() in peer.stdout and previous.strip() not in peer.stdout
                print("PASS same paths and registration, live replacement certificate on", number, flush=True)
        if initial_leaf:
            assert Path(renamed["ssl"]["cert"]) != initial_leaf and initial_leaf.is_file()
        if args.original_fixture:
            args.original_fixture.parent.mkdir(exist_ok=True, parents=True)
            args.original_fixture.write_text(json.dumps({"before": before_edit, "saved": records()}, indent=2))
        nginx_logs = state / "hosts/vhost/logs"
        for site_id in (first_id, second_id):
            assert "GET /" in (nginx_logs / f"{site_id}.log").read_text()
        steps(screenshot("apache-host-sites.png" if httpd else "host-sites.png")
              + row_command(first_id, "log")
              + wait("site-log-nginx-access") + click("site-log-nginx-access")
              + wait("site-log-editor")
              + 'await app.waitUntil(()=>app.texts().some(s=>s.includes("GET /")))\n'
              + screenshot("host-nginx-logs.png")
              + (click("site-log-apache-access")
                 + 'await app.waitUntil(()=>app.texts().some(s=>s.includes("GET /")))\n'
                 + screenshot("host-apache-logs.png") if httpd else "")
              + click("site-log-close"))
        def replace_vhost(content):
            return ('await app.paste("id:site-vhost-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                    + f'await app.paste("id:site-vhost-editor",{{text:{json.dumps(content)}}})\n'
                    + 'await app.waitUntil(()=>app.enabled("id:config-save"))\n')

        def configure(engine, statement):
            specific = state / "hosts/vhost" / engine / f"{first_id}.conf"
            original = specific.read_text()
            keyword = "index " if engine == "nginx" else "DirectoryIndex "
            statement = "".join("    " + statement if line.strip().startswith(keyword) else line
                                for line in original.splitlines(keepends=True))
            assert original != statement and "alias.test" in statement
            steps(click("site-menu-" + first_id) + wait("site-config-" + engine + "-" + first_id)
                  + screenshot("host-active-menu.png") + click("site-config-" + engine + "-" + first_id)
                  + wait("site-vhost-editor")
                  + f'expect(app.value("id:site-vhost-editor")).toBe({json.dumps(original)})\n'
                  + replace_vhost(statement)
                  + screenshot("host-vhost-" + engine + ".png") + click("config-save")
                  + 'await app.waitUntil(()=>app.enabled("id:site-vhost-close") && app.enabled("id:config-save") && app.count("id:notice-success")>0,{timeout:18000})\n'
                  + click("notice-close") + click("site-vhost-close"))
            assert specific.read_text() == statement
            return specific

        (project / "custom.html").write_text("only this site")
        vhosts = [configure("nginx", "index custom.html;\n")]
        assert request("alias.test", secure, crt) == "only this site"
        assert request("second.test", second) == "proof from private site directory"
        if httpd:
            assert request("alias.test", apache_tls, crt) == "proof from private site directory"
            vhosts.append(configure("apache", "DirectoryIndex custom.html\n"))
            assert request("alias.test", apache_tls, crt) == "only this site"
            assert request("second.test", apache_http) == "proof from private site directory"
        steps('app.onDialog(()=>"Cancel")\n' + row_command(first_id, "remove"))
        assert request("alias.test", secure, crt) == "only this site"
        steps('app.onDialog(()=>"Confirm")\n' + row_command(first_id, "remove")
              + 'await app.waitUntil(()=>app.count("id:site-row-' + first_id + '")===0,{timeout:30000})\n'
              + wait("site-row-" + second_id))
        assert [(row["name"], row["id"]) for row in records()] == [("second.test", second_id)]
        assert (project / "index.html").exists() and crt.exists() and key.exists()
        assert all(not f.exists() for f in vhosts)
        for suffix in (".log", ".error.log"):
            assert not (nginx_logs / f"{first_id}{suffix}").exists()
            assert (nginx_logs / f"{second_id}{suffix}").is_file()
        for number in ([secure] if first == second else [first, secure]):
            with socket.socket() as peer:
                assert peer.connect_ex(("127.0.0.1", number)) != 0
        assert request("second.test", second) == "proof from private site directory"
        if args.legacy_nginx:
            assert nginx_conf.read_text().count("include flyenv-sites.conf;") == 1
            assert nginx_conf.with_suffix(".conf.default").read_text() == backup
            assert request("existing.test", existing) == "existing" and external.read_bytes() == original_bytes
            print(f"PASS original listener {existing}, one managed include, preserved wildcard and default", flush=True)
        if args.default_ports:
            steps('app.onDialog(()=>"Confirm")\n' + row_command(second_id, "remove") + wait("site-table-empty")
                  + 'expect(app.count("id:site-apply")).toBe(0)\n')
            assert not records() and not nginx_conf.with_name("flyenv-sites.conf").read_bytes()
            assert request("existing.test", existing) == "existing" and external.read_bytes() == original_bytes
            verify_master(80)
        if httpd:
            assert request("second.test", apache_http) == "proof from private site directory"
            logs = state / "apache/common/logs"
            for suffix in ("access_log", "error_log"):
                assert not (logs / f"{first_id}-{suffix}").exists()
                assert (logs / f"{second_id}-{suffix}").is_file()
            with socket.socket() as peer:
                assert peer.connect_ex(("127.0.0.1", apache_tls)) != 0
        steps('app.onDialog(()=>"Confirm")\n' + click("sidebar-exit"), expect_exit=True)
    stopped = [second, apache_http, apache_base] if httpd else [second]
    if args.legacy_nginx:
        stopped.append(existing)
    for number in set(stopped):
        with socket.socket() as peer:
            assert peer.connect_ex(("127.0.0.1", number)) != 0
    if httpd:
        print(f"Verified the same directory on Apache HTTP {apache_http}, named TLS {apache_tls}, edit, removal and owned shutdown.")
    print(f"Verified real host HTTP {first}/{second}, certificate-verified TLS {secure}, stable IDs and isolated shutdown.")
