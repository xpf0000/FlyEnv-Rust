"""Start two PHP-FPM installations in a development window or an unpacked macOS app."""
import argparse
import contextlib
import hashlib
import http.client
import json
import os
from pathlib import Path
import plistlib
import socket
import struct
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation
from packaged_window import await_result, launch_packaged

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--fpm", type=Path, nargs=2, required=True)
entry = parser.add_mutually_exclusive_group()
entry.add_argument("--screenshots-dir", type=Path, help="Capture the development window")
entry.add_argument("--app", type=Path, help="Verify both module entries in the signed macOS bundle")
entry.add_argument("--legacy-nginx", type=Path, help="Compare an explicit generic include with the original template")
parser.add_argument("--original-checkout", type=Path, default=Path(__file__).resolve().parents[3] / "FlyEnv")
args = parser.parse_args()
bins = [path.resolve(strict=True) for path in args.fpm]
versions = [subprocess.check_output([bin, "-n", "-v"], text=True).splitlines()[0].split()[1] for bin in bins]
assert versions[0] != versions[1]
ids = [quote(str(bin), safe="") for bin in bins]


def click(id):
    return f'await app.press("id:{id}")\n'


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:25000}})\n'


def pid(directory):
    return int((directory / "var/run/php-fpm.pid").read_text())


def endpoint(process):
    lines = subprocess.check_output(["lsof", "-a", "-p", str(process), "-U", "-Fn"], text=True).splitlines()
    paths = [line[1:] for line in lines if line.startswith("n/") and line.endswith(".sock")]
    assert len(paths) == 1, lines
    return Path(paths[0])


def verify_generic_include(base, home, script, sockets):
    # Use the same relative include as a hand-authored server in the app's
    # private Nginx configuration directory. The fixture copies the original
    # template into a separate root before substituting private sockets.
    template = subprocess.check_output([
        "git", "-C", args.original_checkout, "show",
        "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c:static/tmpl/macOS/enable-php.conf",
    ], text=True)
    assert not (home / "nginx/common/conf/enable-php.conf").exists()
    config_dir = base / "custom-nginx"
    config_dir.mkdir()
    config = config_dir / "nginx.conf"
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        port = listener.getsockname()[1]
    temp_paths = "".join(f"{kind}_temp_path {kind}_temp;\n" for kind in
                         ("client_body", "proxy", "fastcgi", "uwsgi", "scgi"))
    config.write_text(f'daemon off;\npid nginx.pid;\nerror_log error.log;\nevents {{}}\nhttp {{\n{temp_paths}'
                      f'server {{ listen 127.0.0.1:{port}; root "{script.parent}"; include enable-php.conf; }}\n}}\n')
    (config_dir / "fastcgi.conf").write_text("fastcgi_param QUERY_STRING $query_string;\nfastcgi_param REQUEST_METHOD $request_method;\n")
    (config_dir / "pathinfo.conf").touch()
    command = [args.legacy_nginx.resolve(strict=True), "-p", str(config_dir) + "/", "-c", config,
               "-e", config_dir / "error.log"]
    missing = subprocess.run([*command, "-t"], capture_output=True, text=True, timeout=10)
    assert missing.returncode and "enable-php.conf" in missing.stderr and "No such file" in missing.stderr, missing.stderr
    print("Both native PHP-FPM pools started. A hand-authored generic include fails Nginx config test when absent.", flush=True)
    for i, path in enumerate(sockets):
        (config_dir / "enable-php.conf").write_text(
            template.replace("/tmp/phpwebstudy-php-cgi-##VERSION##.sock", str(path)))
        subprocess.run([*command, "-t"], check=True, timeout=10)
        with subprocess.Popen(command) as process:
            try:
                await_result(lambda: (config_dir / "nginx.pid").exists()
                             and (config_dir / "nginx.pid").read_text().strip() == str(process.pid),
                             "Private Nginx did not start")
                with contextlib.closing(http.client.HTTPConnection("127.0.0.1", port, timeout=5)) as connection:
                    connection.request("GET", "/" + script.name + "?x=include")
                    response = connection.getresponse()
                    assert response.status == 200
                    assert json.loads(response.read())[:4] == [versions[i], "fpm-fcgi", str(data[i] / "php.ini"), "include"]
                print(f"Original include template with socket {i + 1} served PHP {versions[i]}.", flush=True)
            finally:
                if process.poll() is None:
                    process.terminate()
                    process.wait(timeout=10)


