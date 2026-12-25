"""Exercise PHP project bindings, a real server and independent FPM controls on macOS."""
import argparse
import json
import os
from pathlib import Path
import signal
import runpy
import shutil
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window, root
from packaged_window import await_result

ui = runpy.run_path(str(Path(__file__).with_name("verify-ruby-perl.py")))
wait, press, field, label, action, ready, closed = (
    ui[key] for key in ("wait", "press", "field", "label", "action", "ready", "closed"))
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--fpm", type=Path, nargs=2, required=True)
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--pid-file", action="store_true", help="Publish and verify the PHP server PID")
parser.add_argument("--tray", action="store_true", help="Stop the PHP project from the actual macOS tray")
parser.add_argument("--terminal", action="store_true", help="Use real macOS Terminal and stop via the project row")
args = parser.parse_args()
if args.terminal:
    args.pid_file = True
out = args.screenshots_dir.resolve()
out.mkdir(parents=True, exist_ok=True)


def shot(name):
    return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(out / (name + ".png")))})\n'


def select(index):
    name = versions[index] + "-" + str(kegs[index] / "bin/php")
    return label(name) + f'await app.press({json.dumps("text:" + name)})\n'


def response(index):
    info = ready(port)
    assert info[1:] == [versions[index], str(kegs[index] / "bin/php"), str(folders[1]), "private"], info
    pid = subprocess.check_output(["/usr/sbin/lsof", "-anP", f"-tiTCP:{port}", "-sTCP:LISTEN"], text=True)
    assert int(pid.strip()) == info[0]
    if args.pid_file:
        text = (folders[1] / "service.pid").read_text()
        assert (text.strip() if args.terminal else text) == str(info[0])
    print("PHP", info[1], port, info[0], flush=True)
    return info[0]


