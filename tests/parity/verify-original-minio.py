"""Run pinned FlyEnv MinIO configuration and two independent MinIO servers using only localhost."""
from contextlib import contextmanager
from http.client import HTTPConnection, HTTPException
from pathlib import Path
import argparse
import os
import re
import secrets
import shutil
import signal
import socket
import subprocess
import tempfile
import time
import xml.etree.ElementTree as ET

POLICY = '(version 1)(allow default)(deny network-outbound)(allow network-outbound (remote ip "localhost:*"))'
SANDBOX = ['/usr/bin/sandbox-exec', '-p', POLICY]
FIXTURE_PATH = '/flyenv-private-fixture'
OBJECT = FIXTURE_PATH + '/private-object'


def http(port, path):
    conn = HTTPConnection('127.0.0.1', port, timeout=2)
    try:
        conn.request('GET', path)
        response = conn.getresponse()
        return response.status, response.getheader('Content-Type', ''), response.read(1048576)
    finally:
        conn.close()


def s3(port, method, path, credentials, body=b''):
    # curl reads transient credentials from stdin and contacts the verified loopback endpoint only.
    cfg = (f'user = "{credentials[0]}:{credentials[1]}"\n' if credentials else '') + 'noproxy = "*"\n'
    with tempfile.TemporaryFile() as payload:
        payload.write(body)
        payload.seek(0)
        cmd = [*SANDBOX, '/usr/bin/curl', '--disable', '--config', '-', '--silent', '--show-error', '--max-time', '6',
               '--request', method, '--url', f'http://127.0.0.1:{port}{path}', '--write-out', '\n%{http_code}']
        if credentials:
            cmd += ['--aws-sigv4', 'aws:amz:us-east-1:s3']
        if method == 'PUT':
            cmd += ['--data-binary', '@/dev/fd/' + str(payload.fileno())]
        out = subprocess.run(cmd, input=cfg.encode(), capture_output=True, check=True, pass_fds=(payload.fileno(),)).stdout
    data, status = out.rsplit(b'\n', 1)
    return int(status), data


def binds(pid):
    cmd = ['/usr/sbin/lsof', '-nP', '-a', '-p', str(pid), '-iTCP', '-sTCP:LISTEN', '-Fn']
    result = subprocess.run(cmd, capture_output=True, text=True)
    return {line[1:] for line in result.stdout.splitlines() if line.startswith('n')}


@contextmanager
def serve(binary, root, store, ports, credentials, *, browser=True):
    api, console = ports
    env = {'HOME': str(root), 'TMPDIR': str(root), 'PATH': '/usr/bin:/bin', 'MINIO_UPDATE': 'off',
           'MINIO_ROOT_USER': credentials[0], 'MINIO_ROOT_PASSWORD': credentials[1], 'MINIO_BROWSER': 'on' if browser else 'off'}
    with (root/'startup.log').open('ab') as log:
        cmd = [*SANDBOX, binary, 'server', store, '--address', f'127.0.0.1:{api}', '--console-address', f'127.0.0.1:{console}']
        process = subprocess.Popen(cmd, cwd=root, env=env, stdout=log, stderr=log)
        try:
            deadline = time.monotonic() + 30
            while time.monotonic() < deadline:
                if process.poll() is not None:
                    raise RuntimeError(f'Private MinIO exited {process.returncode}')
                try:
                    if http(api, '/minio/health/ready')[0] == 200:
                        listeners = binds(process.pid)
                        expected_ports = ports if browser else [api]
                        if not all(f'127.0.0.1:{p}' in listeners for p in expected_ports):
                            time.sleep(.1)
                            continue
                        assert all(p.startswith(('127.', '[::1]:')) for p in listeners), listeners
                        if not browser:
                            assert f'127.0.0.1:{console}' not in listeners
                            with socket.socket() as probe:
                                assert probe.connect_ex(('127.0.0.1', console)) != 0
                            break
                        code, ctype, page = http(console, '/')
                        if code == 200 and 'text/html' in ctype and b'<html' in page.lower():
                            break
                except (OSError, HTTPException):
                    pass
                time.sleep(.12)
            else:
                raise TimeoutError(f'MinIO private ready API / console HTML; last owned listeners {binds(process.pid)}')
            yield process.pid
        finally:
            if process.poll() is None:
                process.send_signal(signal.SIGINT)
                try:
                    process.wait(20)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
                    raise
    assert process.returncode == 0 and not binds(process.pid)


@contextmanager
def private_volume(base):
    # MinIO refuses PUT with XMinioStorageFull on the nearly full shared build volume.
    # Its own disposable sparse HFS+ image provides free capacity without deleting existing data.
    image = base/'index.sparseimage'
    mount = base/'mounted'
    mount.mkdir(mode=0o700)
    subprocess.run(['/usr/bin/hdiutil', 'create', '-quiet', '-size', '8g', '-type', 'SPARSE',
                    '-fs', 'HFS+', '-volname', 'FlyEnvMinioFixture', image], check=True, timeout=60)
    subprocess.run(['/usr/bin/hdiutil', 'attach', '-quiet', '-nobrowse', '-mountpoint', mount, image],
                   check=True, timeout=50)
    try:
        yield mount
    finally:
        # A stopped native test host can return while the owned server is still
        # releasing the volume. Give that shutdown a short window to finish.
        until = time.monotonic() + 8
        while True:
            result = subprocess.run(['/usr/bin/hdiutil', 'detach', '-quiet', mount], timeout=25)
            if result.returncode != 16 or time.monotonic() >= until:
                result.check_returncode()
                break
            time.sleep(0.2)


