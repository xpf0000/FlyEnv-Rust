"""MySQL and MariaDB AppKit product route. Run against a new profile, never existing databases."""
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

from mysql_release import release as expected_release
from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser()
parser.add_argument("output", type=Path)
parser.add_argument("--mysql", type=Path, default=Path("/opt/homebrew/opt/mysql/bin/mysqld"))
parser.add_argument("--mariadb", type=Path)
parser.add_argument("--php", type=Path)
parser.add_argument("--site-network-pending", action="store_true",
                    help="Check phpMyAdmin completion in a fresh, unenrolled root with DNS enabled")
parser.add_argument("--scenario", choices=["toast", "transition", "management", "site", "packages", "install", "versions", "switch", "reset"], default="management")
args = parser.parse_args()
if args.site_network_pending and args.scenario != "site":
    parser.error("--site-network-pending requires --scenario site")
args.output.mkdir(parents=True, exist_ok=True)
family = "mariadb" if args.mariadb else "mysql"
if args.mariadb and args.scenario not in ("management", "site", "reset", "packages", "toast", "install"):
    parser.error("Unsupported MariaDB scenario")
server = (args.mariadb or args.mysql).resolve(strict=True)
key = quote(str(server), safe="")
version = expected_release(server)
series = ".".join(version.split(".")[:2])


def wait(element):
    return f'await app.waitFor("id:{element}", {{timeout:30000}})\n'


def press(element):
    return f'await app.waitUntil(()=>app.count("id:{element}") > 0 && app.enabled("id:{element}"),{{timeout:40000}})\nawait app.press("id:{element}")\n'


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
        for binary, stamp in [(server, pid), (alternate, alt_pid)]:
            if not stamp.is_file():
                continue
            process = int(stamp.read_text().strip())
            def ours():
                command = subprocess.run(["ps", "-p", str(process), "-o", "command="], text=True, capture_output=True).stdout
                return command.startswith(str(binary) + " ") and f"--datadir={stamp.parent} " in command
            if ours():
                os.kill(process, signal.SIGTERM)
                eventually(lambda: not ours(), 25)