with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-php-project-") as tmp:
    base = Path(tmp).resolve()
    home, env = ui["sandbox"](base, dict(module="php", brew=[]))
    visibility = home / "module-visibility.json"
    prefs = json.loads(visibility.read_text())
    prefs["showItem"]["php-fpm"] = True
    if args.tray:
        prefs["showItem"] = {key: key in ("php", "php-fpm") for key in prefs["showItem"]}
        (home / "settings.json").write_text(json.dumps({
            "locale": "en", "theme": "light", "accent": "#409eff", "trayStyle": "modern",
        }))
    visibility.write_text(json.dumps(prefs))
    managers = base / "managers"
    for exe in ("port", "brew"):
        shutil.copyfile(root / "tests/fixtures/server-catalog/php.py", managers / exe)
    (managers / "php-test").touch()
    (managers / "tap").touch()
    env.update(PHPRC="/dev/null", PHP_INI_SCAN_DIR="")
    kegs, versions = [], []
    for binary in args.fpm:
        binary = binary.resolve(strict=True)
        version = subprocess.check_output([binary, "-n", "-v"], env=env, text=True).split()[1]
        keg = managers / "Cellar" / ("php@" + version.rsplit(".", 1)[0]) / version
        for name in ("bin/php", "sbin/php-fpm"):
            (keg / name).parent.mkdir(parents=True)
            subprocess.run(["/bin/cp", "-c", binary.parent.parent / name, keg / name], check=True)
        kegs.append(keg)
        versions.append(version)
    env["PATH"] = os.pathsep.join([*(str(keg / "sbin") for keg in kegs), env["PATH"]])
    folders = [base / "CLI worker", base / "PHP site"]
    for folder in folders:
        folder.mkdir()
    (folders[1] / "index.php").write_text(
        '<?php echo json_encode([getmypid(), PHP_VERSION, PHP_BINARY, getcwd(), getenv("VALUE")]);')
    (folders[1] / "fixture.env").write_text("VALUE=private\n")
    with socket.socket() as a, socket.socket() as b:
        for sock in (a, b):
            sock.bind(("127.0.0.1", 0))
        port, extra = (sock.getsockname()[1] for sock in (a, b))
    command = f"exec php -n -S 127.0.0.1:{port}"
    if args.pid_file:
        command = 'printf "%s\\n" $$ > service.pid; ' + command
    doc = home / "php/projects.json"
    enter = press("nav-php") + wait("php-tabs") + wait("project-add")
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=not args.terminal) as steps:
        steps(enter + 'await app.waitUntil(()=>!app.enabled("id:switch-php"))\n'
              + 'await app.hover("id:switch-php")\nawait app.wait(650)\n' + shot("empty")
              + 'expect(app.texts().some(s=>s.includes("Add a PHP project"))).toBe(true)\n')
        for i, folder in enumerate(folders):
            note = folder.name
            steps(press("project-add") + field("project-directory", folder) + field("project-comment", note)
                  + ("" if i else press("project-service")) + press("project-runtime") + select(i))
            if i:
                steps(field("project-command", command) + 'await app.keyboard.press("tab")\n'
                      + 'await app.scroll("id:project-editor-fields",420)\nawait app.wait(300)\n'
                      + field("project-port", port) + press("project-port-add") + field("project-port-0", extra)
                      + press("project-env-mode-file") + field("project-env-file", "fixture.env"))
                if args.pid_file:
                    steps('await app.scroll("id:project-editor-fields",740)\nawait app.wait(300)\n'
                          + field("project-pid", folder / "service.pid"))
            steps(shot("edit-" + str(i)) + press("project-save") + label(note))
            entry = json.loads(doc.read_text())[0]
            assert entry["comment"] == note and entry["isService"] == bool(i)
            assert entry["binBin"] == str(kegs[i] / "bin/php") and entry["binVersion"] == versions[i]
            assert f'#FlyEnv-ID-{entry["id"]}' in (folder / ".flyenv").read_text()
        if args.pid_file:
            assert entry["pidPath"] == str(folders[1] / "service.pid")
        assert entry["projectPort"] == port and entry["additionalProjectPorts"] == [extra]
        site, worker = [item["id"] for item in json.loads(doc.read_text())]
        run = "project-run-" + site
        if args.terminal:
            steps(press("project-more-" + site) + wait("project-terminal-" + site)
                  + press("project-terminal-" + site) + action(run, "Stop"))
            server = response(1)
            receipt = folders[1] / "service.pid"
            try:
                steps('await app.hover("id:' + run + '")\nawait app.wait(700)\n'
                      + label("Stop · PID " + str(server)) + shot("terminal-running"))
                # PID file replacement must never redirect stop to another task.
                with subprocess.Popen(["/bin/sleep", "25"]) as unrelated:
                    try:
                        receipt.write_text(str(unrelated.pid))
                        steps(press(run) + action(run, "Start") + shot("terminal-stopped"))
                        closed(port)
                        assert receipt.read_text() == str(unrelated.pid)
                        assert unrelated.poll() is None
                    finally:
                        unrelated.terminate()
                receipt.unlink()
                steps(press("project-more-" + site) + wait("project-terminal-" + site)
                      + press("project-terminal-" + site) + action(run, "Stop"))
                second = response(1)
                assert second != server
                server = second
                steps('app.onDialog(()=>"Confirm")\n' + press("sidebar-exit"), expect_exit=True)
                closed(port)
            finally:
                if subprocess.run(["/usr/sbin/lsof", "-anP", "-p", str(server), "-d", "cwd", "-Fn"],
                                  capture_output=True, text=True).stdout.splitlines()[-1:] == ["n" + str(folders[1])]:
                    os.kill(server, signal.SIGTERM)
            print("Real PHP Terminal PID, HTTP, replacement isolation, row stop and app exit passed.")
            raise SystemExit(0)
        steps(shot("list") + field("project-search", versions[1])
              + f'await app.waitUntil(()=>!app.count("id:project-row-{worker}"))\n'
              + 'await app.clear("id:project-search")\n' + wait("project-row-" + worker)
              + press("project-more-" + site) + wait("project-remove-" + site)
              + wait("project-open-PhpStorm-" + site) + shot("menu")
              + 'await app.keyboard.press("escape")\nawait app.scroll("id:project-scroll",-940)\n'
              + action(run, "Start") + press("switch-php") + action(run, "Stop"))
        pid = response(1)
        steps(shot("running") + press("nav-php-fpm")
              + wait("service-start-" + quote(str(kegs[1] / "sbin/php-fpm"), safe=""))
              + 'expect(app.count("id:tab-projects")).toBe(0)\n' + shot("fpm") + enter)
        assert response(1) == pid
        steps(press("project-logs-" + site) + wait("project-log-editor") + shot("logs")
              + press("project-file-close") + 'await app.scroll("id:project-scroll",-940)\n'
              + action(run, "Stop") + press(run) + action(run, "Start"))
        closed(port)
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=not args.tray) as steps:
        steps(enter + wait("project-row-" + worker) + action(run, "Start") + press(run) + action(run, "Stop"))
        response(1)
        quick = (field("project-search", " ") + 'await app.keyboard.press("tab")\n' * 3
                 + 'await app.keyboard.press("f2")\n'
                 + f'if (!app.count("id:project-quick-port-{site}")) await app.keyboard.press("space")\n'
                 + wait("project-quick-port-" + site))
        steps(quick + press("project-quick-version-" + site) + select(0)
              + field("project-quick-comment-" + site, "CLI switched")
              + f'await app.submit("id:project-quick-comment-{site}")\n' + label("CLI switched")
              + action(run, "Stop") + shot("switched"))
        assert json.loads(doc.read_text())[0]["binBin"] == str(kegs[0] / "bin/php")
        pid = response(0)
        if args.tray:
            source = base / "php-tray.swift"
            source.write_text(Path(__file__).with_name("mongodb-tray.swift").read_text().replace(
                '"tray-service-mongodb"', '"tray-service-php"'))
            helper = base / "tray"
            subprocess.run(["/usr/bin/swiftc", source, "-o", helper], check=True, timeout=120)
            host_pid = runpy.run_path(str(Path(__file__).with_name("verify-tools-json.py")))["host_pid"]
            steps('const main=app.window("main")\nawait main.pressClose()\n'
                  'await app.waitUntil(()=>main.state()?.visible===false)')
            assert response(0) == pid
            host = host_pid()
            subprocess.run([helper, host], check=True, timeout=20)

            def retired():
                with socket.socket() as client:
                    return client.connect_ex(("127.0.0.1", port)) != 0 and subprocess.run(
                        ["/bin/ps", "-p", str(pid)], capture_output=True).returncode != 0

            await_result(retired, "PHP tray stop did not release its PID and HTTP listener")
            assert host_pid() == host, "The same app host must survive the tray stop"
            print(f"Stopped PHP project PID {pid} from the actual tray with the main window hidden.")
        else:
            steps(press("switch-php") + action(run, "Start"))
        closed(port)
    assert not (managers / "mutations").exists()
    print("Private PHP CLI and PHP-FPM entries, service toggle, HTTP and persistence passed.")
