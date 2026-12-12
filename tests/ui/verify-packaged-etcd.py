"""Verify two real etcd releases and owner replacement in an unpacked signed macOS app."""

import argparse
from base64 import b64decode, b64encode
from http.client import HTTPConnection
import json
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
from urllib.parse import quote

from node_window import show_node_navigation
from packaged_window import await_result, launch_packaged


def verify(program, bins, base):
    home = base / 'app'
    etcd = home / 'etcd'
    for directory in (home, base / 'user'):
        directory.mkdir()
    show_node_navigation(home)
    visibility = home / 'module-visibility.json'
    settings = json.loads(visibility.read_text())
    settings['showItem'].update(etcd=True, node=False, nginx=False)
    visibility.write_text(json.dumps(settings))
    (home / 'settings.json').write_text(json.dumps({'locale': 'en', 'theme': 'system', 'accent': '#07855c'}))

    releases = []
    for original in bins:
        version = original.parent.name
        binary = base / 'legacy' / 'app' / 'etcd' / version / 'etcd'
        binary.parent.mkdir(parents=True)
        shutil.copy2(original, binary)
        banner = subprocess.check_output([binary, '--version'], cwd=base, env={'HOME': str(base / 'user')},
                                         text=True, timeout=8)
        assert f'etcd Version: {version}' in banner.splitlines(), banner
        releases.append((version, binary))

    helper = base / 'packaged-controls'
    subprocess.run(['/usr/bin/swiftc', Path(__file__).with_name('packaged-application.swift'),
                    '-o', helper], check=True)

    def drive(child, action, name):
        subprocess.run([helper, str(child.pid), 'com.flyenv.native.poc', action, name], check=True, timeout=18)

    def stopped(pid):
        if subprocess.run(['/bin/ps', '-p', str(pid), '-o', 'pid='], capture_output=True).returncode != 1:
            return False
        for port in (api_port, peer_port):
            with socket.socket() as probe:
                if probe.connect_ex(('127.0.0.1', port)) == 0:
                    return False
        return True

    def check_owner(child, binary, version):
        receipt, = (etcd / 'runtime').glob('*/launched.pid')
        pid = int(receipt.read_text())
        assert pid > 1
        command = subprocess.check_output(['/bin/ps', '-ww', '-p', str(pid), '-o', 'command='], text=True)
        assert command.strip() == f'{binary} --config-file {receipt.with_name("etcd.yaml")}', command
        listeners = subprocess.check_output(['/usr/sbin/lsof', '-nP', '-a', '-p', str(pid),
                                             '-iTCP', '-sTCP:LISTEN', '-Fn'], text=True)
        assert {line for line in listeners.splitlines() if line.startswith('n')} == {
            f'n127.0.0.1:{api_port}', f'n127.0.0.1:{peer_port}'}, listeners
        status = request('maintenance/status')
        assert status['version'] == version and int(status['leader']) > 0, status
        assert status['leader'] == status['header']['member_id']
        drive(child, 'wait-label', f'PID {pid}')
        return pid

    def request(operation, **fields):
        body = {k: b64encode(v.encode()).decode() for k, v in fields.items()}
        client = HTTPConnection('127.0.0.1', api_port, timeout=5)
        try:
            client.request('POST', '/v3/' + operation, json.dumps(body), {'Content-Type': 'application/json'})
            response = client.getresponse()
            data = json.loads(response.read())
            assert response.status == 200 and 'header' in data, data
            return data
        finally:
            client.close()

    def read_values():
        result = request('kv/range', key='/native')
        return [b64decode(entry['value']).decode() for entry in result.get('kvs', [])]

    def stop_replaced(child, version, binary, stop, start, pid):
        # A stale Stop still points at the old installation until the user refreshes.
        binary.rename(binary.with_name('previous-etcd'))
        shutil.copy2(releases[1][1], binary)
        drive(child, 'press', stop)
        drive(child, 'wait-label', f'Operation failed · etcd {version} installation changed since the launch '
              f'plan was prepared: {binary}. Refresh installations before opening this member.')
        drive(child, 'press', 'notice-close')
        drive(child, 'press', 'service-refresh')
        drive(child, 'wait-label', f'The running etcd {version} member no longer matches the installation at '
              f'{binary}. Stop its owned process before starting another version.')
        drive(child, 'wait', start)
        drive(child, 'absent', stop)
        drive(child, 'absent', 'service-stop-' + quote(str(releases[1][1]), safe=''))
        assert check_owner(child, binary, version) == pid
        assert read_values() == [version]
        drive(child, 'press-label', 'Stop')
        print(f'The stale row refused Stop. The standalone Stop targeted the original PID {pid}.', flush=True)

    with socket.socket() as client, socket.socket() as peer:
        client.bind(('127.0.0.1', 0))
        peer.bind(('127.0.0.1', 0))
        api_port, peer_port = client.getsockname()[1], peer.getsockname()[1]

    for reopen in (False, True):
        with launch_packaged(program, base, home) as child:
            drive(child, 'press', 'nav-etcd')
            if not reopen:
                drive(child, 'selected', 'tab-versions')
                drive(child, 'press', 'tab-service')
            drive(child, 'selected', 'tab-service')
            for version, binary in (reversed(releases) if reopen else releases):
                suffix = quote(str(binary), safe='')
                select, start, stop = [action + '-' + suffix for action in ('select', 'service-start', 'service-stop')]
                if not reopen or binary != releases[1][1]:
                    drive(child, 'press', select)
                drive(child, 'selected', select)
                if not reopen and binary == releases[0][1]:
                    drive(child, 'press', 'tab-config')
                    drive(child, 'selected', 'tab-config')
                    config = etcd / 'etcd.yaml'
                    await_result(config.is_file, 'The packaged app did not create its private etcd configuration')
                    template = config.read_text()
                    assert template == (etcd / 'etcd.yaml.default').read_text()
                    assert '127.0.0.1:2379' in template and '127.0.0.1:2380' in template
                    config.write_text(template.replace(':2379', f':{api_port}').replace(':2380', f':{peer_port}'))
                    drive(child, 'press', 'tab-service')

                drive(child, 'press', start)
                drive(child, 'enabled', stop)
                pid = check_owner(child, binary, version)
                if not reopen:
                    assert read_values() == [], 'A fresh member inherited an existing key'
                    request('kv/put', key='/native', value=version)
                assert read_values() == [version]
                profile = etcd / 'profiles' / version
                assert (profile / 'data/member/snap/db').is_file()
                assert any((profile / 'wal').glob('*.wal'))
                assert not (binary.parent / 'etcd-flyenv-test.etcd').exists()
                print(f'etcd {version} PID {pid} listening on {api_port}/{peer_port}, '
                      f'KV read back on {"reopen" if reopen else "first launch"}.', flush=True)

                if not reopen:
                    out = etcd / f'etcd-{version}-start-out.log'
                    assert 'starting an etcd server' in out.read_text()
                    assert (etcd / f'etcd-{version}-start-error.log').read_bytes() == b''
                    for channel in ('out', 'error'):
                        drive(child, 'press', 'tab-' + channel)
                        drive(child, 'selected', 'tab-' + channel)
                        drive(child, 'enabled', 'log-clear')
                    drive(child, 'press', 'tab-service')

                if reopen and binary == releases[0][1]:
                    stop_replaced(child, version, binary, stop, start, pid)
                else:
                    drive(child, 'press', stop)
                    drive(child, 'enabled', start)
                await_result(lambda: stopped(pid), f'PID {pid} or a private etcd listener survived Stop')
            drive(child, 'press', 'sidebar-exit')
            drive(child, 'press-title', 'Confirm')
            assert child.wait(25) == 0
    print('Both versions preserved independent data and released both ports after every Stop.', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--app', required=True, type=Path)
    parser.add_argument('--bins', nargs=2, required=True, type=Path, help='Two different <version>/etcd binaries')
    args = parser.parse_args()
    bins = [path.resolve(strict=True) for path in args.bins]
    if bins[0].parent.name == bins[1].parent.name:
        parser.error('Provide two different etcd releases')
    app = args.app.resolve(strict=True)
    subprocess.run(['/usr/bin/codesign', '--verify', '--deep', '--strict', app], check=True)
    with tempfile.TemporaryDirectory(prefix='flyenv-release-etcd-', dir='/tmp') as tmp:
        verify(app / 'Contents/MacOS/FlyEnvNativePoC', bins, Path(tmp).resolve())


if __name__ == '__main__':
    main()
