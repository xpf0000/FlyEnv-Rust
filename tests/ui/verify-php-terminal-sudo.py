"""Manually authorize an isolated PHP project launch in Terminal and verify its effective UID."""
import argparse
import json
from pathlib import Path
import runpy
import subprocess
import tempfile

from native_window import live_window
from packaged_window import await_result

ui = runpy.run_path(str(Path(__file__).with_name("verify-ruby-perl.py")))
press, wait, field = (ui[key] for key in ("press", "wait", "field"))
parser = argparse.ArgumentParser(description=__doc__)
entry = parser.add_mutually_exclusive_group()
entry.add_argument("--sidebar", action="store_true", help="Launch with the PHP sidebar switch")
entry.add_argument("--tray", choices=("classic", "modern"), help="Launch from a hidden main window")
args = parser.parse_args()

with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-php-terminal-sudo-") as temporary:
    base = Path(temporary).resolve()
    home, env = ui["sandbox"](base, dict(module="php", brew=[]))
    if args.tray:
        visibility = home / "module-visibility.json"
        prefs = json.loads(visibility.read_text())
        prefs["showItem"] = {key: key == "php" for key in prefs["showItem"]}
        visibility.write_text(json.dumps(prefs))
        (home / "settings.json").write_text(json.dumps({
            "locale": "en", "theme": "light", "accent": "#409eff", "trayStyle": args.tray,
        }))
        here = Path(__file__).resolve().parent
        panel = runpy.run_path(str(here / "verify-tools-json.py"))
        helper = base / "tray"
        source = here / "packaged-application.swift"
        if args.tray == "modern":
            source = base / "php-tray.swift"
            source.write_text((here / "mongodb-tray.swift").read_text().replace(
                '"tray-service-mongodb"', '"tray-service-php"'))
        subprocess.run(["/usr/bin/swiftc", source, "-o", helper], check=True, timeout=120)
    project = base / "PHP Terminal sudo test"
    project.mkdir()
    receipt = project / "effective-uid.txt"
    # An absolute working directory is supplied by the registered project.
    command = "/usr/bin/id -u > ./effective-uid.txt"
    with live_window("App.tsx", home, env=env, background=False, startup_timeout=900) as step:
        step(press("nav-php") + wait("php-tabs") + press("project-add")
             + field("project-directory", project) + field("project-comment", "PHP Terminal sudo test")
             + field("project-command", command) + press("project-sudo") + press("project-save")
             + wait("project-add") + ui["label"]("PHP Terminal sudo test"))
        rows = json.loads((home / "php/projects.json").read_text())
        [row] = rows
        assert row["path"] == str(project) and row["runCommand"] == command and row["isSudo"]
        run = "project-run-" + row["id"]
        assert not receipt.exists()
        print("Use the test app's Apple Events prompt if shown, then authorize sudo in Terminal.", flush=True)
        if args.tray:
            step('await app.waitUntil(()=>app.enabled("id:switch-php"))\n'
                 'const main=app.window("main")\nawait main.pressClose()\n'
                 'await app.waitUntil(()=>main.state()?.visible===false)')
            host = panel["host_pid"]()
            launch = [helper, host]
            if args.tray == "classic":
                launch.extend([panel["HOST"], "choose-classic-tray-command", "PHP"])
            subprocess.run(launch, check=True, timeout=30)
        elif args.sidebar:
            step(press("switch-php")
                 + 'await app.waitUntil(() => app.texts().some(text => text.includes("Sent to Terminal.") || text.includes("已从终端执行")), {timeout:25000})\n')
        else:
            step('await app.scroll("id:project-scroll",940)\n' + press(run))
        await_result(receipt.is_file, "Terminal did not produce the authorized UID receipt", timeout=120)
        assert receipt.read_text() == "0\n" and receipt.stat().st_uid == 0
        if args.tray:
            assert panel["host_pid"]() == host
        origin = f"PHP {args.tray} tray" if args.tray else "PHP sidebar" if args.sidebar else "PHP project row"
        print(f"{origin} dispatched to Terminal and wrote effective UID 0.", flush=True)
