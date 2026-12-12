"""Verify an unpacked macOS app using AppKit controls and a real isolated Nginx."""

import argparse
from contextlib import contextmanager
import json
import os
from pathlib import Path
import plistlib
import signal
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote
from urllib.request import urlopen


ROOT = Path(__file__).resolve().parents[2]
REQUEST = '/release-proof'
BODY = b'FlyEnv release proof\n'


def await_result(check, message, timeout=15):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if check():
            return
        time.sleep(0.15)
    raise AssertionError(message)


def stop_leftover(home, nginx):
    prefix = home / 'nginx/common'
    pidfile = prefix / 'logs/nginx.pid'
    if not pidfile.is_file() or not (pid := pidfile.read_text().strip()).isdigit():
        return
    found = subprocess.run(['/bin/ps', '-p', pid, '-o', 'command='], capture_output=True, text=True)
    if str(prefix) in found.stdout and str(nginx) in found.stdout:
        try:
            os.kill(int(pid), signal.SIGTERM)
        except ProcessLookupError:
            pass


@contextmanager
def launch(program, nginx, base, home):
    user = base / 'user'
    env = {**os.environ, 'HOME': str(user), 'CFFIXED_USER_HOME': str(user),
           'FLYENV_POC_HOME': str(home), 'FLYENV_DATA_ROOT': str(base / 'legacy'),
           'XDG_CONFIG_HOME': str(user / 'config'), 'LANG': 'en_US.UTF-8', 'LC_ALL': 'en_US.UTF-8'}
    log = base / 'host.log'
    with log.open('a') as output:
        child = subprocess.Popen([program, '-ApplePersistenceIgnoreState', 'YES'], env=env, cwd=base,
                                 stdout=output, stderr=output, start_new_session=True)
        try:
            time.sleep(1)
            yield child
        except Exception:
            print(log.read_text(errors='replace')[-3000:], flush=True)
            raise
        finally:
            if child.poll() is None:
                child.terminate()
                try:
                    child.wait(5)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait(5)
            stop_leftover(home, nginx)


def serve(port):
    try:
        with urlopen(f'http://127.0.0.1:{port}{REQUEST}', timeout=1) as response:
            return response.status == 200 and response.read() == BODY
    except OSError:
        return False


def verify(program, bundle_id, nginx, base, check_folder_cancel):
    helper = base / 'packaged-application'
    subprocess.run(['/usr/bin/swiftc', ROOT / 'tests/ui/packaged-application.swift', '-o', helper], check=True)

    def drive(child, action, identifier):
        subprocess.run([helper, str(child.pid), bundle_id, action, identifier], check=True, timeout=18)

    def quit_app(child):
        drive(child, 'press', 'sidebar-exit')
        drive(child, 'press-title', 'Confirm')
        assert child.wait(20) == 0

    home = base / 'app'
    for directory in [home, base / 'user', base / 'legacy']:
        directory.mkdir()
    (home / 'module-visibility.json').write_text('{"showItem":{},"onboardingVersion":1}')
    (home / 'settings.json').write_text('{"locale":"en","theme":"system","accent":"#07855c"}')
    with socket.socket() as hold:
        hold.bind(('127.0.0.1', 0))
        port = hold.getsockname()[1]
    prefix = home / 'nginx/common'
    conf = prefix / 'conf/nginx.conf'
    template = (ROOT / 'crates/modules/nginx/src/nginx.conf').read_text()
    draft = template.replace(':18088', f':{port}').replace('FlyEnv Native PoC', 'FlyEnv release proof')
    row = quote(str(nginx), safe='')

    with launch(program, nginx, base, home) as first:
        drive(first, 'press', 'nav-nginx')
        drive(first, 'press', 'tab-service')
        await_result((home / 'nginx/initialized').is_file, 'Packaged app did not initialize the Nginx layout')
        conf.write_text(draft)
        drive(first, 'press', 'select-' + row)
        selected = home / 'nginx-preferences.json'
        await_result(selected.is_file, 'Packaged app did not save the selected installation')
        assert json.loads(selected.read_text())['selected'] == str(nginx)
        drive(first, 'press', 'service-start-' + row)
        await_result(lambda: serve(port), 'Private Nginx did not answer HTTP 200', timeout=18)
        pid = int((prefix / 'logs/nginx.pid').read_text().strip())
        assert REQUEST in (prefix / 'logs/access.log').read_text()
        print(f'Packaged app PID {first.pid}; Nginx PID {pid}; actual HTTP 200 on {port}.', flush=True)
        quit_app(first)
        with socket.socket() as probe:
            assert probe.connect_ex(('127.0.0.1', port)) != 0
        assert subprocess.run(['/bin/ps', '-p', str(pid)], capture_output=True).returncode == 1

    with launch(program, nginx, base, home) as second:
        drive(second, 'press', 'nav-nginx')
        drive(second, 'press', 'tab-service')
        drive(second, 'selected', 'select-' + row)
        assert conf.read_text() == draft
        quit_app(second)
    print('Reopened with the exact Nginx selection and configuration, then exited normally.', flush=True)
    if check_folder_cancel:
        directory = base / 'Previously selected scan folder'
        directory.mkdir()
        prefs = json.loads(selected.read_text())
        prefs['dirs'] = [str(directory)]
        selected.write_text(json.dumps(prefs))
        original = selected.read_bytes()
        with launch(program, nginx, base, home) as third:
            drive(third, 'press', 'nav-nginx')
            drive(third, 'press', 'tab-service')
            drive(third, 'press', 'service-directories')
            drive(third, 'disabled', 'save-scan-directories')
            for _ in range(2):
                drive(third, 'press', 'add-scan-directory')
                drive(third, 'cancel-folder-panel', 'Cancel')
                drive(third, 'enabled', 'add-scan-directory')
                drive(third, 'disabled', 'save-scan-directories')
                assert selected.read_bytes() == original
        assert selected.read_bytes() == original
        print('Two native folder cancellations preserved the existing scan settings.', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--app', required=True, type=Path)
    parser.add_argument('--nginx', required=True, type=Path)
    parser.add_argument('--check-folder-cancel', action='store_true',
                        help='Also cancel the real AppKit scan folder chooser twice')
    args = parser.parse_args()
    app = args.app.resolve(strict=True)
    subprocess.run(['/usr/bin/codesign', '--verify', '--deep', '--strict', app], check=True)
    info = plistlib.loads((app / 'Contents/Info.plist').read_bytes())
    exe = app / 'Contents/MacOS' / info['CFBundleExecutable']
    with tempfile.TemporaryDirectory(prefix='flyenv-release-nginx-', dir='/tmp') as tmp:
        verify(exe, info['CFBundleIdentifier'], args.nginx.resolve(strict=True),
               Path(tmp).resolve(), args.check_folder_cancel)


if __name__ == '__main__':
    main()