def exercise(binary, base, original, volume):
    base.mkdir(mode=0o700)
    env = {'HOME': str(base), 'TMPDIR': str(base), 'PATH': os.environ['PATH']}
    out = subprocess.check_output([*SANDBOX, binary, '--version'], cwd=base, env=env, text=True, timeout=8)
    release = re.search(r'^minio version (RELEASE\.\S+) \(commit-id=([a-f0-9]+)\)', out)
    assert release
    config_script = Path(__file__).resolve().with_name('original-minio-config.mjs')
    subprocess.run([*SANDBOX, original/'node_modules/.bin/tsx', '--tsconfig', original/'tsconfig.json', config_script, original, base],
                   cwd=original, env=env, check=True, timeout=30)
    binary = binary.resolve(strict=True)
    store = volume/(base.name + ' private object data')
    store.mkdir(mode=0o700)
    credentials = (secrets.token_hex(10), secrets.token_urlsafe(28))
    with socket.socket() as a, socket.socket() as b:
        a.bind(('127.0.0.1', 0))
        b.bind(('127.0.0.1', 0))
        ports = (a.getsockname()[1], b.getsockname()[1])
    content = ('synthetic release ' + release[1]).encode()
    pids = []
    for iteration in range(2):
        with serve(binary, base, store, ports, credentials) as pid:
            pids.append(pid)
            assert s3(ports[0], 'GET', '/', None)[0] == 403
            assert s3(ports[0], 'GET', '/', (credentials[0], 'wrong-fixture-key'))[0] == 403
            if iteration == 0:
                code, result = s3(ports[0], 'PUT', FIXTURE_PATH, credentials)
                assert code == 200, (code, result[:300])
                code, result = s3(ports[0], 'PUT', OBJECT, credentials, content)
                assert code == 200, (code, result[:300])
            status, listing = s3(ports[0], 'GET', '/', credentials)
            assert status == 200 and any(el.text == FIXTURE_PATH[1:] for el in ET.fromstring(listing).iter())
            assert s3(ports[0], 'GET', OBJECT, credentials) == (200, content)
        for p in ports:
            with socket.socket() as probe:
                assert probe.connect_ex(('127.0.0.1', p)) != 0
    assert pids[0] != pids[1] and (store/'.minio.sys').is_dir()
    raw = (base/'startup.log').read_bytes()
    print(f'MinIO {release[1]} {release[2][:8]}, API/console {ports}, PIDs {pids}; signed object persisted, '
          f'raw stdout/stderr contained root username={credentials[0].encode() in raw}, password={credentials[1].encode() in raw}.', flush=True)
    with serve(binary, base, store, ports, credentials, browser=False) as pid:
        assert s3(ports[0], 'GET', OBJECT, credentials) == (200, content)
        print(f'Console disabled: {release[1]}, PID {pid}, owned listeners {sorted(binds(pid))}', flush=True)
    return release[1], store, ports, credentials, content


def history(original, temp):
    # The pinned tree removed this historical test. Run its matching commit's exact files, away from the original checkout.
    commit = 'cea57a46'
    files = ['scripts/service-web-panel-test.ts', 'src/shared/ServiceWebAddress.ts',
             'src/render/components/Consul/Index.vue', 'src/fork/module/Minio/index.ts', 'src/render/components/Minio/Index.vue']
    for name in files:
        to = temp/name
        to.parent.mkdir(exist_ok=True, parents=True)
        to.write_bytes(subprocess.check_output(['git', '-C', original, 'show', commit + ':' + name]))
    (temp/'package.json').write_text('{"type":"module"}\n')
    subprocess.run([*SANDBOX, original/'node_modules/.bin/tsx', temp/files[0]], cwd=temp, check=True, timeout=25)


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('--original', type=Path, required=True)
    cli.add_argument('--server', nargs=2, type=Path, required=True)
    args = cli.parse_args()
    original = args.original.resolve()
    with tempfile.TemporaryDirectory(prefix='flyenv-minio-original-') as tmp:
        root = Path(tmp).resolve()
        history(original, root/'history')
        with private_volume(root) as volume:
            releases = [exercise(binary, root/f'release-{i}', original, volume) for i, binary in enumerate(args.server)]
            assert releases[0][0] != releases[1][0]
            for i, (release, directory, ports, credentials, expected) in enumerate(releases):
                copied = volume/f'stopped index copy {i}'
                shutil.copytree(directory, copied)
                with serve(args.server[1-i], root/f'release-{i}', copied, ports, credentials) as pid:
                    assert s3(ports[0], 'GET', OBJECT, credentials) == (200, expected)
                    print(f'Copied {release} → {releases[1-i][0]}, PID {pid}: signed original bytes recovered.', flush=True)
