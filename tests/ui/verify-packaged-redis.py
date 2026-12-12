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
GROUP_ID = 'release-redis-archive'
GROUP_NAME = 'Release Redis Archive Group'


def verify(program, binaries, cli, base, *, tray_style, check_live_log_clear, check_log_rotation):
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
    if tray_style:
        settings['showItem']['startup-group'] = True
    visibility.write_text(json.dumps(settings))
    appearance = {'locale': 'en', 'theme': 'system', 'accent': '#07855c'}
    if tray_style:
        appearance['trayStyle'] = tray_style
    (home / 'settings.json').write_text(json.dumps(appearance))
    path_dirs = [binary.parent for binary in binaries]

    helper = base / 'packaged-controls'
    subprocess.run(['/usr/bin/swiftc', ROOT / 'tests/ui/packaged-application.swift', '-o', helper], check=True)
    suffixes = [quote(str(binary), safe='') for binary in binaries]
    client_env = {'HOME': str(base / 'user'), 'PATH': '/usr/bin:/bin', 'LC_ALL': 'C'}
    pidfile = redis / 'redis.pid'
    preferences = redis / 'preferences.json'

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
        def stopped():
            with socket.socket() as probe:
                return (subprocess.run(['/bin/ps', '-p', str(pid), '-o', 'pid='], capture_output=True).returncode == 1
                        and probe.connect_ex(('127.0.0.1', port)) != 0)

        await_result(stopped, f'The private Redis PID {pid} or its port {port} was still active')

    def listening(port):
        with socket.socket() as probe:
            return probe.connect_ex(('127.0.0.1', port)) == 0

    def exercise_live_log(child, owner, port):
        log = redis / f'redis-{majors[0]}.log'
        other = redis / f'redis-{majors[1]}.log'
        before, untouched = log.read_bytes(), other.read_bytes()
        drive(child, 'press', 'tab-serverLog')
        drive(child, 'enabled', 'log-clear')
        drive(child, 'press', 'log-clear')
        drive(child, 'press-title', 'Cancel')
        drive(child, 'enabled', 'log-clear')
        assert log.read_bytes() == before and other.read_bytes() == untouched
        drive(child, 'press', 'log-clear')
        drive(child, 'press-title', 'Confirm')
        drive(child, 'wait-label', 'Log cleared')
        drive(child, 'press', 'notice-close')
        assert log.stat().st_size == 0 and other.read_bytes() == untouched
        assert request(port, 'SAVE') == 'OK'
        await_result(lambda: log.stat().st_size > 0, 'Redis did not write its log after clearing')
        if check_log_rotation:
            drive(child, 'press', 'log-refresh')
            drive(child, 'enabled', 'log-clear')
            drive(child, 'press', 'log-clear')
            previous = log.with_suffix('.previous')
            log.rename(previous)
            assert request(port, 'SAVE') == 'OK'
            await_result(lambda: log.is_file() and log.stat().st_size > 0, 'Redis did not open the rotated log path')
            rotated, replacement = previous.read_bytes(), log.read_bytes()
            drive(child, 'press-title', 'Confirm')
            drive(child, 'enabled', 'log-clear')
            assert log.read_bytes() == replacement, 'Confirmation cleared a different Redis log after rotation'
            assert previous.read_bytes() == rotated and other.read_bytes() == untouched
            drive(child, 'wait-label', 'Operation failed · Log file changed before clearing')
            print('Redis log clear refused the replacement file and retained both log identities.', flush=True)
        assert active(0, port) == owner and request(port, 'GET', KEY) == majors[0]
        drive(child, 'press', 'tab-service')
        print(f'Live Redis {versions[0]} wrote again after clearing its log on port {port}.', flush=True)

    def seed_saved_group():
        group_file = home / 'startup-group' / 'flyenv-startup-groups.json'
        assert json.loads(group_file.read_text()) == {'groups': []}
        binary = binaries[1]
        version_path = next((path.parent for path in binary.parents if path.name in {'bin', 'sbin'}),
                            binary.parent)
        group_file.write_text(json.dumps({'groups': [{
            'id': GROUP_ID, 'name': GROUP_NAME, 'createdAt': 1, 'updatedAt': 1,
            'items': [{'id': 'archive-member', 'module': 'redis', 'type': 'service-version',
                       'versionBin': str(binary), 'versionPath': str(version_path)}],
        }]}))

    def exercise_named_group(child, current, ports):
        def toggle():
            if tray_style == 'classic':
                drive(child, 'choose-classic-tray-command', GROUP_NAME)
            else:
                drive(child, 'enabled', 'tray-group-' + GROUP_ID)
                drive(child, 'press', 'tray-group-' + GROUP_ID)

        control(child, 0, False)
        assert_stopped(current, ports[0])
        await_result(lambda: not pidfile.exists(), 'Service stop did not clear the private PID file')
        assert json.loads(preferences.read_text())['selected'] == str(binaries[0])
        drive(child, 'hide-private-main', 'main')
        if tray_style == 'modern':
            drive(child, 'open-modern-tray', 'FlyEnv')
        toggle()
        await_result(lambda: pidfile.is_file() and listening(ports[1]), 'The group Redis did not start')
        group_pid = active(1, ports[1])
        assert request(ports[1], 'GET', KEY) == majors[1]
        assert not listening(ports[0])
        assert json.loads(preferences.read_text())['selected'] == str(binaries[0])
        toggle()
        assert_stopped(group_pid, ports[1])
        await_result(lambda: not pidfile.exists(), 'Group stop did not clear the private PID file')
        if tray_style == 'classic':
            drive(child, 'choose-classic-tray-command', 'Show Main Window')
        else:
            drive(child, 'press', 'tray-show')
            drive(child, 'verify-modern-tray-restore', 'main')
        drive(child, 'selected', 'select-' + suffixes[0])
        print(f'The named {tray_style} tray group started and stopped Redis {versions[1]} '
              f'without changing the selected Redis {versions[0]}.', flush=True)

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
                if tray_style:
                    drive(child, 'press', 'nav-startup-group')
                    drive(child, 'enabled', 'group-add')
                exit_app(child)
            assert json.loads(preferences.read_text())['selected'] == str(binaries[1])
            if tray_style:
                seed_saved_group()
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
                if check_live_log_clear or check_log_rotation:
                    exercise_live_log(child, current, ports[0])
                if tray_style == 'classic':
                    drive(child, 'hide-private-main', 'main')
                    assert active(0, ports[0]) == current
                    drive(child, 'choose-classic-tray-command', 'Show Main Window')
                    assert active(0, ports[0]) == current
                    assert request(ports[0], 'GET', KEY) == majors[0]
                    drive(child, 'hide-private-main', 'main')
                    drive(child, 'choose-classic-tray-command', 'Redis')
                    assert_stopped(current, ports[0])
                    await_result(lambda: not pidfile.exists(), 'Tray stop did not clear the private PID file')
                    drive(child, 'choose-classic-tray-command', 'Redis')
                    drive(child, 'choose-classic-tray-command', 'Show Main Window')
                    drive(child, 'enabled', 'service-stop-' + suffixes[0])
                    restarted = active(0, ports[0])
                    assert restarted != current and request(ports[0], 'GET', KEY) == majors[0]
                    current = restarted
                    print('The native Classic menu stopped and restarted Redis while the main window stayed hidden.', flush=True)
                if tray_style == 'modern':
                    drive(child, 'hide-private-main', 'main')
                    assert active(0, ports[0]) == current
                    drive(child, 'open-modern-tray', 'FlyEnv')
                    drive(child, 'press', 'tray-service-redis')
                    assert_stopped(current, ports[0])
                    await_result(lambda: not pidfile.exists(), 'Tray stop did not clear the private PID file')
                    drive(child, 'enabled', 'tray-service-redis')
                    drive(child, 'press', 'tray-service-redis')
                    drive(child, 'press', 'tray-show')
                    drive(child, 'verify-modern-tray-restore', 'main')
                    drive(child, 'enabled', 'service-stop-' + suffixes[0])
                    restarted = active(0, ports[0])
                    assert restarted != current and request(ports[0], 'GET', KEY) == majors[0]
                    current = restarted
                    print('The native Modern panel stopped and restarted Redis while the main window stayed hidden.', flush=True)
                if tray_style:
                    exercise_named_group(child, current, ports)
                    control(child, 0, True)
                    current = active(0, ports[0])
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
    parser.add_argument('--check-tray', choices=('classic', 'modern'),
                        help='Also verify native close, tray service control and a named startup group')
    parser.add_argument('--check-live-log-clear', action='store_true',
                        help='Also verify Cancel and Clear while the Redis process stays active')
    parser.add_argument('--check-log-rotation', action='store_true',
                        help='Also rotate the active Redis log during the native clear confirmation')
    args = parser.parse_args()
    app = args.app.resolve(strict=True)
    subprocess.run(['/usr/bin/codesign', '--verify', '--deep', '--strict', app], check=True)
    with tempfile.TemporaryDirectory(prefix='flyenv-release-redis-', dir='/tmp') as tmp:
        verify(app / 'Contents/MacOS/FlyEnvNativePoC', [path.resolve(strict=True) for path in args.redis_server],
               args.redis_cli.resolve(strict=True), Path(tmp).resolve(), tray_style=args.check_tray,
               check_live_log_clear=args.check_live_log_clear, check_log_rotation=args.check_log_rotation)


if __name__ == '__main__':
    main()
