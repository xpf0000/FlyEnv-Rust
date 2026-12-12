"""Verify two installed Redis majors with private data through the unpacked macOS app."""

import argparse
from contextlib import ExitStack
import json
import os
from pathlib import Path
import re
import signal
import socket
import subprocess
import tempfile
from urllib.parse import quote

from node_window import show_node_navigation
from packaged_window import await_result, launch_packaged


ROOT = Path(__file__).resolve().parents[2]
KEY = 'flyenv-packaged-major'


def verify(program, binaries, cli, base):
    versions = []
    for binary in binaries:
        banner = subprocess.check_output([binary, '--version'], text=True)
        match = re.search(r'\bv=(\d+\.\d+\.\d+)\b', banner)
        assert match, banner
        versions.append(match.group(1))
    majors = [version.split('.')[0] for version in versions]
    assert len(set(majors)) == 2, 'Provide real redis-server executables from two different major versions'

    home = base / 'app'
    redis = home / 'redis'
    for directory in (home, base / 'user', base / 'legacy'):
        directory.mkdir()
    show_node_navigation(home)
    visibility = home / 'module-visibility.json'
    settings = json.loads(visibility.read_text())
    settings['showItem'].update({'nginx': False, 'node': False, 'redis': True})
    visibility.write_text(json.dumps(settings))
    (home / 'settings.json').write_text('{"locale":"en","theme":"system","accent":"#07855c"}')
    path_dirs = [binary.parent for binary in binaries]

    helper = base / 'packaged-controls'
    subprocess.run(['/usr/bin/swiftc', ROOT / 'tests/ui/packaged-application.swift', '-o', helper], check=True)
    suffixes = [quote(str(binary), safe='') for binary in binaries]
    client_env = {'HOME': str(base / 'user'), 'PATH': '/usr/bin:/bin', 'LC_ALL': 'C'}
    pidfile = redis / 'redis.pid'

    def drive(child, action, name):
        subprocess.run([helper, str(child.pid), 'com.flyenv.native.poc', action, name], check=True, timeout=18)

    def open_service(child, *, new_profile=False):
        drive(child, 'press', 'nav-redis')
        if new_profile:
            drive(child, 'selected', 'tab-versions')
        drive(child, 'press', 'tab-service')

    def control(child, index, start):
        action, next_action = ('start', 'stop') if start else ('stop', 'start')
        drive(child, 'press', f'service-{action}-{suffixes[index]}')
        drive(child, 'enabled', f'service-{next_action}-{suffixes[index]}')

    def request(port, *arguments):
        return subprocess.check_output([cli, '--raw', '-h', '127.0.0.1', '-p', str(port), *arguments],
                                       env=client_env, cwd=base, text=True, timeout=6).strip()

    def active(index, port):
        pid = int(pidfile.read_text())
        info = request(port, 'INFO', 'server').splitlines()
        assert f'process_id:{pid}' in info and f'redis_version:{versions[index]}' in info
        assert request(port, 'CONFIG', 'GET', 'dir').splitlines() == ['dir', str(redis / f'db-{majors[index]}')]
        assert request(port, 'PING') == 'PONG'
        return pid

    def assert_stopped(pid, port):
        assert subprocess.run(['/bin/ps', '-p', str(pid), '-o', 'pid='], capture_output=True).returncode == 1
        with socket.socket() as probe:
            assert probe.connect_ex(('127.0.0.1', port)) != 0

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
            with launch_packaged(program, base, home, path_dirs=path_dirs) as child:
                open_service(child, new_profile=True)
                for index, (major, port) in enumerate(zip(majors, ports)):
                    selector = 'select-' + suffixes[index]
                    drive(child, 'press', selector)
                    drive(child, 'selected', selector)
                    drive(child, 'press', 'tab-config')
                    conf = redis / f'redis-{major}.conf'
                    await_result(conf.is_file, 'The packaged app did not prepare the Redis configuration')
                    before = conf.read_bytes()
                    assert b'\nport 6379\n' in before
                    conf.write_bytes(before.replace(b'\nport 6379\n', f'\nport {port}\n'.encode(), 1))
                    reserved[index].close()
                    drive(child, 'press', 'tab-service')
                    control(child, index, True)
                    pid = active(index, port)
                    assert request(port, 'GET', KEY) == ''
                    assert request(port, 'SET', KEY, major) == 'OK'
                    assert request(port, 'SAVE') == 'OK'
                    assert (redis / f'db-{major}' / 'dump.rdb').is_file()
                    log = (redis / f'redis-{major}.log').read_text().lower()
                    assert 'ready to accept connections' in log
                    control(child, index, False)
                    assert_stopped(pid, port)
                    print(f'Release Redis {versions[index]} saved its private RDB on port {port}.', flush=True)
                exit_app(child)
            assert json.loads((redis / 'preferences.json').read_text())['selected'] == str(binaries[1])
            with launch_packaged(program, base, home, path_dirs=path_dirs) as child:
                open_service(child)
                drive(child, 'selected', 'select-' + suffixes[1])
                control(child, 1, True)
                previous = active(1, ports[1])
                assert request(ports[1], 'GET', KEY) == majors[1]
                drive(child, 'disabled', 'service-start-' + suffixes[0])
                control(child, 1, False)
                assert_stopped(previous, ports[1])
                control(child, 0, True)
                drive(child, 'selected', 'select-' + suffixes[0])
                current = active(0, ports[0])
                assert request(ports[0], 'GET', KEY) == majors[0]
                exit_app(child)
                assert_stopped(current, ports[0])
            assert not pidfile.exists()
        print('Release Redis restored both majors on reopen and reaped the private processes.', flush=True)
    finally:
        if pidfile.is_file() and (value := pidfile.read_text().strip()).isdigit():
            receipt = subprocess.run(['/usr/sbin/lsof', '-a', '-p', value, '-d', 'cwd,txt', '-Fn'],
                                     capture_output=True, text=True).stdout.splitlines()
            if any(f'n{binary}' in receipt and f'n{redis / f"db-{major}"}' in receipt
                   for binary, major in zip(binaries, majors)):
                try:
                    os.kill(int(value), signal.SIGTERM)
                    await_result(lambda: subprocess.run(['/bin/ps', '-p', value], capture_output=True).returncode == 1,
                                 'The private Redis fallback process did not exit')
                except ProcessLookupError:
                    pass


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--app', required=True, type=Path)
    parser.add_argument('--redis-server', required=True, nargs=2, type=Path)
    parser.add_argument('--redis-cli', required=True, type=Path)
    args = parser.parse_args()
    app = args.app.resolve(strict=True)
    subprocess.run(['/usr/bin/codesign', '--verify', '--deep', '--strict', app], check=True)
    with tempfile.TemporaryDirectory(prefix='flyenv-release-redis-', dir='/tmp') as tmp:
        verify(app / 'Contents/MacOS/FlyEnvNativePoC', [path.resolve(strict=True) for path in args.redis_server],
               args.redis_cli.resolve(strict=True), Path(tmp).resolve())


if __name__ == '__main__':
    main()
