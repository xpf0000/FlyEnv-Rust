"""Verify two real PostgreSQL versions through an unpacked macOS app."""

import argparse
from contextlib import ExitStack
import json
from pathlib import Path
import socket
import subprocess
import tempfile
from urllib.parse import quote

from node_window import show_node_navigation
from packaged_window import await_result, launch_packaged


ROOT = Path(__file__).resolve().parents[2]


def verify(program, binaries, base):
    versions = [subprocess.check_output([binary, '--version'], text=True).split()[2] for binary in binaries]
    majors = [version.split('.')[0] for version in versions]
    assert len(set(majors)) == 2, 'Provide pg_ctl from two different PostgreSQL majors'
    rows = [quote(str(binary), safe='') for binary in binaries]
    home = base / 'app'
    for folder in (home, base / 'user', base / 'legacy'):
        folder.mkdir()
    show_node_navigation(home)
    visibility = home / 'module-visibility.json'
    settings = json.loads(visibility.read_text())
    settings['showItem'].update({'nginx': False, 'node': False, 'postgresql': True})
    visibility.write_text(json.dumps(settings))
    (home / 'settings.json').write_text('{"locale":"en","theme":"system","accent":"#07855c"}')
    profiles = [home / 'postgresql' / ('postgresql' + major) for major in majors]
    env = {'HOME': str(base / 'user'), 'PATH': '/usr/bin:/bin', 'LC_ALL': 'C'}

    helper = base / 'packaged-controls'
    subprocess.run(['/usr/bin/swiftc', ROOT / 'tests/ui/packaged-application.swift',
                    '-o', helper], check=True)

    def drive(child, action, name):
        subprocess.run([helper, str(child.pid), 'com.flyenv.native.poc', action, name],
                       check=True, timeout=21)

    def open_service(child):
        drive(child, 'press', 'nav-postgresql')
        drive(child, 'press', 'tab-service')

    def select(child, index):
        drive(child, 'press', 'select-' + rows[index])
        drive(child, 'selected', 'select-' + rows[index])

    def receipt(index):
        lines = (profiles[index] / 'postmaster.pid').read_text().splitlines()
        assert Path(lines[1]).resolve() == profiles[index]
        return int(lines[0]), int(lines[3]), Path(lines[4])

    def sql(index, statement):
        _, port, directory = receipt(index)
        assert directory.stat().st_mode & 0o777 == 0o700
        return subprocess.check_output(
            [binaries[index].with_name('psql'), '-XAtwq', '-v', 'ON_ERROR_STOP=1',
             '-h', directory, '-p', str(port), '-U', 'root', '-d', 'postgres', '-c', statement],
            cwd=base, env=env, timeout=10, text=True).strip()

    def control(child, index, start):
        action, after = ('start', 'stop') if start else ('stop', 'start')
        drive(child, 'press', f'service-{action}-{rows[index]}')
        drive(child, 'enabled', f'service-{after}-{rows[index]}')

    def gone(pid):
        return subprocess.run(['/bin/ps', '-p', str(pid), '-o', 'pid='], capture_output=True).returncode == 1

    def exit_app(child):
        drive(child, 'press', 'sidebar-exit')
        drive(child, 'press-title', 'Confirm')
        assert child.wait(25) == 0

    try:
        with ExitStack() as stack:
            reserved = [stack.enter_context(socket.socket()) for _ in binaries]
            for sock in reserved:
                sock.bind(('127.0.0.1', 0))
            ports = [sock.getsockname()[1] for sock in reserved]
            with launch_packaged(program, base, home) as child:
                open_service(child)
                for index, profile in enumerate(profiles):
                    select(child, index)
                    drive(child, 'press', 'details-' + rows[index])
                    drive(child, 'press', 'postgresql-profile-' + rows[index])
                    drive(child, 'press', 'postgresql-initialize')
                    drive(child, 'press-title', 'Confirm')
                    await_result((profile / 'postgresql.conf.default').is_file,
                                 'Private initialization did not publish a configuration', timeout=30)
                    drive(child, 'press', 'postgresql-profile-close')
                    major = majors[index]
                    assert (profile / 'PG_VERSION').read_text().strip() == major
                    conf = profile / 'postgresql.conf'
                    conf.write_text(conf.read_text() + f"\nlisten_addresses = '127.0.0.1'\nport = {ports[index]}\n")
                    reserved[index].close()
                    control(child, index, True)
                    pid, port, _ = receipt(index)
                    assert port == ports[index]
                    assert sql(index, 'SHOW server_version').split()[0] == versions[index]
                    sql(index, f"CREATE TABLE proof (series text); INSERT INTO proof VALUES ('{major}');")
                    assert sql(index, 'SELECT series FROM proof') == major
                    control(child, index, False)
                    assert gone(pid)
                    print(f'Release PostgreSQL {versions[index]} created and stopped its private database.', flush=True)
                exit_app(child)
            with launch_packaged(program, base, home) as child:
                open_service(child)
                drive(child, 'selected', 'select-' + rows[1])
                control(child, 1, True)
                previous, _, _ = receipt(1)
                assert sql(1, 'SELECT series FROM proof') == majors[1]
                control(child, 0, True)
                drive(child, 'selected', 'select-' + rows[0])
                current, _, _ = receipt(0)
                assert gone(previous) and current != previous
                assert sql(0, 'SELECT series FROM proof') == majors[0]
                exit_app(child)
                assert gone(current)
                for port in ports:
                    with socket.socket() as check:
                        assert check.connect_ex(('127.0.0.1', port)) != 0
            print('Release reopened both databases, switched versions, and reaped the private processes.', flush=True)
    finally:
        for index, profile in enumerate(profiles):
            try:
                pid, _, _ = receipt(index)
            except FileNotFoundError:
                continue
            command = subprocess.run(['/bin/ps', '-p', str(pid), '-o', 'command='],
                                     capture_output=True, text=True).stdout
            if str(binaries[index].with_name('postgres')) in command and str(profile) in command:
                subprocess.run([binaries[index], 'stop', '-D', profile, '-m', 'fast', '-w', '-t', '10'],
                               cwd=base, env=env, timeout=15, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--app', required=True, type=Path)
    parser.add_argument('--pg-ctl', required=True, type=Path, nargs=2)
    args = parser.parse_args()
    app = args.app.resolve(strict=True)
    subprocess.run(['/usr/bin/codesign', '--verify', '--deep', '--strict', app], check=True)
    with tempfile.TemporaryDirectory(prefix='flyenv-release-postgresql-', dir='/tmp') as temp:
        verify(app / 'Contents/MacOS/FlyEnvNativePoC',
               [p.resolve(strict=True) for p in args.pg_ctl], Path(temp).resolve())


if __name__ == '__main__':
    main()
