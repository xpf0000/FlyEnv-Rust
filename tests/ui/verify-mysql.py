"""MySQL-only AppKit product route. Run against a new profile, never existing databases."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
from contextlib import contextmanager
import signal
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser()
parser.add_argument("output", type=Path)
parser.add_argument("--mysql", type=Path, default=Path("/opt/homebrew/opt/mysql/bin/mysqld"))
parser.add_argument("--php", type=Path)
parser.add_argument("--scenario", choices=["management", "site", "packages", "reset"], default="management")
args = parser.parse_args()
args.output.mkdir(parents=True, exist_ok=True)
server = args.mysql.resolve(strict=True)
key = quote(str(server), safe="")
version = subprocess.check_output([server, "--version"], text=True).split("Ver ")[1].split()[0]
series = ".".join(version.split(".")[:2])


def wait(element):
    return f'await app.waitFor("id:{element}", {{timeout:30000}})\n'


def press(element):
    return f'await app.waitUntil(()=>app.count("id:{element}") && app.enabled("id:{element}"),{{timeout:40000}})\nawait app.press("id:{element}")\n'


def paste(element, value):
    return wait(element) + f'await app.paste("id:{element}",{{text:{json.dumps(value)}}})\n'


def shot(name):
    return f'await app.screenshot({json.dumps(str(args.output.resolve() / (name+".png")))})\n'


def eventually(fn, timeout=20):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if fn():
            return
        time.sleep(.1)
    raise AssertionError("Timed out waiting for filesystem effect")


@contextmanager
def session():
    try:
        with live_window("App.tsx", home, env=env, startup_timeout=420, reject_log=("rebuilt App.tsx",)) as steps:
            try:
                yield steps
            except Exception:
                try:
                    steps(shot("failure-" + args.scenario))
                except Exception:
                    pass
                raise
    finally:
        # If a dev host dies, reap only its own server before removing the temporary profile.
        if pid.is_file():
            process = int(pid.read_text().strip())
            def ours():
                command = subprocess.run(["ps", "-p", str(process), "-o", "command="], text=True, capture_output=True).stdout
                return command.startswith(str(server) + " ") and f"--datadir={pid.parent} " in command
            if ours():
                os.kill(process, signal.SIGTERM)
                eventually(lambda: not ours(), 25)


with tempfile.TemporaryDirectory(prefix="flyenv-mysql-appkit-") as tmp:
    root = Path(tmp).resolve()
    home, backups = root / "data", root / "backups"
    home.mkdir()
    backups.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    saved = json.loads(visibility.read_text())
    saved["showItem"].update({"mysql": True, "node": False, "mongodb": False})
    visibility.write_text(json.dumps(saved))
    env = application_environment(root, root / "fnm", root / "nvm")
    env.update(HOME=str(root), HOMEBREW_NO_AUTO_UPDATE="1", HOMEBREW_NO_ANALYTICS="1")
    dirs = [str(server.parent)]
    if args.php:
        dirs += [str(args.php.resolve(strict=True).parent), str(args.php.resolve().parent.parent / "bin")]
    env["PATH"] = os.pathsep.join([*dirs, env["PATH"]])
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        port = listener.getsockname()[1]
    start = press("nav-mysql") + wait("mysql-tabs") + press("tab-service") + press("select-" + key)
    manage = press("details-" + key) + press("mysql-manage-" + key) + wait("mysql-add")
    ready = 'await app.waitUntil(()=>app.enabled("id:mysql-add"),{timeout:30000})\n'
    config = home / "mysql" / f"my-{series}.cnf"
    record = home / "mysql" / f"management-{series}.json"
    pid = home / "mysql" / f"data-{series}" / ".flyenv-server.pid"
    with session() as steps:
        steps(start)
        if args.scenario == "packages":
            steps(press("tab-versions") + wait("catalog-homepage") + press("tab-brew") +
                  'await app.waitUntil(()=>app.texts().some(t=>t.includes("mysql@")),{timeout:50000})\n' + shot("brew") +
                  press("tab-port") +
                  'await app.waitUntil(()=>app.texts().some(t=>t.includes("mysql57")),{timeout:50000})\n' + shot("port"))
        else:
            steps(press("tab-config") + wait("mysql-config-editor") + press("tab-common") + wait("common-port") +
                  'await app.waitUntil(()=>app.value("id:common-port")==="3306")\n' +
                  'await app.paste("id:common-port",{text:"0"})\nawait app.keyboard.press("mod+a")\n' +
                  paste("common-port", str(port)) + shot("common") + press("config-save") +
                  'await app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")), {timeout:20000})\n' +
                  press("notice-close") + press("tab-service") + press("service-start-" + key) + wait("mysql-socket") + (shot("service") if args.scenario == "management" else ""))
            assert f"port = {port}" in config.read_text()
        if args.scenario == "site":
            steps(press("mysql-phpmyadmin") + wait("mysql-admin-dialog") + shot("site-confirm") +
                  press("mysql-admin-cancel") + press("mysql-phpmyadmin") + press("mysql-admin-confirm") + shot("download"))
            eventually(lambda: any((home/"mysql").glob("phpMyAdmin-*/index.php")), 95)
            eventually(lambda: any("phpmyadmin.test" in p.read_text() for p in home.rglob("host.json")), 30)
            steps(press("mysql-admin-confirm"))
            cfg = next((home/"mysql").glob("phpMyAdmin-*/config.inc.php"))
            eventually(lambda: "private MySQL socket" in cfg.read_text())
            php = args.php.parent.parent / "bin/php"
            probe = """require $argv[1]; $s=$cfg['Servers'][1];
              $db=new mysqli($s['host'],'root','root','',0,$s['socket']);
              echo $db->query('SELECT @@port')->fetch_row()[0];"""
            def login():
                return subprocess.check_output([php, "-n", "-r", probe, cfg], text=True, timeout=10)
            assert login().strip() == str(port)
            steps(shot("site"))
            original = cfg.read_bytes()
            custom = original + b"// Preserve user additions.\n"
            cfg.write_bytes(custom)
            steps(press("mysql-phpmyadmin") +
                  'await app.waitUntil(()=>app.texts().some(t=>t.includes("Custom phpMyAdmin configuration preserved")))\n'
                  + shot("site-preserve"))
            assert cfg.read_bytes() == custom
            steps(press("notice-close") + press("service-stop-" + key) + wait("service-start-" + key))
            eventually(lambda: not pid.exists())
            assert "stopped" in login()
        elif args.scenario == "reset":
            before = pid.read_text()
            steps(manage + ready + press("mysql-root") + wait("mysql-reset") +
                  'app.onDialog(()=>"Cancel")\n' + press("mysql-reset") + wait("mysql-password"))
            assert before == pid.read_text() and not record.exists()
            steps(press("mysql-generate") + press("mysql-save") + wait("mysql-retry"))
            assert before == pid.read_text()
            steps(press("mysql-root") + wait("mysql-reset") +
                  'app.onDialog(()=>"Confirm")\n' + press("mysql-reset") +
                  'await app.waitUntil(()=>!app.count("id:mysql-editor") && app.enabled("id:mysql-add"),{timeout:25000})\n' +
                  'expect(app.count("id:mysql-retry")).toBe(0)\n' + shot("recovery"))
            assert before != pid.read_text()
            steps(press("mysql-toggle") + ready + press("mysql-close"))
            eventually(lambda: not pid.exists())
        elif args.scenario == "management":
            steps(manage + ready + shot("manage") + press("mysql-add") + wait("mysql-database") + 'expect(app.value("id:mysql-user")).toBe("")\n' + shot("add") +
                  paste("mysql-database", "sampledb") + press("mysql-collation") +
                  'await app.press("role:option[utf8mb4_bin]")\n' + press("mysql-submit") + wait("mysql-select-sampledb"))
            assert record.stat().st_mode & 0o077 == 0
            steps(ready + paste("mysql-mark-sampledb", "本地验收") + 'await app.keyboard.press("Enter")\n')
            eventually(lambda: "本地验收" in record.read_text())
            steps(press("mysql-select-sampledb") + press("mysql-dir") + press("mysql-dir-setting") + wait("mysql-directory"))
            steps(paste("mysql-directory", str(backups)) + press("mysql-submit") + ready)
            steps(press("mysql-backup") + ready + shot("backup"))
            eventually(lambda: len(list(backups.glob("*.sql"))) == 1)
            assert b"sampledb" in next(backups.glob("*.sql")).read_bytes()
            steps(press("mysql-close") + press("service-stop-" + key) + wait("service-start-" + key))
            eventually(lambda: not pid.exists())
    if args.scenario == "management":
        with session() as steps:
            steps(start + manage + press("mysql-toggle") + wait("mysql-select-sampledb") +
                  'expect(app.value("id:mysql-mark-sampledb")).toBe("本地验收")\n' +
                  press("mysql-toggle") + ready + press("mysql-close"))
            eventually(lambda: not pid.exists())
    print("PASSED", args.scenario, version)
