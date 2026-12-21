"""Run two real PostgreSQL installations through the normal macOS application."""
import argparse
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--pg-ctl", type=Path, nargs=2, required=True)
parser.add_argument("--screenshots-dir", type=Path)
parser.add_argument("--original-fixtures", type=Path, help="Export the exact data displayed by the original-renderer replay")
args = parser.parse_args()
bins = [path.resolve(strict=True) for path in args.pg_ctl]
versions = [subprocess.check_output([bin, "--version"], text=True).split()[2] for bin in bins]
majors = [version.split(".")[0] for version in versions]
assert len(set(majors)) == 2
if args.screenshots_dir:
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)


def free_ports():
    with socket.socket() as first, socket.socket() as second:
        for server in (first, second):
            server.bind(("127.0.0.1", 0))
        return [first.getsockname()[1], second.getsockname()[1]]


def process_gone(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return True
    return False


def screenshot(name):
    if not args.screenshots_dir:
        return ""
    path = json.dumps(str((args.screenshots_dir / f"{name}.png").resolve()))
    return f"\nawait app.screenshot({path})"


def select(index):
    key = quote(str(bins[index]), safe="")
    return (f'await app.waitFor("id:select-{key}")\nawait app.press("id:select-{key}")\n'
            f'await app.waitUntil(()=>app.accessibility("id:select-{key}")?.selected===true)\n')


def control(index, start):
    action, next_action = ("start", "stop") if start else ("stop", "start")
    key = quote(str(bins[index]), safe="")
    return (f'await app.waitUntil(()=>app.count("id:service-{action}-{key}") > 0 && app.enabled("id:service-{action}-{key}"),{{timeout:25000}})\n'
            f'await app.press("id:service-{action}-{key}")\n'
            f'await app.waitUntil(()=>app.count("id:service-{next_action}-{key}") > 0 && app.enabled("id:service-{next_action}-{key}"),{{timeout:25000}})\n')


def save(contents):
    return ('await app.paste("id:postgresql-config-editor",{text:" "})\n'
            'await app.keyboard.press("mod+a")\n'
            f'await app.paste("id:postgresql-config-editor",{{text:{json.dumps(contents)}}})\n'
            'await app.keyboard.press("mod+s")\n'
            'await app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")))\n'
            'await app.press("id:notice-close")\n')


enter = ('await app.waitFor("id:nav-postgresql")\nawait app.press("id:nav-postgresql")\n'
         'await app.waitFor("id:postgresql-tabs")\nawait app.press("id:tab-service")\n')

with tempfile.TemporaryDirectory(prefix="flyenv-postgresql-workflow-") as tmp:
    root = Path(tmp).resolve()
    home = root / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    saved = json.loads(visibility.read_text())
    saved["showItem"].update({"postgresql": True, "node": False})
    visibility.write_text(json.dumps(saved))
    (home / "settings.json").write_text(json.dumps(dict(locale="en", theme="light", accent="#409eff")))
    env = application_environment(root, root / "fnm", root / "nvm")
    env["PATH"] = os.pathsep.join([*(str(bin.parent) for bin in bins), env["PATH"]])
    profiles = [home / "postgresql" / f"postgresql{major}" for major in majors]
    ports = free_ports()
    mirror = args.original_fixtures
    if mirror:
        mirror.mkdir(parents=True, exist_ok=True)
        rows = [{"version": versions[i], "bin": str(bins[i]), "path": str(bins[i].parent.parent) + "/",
                 "directory": str(profiles[i])} for i in sorted(range(len(bins)), key=lambda i: int(majors[i]), reverse=True)]
        (mirror / "profiles.json").write_text(json.dumps({"base": str(home / "postgresql"), "rows": rows}, indent=2))

    def pidfile(index):
        return (profiles[index] / "postmaster.pid").read_text().splitlines()

    def sql(index, statement):
        receipt = pidfile(index)
        assert Path(receipt[1]).resolve() == profiles[index], receipt
        assert int(receipt[3]) == ports[index], receipt
        socket_path = Path(receipt[4])
        assert socket_path.stat().st_mode & 0o777 == 0o700
        result = subprocess.check_output([
            bins[index].with_name("psql"), "-XAtq", "-v", "ON_ERROR_STOP=1", "-h", socket_path,
            "-p", str(ports[index]), "-U", "root", "-d", "postgres", "-c", statement,
        ], cwd=root, env={"HOME": str(root), "LC_ALL": "C", "PATH": "/usr/bin:/bin"}, text=True, timeout=12)
        return result.strip()

    with live_window("App.tsx", home, env=env) as steps:
        steps(enter)
        for i, major in enumerate(majors):
            profile = json.dumps(str(profiles[i]))
            key = quote(str(bins[i]), safe="")
            steps(select(i) + 'await app.waitFor("id:postgresql-data-directory")\n'
                  f'await app.waitUntil(()=>app.texts().some(s=>s.includes({profile})))\n'
                  f'await app.press("id:details-{key}")\nawait app.press("id:postgresql-profile-{key}")\n'
                  'await app.waitUntil(()=>app.enabled("id:postgresql-initialize"))\n'
                  'app.onDialog(()=>"Confirm")\nawait app.press("id:postgresql-initialize")\n'
                  'await app.waitUntil(()=>app.texts().includes("Data directory is ready"),{timeout:90000})\nawait app.press("id:postgresql-profile-close")\n'
                  'await app.press("id:tab-config")\nawait app.waitFor("id:postgresql-config-editor")')
            cfg = profiles[i] / "postgresql.conf"
            contents = f"# PostgreSQL {major} workflow fixture\n" + cfg.read_text() + f"\nlisten_addresses = '127.0.0.1'\nport = {ports[i]}\n"
            steps(save(contents) + 'await app.press("id:config-check")\n'
                  'await app.waitUntil(()=>app.texts().some(s=>s.includes("Configuration check passed")))\n'
                  'await app.press("id:notice-close")\n'
                  'await app.press("id:tab-service")\nawait app.press("id:tab-config")\n'
                  f'await app.waitUntil(()=>app.texts().includes("# PostgreSQL {major} workflow fixture"))' + screenshot(f"postgresql-{major}-config") + '\n'
                  'await app.press("id:tab-service")\n' + control(i, True) +
                  'await app.waitFor("id:postgresql-pgadmin-open")\nawait app.waitFor("id:postgresql-data-directory")\n'
                  'expect(app.count("id:postgresql-initialize")).toBe(0)\n'
                  'expect(app.enabled("id:postgresql-change-dir")).toBe(false)\n'
                  'expect(app.layout("id:postgresql-change-dir").y<128).toBe(true)\n'
                  + screenshot(f"postgresql-{major}-service") +
                  f'\nawait app.press("id:details-{key}")\n'
                  f'await app.press("id:postgresql-profile-{key}")\n'
                  'await app.waitFor("id:postgresql-socket-directory")\nawait app.press("id:postgresql-profile-close")')
            assert cfg.read_text() == contents
            if mirror:
                shutil.copyfile(cfg, mirror / f"postgresql-{major}.conf")
                shutil.copyfile(cfg.with_name("postgresql.conf.default"), mirror / f"postgresql-{major}.default.conf")
            pid = int(pidfile(i)[0])
            assert sql(i, f"CREATE TABLE proof (series text); INSERT INTO proof VALUES ('{major}'); SELECT series FROM proof;") == major
            server_version = sql(i, "SHOW server_version")
            assert server_version.split()[0] == versions[i], server_version
            if i == 0:
                steps('await app.press("id:tab-config")\nawait app.waitFor("id:postgresql-config-editor")\n'
                      + save(contents + "max_connections = 42\n"))
                until = time.monotonic() + 25
                while time.monotonic() < until:
                    receipt = profiles[i] / "postmaster.pid"
                    try:
                        lines = pidfile(i)
                    except FileNotFoundError:
                        lines = []
                    if lines and lines[-1].strip() == "ready" and int(lines[0]) != pid:
                        break
                    time.sleep(0.1)
                assert int(pidfile(i)[0]) != pid and process_gone(pid)
                assert sql(i, "SHOW max_connections") == "42"
                pid = int(pidfile(i)[0])
            if i == 1:
                other = i - 1
                other_cfg = profiles[other] / "postgresql.conf"
                original_owner_cfg = cfg.read_bytes()
                other_contents = other_cfg.read_text() + "\n# saved while another profile was running\n"
                steps('await app.setViewport(860,640)\n' + select(other) +
                      f'await app.waitUntil(()=>app.texts().includes({json.dumps(str(profiles[other]))}))\n'
                      'expect(app.enabled("id:postgresql-change-dir")).toBe(false)' +
                      screenshot(f"postgresql-{major}-owner-with-other-selection") +
                      '\nawait app.setViewport(1200,800)\nawait app.press("id:tab-config")\n'
                      f'await app.waitUntil(()=>app.texts().includes("# PostgreSQL {majors[other]} workflow fixture"))\n' +
                      save(other_contents))
                assert other_cfg.read_text() == other_contents
                steps('await app.press("id:tab-logs")\nawait app.waitFor("id:postgresql-log")\n'
                      f'await app.waitUntil(()=>app.texts().join("").includes("port {ports[other]}"))\n'
                      'await app.press("id:tab-service")\n' + select(i))
                assert cfg.read_bytes() == original_owner_cfg and int(pidfile(i)[0]) == pid
                assert not (profiles[other] / "postmaster.pid").exists()
                assert sql(i, "SELECT series FROM proof") == major
            steps('await app.press("id:tab-logs")\nawait app.waitFor("id:postgresql-log")\n'
                  'expect(app.count("id:postgresql-log-files")).toBe(0)\n'
                  'expect(app.layout("id:postgresql-log").y<110).toBe(true)\n'
                  'await app.waitUntil(()=>app.enabled("id:log-refresh"))\nawait app.press("id:log-refresh")\n'
                  'await app.waitUntil(()=>app.texts().join("").includes("ready to accept connections"))' +
                  screenshot(f"postgresql-{major}-log"))
            if mirror:
                shutil.copyfile(profiles[i] / "pg.log", mirror / f"postgresql-{major}.log")
            steps('await app.press("id:tab-service")\n' + control(i, False))
            if i == 1:
                steps('await app.press("id:tab-logs")\nawait app.waitUntil(()=>app.enabled("id:log-clear"))\n'
                      'app.onDialog(()=>"Cancel")\nawait app.press("id:log-clear")\n'
                      'await app.waitUntil(()=>app.enabled("id:log-clear"))')
                assert (profiles[i] / "pg.log").stat().st_size > 0
                steps('app.onDialog(()=>"Confirm")\nawait app.press("id:log-clear")\n'
                      'await app.waitFor("id:notice-close")\nawait app.press("id:notice-close")\n'
                      'await app.press("id:tab-service")')
                assert (profiles[i] / "pg.log").stat().st_size == 0
            assert process_gone(pid) and not (profiles[i] / "postmaster.pid").exists()
            with socket.socket() as probe:
                assert probe.connect_ex(("127.0.0.1", ports[i])) != 0
            if args.screenshots_dir:
                for document in (cfg, profiles[i] / "pg.log"):
                    (args.screenshots_dir / f"postgresql-{major}-{document.name}").write_bytes(document.read_bytes())
            print(f"PostgreSQL {versions[i]} AppKit, port {ports[i]}, stopped PID {pid}", flush=True)

    with live_window("App.tsx", home, env=env) as steps:
        last_key = quote(str(bins[-1]), safe="")
        steps(enter + f'await app.waitUntil(()=>app.accessibility("id:select-{last_key}")?.selected===true)')
        for i, major in enumerate(majors):
            steps(control(i, True))
            assert sql(i, "SELECT series FROM proof") == major
            steps(control(i, False))
        preferences = home / "postgresql" / "preferences.json"
        first_key = quote(str(bins[0]), safe="")
        with socket.socket() as blocked_port:
            blocked_port.bind(("127.0.0.1", 0))
            blocked_port.listen()
            target_port = blocked_port.getsockname()[1]
            cfg = profiles[0] / "postgresql.conf"
            text = cfg.read_text()
            active_port = f"\nport = {ports[0]}\n"
            assert text.count(active_port) == 1
            changed = text.replace(active_port, f"\nport = {target_port}\n")
            steps(select(0) + 'await app.press("id:tab-config")\n'
                  'await app.waitFor("id:postgresql-config-editor")\n' + save(changed)
                  + 'await app.press("id:tab-service")\n'
                  + f'await app.press("id:service-start-{first_key}")\n'
                  + 'await app.waitFor("id:message-error")\nawait app.wait(500)\n'
                  'expect(app.count("id:message-error")).toBe(1)\n'
                  'expect(app.count("id:notice-close")).toBe(0)\n'
                  + screenshot("postgresql-start-error") +
                  '\nawait app.press("id:message-close")\n'
                  'await app.waitUntil(()=>!app.count("id:message-error"))\n'
                  'expect(app.texts().some(t=>t.includes("FATAL") || t.includes("Cannot bind"))).toBe(false)\n'
                  + control(1, True))
            assert cfg.read_text() == changed
            ports[0] = target_port
            previous = int(pidfile(1)[0])
            steps(f'await app.waitUntil(()=>app.accessibility("id:select-{last_key}")?.selected===true)')
            steps(f'await app.waitUntil(()=>app.enabled("id:service-start-{first_key}"))\n'
                  f'await app.press("id:service-start-{first_key}")\n'
                  'await app.waitFor("id:message-error")\n'
                  'expect(app.count("id:notice-close")).toBe(0)\n'
                  'expect(app.texts().filter(line=>line.includes("Cannot bind")).length).toBe(1)\n'
                  'expect(Math.abs(app.layout("id:message-error").y-16)<1).toBe(true)\n'
                  + screenshot("postgresql-bind-error") +
                  '\nawait app.press("id:message-close")\n'
                  f'expect(app.accessibility("id:select-{last_key}")?.selected).toBe(true)')
            assert json.loads(preferences.read_text())["selected"] == str(bins[1])
            assert int(pidfile(1)[0]) == previous and sql(1, "SELECT series FROM proof") == majors[1]
            assert not (profiles[0] / "postmaster.pid").exists()
        steps(control(0, True))
        steps(f'await app.waitUntil(()=>app.accessibility("id:select-{first_key}")?.selected===true)')
        steps('await app.waitFor("id:postgresql-data-directory")' + screenshot("postgresql-direct-switch"))
        assert json.loads(preferences.read_text())["selected"] == str(bins[0])
        acquired = int(pidfile(0)[0])
        assert previous != acquired
        assert process_gone(previous) and not (profiles[1] / "postmaster.pid").exists()
        assert sql(0, "SELECT series FROM proof") == majors[0]
        steps(control(0, False))
        assert process_gone(acquired)
        print(f"PostgreSQL occupied port preserved {previous}, direct switch acquired {acquired}", flush=True)
    print(f"Both versions {versions} retained separate SQL data after reopening the application", flush=True)
