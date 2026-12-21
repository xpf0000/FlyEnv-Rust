"""Verify native config import, distinct data and service ownership in the signed MongoDB module."""

import argparse
from contextlib import ExitStack
import json
from pathlib import Path
import plistlib
import re
import socket
import subprocess
import tempfile
from urllib.parse import quote

from node_window import show_node_navigation
from packaged_window import await_result, launch_packaged, launch_workspace_app


def exited(pid):
    return subprocess.run(['/bin/ps', '-p', str(pid), '-o', 'pid='], capture_output=True).returncode == 1


def closed(port):
    with socket.socket() as peer:
        return peer.connect_ex(('127.0.0.1', port)) != 0


def verify(app, binaries, mongosh, node, base):
    versions = []
    for binary in binaries:
        output = subprocess.check_output([binary, '--version'], text=True)
        match = re.search(r'^db version v(\d+\.\d+\.\d+)', output, re.MULTILINE)
        assert match, output
        versions.append(match.group(1))
    series = [version.rsplit('.', 1)[0] for version in versions]
    assert len(set(series)) == 2, 'Provide mongod from two different MongoDB series'
    rows = [quote(str(binary), safe='') for binary in binaries]
    paths = [binary.parent for binary in binaries]
    home = base / 'app'
    for folder in (home, base / 'user', base / 'legacy'):
        folder.mkdir()
    show_node_navigation(home)
    visibility = home / 'module-visibility.json'
    settings = json.loads(visibility.read_text())
    settings['showItem'].update({'nginx': False, 'node': False, 'mongodb': True})
    visibility.write_text(json.dumps(settings))
    (home / 'settings.json').write_text('{"locale":"en","theme":"system","accent":"#07855c"}')
    module = home / 'mongodb'
    profiles = [module / ('data-' + value) for value in series]
    pidfile = module / 'mongodb.pid'
    config = [module / ('mongodb-' + value + '.conf') for value in series]

    shell_home = base / 'mongosh'
    shell_home.mkdir()
    shell_env = {'HOME': str(shell_home), 'XDG_CONFIG_HOME': str(shell_home), 'PATH': '/usr/bin:/bin',
                 'MONGOSH_DISABLE_TELEMETRY': '1', 'LC_ALL': 'C'}
    shell = [node, mongosh] if node else [mongosh]
    info = plistlib.loads((app / 'Contents/Info.plist').read_bytes())
    program = app / 'Contents/MacOS' / info['CFBundleExecutable']
    helper = base / 'packaged-mongodb-controls'
    subprocess.run(['/usr/bin/swiftc', Path(__file__).with_name('packaged-application.swift'), '-o', helper], check=True)

    def drive(pid, action, control):
        subprocess.run([helper, str(pid), info['CFBundleIdentifier'], action, control], check=True, timeout=20)

    def select(pid, index):
        drive(pid, 'press', 'select-' + rows[index])
        drive(pid, 'selected', 'select-' + rows[index])

    def open_service(pid):
        drive(pid, 'press', 'nav-mongodb')
        drive(pid, 'press', 'tab-service')

    def control(pid, index, start):
        action, after = ('start', 'stop') if start else ('stop', 'start')
        drive(pid, 'press', f'service-{action}-{rows[index]}')
        drive(pid, 'enabled', f'service-{after}-{rows[index]}')

    def quit_app(pid):
        drive(pid, 'press', 'sidebar-exit')
        drive(pid, 'press-title', 'Confirm')

    def import_config(pid, fixture, contents):
        folder = base / f'FlyEnv-Config-Import-{fixture}'
        folder.mkdir()
        source = folder / 'FlyEnv-Input.conf'
        source.write_bytes(contents)
        drive(pid, 'press', 'config-import')
        drive(pid, 'import-private-config', str(source))
        drive(pid, 'enabled', 'config-save')
        return source

    def stopped(pid, port):
        await_result(lambda: exited(pid) and closed(port) and not pidfile.exists(),
                     f'Private MongoDB still owns PID {pid}, port {port}, or its PID file')

    def replaced(previous, port):
        try:
            return int(pidfile.read_text()) != previous and not closed(port)
        except (FileNotFoundError, ValueError):
            return False

    def query(index, port, *, insert):
        owner = int(pidfile.read_text())
        assert base.stat().st_mode & 0o777 == 0o700
        assert profiles[index].resolve(strict=True) == profiles[index]
        assert (profiles[index] / '.flyenv-owned').read_bytes() == b'mongodb\n'
        value = json.dumps(series[index])
        js = (
            'const server = db.serverStatus(); const args = db.adminCommand({getCmdLineOpts:1}).parsed; '
            f'if (Number(server.pid) !== {owner} || server.version !== {json.dumps(versions[index])} || '
            f'args.storage.dbPath !== {json.dumps(str(profiles[index]))} || args.net.port !== {port} || '
            'args.net.bindIp !== "127.0.0.1") { throw Error("Unexpected MongoDB instance"); } '
        )
        if insert:
            js += f'db.releaseproof.insertOne({{_id:"owner",series:{value}}}); '
        js += 'print(JSON.stringify([db.adminCommand({ping:1}).ok,db.releaseproof.findOne({_id:"owner"}).series]));'
        uri = f'mongodb://127.0.0.1:{port}/flyenv_release_proof?directConnection=true&serverSelectionTimeoutMS=3000'
        result = subprocess.check_output([*shell, '--quiet', '--norc', uri, '--eval', js],
                                         cwd=shell_home, env=shell_env, text=True, timeout=18)
        assert json.loads(result) == [1, series[index]]
        return owner

    with ExitStack() as stack:
        reserved = [stack.enter_context(socket.socket()) for _ in binaries]
        for peer in reserved:
            peer.bind(('127.0.0.1', 0))
        ports = [peer.getsockname()[1] for peer in reserved]
        restart_socket = stack.enter_context(socket.socket())
        restart_socket.bind(('127.0.0.1', 0))
        restart_port = restart_socket.getsockname()[1]
        with launch_workspace_app(helper, program, base, path_dirs=paths) as pid:
            open_service(pid)
            for index, port in enumerate(ports):
                select(pid, index)
                drive(pid, 'press', 'tab-config')
                drive(pid, 'enabled', 'config-import')
                original = config[index].read_bytes()
                network = b'\nnet:\n  bindIp: 127.0.0.1, ::1\n  ipv6: true\n'
                assert original.endswith(network)
                loopback = f'\nnet:\n  bindIp: 127.0.0.1\n  ipv6: false\n  port: {port}\n'.encode()
                contents = original.removesuffix(network) + loopback
                source = import_config(pid, series[index], contents)
                assert config[index].read_bytes() == original
                drive(pid, 'press', 'config-save')
                await_result(lambda: config[index].read_bytes() == contents, 'MongoDB configuration did not save')
                assert source.read_bytes() == contents
                reserved[index].close()
                drive(pid, 'press', 'tab-service')
                control(pid, index, True)
                owner = query(index, port, insert=True)
                print(f'MongoDB {versions[index]} imported and saved its config and wrote data '
                      f'on port {port} in PID {owner}.', flush=True)
                if index == 0:
                    drive(pid, 'press', 'tab-config')
                    drive(pid, 'enabled', 'config-import')
                    assigned = json.dumps(str(profiles[index])).encode()
                    outside = json.dumps(str(base / 'different-data-root')).encode()
                    assert contents.count(assigned) == 1
                    invalid = contents.replace(assigned, outside, 1)
                    import_config(pid, 'unsupported-data-directory', invalid)
                    drive(pid, 'press', 'config-save')
                    drive(pid, 'wait-label', 'Operation failed · MongoDB requires its assigned data and log files')
                    assert config[index].read_bytes() == contents and not (base / 'different-data-root').exists()
                    assert query(index, port, insert=False) == owner
                    drive(pid, 'press', 'notice-close')
                    drive(pid, 'press', 'config-reload')
                    drive(pid, 'press-title', 'Confirm')
                    drive(pid, 'enabled', 'config-import')
                    print(f'Rejected a different MongoDB data directory and retained PID {owner}.', flush=True)
                    revised = contents.replace(f'  port: {port}\n'.encode(), f'  port: {restart_port}\n'.encode(), 1)
                    assert revised != contents
                    import_config(pid, 'running-port-change', revised)
                    restart_socket.close()
                    drive(pid, 'press', 'config-save')
                    await_result(lambda: replaced(owner, restart_port),
                                 'The saved MongoDB port did not become active', timeout=30)
                    assert config[index].read_bytes() == revised and exited(owner) and closed(port)
                    owner = query(index, restart_port, insert=False)
                    print(f'Saved the new port {restart_port}, reopened the same MongoDB data in PID {owner}, '
                          f'and released {port}.', flush=True)
                    ports[index] = port = restart_port
                logfile = module / f'mongodb-{series[index]}.log'
                assert any(json.loads(line).get('msg') == 'Waiting for connections'
                           for line in logfile.read_text().splitlines() if line.strip())
                drive(pid, 'press', 'tab-logs')
                drive(pid, 'enabled', 'log-reveal')
                drive(pid, 'press', 'tab-service')
                control(pid, index, False)
                stopped(owner, port)
            quit_app(pid)
            await_result(lambda: exited(pid), 'The private MongoDB window did not quit')

        with launch_packaged(program, base, home, path_dirs=paths) as reopened:
            open_service(reopened.pid)
            drive(reopened.pid, 'selected', 'select-' + rows[1])
            control(reopened.pid, 1, True)
            owner = query(1, ports[1], insert=False)
            drive(reopened.pid, 'enabled', 'service-start-' + rows[0])
            control(reopened.pid, 0, True)
            assert exited(owner) and closed(ports[1])
            drive(reopened.pid, 'selected', 'select-' + rows[0])
            owner = query(0, ports[0], insert=False)
            quit_app(reopened.pid)
            assert reopened.wait(25) == 0
            stopped(owner, ports[0])
    print('Reopened both MongoDB data sets, switched owners, and released all private listeners.', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--app', required=True, type=Path)
    parser.add_argument('--mongod', required=True, nargs=2, type=Path)
    parser.add_argument('--mongosh', required=True, type=Path)
    parser.add_argument('--node', type=Path, help='Use this installed Node for a JS mongosh launcher')
    args = parser.parse_args()
    app = args.app.resolve(strict=True)
    subprocess.run(['/usr/bin/codesign', '--verify', '--deep', '--strict', app], check=True)
    with tempfile.TemporaryDirectory(prefix='flyenv-release-mongodb-', dir='/tmp') as root:
        verify(app, [binary.resolve(strict=True) for binary in args.mongod], args.mongosh.resolve(strict=True),
               args.node.resolve(strict=True) if args.node else None, Path(root).resolve())


if __name__ == '__main__':
    main()
