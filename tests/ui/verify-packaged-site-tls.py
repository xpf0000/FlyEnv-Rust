"""Issue a site certificate in the signed app and verify both real HTTPS listeners."""

import argparse
from contextlib import ExitStack
from http.client import HTTPResponse
import json
from pathlib import Path
import plistlib
import socket
import ssl
import subprocess
import tempfile
from urllib.parse import quote

from node_window import show_node_navigation
from packaged_window import await_result, launch_packaged, launch_workspace_app


def port_closed(port):
    with socket.socket() as peer:
        return peer.connect_ex(('127.0.0.1', port)) != 0


def request(host, port, ca, leaf):
    context = ssl.create_default_context(cafile=ca)
    with socket.create_connection(('127.0.0.1', port), timeout=5) as connection:
        with context.wrap_socket(connection, server_hostname=host) as secure:
            assert secure.getpeercert(binary_form=True) == leaf
            secure.sendall(f'GET / HTTP/1.1\r\nHost: {host}:{port}\r\nConnection: close\r\n\r\n'.encode())
            response = HTTPResponse(secure)
            response.begin()
            assert response.status == 200 and response.read() == b'Private TLS site'


def verify(app, nginx, caddy, base):
    info = plistlib.loads((app / 'Contents/Info.plist').read_bytes())
    program = app / 'Contents/MacOS' / info['CFBundleExecutable']
    helper = base / 'packaged-tls-controls'
    subprocess.run(['/usr/bin/swiftc', Path(__file__).with_name('packaged-application.swift'), '-o', helper], check=True)
    home = base / 'app'
    for directory in (home, base / 'user', base / 'legacy'):
        directory.mkdir()
    show_node_navigation(home)
    visibility = home / 'module-visibility.json'
    flags = json.loads(visibility.read_text())
    flags['showItem'].update({'hosts': True, 'nginx': True, 'caddy': True, 'node': False})
    visibility.write_text(json.dumps(flags))
    (home / 'settings.json').write_text('{"locale":"en","theme":"system","accent":"#07855c"}')
    project = base / 'private website'
    project.mkdir()
    (project / 'index.html').write_bytes(b'Private TLS site')
    engines = {'nginx': nginx, 'caddy': caddy}
    path_dirs = [binary.parent for binary in engines.values()]
    rows = {module: quote(str(binary), safe='') for module, binary in engines.items()}

    def drive(pid, action, control):
        subprocess.run([helper, str(pid), info['CFBundleIdentifier'], action, control], check=True, timeout=18)

    def quit_app(pid):
        drive(pid, 'press', 'sidebar-exit')
        drive(pid, 'press-title', 'Confirm')

    with launch_packaged(program, base, home, path_dirs=path_dirs) as child:
        drive(child.pid, 'press', 'nav-hosts')
        drive(child.pid, 'wait-label', 'No Data')
        for module, row in rows.items():
            drive(child.pid, 'press', 'nav-' + module)
            drive(child.pid, 'press', 'tab-service')
            drive(child.pid, 'press', 'select-' + row)
            drive(child.pid, 'selected', 'select-' + row)
            drive(child.pid, 'press', 'tab-config')
            drive(child.pid, 'enabled', 'config-save' if module == 'nginx' else 'config-check')
        quit_app(child.pid)
        assert child.wait(20) == 0

    with ExitStack() as sockets:
        ports = []
        for _ in range(4):
            reserved = sockets.enter_context(socket.socket())
            reserved.bind(('127.0.0.1', 0))
            ports.append(reserved.getsockname()[1])
    nginx_http, nginx_https, caddy_http, caddy_https = ports
    settings = home / 'hosts/host.json'
    assert json.loads(settings.read_text()) == []
    host = 'certificate.test'
    alias = 'alias-certificate.test'
    # Supply a persisted site and private high ports. The editor enables and saves the certificate.
    settings.write_text(json.dumps([{
        'type': 'php', 'id': 231, 'name': host, 'alias': '', 'root': str(project), 'useSSL': True,
        'port': {'nginx': nginx_http, 'nginx_ssl': nginx_https, 'caddy': caddy_http, 'caddy_ssl': caddy_https},
    }]))
    material = home / 'hosts/certificates'
    root = material / 'authority/FlyEnv-Root-CA.crt'

    def stored():
        return json.loads(settings.read_text())[0]

    def leaf_and_key():
        record = stored()
        assert record['id'] == 231 and record['autoSSL'] is True and record['useSSL'] is True
        return [Path(record['ssl'][field]).resolve(strict=True) for field in ('cert', 'key')]

    with launch_workspace_app(helper, program, base, path_dirs=path_dirs) as pid:
        drive(pid, 'press', 'nav-hosts')
        drive(pid, 'press', 'site-menu-231')
        drive(pid, 'press', 'site-edit-231')
        drive(pid, 'press', 'site-auto-tls')
        drive(pid, 'press', 'site-ssl-tips')
        drive(pid, 'press', 'site-check-trust')
        drive(pid, 'wait-label', 'Save a site with a generated certificate first.')
        drive(pid, 'press', 'site-ssl-tips')
        assert not root.exists()
        drive(pid, 'press', 'site-save')
        drive(pid, 'absent', 'site-save')
        leaf, key = leaf_and_key()
        assert leaf.is_relative_to(material / 'sites/231') and key.is_relative_to(material / 'sites/231')
        for secret in (key, root.with_suffix('.key')):
            assert secret.stat().st_mode & 0o777 == 0o600
        root_bytes, leaf_bytes = root.read_bytes(), leaf.read_bytes()
        leaf_der = ssl.PEM_cert_to_DER_cert(leaf_bytes.decode())
        conf = home / 'nginx/common/conf/nginx.conf'
        assert '127.0.0.1:18088' not in conf.read_text()
        for module, row in rows.items():
            drive(pid, 'press', 'nav-' + module)
            drive(pid, 'press', 'tab-service')
            drive(pid, 'press', 'service-start-' + row)
            drive(pid, 'enabled', 'service-stop-' + row)
        for port in (nginx_https, caddy_https):
            request(host, port, root, leaf_der)
        drive(pid, 'press', 'nav-hosts')
        drive(pid, 'press', 'site-menu-231')
        drive(pid, 'press', 'site-edit-231')
        drive(pid, 'press', 'site-ssl-tips')
        drive(pid, 'press', 'site-check-trust')
        drive(pid, 'wait-label', 'macOS does not trust this root certificate.')
        drive(pid, 'press', 'site-ssl-tips')
        drive(pid, 'press', 'site-save')
        drive(pid, 'absent', 'site-save')
        assert leaf_and_key() == [leaf, key]
        assert root.read_bytes() == root_bytes and leaf.read_bytes() == leaf_bytes
        for port in (nginx_https, caddy_https):
            request(host, port, root, leaf_der)
        drive(pid, 'press', 'site-menu-231')
        drive(pid, 'press', 'site-edit-231')
        drive(pid, 'type-new-site-alias', alias)
        drive(pid, 'press', 'site-save')
        drive(pid, 'absent', 'site-save')
        renewed_leaf, renewed_key = leaf_and_key()
        assert stored()['alias'] == alias and root.read_bytes() == root_bytes
        assert renewed_leaf != leaf and renewed_key != key
        assert renewed_leaf.read_bytes() != leaf_bytes and leaf.read_bytes() == leaf_bytes
        renewed_der = ssl.PEM_cert_to_DER_cert(renewed_leaf.read_text())
        for port in (nginx_https, caddy_https):
            for name in (host, alias):
                request(name, port, root, renewed_der)
        quit_app(pid)
        await_result(lambda: subprocess.run(['/bin/ps', '-p', str(pid)], capture_output=True).returncode == 1,
                     'The private LaunchServices instance did not quit')
    await_result(lambda: all(port_closed(port) for port in ports), 'The private TLS fixture still had a listener')
    with launch_packaged(program, base, home, path_dirs=path_dirs) as reopened:
        drive(reopened.pid, 'press', 'nav-hosts')
        drive(reopened.pid, 'press', 'site-menu-231')
        drive(reopened.pid, 'press', 'site-edit-231')
        drive(reopened.pid, 'press', 'site-ssl-tips')
        drive(reopened.pid, 'press', 'site-check-trust')
        drive(reopened.pid, 'wait-label', 'macOS does not trust this root certificate.')
        drive(reopened.pid, 'press', 'site-ssl-tips')
        assert leaf_and_key() == [renewed_leaf, renewed_key] and root.read_bytes() == root_bytes
        drive(reopened.pid, 'press', 'site-cancel')
        quit_app(reopened.pid)
        assert reopened.wait(20) == 0
    print(f'Issued and reused the certificate, then renewed it for an alias on Nginx {nginx_https} and Caddy {caddy_https}.', flush=True)
    print('The native macOS trust check reported the new root untrusted. All private listeners closed.', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for argument in ('app', 'nginx', 'caddy'):
        parser.add_argument('--' + argument, type=Path, required=True)
    args = parser.parse_args()
    app, nginx, caddy = (path.resolve(strict=True) for path in (args.app, args.nginx, args.caddy))
    subprocess.run(['/usr/bin/codesign', '--verify', '--deep', '--strict', app], check=True)
    with tempfile.TemporaryDirectory(prefix='flyenv-release-site-tls-', dir='/tmp') as root:
        verify(app, nginx, caddy, Path(root).resolve())


if __name__ == '__main__':
    main()