def run_script(path, script):
    def record(kind, payload=b""):
        return struct.pack("!BBHHBB", 1, kind, 1, len(payload), 0, 0) + payload

    params = b""
    for name, value in [("SCRIPT_FILENAME", str(script)), ("REQUEST_METHOD", "GET"), ("QUERY_STRING", "x=proof")]:
        key, val = name.encode(), value.encode()
        assert max(len(key), len(val)) < 128
        params += bytes([len(key), len(val)]) + key + val
    with socket.socket(socket.AF_UNIX) as connection:
        connection.settimeout(4)
        connection.connect(str(path))
        connection.sendall(record(1, bytes([0, 1, 0, 0, 0, 0, 0, 0])) + record(4, params) + record(4) + record(5))
        output = b""
        with connection.makefile("rb") as stream:
            while True:
                _, kind, _, length, padding, _ = struct.unpack("!BBHHBB", stream.read(8))
                payload = stream.read(length)
                stream.read(padding)
                if kind == 6:
                    output += payload
                elif kind == 3:
                    break
        return json.loads(output.split(b"\r\n\r\n", 1)[1])


def verify_packaged(app, base, home, script, data):
    subprocess.run(['/usr/bin/codesign', '--verify', '--deep', '--strict', app], check=True)
    info = plistlib.loads((app / 'Contents/Info.plist').read_bytes())
    program = app / 'Contents/MacOS' / info['CFBundleExecutable']
    helper = base / 'packaged-php-controls'
    swift = Path(__file__).with_name('packaged-application.swift')
    subprocess.run(['/usr/bin/swiftc', swift, '-o', helper], check=True)
    (base / 'legacy').mkdir()
    (home / 'settings.json').write_text('{"locale":"en","theme":"system","accent":"#07855c"}')
    path_dirs = [binary.parent for binary in bins]

    def drive(app_child, verb, target):
        subprocess.run([helper, str(app_child.pid), info['CFBundleIdentifier'], verb, target],
                       check=True, timeout=18)

    def quit_app(app_child):
        drive(app_child, 'press', 'sidebar-exit')
        drive(app_child, 'press-title', 'Confirm')
        assert app_child.wait(20) == 0

    def check_response(index, path):
        assert run_script(path, script)[:4] == [versions[index], 'fpm-fcgi', str(data[index] / 'php.ini'), 'proof']

    def check_released(process, path):
        def stopped():
            return (not path.exists() and subprocess.run(['/bin/ps', '-p', str(process)],
                                                          capture_output=True).returncode == 1)

        await_result(stopped, f'PHP-FPM still owns private PID {process} or its socket')

    with launch_packaged(program, base, home, path_dirs=path_dirs) as child:
        drive(child, 'press', 'nav-php')
        drive(child, 'press', 'tab-service')
        drive(child, 'press', 'select-' + ids[0])
        drive(child, 'selected', 'select-' + ids[0])
        drive(child, 'press', 'nav-php-fpm')
        for identity in ids:
            drive(child, 'press', 'service-start-' + identity)
            drive(child, 'enabled', 'service-stop-' + identity)
        processes = [pid(directory) for directory in data]
        assert processes[0] != processes[1]
        sockets = [endpoint(process) for process in processes]
        assert sockets[0] != sockets[1]
        for index, path in enumerate(sockets):
            check_response(index, path)
        drive(child, 'press', 'nav-php')
        drive(child, 'selected', 'select-' + ids[0])
        drive(child, 'press', 'nav-php-fpm')
        for identity in ids:
            drive(child, 'enabled', 'service-stop-' + identity)
        drive(child, 'selected', 'select-' + ids[0])
        drive(child, 'press', 'service-stop-' + ids[0])
        check_released(processes[0], sockets[0])
        assert pid(data[1]) == processes[1]
        check_response(1, sockets[1])
        print(f'App PID {child.pid}. PHP-FPM {versions} replied via private FastCGI on PIDs {processes}.', flush=True)
        quit_app(child)
    check_released(processes[1], sockets[1])

    with launch_packaged(program, base, home, path_dirs=path_dirs) as reopened:
        drive(reopened, 'press', 'nav-php')
        drive(reopened, 'press', 'tab-service')
        drive(reopened, 'selected', 'select-' + ids[0])
        drive(reopened, 'press', 'nav-php-fpm')
        for identity in ids:
            drive(reopened, 'enabled', 'service-start-' + identity)
        quit_app(reopened)
    print('The packaged PHP and PHP-FPM entries shared both owners, reaped them, and restored selection.', flush=True)


