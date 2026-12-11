"""Generate the pinned FlyEnv Consul document and run two real agents on private ports."""

import argparse
from contextlib import ExitStack, contextmanager
from http.client import HTTPConnection, HTTPException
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
SANDBOX = ['/usr/bin/sandbox-exec', '-p', '(version 1)(allow default)(deny network-outbound)'
           '(allow network-outbound (remote ip "localhost:*"))']
CONFIG = '''import consul from './src/fork/module/Consul';
globalThis.Server = { BaseDir: process.argv[2] };
consul.init();
await consul.initConfig({version: process.argv[3]});
'''


def checkout(original, tree):
    tree.mkdir()
    export = subprocess.Popen(['git', '-C', original, 'archive', REVISION, 'src', 'scripts',
                               'package.json', 'tsconfig.json'], stdout=subprocess.PIPE)
    with export.stdout:
        subprocess.run(['tar', '-x', '-C', tree], stdin=export.stdout, check=True,
                       env={**os.environ, 'LC_ALL': 'C'})
    assert export.wait() == 0
    (tree / 'node_modules').symlink_to(original / 'node_modules', target_is_directory=True)
    (tree / 'consul-config.mts').write_text(CONFIG)


def historical(original, tree, root, node):
    web = tree / 'scripts/service-web-panel-test.ts'
    web.write_bytes(subprocess.check_output(['git', '-C', original, 'show',
                                            '885e2c2b^:scripts/service-web-panel-test.ts']))
    home = root / 'historical'
    home.mkdir()
    env = {**os.environ, 'HOME': str(home), 'TMPDIR': str(home), 'LC_ALL': 'C'}
    for script in (tree / 'scripts/consul-stop-test.ts', web):
        subprocess.run([node, tree / 'node_modules/.bin/tsx', '--tsconfig', tree / 'tsconfig.json', script],
                       cwd=tree, env=env, check=True, timeout=80)


def ports():
    names = ['http', 'server', 'serf_lan', 'serf_wan', 'dns']
    with ExitStack() as stack:
        held = [stack.enter_context(socket.socket()) for _ in names]
        for sock in held:
            sock.bind(('127.0.0.1', 0))
        listeners = dict(zip(names, [sock.getsockname()[1] for sock in held]))
        for name in ('serf_lan', 'serf_wan', 'dns'):
            udp = stack.enter_context(socket.socket(type=socket.SOCK_DGRAM))
            udp.bind(('127.0.0.1', listeners[name]))
        return listeners


def http(port, path, method='GET', body=None):
    client = HTTPConnection('127.0.0.1', port, timeout=2)
    try:
        client.request(method, path, body=body)
        response = client.getresponse()
        return response.status, response.read()
    finally:
        client.close()


@contextmanager
def agent(binary, conf, layout, env, http_port, leave):
    pid_file = layout / 'consul.pid'
    log = layout / 'consul.log'
    console_path = layout / 'output.log'
    with console_path.open('w') as console:
        child = subprocess.Popen([*SANDBOX, binary, 'agent', f'-config-file={conf}',
                                  f'-data-dir={layout / "private consul data"}', f'-log-file={log}',
                                  '-bind=127.0.0.1', f'-pid-file={pid_file}'],
                                 cwd=layout, env=env, stdout=console, stderr=console, start_new_session=True)
        try:
            until = time.monotonic() + 28
            while child.poll() is None and time.monotonic() < until:
                try:
                    status, leader = http(http_port, '/v1/status/leader')
                    if status == 200 and json.loads(leader):
                        break
                except (OSError, HTTPException):
                    pass
                time.sleep(0.15)
            else:
                raise RuntimeError(console_path.read_text(errors='replace')[-3500:])
            assert int(pid_file.read_text()) == child.pid
            yield child.pid
        finally:
            if child.poll() is None:
                child.send_signal(signal.SIGINT)
                try:
                    child.wait(timeout=60)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait(timeout=5)
                    raise
    message = 'Graceful exit completed' if leave else 'Graceful shutdown disabled. Exiting'
    output = console_path.read_text(errors='replace')
    assert child.returncode == (0 if leave else 1) and message in output and not pid_file.exists(), (
        child.returncode, pid_file.exists(), output[-2500:])


