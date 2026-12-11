"""Run the original FrankenPHP template and foreground arguments in private directories."""

import argparse
import http.client
import json
import os
from pathlib import Path
import re
import socket
import subprocess
import tempfile
import time

REV = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'


def verify(binary, original):
    binary = binary.resolve(strict=True)
    template = subprocess.check_output([
        'git', '-C', original, 'show', f'{REV}:static/tmpl/frankenphp.Caddyfile'
    ], text=True)
    with tempfile.TemporaryDirectory(prefix='flyenv-franken-parity-') as temp:
        root = Path(temp).resolve()
        for name in ['home', 'data', 'config', 'tmp', 'ini', 'vhosts', 'www']:
            (root / name).mkdir(mode=0o700)
        env = dict(HOME=str(root/'home'), XDG_DATA_HOME=str(root/'data'),
                   XDG_CONFIG_HOME=str(root/'config'), TMPDIR=str(root/'tmp'),
                   PHPRC=str(root/'ini'), PHP_INI_SCAN_DIR=str(root/'ini'),
                   PATH='/usr/bin:/bin', LANG='C')
        def execute(*args):
            return subprocess.run([binary, *args], cwd=root, env=env, timeout=15,
                                  capture_output=True, text=True, check=True)
        version = execute('--version')
        banner = (version.stdout + version.stderr).strip()
        match = re.search(r'FrankenPHP\s+v?([\d.]+).*?PHP\s+v?([\d.]+).*?Caddy\s+v?([\d.]+)', banner, re.I)
        assert match, banner
        (root/'www/index.php').write_text('<?php echo json_encode([PHP_VERSION,PHP_SAPI,__DIR__]);')
        with socket.socket() as sock:
            sock.bind(('127.0.0.1', 0))
            port = sock.getsockname()[1]
        (root/'vhosts/site.conf').write_text(
            f'http://127.0.0.1:{port} {{\n bind 127.0.0.1\n root * "{root}/www"\n php_server\n}}\n')
        # Disable the admin endpoint and certificate trust, and bound thread use for the fixture.
        content = template.replace('{', '{\n admin off\n auto_https off\n skip_install_trust', 1)
        content = content.replace('frankenphp {', 'frankenphp {\n num_threads 1', 1)
        (root/'Caddyfile').write_text(content.replace('##LOG_FILE##', str(root/'frankenphp.log'))
                                      .replace('##VHOST-DIR##', str(root/'vhosts')))
        adapted = json.loads(execute('adapt', '--config', 'Caddyfile').stdout)
        assert 'frankenphp' in adapted['apps']
        writer = adapted['logging']['logs']['default']['writer']
        assert writer['filename'] == str(root/'frankenphp.log') and writer['roll_keep'] == 5, writer
        execute('validate', '--config', 'Caddyfile')
        pidfile = root/'frankenphp.pid'
        with (root/'start-out.log').open('ab') as out, (root/'start-error.log').open('ab') as err:
            proc = subprocess.Popen([binary, 'run', '--config', 'Caddyfile', '--pidfile', pidfile],
                                    cwd=root, env=env, stdin=subprocess.DEVNULL, stdout=out, stderr=err)
            try:
                for _ in range(100):
                    assert proc.poll() is None, (root/'start-error.log').read_text()
                    connection = http.client.HTTPConnection('127.0.0.1', port, timeout=1)
                    try:
                        connection.request('GET', '/index.php')
                        response = connection.getresponse()
                        body = json.loads(response.read())
                        assert response.status == 200 and body == [match[2], 'frankenphp', str(root/'www')], body
                        break
                    except (OSError, http.client.HTTPException):
                        time.sleep(.05)
                    finally:
                        connection.close()
                else:
                    raise AssertionError('HTTP never became ready')
                assert int(pidfile.read_text()) == proc.pid
            finally:
                proc.terminate()
                try:
                    proc.wait(timeout=8)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()
                    raise
        assert proc.returncode == 0, proc.returncode
        with socket.socket() as check:
            assert check.connect_ex(('127.0.0.1', port)) != 0
        print(json.dumps(dict(binary=str(binary), versions=match.groups(), sapi=body[1], pid=proc.pid,
                              port=port, exit=proc.returncode, writer=writer['roll_size_mb'],
                              startup_bytes=[(root/f'start-{name}.log').stat().st_size for name in ('out','error')])))


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--original', type=Path, required=True)
    parser.add_argument('binaries', type=Path, nargs='+')
    args = parser.parse_args()
    for exe in args.binaries:
        verify(exe, args.original)
