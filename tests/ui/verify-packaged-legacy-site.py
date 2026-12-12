"""Exercise an original-format PHP site through a signed macOS application."""

import argparse
from contextlib import ExitStack
import hashlib
import json
import os
from pathlib import Path
import plistlib
import socket
import subprocess
import tempfile
from urllib.parse import quote

from node_window import show_node_navigation
from packaged_window import await_result, launch_packaged


def available(port):
    with socket.socket() as peer:
        return peer.connect_ex(('127.0.0.1', port)) != 0


def request(name, port, path):
    return subprocess.check_output([
        '/usr/bin/curl', '-q', '--noproxy', '*', '-fsS', '--max-time', '5',
        '--resolve', f'{name}:{port}:127.0.0.1', f'http://{name}:{port}/{path}',
    ], text=True)


def local_port(path, original, port):
    text = path.read_text()
    assert text.count(original) == 1, path
    path.write_text(text.replace(original, f'127.0.0.1:{port}', 1))


def verify(app, nginx, caddy, fpm, base):
    info = plistlib.loads((app / 'Contents/Info.plist').read_bytes())
    program = app / 'Contents/MacOS' / info['CFBundleExecutable']
    helper = base / 'packaged-site-controls'
    subprocess.run(['/usr/bin/swiftc', Path(__file__).with_name('packaged-application.swift'), '-o', helper], check=True)
    banner = subprocess.check_output([fpm, '-n', '-v'], text=True)
    version = next(line.split()[1] for line in banner.splitlines() if line.startswith('PHP '))
    minor = int(''.join(version.split('.')[:2]))
    home = base / 'app'
    for directory in (home, base / 'user', base / 'legacy'):
        directory.mkdir()
    show_node_navigation(home)
    visibility = home / 'module-visibility.json'
    flags = json.loads(visibility.read_text())
    flags['showItem'].update({'hosts': True, 'nginx': True, 'caddy': True, 'php': True, 'node': False})
    visibility.write_text(json.dumps(flags))
    (home / 'settings.json').write_text('{"locale":"en","theme":"system","accent":"#07855c"}')
    project = base / 'shared site root'
    project.mkdir()
    script = project / 'probe.php'
    script.write_text('<?php echo PHP_VERSION . ":" . PHP_SAPI . ":" . $_GET["q"];')
    (project / 'index.html').write_text('isolated static site')
    paths = [binary.parent for binary in (nginx, caddy, fpm)]
    rows = {name: quote(str(binary), safe='') for name, binary in [('nginx', nginx), ('caddy', caddy), ('php', fpm)]}

    def drive(child, action, control):
        subprocess.run([helper, str(child.pid), info['CFBundleIdentifier'], action, control], check=True, timeout=18)

    def tab(child, module, page):
        drive(child, 'press', 'nav-' + module)
        drive(child, 'press', 'tab-' + page)

    def start(child, module):
        tab(child, module, 'service')
        drive(child, 'press', 'service-start-' + rows[module])
        drive(child, 'enabled', 'service-stop-' + rows[module])

    def close(child):
        drive(child, 'press', 'sidebar-exit')
        drive(child, 'press-title', 'Confirm')
        assert child.wait(20) == 0

    with launch_packaged(program, base, home, path_dirs=paths) as child:
        drive(child, 'press', 'nav-hosts')
        drive(child, 'wait-label', 'No sites')
        for module in ('nginx', 'caddy'):
            tab(child, module, 'service')
            drive(child, 'press', 'select-' + rows[module])
            drive(child, 'selected', 'select-' + rows[module])
            drive(child, 'press', 'tab-config')
            drive(child, 'enabled', 'config-check')
        close(child)

    with ExitStack() as sockets:
        ports = []
        for _ in range(6):
            reserved = sockets.enter_context(socket.socket())
            reserved.bind(('127.0.0.1', 0))
            ports.append(reserved.getsockname()[1])
    nginx_site, caddy_site, nginx_static, caddy_static, nginx_base, caddy_base = ports

    file = home / 'hosts/host.json'
    assert json.loads(file.read_text()) == []
    legacy = {'id': 231, 'name': 'legacy.test', 'type': 'php', 'alias': '', 'root': str(project),
              'port': {'nginx': nginx_site, 'caddy': caddy_site}, 'useSSL': False,
              'phpVersion': minor, 'phpVersionFull': version, 'mark': 'Preserve the original row'}
    static = {'id': 232, 'name': 'static.test', 'type': 'php', 'alias': '', 'root': str(project),
              'port': {'nginx': nginx_static, 'caddy': caddy_static}, 'useSSL': False}
    original = json.dumps([legacy, static]).encode()
    file.write_bytes(original)
    nginx_conf = home / 'nginx/common/conf/nginx.conf'
    caddy_conf = home / 'caddy/Caddyfile'

    with launch_packaged(program, base, home, path_dirs=paths) as child:
        start(child, 'php')
        php_dir = home / 'php' / ('php-' + hashlib.sha256(os.fsencode(fpm)).hexdigest()[:16])
        php_pid = int((php_dir / 'var/run/php-fpm.pid').read_text())
        drive(child, 'press', 'nav-hosts')
        drive(child, 'press', 'site-edit-231')
        drive(child, 'wait-label', f'Inherited PHP {version} · {fpm}')
        drive(child, 'press', 'site-cancel')
        drive(child, 'absent', 'site-save')
        assert file.read_bytes() == original
        drive(child, 'press', 'site-apply')
        await_result(lambda: 'include flyenv-sites.conf;' in nginx_conf.read_text(), 'Nginx did not stage the site include')
        local_port(nginx_conf, '127.0.0.1:18088', nginx_base)
        local_port(caddy_conf, '127.0.0.1:8180', caddy_base)
        for module in ('nginx', 'caddy'):
            start(child, module)

        def verify_responses():
            for port in (nginx_site, caddy_site):
                assert request('legacy.test', port, 'probe.php?q=legacy') == f'{version}:fpm-fcgi:legacy'
            for port in (nginx_static, caddy_static):
                assert request('static.test', port, '') == 'isolated static site'

        verify_responses()
        assert file.read_bytes() == original
        drive(child, 'press', 'nav-hosts')
        drive(child, 'press', 'site-remove-231')
        drive(child, 'press-title', 'Cancel')
        verify_responses()
        assert file.read_bytes() == original
        drive(child, 'press', 'site-remove-231')
        drive(child, 'press-title', 'Confirm')
        await_result(lambda: available(nginx_site) and available(caddy_site), 'Removed site still had an HTTP listener')
        drive(child, 'absent', 'site-row-231')
        saved = json.loads(file.read_text())
        assert saved == [static] and script.is_file()
        for port in (nginx_static, caddy_static):
            assert request('static.test', port, '') == 'isolated static site'
        close(child)

    await_result(lambda: all(available(port) for port in ports), 'The application left a fixture HTTP listener')
    assert subprocess.run(['/bin/ps', '-p', str(php_pid)], capture_output=True).returncode == 1
    print(f'Legacy PHP {minor} resolved to {version} (PID {php_pid}) on Nginx {nginx_site} and Caddy {caddy_site}.', flush=True)
    print(f'The remaining static site stayed live on {nginx_static} and {caddy_static} until application exit.', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for argument in ('app', 'nginx', 'caddy', 'fpm'):
        parser.add_argument('--' + argument, type=Path, required=True)
    args = parser.parse_args()
    app, nginx, caddy, fpm = (path.resolve(strict=True) for path in (args.app, args.nginx, args.caddy, args.fpm))
    subprocess.run(['/usr/bin/codesign', '--verify', '--deep', '--strict', app], check=True)
    with tempfile.TemporaryDirectory(prefix='flyenv-release-legacy-site-', dir='/tmp') as root:
        verify(app, nginx, caddy, fpm, Path(root).resolve())


if __name__ == '__main__':
    main()