with tempfile.TemporaryDirectory(prefix="flyenv-php-ui-") as tmp:
    base = Path(tmp).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update({"php": True, "php-fpm": True, "node": False, "mongodb": False})
    visibility.write_text(json.dumps(settings))
    env = application_environment(base, base / "fnm", base / "nvm")
    env["PATH"] = os.pathsep.join([*(str(bin.parent) for bin in bins), env["PATH"]])
    private = base / "user"
    private.mkdir()
    env["HOME"] = str(private)
    script = base / "test.php"
    script.write_text('<?php echo json_encode([PHP_VERSION, PHP_SAPI, php_ini_loaded_file(), $_GET["x"], ini_get("memory_limit")]);')
    data = [home / "php" / ("php-" + hashlib.sha256(os.fsencode(path)).hexdigest()[:16]) for path in bins]
    if args.app:
        verify_packaged(args.app.resolve(strict=True), base, home, script, data)
        raise SystemExit(0)
    def capture(name):
        if not args.screenshots_dir:
            return ""
        args.screenshots_dir.mkdir(exist_ok=True, parents=True)
        return 'await app.wait(280)\nawait app.screenshot(' + json.dumps(str((args.screenshots_dir / (name + ".png")).resolve())) + ')\n'

    enter = wait("nav-php") + click("nav-php") + wait("php-tabs") + click("tab-service")
    with live_window("App.tsx", home, env=env, startup_timeout=420) as steps:
        steps(enter + wait("select-" + ids[0]) + wait("select-" + ids[1]) + click("select-" + ids[0])
              + 'await app.waitUntil(()=>app.accessibility("id:select-' + ids[0] + '")?.selected === true)\n')
        steps('expect(app.count("id:service-start-' + ids[0] + '")).toBe(0)\n' + capture("php-service")
              + click("nav-php-fpm") + wait("select-" + ids[0]) + capture("php-fpm-service"))
        for id in ids:
            steps(f'await app.hover("id:select-{id}")\n' + wait("service-start-" + id) + click("service-start-" + id) + wait("service-stop-" + id))
        steps(wait("service-stop-" + ids[0]) + wait("service-stop-" + ids[1]) + capture("php-fpm-running")
              + click("nav-php") + wait("select-" + ids[0]))
        processes = [pid(directory) for directory in data]
        assert processes[0] != processes[1]
        sockets = [endpoint(process) for process in processes]
        for i, path in enumerate(sockets):
            assert run_script(path, script)[:4] == [versions[i], "fpm-fcgi", str(data[i] / "php.ini"), "proof"]
        if args.legacy_nginx:
            verify_generic_include(base, home, script, sockets)
            for id, path in zip(ids, sockets):
                steps(click("nav-php-fpm") + click("service-stop-" + id) + wait("service-start-" + id))
                assert not path.exists()
            raise SystemExit(0)
        steps(f'await app.hover("id:details-{ids[1]}")\n' + wait("php-open-ini-" + ids[1])
              + capture("php-menu") + click("php-open-ini-" + ids[1]) + wait("php-ini-editor")
              + capture("php-ini"))
        original = (data[1] / "php.ini").read_text()
        error_log = data[1] / "var/log/test-error.log"
        error_log.write_text("Private PHP error log\n")
        contents = original + f'\n[PHP]\nmemory_limit = 125M\nerror_log = "{error_log}"\n'
        editor = "php-ini-editor"
        steps(f'await app.paste("id:{editor}",{{text:" "}})\nawait app.keyboard.press("mod+a")\n'
              + f'await app.paste("id:{editor}",{{text:{json.dumps(contents)}}})\n'
              + 'await app.keyboard.press("mod+s")\n'
              + 'await app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")),{timeout:25000})\n')
        deadline = time.monotonic() + 20
        while time.monotonic() < deadline:
            try:
                replacement = pid(data[1])
                if replacement != processes[1] and run_script(sockets[1], script)[-1] == "125M":
                    break
            except (FileNotFoundError, OSError, ValueError):
                pass
            time.sleep(0.08)
        else:
            raise AssertionError("Saved INI did not restart the bound PHP-FPM owner")
        assert pid(data[0]) == processes[0]
        def menu(item, index=1):
            action = "php-open-" + item + "-" + ids[index]
            return f'await app.hover("id:details-{ids[index]}")\n' + wait(action) + click(action)

        for index, entry in enumerate(("php", "php-fpm")):
            switch = click("php-close-panel") if entry == "php" else click("nav-php-fpm")
            steps(switch + menu("extensions", index) + wait("php-extensions-search") + wait("php-extension-core")
                  + 'expect(app.enabled("id:php-extensions-folder")).toBe(false)\n'
                  + capture(entry + "-extensions") + 'await app.type("id:php-extensions-search"," ZLiB ")\n'
                  + wait("php-extension-zlib") + 'expect(app.count("id:php-extension-core")).toBe(0)\n'
                  + capture(entry + "-extensions-search") + click("php-extensions-ini") + wait("php-ini-editor")
                  + f'expect(app.texts().some(t=>t.includes("php.ini - {versions[index]} -"))).toBe(true)\n'
                  + capture(entry + "-extensions-ini") + click("php-close-panel") + wait("php-extension-zlib")
                  + click("php-extensions-close"))
        assert pid(data[1]) == replacement and pid(data[0]) == processes[0]
        steps(click("nav-php") + menu("disabled") + wait("php-disabled-save")
              + 'await app.waitUntil(()=>app.texts().includes("exec"))\n' + capture("php-disable-entry"))
        steps('await app.type("id:php-disabled-search","exec")\n'
              + 'await app.waitUntil(()=>!app.texts().includes("system"))\n'
              + wait("php-disabled-check-exec") + click("php-disabled-check-exec")
              + 'expect(app.accessibility("id:php-disabled-check-exec")?.checked).toBe("true")\n'
              + capture("php-disable")
              + click("php-disabled-ini") + wait("php-ini-editor") + capture("php-disable-ini")
              + click("php-close-panel") + 'await app.waitUntil(()=>!app.count("id:php-close-panel"))\n'
              + 'await app.wait(400)\n' + capture("php-disable-return"))
        steps('expect(app.accessibility("id:php-disabled-check-exec")?.checked).toBe("true")\n'
              + click("php-disabled-save") + 'await app.waitUntil(()=>app.texts().includes("Success"))\n'
              + capture("php-disabled-saved"))
        assert "disable_functions = exec" in (data[1] / "php.ini").read_text()
        assert "disable_functions = exec" not in (data[0] / "php.ini").read_text()
        steps(click("php-disabled-close") + menu("error") + wait("php-error-log")
              + 'await app.waitUntil(()=>app.enabled("id:log-clear"))\n' + capture("php-error")
              + click("php-close-panel") + click("nav-php-fpm") + menu("log") + wait("php-fpm-log")
              + capture("php-fpm-log") + click("php-close-panel") + menu("slow") + wait("php-slow-log")
              + 'expect(app.enabled("id:log-clear")).toBe(true)\n'
              + capture("php-fpm-slow") + click("php-close-panel") + click("nav-php"))
        assert pid(data[1]) == replacement and pid(data[0]) == processes[0]
        steps(f'expect(app.accessibility("id:select-{ids[0]}")?.selected).toBe(true)\n'
              + click("nav-php-fpm") + wait("service-stop-" + ids[0])
              + f'await app.hover("id:details-{ids[1]}")\n' + wait("php-open-fpm-" + ids[1])
              + capture("php-fpm-menu") + click("php-open-fpm-" + ids[1]) + wait("php-fpm-editor")
              + capture("php-fpm-conf") + click("php-close-panel")
              + click("service-stop-" + ids[0]) + wait("service-start-" + ids[0]))
        assert not sockets[0].exists()
        assert run_script(sockets[1], script)[:2] == [versions[1], "fpm-fcgi"]
        steps(menu("ini") + wait("php-ini-editor") + click("tab-common") + wait("common-memory_limit")
              + capture("php-common") + 'await app.clear("id:common-memory_limit")\n'
              + 'await app.type("id:common-memory_limit","126M")\n' + click("config-save")
              + 'await app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")),{timeout:25000})\n')
        before = replacement
        deadline = time.monotonic() + 20
        while time.monotonic() < deadline:
            try:
                replacement = pid(data[1])
                if replacement != before and run_script(sockets[1], script)[-1] == "126M":
                    break
            except (FileNotFoundError, OSError, ValueError):
                pass
            time.sleep(0.08)
        else:
            raise AssertionError("Immediate common settings save did not reach the correct FPM pool")
        assert (home / "php" / "CA" / "cacert.pem").read_bytes() == (
            Path(__file__).resolve().parents[2] / "crates/modules/php/src/cacert.pem").read_bytes()
        assert "disable_functions = exec" in (data[1] / "php.ini").read_text()
        assert not sockets[0].exists()
        steps(click("php-close-panel") + menu("fpm") + wait("php-fpm-editor")
              + 'expect(app.count("id:tab-common")).toBe(0)\n' + click("php-close-panel")
              + click("nav-php") + menu("ini") + wait("common-memory_limit")
              + click("tab-code") + wait("php-ini-editor") + click("php-close-panel"))
        steps('app.onDialog(()=>"Confirm")\n' + click("sidebar-exit"), expect_exit=True)
    for process in [*processes, before, replacement]:
        try:
            os.kill(process, 0)
        except ProcessLookupError:
            pass
        else:
            raise AssertionError(f"Owned PHP-FPM PID {process} remains")
    assert not any(path.exists() for path in sockets)
    print(f"PHP-FPM {versions} replied over private FastCGI, preserved the original choice and released both owners.")