def exercise(binary, workspace, tree, node):
    workspace.mkdir()
    env = {'HOME': str(workspace), 'TMPDIR': str(workspace), 'PATH': '/usr/bin:/bin', 'LC_ALL': 'C'}
    banner = subprocess.check_output([*SANDBOX, binary, 'version'], env=env, cwd=workspace, text=True, timeout=10)
    version = re.search(r'^Consul v(\d+\.\d+\.\d+)\b', banner, re.MULTILINE)[1]
    subprocess.run([node, tree / 'node_modules/.bin/tsx', '--tsconfig', tree / 'tsconfig.json',
                    tree / 'consul-config.mts', workspace, version], cwd=tree,
                   env={**env, 'PATH': os.environ['PATH']}, check=True, timeout=25)
    layout = workspace / 'consul'
    prefix = layout / f'consul-{version.split(".")[0]}'
    defaults = prefix.with_suffix('.default')
    conf = prefix.with_suffix('.json')
    settings = json.loads(conf.read_text())
    assert settings == json.loads(defaults.read_text())
    assert settings == {'server': True, 'bootstrap_expect': 1, 'client_addr': '127.0.0.1',
                        'ui_config': {'enabled': True}}
    listeners = ports()
    control = listeners['http']
    pids = []
    for restart in (False, True):
        config = {**settings, 'ports': {**listeners, 'https': -1, 'grpc': -1, 'grpc_tls': -1},
                  'disable_update_check': True}
        if restart:
            config['skip_leave_on_interrupt'] = False
        conf.write_text(json.dumps(config))
        with agent(binary, conf, layout, env, control, leave=restart) as pid:
            pids.append(pid)
            status, panel = http(control, '/ui/')
            assert status == 200 and b'<title>Consul' in panel, (status, panel[:120])
            address = subprocess.check_output(['/usr/bin/dig', '@127.0.0.1', '-p', str(listeners['dns']),
                                               'consul.service.consul', 'A', '+short', '+time=2', '+tries=1'],
                                              text=True, env=env, timeout=5)
            assert address.strip() == '127.0.0.1', address
            if not restart:
                assert http(control, '/v1/kv/private/fixture', 'PUT', b'consul-' + version.encode()) == (200, b'true')
            assert http(control, '/v1/kv/private/fixture?raw') == (200, b'consul-' + version.encode())
        for port in listeners.values():
            with socket.socket() as probe:
                assert probe.connect_ex(('127.0.0.1', port)) != 0
        for name in ('serf_lan', 'serf_wan', 'dns'):
            with socket.socket(type=socket.SOCK_DGRAM) as probe:
                probe.bind(('127.0.0.1', listeners[name]))
    assert pids[0] != pids[1]
    assert any(log.stat().st_size for log in layout.glob('consul*.log'))
    print(f'Consul {version}: PIDs {pids}, HTTP {control}, DNS {listeners["dns"]}, '
          'real UI, retained KV and released ports.', flush=True)
    return version


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--original', required=True, type=Path)
    parser.add_argument('--consul', nargs=2, required=True, type=Path)
    parser.add_argument('--node', default='node')
    parser.add_argument('--historical', action='store_true', help='also run the pinned stop and retired web panel tests')
    args = parser.parse_args()
    # The tsx CLI opens a Unix socket inside TMPDIR. macOS limits its path length.
    with tempfile.TemporaryDirectory(prefix='flyenv-consul-', dir='/tmp') as temp:
        root = Path(temp).resolve()
        tree = root / 'source'
        original = args.original.resolve(strict=True)
        checkout(original, tree)
        if args.historical:
            historical(original, tree, root, args.node)
        versions = {exercise(binary.resolve(strict=True), root / str(index), tree, args.node)
                    for index, binary in enumerate(args.consul)}
        assert len(versions) == 2


if __name__ == '__main__':
    main()
