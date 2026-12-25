"""Start and stop a private HTTP project from the classic macOS tray."""
import argparse
import json
from pathlib import Path
import runpy
import socket
import subprocess
import tempfile

from native_window import live_window
from packaged_window import await_result

HERE = Path(__file__).resolve().parent
panel = runpy.run_path(str(HERE / "verify-tools-json.py"))
ui = runpy.run_path(str(HERE / "verify-ruby-perl.py"))
press, wait, field = ui["press"], ui["wait"], ui["field"]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--php", type=Path, required=True)
args = parser.parse_args()
php = args.php.resolve(strict=True)

with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-php-classic-") as temporary:
    base = Path(temporary).resolve()
    home, env = ui["sandbox"](base, dict(module="php", brew=[]))
    visibility = home / "module-visibility.json"
    prefs = json.loads(visibility.read_text())
    prefs["showItem"] = {key: key == "php" for key in prefs["showItem"]}
    visibility.write_text(json.dumps(prefs))
    (home / "settings.json").write_text(json.dumps({
        "locale": "en", "theme": "light", "accent": "#409eff", "trayStyle": "classic",
    }))
    project = base / "private project"
    project.mkdir()
    (project / "index.php").write_text("<?php echo json_encode([getmypid(), PHP_BINARY, getcwd()]);")
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        port = listener.getsockname()[1]
    helper = base / "tray"
    subprocess.run(["/usr/bin/swiftc", HERE / "packaged-application.swift", "-o", helper],
                   check=True, timeout=120)
    with live_window("App.tsx", home, env=env, background=False, startup_timeout=900) as step:
        step(press("nav-php") + wait("php-tabs") + press("project-add")
             + field("project-directory", project) + field("project-comment", "Private PHP tray")
             + field("project-command", f'exec "{php}" -n -S 127.0.0.1:{port}')
             + press("project-save") + ui["label"]("Private PHP tray")
             + 'await app.waitUntil(()=>app.enabled("id:switch-php"))\n')
        ui["closed"](port)
        host = panel["host_pid"]()
        step('const main=app.window("main")\nawait main.pressClose()\n'
             'await app.waitUntil(()=>main.state()?.visible===false)')
        command = [helper, host, panel["HOST"], "choose-classic-tray-command", "PHP"]
        subprocess.run(command, check=True, timeout=30)
        pid, binary, cwd = ui["ready"](port)
        assert Path(binary).resolve() == php and cwd == str(project)
        assert subprocess.check_output(["/usr/sbin/lsof", "-anP", f"-tiTCP:{port}", "-sTCP:LISTEN"],
                                       text=True).strip() == str(pid)
        subprocess.run(command, check=True, timeout=30)

        def stopped():
            with socket.socket() as client:
                return (client.connect_ex(("127.0.0.1", port)) != 0
                        and subprocess.run(["/bin/ps", "-p", str(pid)], capture_output=True).returncode != 0)

        await_result(stopped, "PHP classic tray did not release the HTTP listener and PID")
        assert panel["host_pid"]() == host
        print("Classic tray started and stopped the exact private PHP process with the main window hidden.")
