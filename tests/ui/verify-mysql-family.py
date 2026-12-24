"""Run two MySQL and two MariaDB releases through the normal macOS application."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
from contextlib import ExitStack
from urllib.parse import quote

from mysql_release import release as expected_release
from native_window import live_window
from node_window import application_environment, show_node_navigation


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--mysql", type=Path, nargs=2, help="Omit to test MariaDB alone")
parser.add_argument("--mariadb", type=Path, nargs=2, required=True)
parser.add_argument("--screenshots-dir", type=Path)
parser.add_argument("--original-fixtures", type=Path, help="Export matching snapshots for the original SQL family renderer")
args = parser.parse_args()
if args.screenshots_dir:
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)

families = [(name, [path.resolve(strict=True) for path in getattr(args, name)]) for name in ("mysql", "mariadb") if getattr(args, name)]
versions = {name: [expected_release(binary) for binary in bins] for name, bins in families}
series = {name: [".".join(version.split(".")[:2]) for version in releases] for name, releases in versions.items()}
assert all(len(set(releases)) == 2 for releases in series.values())


def shot(name):
    if not args.screenshots_dir:
        return ""
    return "\nawait app.screenshot(" + json.dumps(str((args.screenshots_dir / f"{name}.png").resolve())) + ")"


def enter(family):
    return (f'await app.waitFor("id:nav-{family}")\nawait app.press("id:nav-{family}")\n'
            f'await app.waitFor("id:{family}-tabs")\nawait app.press("id:tab-service")\n')


def select(bin):
    key = quote(str(bin), safe="")
    return (f'await app.waitFor("id:select-{key}")\nawait app.press("id:select-{key}")\n'
            f'await app.waitUntil(()=>app.accessibility("id:select-{key}")?.selected===true)\n')


def power(bin, start):
    action, next_action = ("start", "stop") if start else ("stop", "start")
    key = quote(str(bin), safe="")
    return (f'await app.waitUntil(()=>app.count("id:service-{action}-{key}") > 0 && app.enabled("id:service-{action}-{key}"),{{timeout:40000}})\n'
            f'await app.press("id:service-{action}-{key}")\n'
            f'await app.waitUntil(()=>app.count("id:service-{next_action}-{key}") > 0 && app.enabled("id:service-{next_action}-{key}"),{{timeout:40000}})\n')


def edit(family, text):
    editor = f"id:{family}-config-editor"
    return (f'await app.paste("{editor}",{{text:" "}})\nawait app.keyboard.press("mod+a")\n'
            f'await app.paste("{editor}",{{text:{json.dumps(text)}}})\n'
            'await app.keyboard.press("mod+s")\n'
            'await app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")), {timeout:20000})\n'
            'await app.press("id:notice-close")\n')


def find_log(query):
    needle = json.dumps("".join(query.lower().split()))
    return ('await app.waitUntil(()=>app.enabled("id:log-refresh"))\n'
            'await app.keyboard.press("mod+f")\nawait app.waitFor("id:log-search")\n'
            f'await app.paste("id:log-search",{{text:{json.dumps(query)}}})\n'
            'await app.press("id:log-find-next")\n'
            'await app.press("id:log-tools-close")\n'
            f'await app.waitUntil(()=>app.texts().join("").toLowerCase().replace(/\\s+/g, "").includes({needle}),{{timeout:15000}})')


def running(pid):
    try:
        os.kill(pid, 0)
        return True
    except ProcessLookupError:
        return False


with tempfile.TemporaryDirectory(prefix="flyenv-mysql-family-appkit-") as tmp:
    root = Path(tmp).resolve()
    home = root / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    saved = json.loads(visibility.read_text())
    saved["showItem"].update({"mysql": bool(args.mysql), "mariadb": True, "node": False, "mongodb": False})
    visibility.write_text(json.dumps(saved))
    env = application_environment(root, root / "fnm", root / "nvm")
    env["PATH"] = os.pathsep.join([*(str(bin.parent) for _, bins in families for bin in bins), env["PATH"]])
    with ExitStack() as stack:
        sockets = {(name, i): stack.enter_context(socket.socket()) for name, _ in families for i in range(2)}
        for listener in sockets.values():
            listener.bind(("127.0.0.1", 0))
        ports = {key: listener.getsockname()[1] for key, listener in sockets.items()}

    mirror = args.original_fixtures
    if mirror:
        mirror.mkdir(parents=True, exist_ok=True)
        profiles = {"mysql": {"base": "", "rows": []}}
        for name, bins in families:
            rows = [{"bin": str(bin), "path": str(bin.parent.parent) + "/",
                     "version": versions[name][i], "series": series[name][i]} for i, bin in enumerate(bins)]
            rows.sort(key=lambda row: tuple(map(int, row["version"].split("."))), reverse=True)
            profiles[name] = {"base": str(home / name), "rows": rows, "order": series[name]}
        (mirror / "profiles.json").write_text(json.dumps(profiles, indent=2))

    def receipt(name, i):
        data = home / name / f"data-{series[name][i]}"
        return data / ".flyenv-server.pid"

    def sql(name, bin, i, command, *, credentials=True, sock=None):
        auth = root / ("sql-credentials" if credentials else "sql-wrong")
        if not auth.exists():
            with os.fdopen(os.open(auth, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600), "w") as stream:
                stream.write("[client]\nuser=root\npassword=" + ("root" if credentials else "wrong-fixture-password") + "\n")
        transport = (["--protocol=TCP", "-h", "127.0.0.1", "-P", str(ports[name, i])]
                     if sock is None else ["--protocol=SOCKET", "--socket=" + str(sock)])
        return subprocess.run(
            [bin.with_name(name), "--defaults-file=" + str(auth), *transport, "--connect-timeout=3", "-BN"],
            env={"HOME": str(root), "PATH": "/usr/bin:/bin", "LC_ALL": "C"}, cwd=root,
            input=command, capture_output=True, text=True, timeout=15, check=credentials,
        )

    with live_window("App.tsx", home, env=env, startup_timeout=420, reject_log=("rebuilt App.tsx",)) as steps:
        for i in range(2):
            processes = {}
            for name, bins in families:
                current, release = bins[i], series[name][i]
                editor = f'id:{name}-config-editor'
                steps(enter(name) + select(current) + 'await app.press("id:tab-config")\n'
                      + f'await app.waitFor("{editor}")')
                config = home / name / f"my-{release}.cnf"
                error_log = home / name / f"error-{release}.log"
                slow_log = home / name / f"slow-{release}.log"
                contents = config.read_text().replace("port = 3306", f"port = {ports[name, i]}")
                if name == "mysql":
                    contents += f"\nport = {ports[name, i]}\n"
                address = Path(f"/tmp/flyenv-{name}-{ports[name, i]}.sock")
                assert "/tmp/mysql.sock" in contents or name == "mysql"
                contents = contents.replace("/tmp/mysql.sock", str(address))
                if name == "mysql" and str(address) not in contents:
                    contents += f"socket = {address}\n"
                assert contents.startswith("[mariadbd]" if name == "mariadb" else "[mysqld]")
                if name == "mariadb" and i == 1:
                    contents = contents.replace("[mariadbd]", "[mysqld]", 1)
                contents += "\nslow-query-log = 1\nlong-query-time = 0\n"
                socket_label = (f'await app.waitFor("id:mariadb-socket")\n'
                                f'await app.waitUntil(()=>app.texts().includes("Unix socket ({release}) · {address}"))\n'
                                if name == "mariadb" else "")
                steps(edit(name, contents) + 'await app.press("id:config-check")\n'
                      'await app.waitUntil(()=>app.texts().some(s=>s.includes("Configuration check passed")), {timeout:15000})\n'
                      'await app.press("id:notice-close")' + shot(f"{name}-{release}-config") + '\n'
                      'await app.press("id:tab-service")\n' + power(current, True) +
                      socket_label + shot(f"{name}-{release}-service"))
                assert config.read_text() == contents
                if mirror:
                    (mirror / f"{name}-{release}-config.txt").write_bytes(config.read_bytes())
                marker = name + "-" + release
                connected = sql(name, current, i, "SELECT VERSION(), @@port, @@datadir, @@socket;").stdout.strip().split("\t")
                assert connected[0].startswith(versions[name][i]), connected
                assert connected[1] == str(ports[name, i]), connected
                assert Path(connected[2]).resolve() == receipt(name, i).parent
                sock = Path(connected[3])
                assert sock.is_socket() and sock == address
                assert sql(name, current, i, "SELECT VERSION();", credentials=False).returncode != 0
                created = sql(name, current, i,
                              "CREATE DATABASE proof; CREATE TABLE proof.data(value VARCHAR(32)); "
                              f"INSERT INTO proof.data VALUES ('{marker}'); SELECT value FROM proof.data;",
                              sock=sock).stdout.strip()
                assert created == marker
                processes[name] = int(receipt(name, i).read_text().strip())
                if i == 1:
                    indicator = f'await app.waitFor("id:service-stop-{quote(str(current), safe="")}")'
                    steps(select(bins[0]) + indicator + "\n" + socket_label +
                          shot(f"{name}-{release}-other-selection") + '\n' + select(current))
                    assert running(processes[name])
                else:
                    steps('await app.press("id:tab-config")\n' + f'await app.waitFor("{editor}")\n'
                          + edit(name, contents + "max-connections = 66\n"))
                    until = time.monotonic() + 35
                    while time.monotonic() < until:
                        try:
                            replacement = int(receipt(name, i).read_text().strip())
                        except (FileNotFoundError, ValueError):
                            replacement = 0
                        if replacement and replacement != processes[name]:
                            result = sql(name, current, i, "SELECT @@max_connections;", credentials=False)
                            if "Access denied" in result.stderr:
                                break
                        time.sleep(0.1)
                    assert replacement and replacement != processes[name] and not running(processes[name])
                    processes[name] = replacement
                    assert sql(name, current, i, "SELECT @@max_connections;").stdout.strip() == "66"
                probe = "flyenv-slow-proof-" + marker
                assert sql(name, current, i, f"SELECT '{probe}';").stdout.strip() == probe
                assert "ready for connections" in error_log.read_text().lower()
                assert probe in slow_log.read_text()
                steps('await app.press("id:tab-error-log")\n' + f'await app.waitFor("id:{name}-error-log")\n' +
                      find_log("ready for connections")
                      + shot(f"{name}-{release}-error-log") + '\n'
                      + 'await app.press("id:tab-slow-log")\n' + f'await app.waitFor("id:{name}-slow-log")\n' +
                      find_log(probe)
                      + shot(f"{name}-{release}-slow-log"))
                if mirror:
                    for view, log in (("error-log", error_log), ("slow-log", slow_log)):
                        (mirror / f"{name}-{release}-{view}.txt").write_bytes(log.read_bytes())
                if args.screenshots_dir:
                    for document in (config, error_log, slow_log):
                        (args.screenshots_dir / f"{name}-{document.name}").write_bytes(document.read_bytes())
            for name, bins in families:
                assert sql(name, bins[i], i, "SELECT value FROM proof.data;").stdout.strip() == name + "-" + series[name][i]
                assert running(processes[name])
            for name, bins in families:
                steps(enter(name) + power(bins[i], False))
                assert not receipt(name, i).exists(), f"{name} {series[name][i]} kept its live PID file"
                assert not running(processes[name]), f"{name} {series[name][i]} kept its server process"
                with socket.socket() as probe:
                    assert probe.connect_ex(("127.0.0.1", ports[name, i])) != 0
                print(f"{name} {versions[name][i]} SQL and both native logs, port {ports[name, i]}, stopped PID {processes[name]}", flush=True)

    with live_window("App.tsx", home, env=env, startup_timeout=420, reject_log=("rebuilt App.tsx",)) as steps:
        for name, bins in families:
            key = quote(str(bins[-1]), safe="")
            steps(enter(name) + f'await app.waitUntil(()=>app.accessibility("id:select-{key}")?.selected===true)')
            old, new = bins
            old_key = quote(str(old), safe="")
            next_key = quote(str(new), safe="")
            preferences = home / name / "preferences.json"
            with socket.socket() as occupied:
                occupied.bind(("127.0.0.1", 0))
                occupied.listen()
                target_port = occupied.getsockname()[1]
                config = home / name / f"my-{series[name][1]}.cnf"
                original_port = f"port = {ports[name, 1]}"
                text = config.read_text()
                assert text.count(original_port) == 1
                changed = text.replace(original_port, f"port = {target_port}")
                steps('await app.press("id:tab-config")\n'
                      + f'await app.waitFor("id:{name}-config-editor")\n'
                      + edit(name, changed) + 'await app.press("id:tab-service")')
                assert config.read_text() == changed
                ports[name, 1] = target_port
                steps(power(old, True))
                old_pid = int(receipt(name, 0).read_text().strip())
                assert sql(name, old, 0, "SELECT value FROM proof.data;").stdout.strip() == name + "-" + series[name][0]
                steps(f'await app.waitUntil(()=>app.accessibility("id:select-{old_key}")?.selected===true)')
                steps(f'await app.waitFor("id:service-start-{next_key}")\n'
                      f'await app.waitUntil(()=>app.enabled("id:service-start-{next_key}"))\n'
                      f'await app.press("id:service-start-{next_key}")\n'
                      f'await app.waitUntil(()=>app.texts().some(s=>s.includes("Cannot bind loopback port {ports[name, 1]}")),{{timeout:20000}})\n'
                      'await app.press("id:message-close")\n'
                      f'await app.waitUntil(()=>app.accessibility("id:select-{old_key}")?.selected===true)')
                assert json.loads(preferences.read_text())["selected"] == str(old)
                assert int(receipt(name, 0).read_text().strip()) == old_pid
                assert not receipt(name, 1).exists()
                assert sql(name, old, 0, "SELECT value FROM proof.data;").stdout.strip() == name + "-" + series[name][0]
            steps(power(new, True) +
                  f'await app.waitUntil(()=>app.accessibility("id:select-{next_key}")?.selected===true)' +
                  shot(name + "-direct-switch"))
            assert json.loads(preferences.read_text())["selected"] == str(new)
            assert not receipt(name, 0).exists() and not running(old_pid)
            with socket.socket() as probe:
                assert probe.connect_ex(("127.0.0.1", ports[name, 0])) != 0
            new_pid = int(receipt(name, 1).read_text().strip())
            assert old_pid != new_pid
            assert sql(name, new, 1, "SELECT value FROM proof.data;").stdout.strip() == name + "-" + series[name][1]
            steps(power(new, False))
            assert not receipt(name, 1).exists() and not running(new_pid)
            print(f"{name} occupied port preserved {old_pid}, direct switch acquired {new_pid}", flush=True)
    print("All tested authenticated SQL profiles retained independent data after reopening", flush=True)