with tempfile.TemporaryDirectory(prefix="flyenv-mysql-appkit-") as tmp:
    root = Path(tmp).resolve()
    home, backups = root / "data", root / "backups"
    home.mkdir()
    if args.site_network_pending:
        (home / "site-network.json").write_text(json.dumps(dict(enabled=True, writeHosts=False, ipv6=True)))
        (home / "settings.json").write_text(json.dumps(dict(locale="zh-CN" if args.mariadb else "en", theme="light", accent="#409eff")))
    backups.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    saved = json.loads(visibility.read_text())
    saved["showItem"].update({family: True, "node": False, "mongodb": False})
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
    start = press("nav-" + family) + wait(family + "-tabs") + press("tab-service") + press("select-" + key)
    manage = press("details-" + key) + press("mysql-manage-" + key) + wait("mysql-add")
    ready = 'await app.waitUntil(()=>app.enabled("id:mysql-add"),{timeout:30000})\n'
    config = home / family / f"my-{series}.cnf"
    record = home / family / f"management-{series}.json"
    pid = home / family / f"data-{series}" / ".flyenv-server.pid"
    alternate = Path("/opt/local/lib/mysql57/bin/mysqld").resolve()
    alt_key = quote(str(alternate), safe="")
    alt_pid = home / "mysql/data-5.7/.flyenv-server.pid"
    if args.mariadb and args.scenario == "reset":
        (home / "settings.json").write_text('{"locale":"zh-CN","theme":"dark","accent":"#409eff"}')
    elif args.mariadb and args.scenario == "management":
        (home / "settings.json").write_text('{"locale":"en","theme":"light","accent":"#409eff"}')
    elif args.scenario in ("packages", "versions", "switch", "management", "transition", "toast"):
        (home / "settings.json").write_text('{"locale":"zh-CN","theme":"light","accent":"#409eff"}')
    if args.scenario == "install":
        assert server.is_relative_to("/opt/homebrew/Cellar/" + family)
        (root / "fixture").touch()
        brew = root / "brew"
        fixture = (Path(__file__).resolve().parents[1] / "fixtures/mysql-catalog/brew").read_text()
        brew.write_text(fixture.replace("mysql", family).replace("9.6.0", version) if args.mariadb else fixture)
        brew.chmod(0o700)
        env["PATH"] = str(root) + os.pathsep + env["PATH"]
    custom = (args.mariadb and args.scenario == "install") or args.scenario in ("toast", "transition", "management", "site", "reset")
    address = Path(f"/tmp/flyenv app-{port}.sock" if custom else "/tmp/mysql.sock")
    edit_socket = ""
    if custom and not args.mariadb:
        edit_socket = ('await app.press("role:checkbox[socket]")\nawait app.press("role:checkbox[socket]")\n'
                       'await app.press("role:checkbox[socket]")\n'
                       'await app.paste("id:common-socket",{text:"x"})\nawait app.keyboard.press("mod+a")\n' +
                       paste("common-socket", str(address)))
    edit_port = 'await app.press("role:checkbox[port]")\n'
    if args.mariadb:
        edit_port = ""
        edit_socket = ('await app.paste("id:common-socket",{text:"x"})\nawait app.keyboard.press("mod+a")\n' +
                       paste("common-socket", str(address)))
    with session() as steps:
        steps(start)
        if args.mariadb and args.scenario == "management":
            steps('expect(app.texts().filter(t=>/^\\d+[.]\\d+[.]\\d+$/.test(t)).join(",")).toBe("12.3.2,11.8.8")\n' +
                  shot("stopped") + press("service-refresh") + wait("select-" + key))
        if args.mariadb and args.scenario == "reset":
            steps('await app.setViewport(800,700)\nawait app.wait(300)\n' + shot("narrow"))
        if args.scenario in ("management", "transition", "toast") and not (args.mariadb and args.scenario == "management"):
            steps('await app.setViewport(1451,1055)\nawait app.wait(300)\n')
        if args.scenario == "versions":
            expected = ["9.6.0", "8.4.13", "5.7.44"]
            if Path("/opt/homebrew/opt/mysql@8.0/bin/mysqld").is_file():
                expected.insert(2, "8.0.46")
            assert version in expected
            rows = ('expect(app.texts().filter(s=>/^[0-9]+[.][0-9]+[.][0-9]+$/.test(s)).join(",")).toBe("' + ','.join(expected) + '")\n' +
                    'expect(app.texts().some(s=>s.includes("Unix 套接字") || s.includes("PID ") || s==="已停止")).toBe(false)\n')
            steps(rows + press("service-refresh") +
                  'await app.waitUntil(()=>app.enabled("id:service-refresh"))\n' +
                  wait("select-" + key) + rows + shot("stopped-" + series))
            if args.php:
                steps(press("mysql-phpmyadmin") + wait("mysql-admin-dialog") + shot("admin-entry") + press("mysql-admin-cancel"))
        if args.scenario == "switch":
            assert alternate.is_file() and series != "5.7"
            steps('await app.setViewport(1448,1055)\nawait app.wait(300)\n' + shot("three-stopped"))
            steps(press("select-" + alt_key) + press("tab-config") + wait(family + "-config-editor") +
                  press("tab-common") + wait("common-port") +
                  'await app.press("role:checkbox[port]")\n' +
                  'await app.paste("id:common-port",{text:"0"})\nawait app.keyboard.press("mod+a")\n' +
                  paste("common-port", str(port)) + press("config-save") + wait("notice-close") +
                  press("notice-close") + press("tab-service") + press("select-" + key))
        if args.scenario in ("toast", "transition"):
            steps(press("tab-config") + wait(family + "-config-editor") + press("tab-common") + wait("common-port") +
                  edit_socket + edit_port + 'await app.paste("id:common-port",{text:"0"})\n'
                  'await app.keyboard.press("mod+a")\n' + paste("common-port", str(port)) +
                  press("config-save") + wait("notice-close") + press("notice-close") + press("tab-service") + manage + ready)
            for action in (() if args.scenario == "toast" else ("start", "restart", "stop")):
                during = (press("mysql-restart" if action == "restart" else "mysql-toggle") +
                      wait("mysql-transition") +
                      'expect(app.count("id:mysql-toggle")).toBe(0)\n'
                      'expect(app.count("id:mysql-restart")).toBe(0)\n'
                      'expect(app.enabled("id:mysql-add")).toBe(false)\n'
                      'expect(app.enabled("id:mysql-close")).toBe(true)\n'
                      'expect(app.enabled("id:mysql-admin")).toBe(true)\n'
                      'expect(app.layout("id:mysql-transition").x < app.layout("id:mysql-add").x).toBe(true)\n'
                      'expect(app.texts().some(t=>t.startsWith("加载中") || t.startsWith("Loading"))).toBe(false)\n' +
                      shot(action))
                if action == "stop" and series != "5.7":
                    # 8.0 can exit before AppKit returns from press(). Hold only this
                    # temporary server to observe the pending request, never the UI.
                    process = int(pid.read_text().strip())
                    command = subprocess.check_output(["ps", "-p", str(process), "-o", "command="], text=True)
                    if not (command.startswith(str(server) + " ") and f"--datadir={pid.parent} " in command
                            and f"--socket={address} " in command):
                        raise AssertionError("Unexpected test server")
                    os.kill(process, signal.SIGSTOP)
                    try:
                        steps(during)
                    finally:
                        os.kill(process, signal.SIGCONT)
                else:
                    steps(during)
                steps(ready + wait("mysql-toggle") +
                      'expect(app.count("id:mysql-transition")).toBe(0)\n' +
                      f'expect(app.count("id:mysql-restart")).toBe({int(action != "stop")})\n')
                assert pid.exists() == (action != "stop")
            with socket.socket() as occupied:
                occupied.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
                occupied.bind(("127.0.0.1", port))
                occupied.listen()
                toast = (wait("message-error") +
                         'expect(app.count("id:message-error")).toBe(1)\n'
                         'expect(Math.abs(app.layout("id:message-error").y-16)<1).toBe(true)\n'
                         'expect(Math.abs(app.layout("id:message-error").x+app.layout("id:message-error").width/2-725.5)<1.5).toBe(true)\n'
                         'expect(app.count("id:notice-close")).toBe(0)\n'
                         'expect(app.texts().filter(t=>t.includes("Cannot bind loopback port")).length).toBe(1)\n')
                steps(press("mysql-toggle") + ready + wait("mysql-toggle") + toast +
                      'expect(app.count("id:mysql-transition")).toBe(0)\n' + shot("failed-start") +
                      press("message-close") + 'await app.waitUntil(()=>!app.count("id:message-error"), {timeout:1000})\n'
                      'expect(app.count("id:mysql-manage")).toBe(1)\n')
                assert not pid.exists()
                if args.scenario == "toast":
                    steps(press("mysql-close") + press("service-start-" + key) + toast + shot("service-error") +
                          'await app.waitUntil(()=>!app.count("id:message-error"), {timeout:5000})\n')
                    assert not pid.exists()
        elif args.scenario == "install":
            # Only this private test manager advertises this synthetic release.
            change = "change-brew-" + family + "%408.91"
            terminal = "brew-task-terminal"
            end = "brew-task-end"
            versions = press("tab-versions") + press("tab-brew")
            done = 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:45000})\n'
            steps(press("tab-config") + wait(family + "-config-editor") + press("tab-common") + wait("common-port") +
                  edit_port + (edit_socket if args.mariadb else "") +
                  'await app.paste("id:common-port",{text:"0"})\nawait app.keyboard.press("mod+a")\n' +
                  paste("common-port", str(port)) + press("config-save") + wait("notice-close") + press("notice-close"))
            steps(versions + wait(change) +
                  ('expect(app.texts().filter(s=>/^mysql(@[0-9.]+)?$/.test(s)).join(",")).toBe("mysql,mysql@9.7,mysql@8.4,mysql@8.91,mysql@8.0")\n').replace("mysql", family) +
                  press(change) + wait(terminal) + f'expect(app.count("id:change-brew-{family}")).toBe(0)\n')
            eventually(lambda: (root / "started").exists())
            steps(shot("install") + press("tab-service") + press("service-start-" + key) + wait("service-stop-" + key) + shot("parallel"))
            before = pid.read_text()
            steps(versions + wait(terminal) + shot("reattached"))
            (root / "continue").touch()
            steps(done + shot("finished") + press(end) + wait(change))
            assert (root / "installed").exists() and pid.read_text() == before
            steps('app.onDialog(()=>"Confirm")\n' + press(change) + done + press(end) + wait(change))
            assert not (root / "installed").exists() and pid.read_text() == before
            (root / "fail").touch()
            steps(press(change) + done + 'expect(app.texts().some(s=>s.includes("17"))).toBe(true)\n' + shot("failed") + press(end))
            (root / "continue").unlink()
            (root / "started").unlink()
            steps(press(change) + wait(terminal))
            eventually(lambda: (root / "started").exists())
            steps(press(end) + wait(change) + press("tab-service"))
            assert pid.read_text() == before
            steps(press("service-stop-" + key))
            eventually(lambda: not pid.exists())
            assert (root / "calls").read_text().splitlines().count(f"install --formula --verbose homebrew/core/{family}@8.91") == 3
        elif args.mariadb and args.scenario == "packages":
            steps(press("tab-versions") + wait("catalog-homepage") + press("tab-brew") +
                  'await app.waitUntil(()=>app.texts().includes("mariadb@11.8"),{timeout:50000})\n' +
                  'expect(app.texts().includes("可用版本")).toBe(true)\n' + shot("brew") +
                  press("tab-port") +
                  'await app.waitUntil(()=>app.texts().some(t=>t.startsWith("mariadb-")),{timeout:50000})\n' + shot("port"))
        elif args.scenario == "packages":
            steps(press("tab-versions") + wait("catalog-homepage") + press("tab-brew") +
                  'await app.waitUntil(()=>app.count("id:upgrade-brew-mysql") > 0 && app.texts().includes("mysql@8.4"),{timeout:50000})\n' +
                  'expect(app.texts().filter(s=>/^mysql(@[0-9.]+)?$/.test(s)).join(",")).toBe("mysql,mysql@9.7,mysql@8.4,mysql@8.0")\n' +
                  'expect(app.texts().includes("可用版本")).toBe(true)\nexpect(app.count("id:notice-close")).toBe(0)\n' +
                  shot("brew") +
                  press("tab-port") +
                  'await app.waitUntil(()=>app.texts().some(t=>t.includes("mysql57")),{timeout:50000})\n' + shot("port"))
        else:
            # The common tab remains selected after changing versions.
            open_common = "" if args.scenario == "switch" else wait(family + "-config-editor") + press("tab-common")
            steps(press("tab-config") + open_common + wait("common-port") +
                  'await app.waitUntil(()=>app.value("id:common-port")==="3306")\n'
                  'expect(app.value("id:common-socket")).toBe("/tmp/mysql.sock")\n'
                  f'expect(app.accessibility("role:checkbox[socket]")?.checked).toBe("{str(bool(args.mariadb)).lower()}")\n' +
                  shot("defaults") + edit_socket + edit_port +
                  'await app.paste("id:common-port",{text:"0"})\nawait app.keyboard.press("mod+a")\n' +
                  paste("common-port", str(port)) + shot("common") + press("config-save") +
                  (wait("notice-success") if args.scenario == "site" else
                   'await app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved") || s.includes("保存") || s.includes("已存")), {timeout:20000})\n') +
                  press("notice-close") + press("tab-service") + press("service-start-" + key) + wait("service-stop-" + key) + (shot("service") if args.scenario == "management" else ""))
            assert f"port = {port}" in config.read_text()
            assert address.is_socket()
            reported = subprocess.check_output([server.with_name(family), "--no-defaults", "--protocol=SOCKET",
                                               "--socket=" + str(address), "-uroot", "-BN", "-e", "SELECT @@socket"],
                                              env=dict(env, MYSQL_PWD="root"), text=True)
            assert reported.strip() == str(address)
        if args.scenario == "versions":
            steps(rows + shot("running-" + series))
            sql = subprocess.check_output([server.with_name(family), "--no-defaults", "-h127.0.0.1", "-P", str(port),
                                           "-uroot", "-BN", "-e", "SELECT VERSION(),@@datadir"],
                                          env=dict(env, MYSQL_PWD="root"), text=True)
            release, data = sql.strip().split("\t")
            assert release == version and Path(data).resolve() == pid.parent
            steps(press("service-stop-" + key) + wait("service-start-" + key))
            eventually(lambda: not pid.exists())
        if args.scenario == "switch":
            previous = pid.read_text()
            steps(f'await app.hover("id:select-{alt_key}")\nawait app.wait(300)\n' + shot("hover") +
                  press("service-start-" + alt_key) + wait("service-stop-" + alt_key) +
                  'await app.hover("id:tab-service")\nawait app.wait(300)\n' + shot("three-switched"))
            assert not pid.exists() and alt_pid.read_text() != previous
            process = subprocess.check_output(["ps", "-p", alt_pid.read_text().strip(), "-o", "command="], text=True)
            assert process.startswith(str(alternate) + " ") and str(alt_pid.parent) in process
            steps(press("service-stop-" + alt_key) + wait("service-start-" + alt_key))
            eventually(lambda: not alt_pid.exists())
        if args.scenario == "site":
            steps(press("mysql-phpmyadmin") + wait("mysql-admin-dialog") +
                  'expect(app.texts().some(t=>t.includes("according to your site settings") || t.includes("按站点设置同步"))).toBe(true)\n' +
                  shot("site-confirm") + press("mysql-admin-cancel") +
                  'await app.waitUntil(()=>!app.count("id:mysql-admin-dialog"))\n')
            assert not list((home/family).glob("phpMyAdmin-*"))
            assert not any("phpmyadmin.test" in p.read_text() for p in home.rglob("host.json"))
            steps(press("mysql-phpmyadmin") + press("mysql-admin-confirm") + shot("download"))
            eventually(lambda: any((home/family).glob("phpMyAdmin-*/index.php")), 95)
            eventually(lambda: any("phpmyadmin.test" in p.read_text() for p in home.rglob("host.json")), 30)
            steps('await app.waitFor("text:100%")\n' +
                  f'expect(app.count("id:mysql-site-warning")).toBe({int(args.site_network_pending)})\n' +
                  shot("site-registration") + press("mysql-admin-confirm"))
            stored = (home / "hosts/host.json").read_bytes()
            cfg = next((home/family).glob("phpMyAdmin-*/config.inc.php"))
            eventually(lambda: "FlyEnv MySQL socket" in cfg.read_text())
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
            assert (home / "hosts/host.json").read_bytes() == stored
            steps(press("notice-close") + press("service-stop-" + key) + wait("service-start-" + key))
            eventually(lambda: not pid.exists())
            assert "stopped" in login()
        elif args.scenario == "reset":
            before = pid.read_text()
            cancel_reset = ('expect(app.texts().some(t=>t.includes("MariaDB")&&t.includes("重置"))).toBe(true)\n'
                            'let question=""\napp.onDialog(d=>{question=d.message;return "取消"})\n'
                            + press("mysql-reset") + 'await app.waitUntil(()=>question.includes("MariaDB")&&question.includes("root"))\n'
                            if args.mariadb else 'app.onDialog(()=>"Cancel")\n' + press("mysql-reset"))
            steps(manage + ready + press("mysql-root") + wait("mysql-reset") +
                  cancel_reset + wait("mysql-password"))
            assert before == pid.read_text() and not record.exists()
            steps(press("mysql-generate") + press("mysql-save") + wait("mysql-retry"))
            assert before == pid.read_text()
            steps(press("mysql-root") + wait("mysql-reset") +
                  ('app.onDialog(()=>"确定")\n' if args.mariadb else 'app.onDialog(()=>"Confirm")\n') + press("mysql-reset") +
                  'await app.waitUntil(()=>!app.count("id:mysql-editor") && app.enabled("id:mysql-add"),{timeout:25000})\n' +
                  'expect(app.count("id:mysql-retry")).toBe(0)\n' + shot("recovery"))
            assert before != pid.read_text()
            steps(press("mysql-toggle") + ready + press("mysql-close"))
            eventually(lambda: not pid.exists())
        elif args.scenario == "management":
            if args.mariadb and args.php:
                steps(press("mysql-phpmyadmin") + wait("mysql-admin-dialog") + shot("site-confirm") +
                      press("mysql-admin-cancel") + wait("service-stop-" + key))
                assert not list((home / family).glob("phpMyAdmin-*"))
            steps(manage + ready + shot("manage") + press("mysql-add") + wait("mysql-database") + 'expect(app.value("id:mysql-user")).toBe("")\n' + shot("add") +
                  (press("mysql-generate") if args.mariadb else "") + paste("mysql-database", "sampledb") + press("mysql-collation") +
                  ('await app.press("role:option[utf8mb4_uca1400_ai_ci]")\n' if args.mariadb else
                   'await app.press("role:option[utf8mb4_bin]")\n') + press("mysql-submit") + wait("mysql-select-sampledb"))
            if args.mariadb:
                collation = subprocess.check_output([server.with_name(family), "--no-defaults", "--protocol=SOCKET",
                    "--socket=" + str(address), "-uroot", "-BN", "-e",
                    "SELECT DEFAULT_COLLATION_NAME FROM information_schema.SCHEMATA WHERE SCHEMA_NAME='sampledb'"],
                    env=dict(env, MYSQL_PWD="root"), text=True)
                assert collation.strip() == "utf8mb4_uca1400_ai_ci", collation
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
            stopped = ('expect(app.texts().some(t=>t.includes("MariaDB")&&t.includes("run"))).toBe(true)\n'
                       + shot("stopped-drawer") if args.mariadb else "")
            steps(start + manage + stopped + press("mysql-toggle") + wait("mysql-select-sampledb") +
                  'expect(app.value("id:mysql-mark-sampledb")).toBe("本地验收")\n' +
                  press("mysql-toggle") + ready + press("mysql-close"))
            eventually(lambda: not pid.exists())
    if custom:
        assert not address.exists()
    print("PASSED", args.scenario, version)
