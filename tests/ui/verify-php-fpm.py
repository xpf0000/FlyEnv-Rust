"""Start two PHP-FPM installations in a development window or an unpacked macOS app."""
import argparse
import hashlib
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
        for identity in ids:
            drive(child, 'press', 'service-start-' + identity)
            drive(child, 'enabled', 'service-stop-' + identity)
        processes = [pid(directory) for directory in data]
        assert processes[0] != processes[1]
        sockets = [endpoint(process) for process in processes]
        assert sockets[0] != sockets[1]
        for index, path in enumerate(sockets):
            check_response(index, path)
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
    enter = wait("nav-php") + click("nav-php") + wait("php-tabs")
    with live_window("App.tsx", home, env=env, startup_timeout=420) as steps:
        steps(enter + wait("select-" + ids[0]) + wait("select-" + ids[1]) + click("select-" + ids[0])
              + 'await app.waitUntil(()=>app.accessibility("id:select-' + ids[0] + '")?.selected === true)\n')
        for id in ids:
            steps(wait("service-start-" + id) + click("service-start-" + id) + wait("service-stop-" + id))
        steps(wait("nav-php-fpm") + click("nav-php-fpm") + wait("service-stop-" + ids[0])
              + wait("service-stop-" + ids[1]) + click("nav-php"))
        processes = [pid(directory) for directory in data]
        assert processes[0] != processes[1]
        sockets = [endpoint(process) for process in processes]
        for i, path in enumerate(sockets):
            assert run_script(path, script)[:4] == [versions[i], "fpm-fcgi", str(data[i] / "php.ini"), "proof"]
        if args.screenshots_dir:
            args.screenshots_dir.mkdir(exist_ok=True, parents=True)
            steps("await app.screenshot(" + json.dumps(str((args.screenshots_dir / "php-fpm-running.png").resolve())) + ")")
        steps(click("details-" + ids[1]) + wait("php-open-ini") + click("php-open-ini") + wait("php-ini-editor"))
        original = (data[1] / "php.ini").read_text()
        contents = original + "\n[PHP]\nmemory_limit = 125M\n"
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
        steps(click("tab-service") + f'expect(app.accessibility("id:select-{ids[0]}")?.selected).toBe(true)\n'
              + click("service-stop-" + ids[0]) + wait("service-start-" + ids[0]))
        assert not sockets[0].exists()
        assert run_script(sockets[1], script)[:2] == [versions[1], "fpm-fcgi"]
        steps('app.onDialog(()=>"Confirm")\n' + click("sidebar-exit"), expect_exit=True)
    for process in [*processes, replacement]:
        try:
            os.kill(process, 0)
        except ProcessLookupError:
            pass
        else:
            raise AssertionError(f"Owned PHP-FPM PID {process} remains")
    assert not any(path.exists() for path in sockets)
    print(f"PHP-FPM {versions} replied over private FastCGI, preserved the original choice and released both owners.")
