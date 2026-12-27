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


def port_closed(port):
    with socket.socket() as peer:
        return peer.connect_ex(('127.0.0.1', port)) != 0


def request(name, port, path, *, status_only=False):
    output = ['-sS', '-o', '/dev/null', '-w', '%{http_code}'] if status_only else ['-fsS']
    return subprocess.check_output([
        '/usr/bin/curl', '-q', '--noproxy', '*', *output, '--max-time', '5',
        '--resolve', f'{name}:{port}:127.0.0.1', f'http://{name}:{port}/{path}',
    ], text=True)


def verify(app, nginx, caddy, fpm, replacement, base):
    info = plistlib.loads((app / 'Contents/Info.plist').read_bytes())
    program = app / 'Contents/MacOS' / info['CFBundleExecutable']
    helper = base / 'packaged-site-controls'
    subprocess.run(['/usr/bin/swiftc', Path(__file__).with_name('packaged-application.swift'), '-o', helper], check=True)
    def php_version(binary):
        banner = subprocess.check_output([binary, '-n', '-v'], text=True)
        return next(line.split()[1] for line in banner.splitlines() if line.startswith('PHP '))

    version = php_version(fpm)
    minor = int(''.join(version.split('.')[:2]))
    replacement_version = php_version(replacement) if replacement else None
    if replacement_version:
        assert replacement_version.split('.')[:2] != version.split('.')[:2]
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
    if replacement:
        paths.append(replacement.parent)
        rows['php-replacement'] = quote(str(replacement), safe='')

    def drive(child, action, control):
        subprocess.run([helper, str(child.pid), info['CFBundleIdentifier'], action, control], check=True, timeout=18)

    def tab(child, module, page):
        drive(child, 'press', 'nav-' + module)
        drive(child, 'press', 'tab-' + page)

    def start(child, module, row=None):
        tab(child, module, 'service')
        row = row or rows[module]
        drive(child, 'press', 'service-start-' + row)
        drive(child, 'enabled', 'service-stop-' + row)

    def close(child):
        drive(child, 'press', 'sidebar-exit')
        drive(child, 'press-title', 'Confirm')
        assert child.wait(20) == 0

    with launch_packaged(program, base, home, path_dirs=paths) as child:
        drive(child, 'press', 'nav-hosts')
        drive(child, 'wait-label', 'No Data')
        for module in ('nginx', 'caddy'):
            tab(child, module, 'service')
            drive(child, 'press', 'select-' + rows[module])
            drive(child, 'selected', 'select-' + rows[module])
            drive(child, 'press', 'tab-config')
            drive(child, 'enabled', 'config-save' if module == 'nginx' else 'config-check')
        close(child)

    with ExitStack() as sockets:
        ports = []
        for _ in range(4):
            reserved = sockets.enter_context(socket.socket())
            reserved.bind(('127.0.0.1', 0))
            ports.append(reserved.getsockname()[1])
    nginx_site, caddy_site, nginx_static, caddy_static = ports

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

    def fpm_pid(binary):
        php_dir = home / 'php' / ('php-' + hashlib.sha256(os.fsencode(binary)).hexdigest()[:16])
        return int((php_dir / 'var/run/php-fpm.pid').read_text())

    with launch_packaged(program, base, home, path_dirs=paths) as child:
        start(child, 'php')
        php_pids = [fpm_pid(fpm)]
        if replacement:
            start(child, 'php', rows['php-replacement'])
            php_pids.append(fpm_pid(replacement))
            assert php_pids[0] != php_pids[1]
        drive(child, 'press', 'nav-hosts')
        drive(child, 'press', 'site-menu-231')
        drive(child, 'press', 'site-edit-231')
        drive(child, 'wait-label', f'Inherited PHP {version} · {fpm}')
        drive(child, 'press', 'site-cancel')
        drive(child, 'absent', 'site-save')
        assert file.read_bytes() == original
        drive(child, 'absent', 'site-apply')
        drive(child, 'press', 'site-menu-231')
        drive(child, 'press', 'site-edit-231')
        drive(child, 'press', 'site-save')
        drive(child, 'absent', 'site-save')
        original = file.read_bytes()
        applied, unchanged = json.loads(original)
        assert unchanged == static
        for key in ('id', 'name', 'mark', 'phpVersion', 'phpVersionFull'):
            assert applied[key] == legacy[key]
        await_result(lambda: 'include flyenv-sites.conf;' in nginx_conf.read_text(), 'Nginx did not stage the site include')
        assert '127.0.0.1:18088' not in nginx_conf.read_text()
        for module in ('nginx', 'caddy'):
            start(child, module)

        def verify_responses(expected_version):
            for port in (nginx_site, caddy_site):
                assert request('legacy.test', port, 'probe.php?q=legacy') == f'{expected_version}:fpm-fcgi:legacy'
            for port in (nginx_static, caddy_static):
                assert request('static.test', port, '') == 'isolated static site'
                assert request('static.test', port, 'probe.php', status_only=True) == '404'

        verify_responses(version)
        assert file.read_bytes() == original
        drive(child, 'press', 'nav-hosts')
        drive(child, 'press', 'site-menu-231')
        drive(child, 'press', 'site-remove-231')
        drive(child, 'press-title', 'Cancel')
        verify_responses(version)
        assert file.read_bytes() == original
        if replacement:
            drive(child, 'press', 'site-menu-231')
            drive(child, 'press', 'site-edit-231')
            drive(child, 'press-combo', 'PHP-FPM version')
            drive(child, 'click-visible-choice', f'{replacement_version} · {replacement}')
            drive(child, 'press', 'site-save')
            await_result(lambda: json.loads(file.read_text())[0].get('phpBin') == str(replacement),
                         'The native Site editor did not save the new PHP binding')
            drive(child, 'absent', 'site-save')
            selected = json.loads(file.read_text())[0]
            assert selected['id'] == legacy['id'] and selected['mark'] == legacy['mark']
            assert 'phpVersion' not in selected and 'phpVersionFull' not in selected
            assert selected['port']['nginx'] == nginx_site and selected['port']['caddy'] == caddy_site
            assert 'frankenphp' not in selected['port']
            verify_responses(replacement_version)
            assert [fpm_pid(fpm), fpm_pid(replacement)] == php_pids
            print(f'Both servers switched to PHP-FPM {replacement_version} (PID {php_pids[1]}).', flush=True)
        drive(child, 'press', 'site-menu-231')
        drive(child, 'press', 'site-remove-231')
        drive(child, 'press-title', 'Confirm')
        await_result(lambda: port_closed(nginx_site) and port_closed(caddy_site), 'Removed site still had an HTTP listener')
        drive(child, 'absent', 'site-row-231')
        saved = json.loads(file.read_text())
        assert saved == [static] and script.is_file()
        for port in (nginx_static, caddy_static):
            assert request('static.test', port, '') == 'isolated static site'
        close(child)

    await_result(lambda: all(port_closed(port) for port in ports), 'The application left a fixture HTTP listener')
    for pid in php_pids:
        assert subprocess.run(['/bin/ps', '-p', str(pid)], capture_output=True).returncode == 1
    print(f'Legacy PHP {minor} resolved to {version} (PID {php_pids[0]}) '
          f'on Nginx {nginx_site} and Caddy {caddy_site}.', flush=True)
    print(f'The remaining static site stayed live on {nginx_static} and {caddy_static} until application exit.', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for argument in ('app', 'nginx', 'caddy', 'fpm'):
        parser.add_argument('--' + argument, type=Path, required=True)
    parser.add_argument('--switch-fpm', type=Path, help='Change the active site to a different PHP-FPM minor version')
    args = parser.parse_args()
    app, nginx, caddy, fpm = (path.resolve(strict=True) for path in (args.app, args.nginx, args.caddy, args.fpm))
    subprocess.run(['/usr/bin/codesign', '--verify', '--deep', '--strict', app], check=True)
    with tempfile.TemporaryDirectory(prefix='flyenv-release-legacy-site-', dir='/tmp') as root:
        replacement = args.switch_fpm.resolve(strict=True) if args.switch_fpm else None
        verify(app, nginx, caddy, fpm, replacement, Path(root).resolve())


if __name__ == '__main__':
    main()
