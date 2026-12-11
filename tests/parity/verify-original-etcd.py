"""Run the pinned FlyEnv etcd configuration with two real macOS distributions."""

import argparse
from contextlib import contextmanager
import json
import os
from pathlib import Path
import re
import signal
import socket
import subprocess
import tempfile
import time


REVISION = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
SANDBOX = ('/usr/bin/sandbox-exec', '-p', '(version 1)(allow default)(deny network-outbound)'
           '(allow network-outbound (remote ip "localhost:*"))')
CONFIG = '''import etcd from './src/fork/module/ETCD';
globalThis.Server = { BaseDir: process.argv[2] };
etcd.init();
await etcd.initConfig();
'''


def checkout(original, tree):
    tree.mkdir()
    export = subprocess.Popen(['git', '-C', original, 'archive', REVISION, 'src', 'package.json',
                               'tsconfig.json'], stdout=subprocess.PIPE)
    with export.stdout:
        subprocess.run(['tar', '-x', '-C', tree], stdin=export.stdout, check=True,
                       env={**os.environ, 'LC_ALL': 'C'})
    assert export.wait() == 0
    (tree / 'node_modules').symlink_to(original / 'node_modules', target_is_directory=True)
    (tree / 'etcd-config.mts').write_text(CONFIG)


def ports():
    with socket.socket() as client, socket.socket() as peer:
        for endpoint in (client, peer):
            endpoint.bind(('127.0.0.1', 0))
        return tuple(endpoint.getsockname()[1] for endpoint in (client, peer))


@contextmanager
def serving(binary, cwd, env, listeners):
    client, peer = listeners
    version = subprocess.check_output([*SANDBOX, binary, '--version'], cwd=cwd, env=env, text=True, timeout=10)
    name = re.search(r'(?m)^etcd Version: (\d+\.\d+\.\d+)$', version)[1]
    stdout, stderr = [cwd / f'etcd-{name}-start-{stream}.log' for stream in ('out', 'error')]
    command = [*SANDBOX, binary, '--config-file', cwd/'etcd.yaml']
    ctl = [*SANDBOX, binary.with_name('etcdctl'), '--endpoints', f'http://127.0.0.1:{client}',
           '--dial-timeout=1s', '--command-timeout=2s']

    def call(*args):
        return subprocess.check_output([*ctl, *args], cwd=cwd, env=env, stderr=subprocess.PIPE,
                                       text=True, timeout=5).strip()

    with stdout.open('a') as output, stderr.open('a') as error:
        child = subprocess.Popen(command, cwd=cwd, env=env, stdout=output, stderr=error, start_new_session=True)
        try:
            until = time.monotonic() + 15
            while child.poll() is None and time.monotonic() < until:
                try:
                    leader = json.loads(call('endpoint', 'status', '-w', 'json'))[0]['Status']
                    if leader.get('leader') and leader['version'] == name:
                        break
                except subprocess.CalledProcessError:
                    time.sleep(0.15)
            else:
                raise AssertionError(stderr.read_text(errors='replace')[-3500:])
            owned = subprocess.check_output(['/usr/sbin/lsof', '-anP', '-p', str(child.pid), '-iTCP',
                                             '-sTCP:LISTEN', '-Fn'], text=True)
            assert all(f'n127.0.0.1:{port}' in owned.splitlines() for port in (client, peer)), owned
            yield name, child.pid, call
        finally:
            if child.poll() is None:
                child.send_signal(signal.SIGTERM)
                try:
                    child.wait(10)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait(5)
                    raise
    log = (stdout.read_text() + stderr.read_text()).lower()
    assert child.returncode in (0, -signal.SIGTERM) and 'closed etcd server' in log, (child.returncode, log[-2600:])
    assert 'ready to serve client requests' in log


def exercise(binary, tree, workspace, node):
    workspace.mkdir()
    user = workspace / 'user'
    user.mkdir()
    env = {'HOME': str(user), 'TMPDIR': str(user), 'PATH': '/usr/bin:/bin', 'LC_ALL': 'C'}
    subprocess.run([node, tree/'node_modules/.bin/tsx', '--tsconfig', tree/'tsconfig.json',
                    tree/'etcd-config.mts', workspace], cwd=tree, env={**env, 'PATH': os.environ['PATH']},
                   check=True, timeout=30)
    layout = workspace / 'etcd'
    conf = layout / 'etcd.yaml'
    template = conf.read_text()
    assert template == (layout/'etcd.yaml.default').read_text()
    assert 'http://0.0.0.0:2379' in template and 'http://0.0.0.0:2380' in template
    client, peer = ports()
    conf.write_text(template.replace('0.0.0.0', '127.0.0.1').replace(':2379', f':{client}')
                    .replace(':2380', f':{peer}'))
    pids = []
    for restart in (False, True):
        with serving(binary, layout, env, (client, peer)) as (version, pid, ctl):
            pids.append(pid)
            if not restart:
                assert ctl('put', 'private-proof', version) == 'OK'
            assert ctl('get', 'private-proof', '--print-value-only') == version
        for port in (client, peer):
            with socket.socket() as probe:
                assert probe.connect_ex(('127.0.0.1', port)) != 0
    assert pids[0] != pids[1]
    assert (layout/'etcd-flyenv-test.etcd/member/snap/db').is_file()
    print(f'etcd {version}: PIDs {pids}, client {client}, peer {peer}, KV survived restart.', flush=True)
    return version


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--original', required=True, type=Path)
    parser.add_argument('--etcd', nargs=2, required=True, type=Path)
    parser.add_argument('--node', default='node')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix='flyenv-etcd-', dir='/tmp') as temp:
        root = Path(temp).resolve()  # Keep the tsx Unix socket path below the macOS limit.
        tree = root / 'source'
        checkout(args.original.resolve(strict=True), tree)
        results = {exercise(binary.resolve(strict=True), tree, root / str(index), args.node)
                   for index, binary in enumerate(args.etcd)}
        assert len(results) == 2
