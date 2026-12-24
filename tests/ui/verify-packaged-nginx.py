"""Verify an unpacked macOS app using AppKit controls and a real isolated Nginx."""

import argparse
from contextlib import contextmanager
import json
import os
from pathlib import Path
import plistlib
import select
import shlex
import shutil
import signal
import socket
import subprocess
import tempfile
from urllib.error import HTTPError
from urllib.parse import quote
from urllib.request import urlopen

from packaged_window import await_result, launch_packaged, launch_workspace_app as launch_for_file_panels

ROOT = Path(__file__).resolve().parents[2]
REQUEST = '/release-proof'
BODY = b'FlyEnv release proof\n'
MISSING = '/missing-live-log-proof'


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
    try:
        with launch_packaged(program, base, home) as child:
            yield child
    finally:
        stop_leftover(home, nginx)


def serve(port):
    try:
        with urlopen(f'http://127.0.0.1:{port}{REQUEST}', timeout=1) as response:
            return response.status == 200 and response.read() == BODY
    except OSError:
        return False


def request_missing(port):
    try:
        with urlopen(f'http://127.0.0.1:{port}{MISSING}', timeout=3):
            raise AssertionError('The private missing file should have produced HTTP 404')
    except HTTPError as error:
        with error:
            assert error.code == 404


def nginx_package_sources():
    env = {**os.environ, 'LC_ALL': 'C'}

    def read(*args):
        return subprocess.check_output(args, text=True, env=env, timeout=45)

    brew, port = shutil.which('brew'), shutil.which('port')
    assert brew and port, 'The package source check requires Homebrew and MacPorts on PATH'
    formula = json.loads(read(brew, 'info', '--json=v2', '--formula', 'nginx'))['formulae'][0]
    brew_name = formula['full_name']
    brew_installed = tuple(sorted(item['version'] for item in formula['installed']))
    brew_action = 'uninstall' if brew_installed else 'install'
    target = brew_name if '/' in brew_name else 'homebrew/core/' + brew_name
    brew_command = f'{shlex.quote(brew)} {brew_action} --formula --verbose {target}'

    entries = read(port, 'search', '--name', '--line', '--regex', '^nginx[0-9]*$')
    port_name, port_version, *_ = next(line.split('\t') for line in entries.splitlines()
                                        if line.startswith('nginx\t'))
    port_installed = tuple(sorted(line.strip() for line in read(port, 'installed', port_name).splitlines()
                                  if line.strip().startswith(port_name + ' @')))
    port_action = 'uninstall --follow-dependents' if (Path('/opt/local/sbin') / port_name).exists() else 'install'
    port_command = ('/usr/bin/sudo ' if port == '/opt/local/bin/port' else '') + shlex.quote(port)
    return {
        'brew': (brew_name, formula['versions']['stable'], brew_installed, brew_command),
        'port': (port_name, port_version, port_installed,
                 f'{port_command} clean -v {port_name}\n{port_command} {port_action} -v {port_name}'),
    }


def verify(program, bundle_id, nginx, base, *, check_folder_cancel, check_scan_folders,
           check_config_panels, check_config_export, check_config_import, check_app_log_reveal,
           check_window_drag, check_tab_keyboard, check_package_sources, check_live_log_clear,
           check_log_rotation):
    helper = base / 'packaged-application'
    subprocess.run(['/usr/bin/swiftc', ROOT / 'tests/ui/packaged-application.swift', '-o', helper], check=True)

    def drive_pid(pid, action, identifier):
        subprocess.run([helper, str(pid), bundle_id, action, identifier], check=True, timeout=18)

    def drive(child, action, identifier):
        drive_pid(child.pid, action, identifier)

    def quit_app(child):
        drive(child, 'press', 'sidebar-exit')
        drive(child, 'press-title', 'Confirm')
        assert child.wait(20) == 0

    def exercise_live_logs(child, prefix, port, owner):
        access, error = (prefix / 'logs' / name for name in ('access.log', 'error.log'))
        request_missing(port)
        await_result(lambda: MISSING.encode() in error.read_bytes(), 'The private 404 did not reach the error log')
        drive(child, 'press', 'tab-errorLog')
        drive(child, 'enabled', 'log-clear')
        mode = error.stat().st_mode & 0o777
        try:
            error.chmod(0)
            drive(child, 'disabled', 'log-clear')
            drive(child, 'disabled', 'log-reveal')
        finally:
            error.chmod(mode)
        drive(child, 'enabled', 'log-clear')
        drive(child, 'enabled', 'log-reveal')

        for tab, target, other in [('tab-accessLog', access, error), ('tab-errorLog', error, access)]:
            drive(child, 'press', tab)
            drive(child, 'enabled', 'log-clear')
            before, untouched = target.read_bytes(), other.read_bytes()
            assert before and untouched
            drive(child, 'press', 'log-clear')
            drive(child, 'press-title', 'Cancel')
            drive(child, 'enabled', 'log-clear')
            assert target.read_bytes() == before and other.read_bytes() == untouched
            drive(child, 'press', 'log-clear')
            drive(child, 'press-title', 'Confirm')
            drive(child, 'wait-label', 'Success')
            drive(child, 'press', 'notice-close')
            assert target.stat().st_size == 0 and other.read_bytes() == untouched
            if target == access:
                assert serve(port)
                expected = REQUEST
            else:
                request_missing(port)
                expected = MISSING
            await_result(lambda: expected.encode() in target.read_bytes(), 'Nginx did not write to its cleared log')
            assert int((prefix / 'logs/nginx.pid').read_text()) == owner
            drive(child, 'enabled', 'log-refresh')
            drive(child, 'press', 'log-refresh')
        print('Native log access recovered, Cancel preserved both files, and Nginx wrote after both clears.', flush=True)
        if check_log_rotation:
            drive(child, 'press', 'tab-accessLog')
            drive(child, 'enabled', 'log-clear')
            drive(child, 'press', 'log-clear')
            previous = access.with_suffix('.previous')
            access.rename(previous)
            assert int((prefix / 'logs/nginx.pid').read_text()) == owner
            os.kill(owner, signal.SIGUSR1)
            await_result(access.is_file, 'Nginx did not reopen its private access log')
            assert serve(port)
            await_result(lambda: REQUEST.encode() in access.read_bytes(), 'Nginx did not write to its replacement log')
            rotated, replacement, untouched = previous.read_bytes(), access.read_bytes(), error.read_bytes()
            drive(child, 'press-title', 'Confirm')
            drive(child, 'enabled', 'log-clear')
            assert access.read_bytes() == replacement, 'Confirmation cleared a different Nginx log after rotation'
            assert previous.read_bytes() == rotated and error.read_bytes() == untouched
            drive(child, 'wait-label', 'The file changed on disk. Reload to review the current version. '
                  '· Log file changed before clearing')
            drive(child, 'press', 'message-close')
            drive(child, 'press', 'log-refresh')
            drive(child, 'enabled', 'log-clear')
            drive(child, 'press', 'log-clear')
            drive(child, 'press-title', 'Confirm')
            drive(child, 'wait-label', 'Success')
            drive(child, 'press', 'notice-close')
            assert access.stat().st_size == 0 and previous.read_bytes() == rotated
            assert serve(port) and int((prefix / 'logs/nginx.pid').read_text()) == owner
            print('After rotation, Nginx kept both logs until the replacement was reviewed and confirmed.', flush=True)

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
    sample = (ROOT / 'crates/modules/nginx/src/nginx.conf').read_text()
    template = (ROOT / 'crates/modules/nginx/src/macos/nginx.conf').read_text()
    draft = sample.replace(':18088', f':{port}').replace('FlyEnv Native PoC', 'FlyEnv release proof')
    if check_live_log_clear or check_log_rotation:
        empty = base / 'empty-site'
        empty.mkdir()
        location = '        location / {'
        assert draft.count(location) == 1
        missing = f'        location = {MISSING} {{\n            root "{empty}";\n        }}\n'
        draft = draft.replace(location, missing + location, 1)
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
        if check_live_log_clear or check_log_rotation:
            exercise_live_logs(first, prefix, port, pid)
        quit_app(first)
        with socket.socket() as probe:
            assert probe.connect_ex(('127.0.0.1', port)) != 0
        assert subprocess.run(['/bin/ps', '-p', str(pid)], capture_output=True).returncode == 1

    with launch(program, nginx, base, home) as second:
        drive(second, 'press', 'nav-nginx')
        drive(second, 'press', 'tab-service')
        drive(second, 'selected', 'select-' + row)
        assert conf.read_text() == draft
        if check_package_sources:
            expected = nginx_package_sources()
            prefs = selected.read_bytes()
            drive(second, 'press', 'tab-versions')
            for manager, (name, version, _, command) in expected.items():
                drive(second, 'press', 'tab-' + manager)
                drive(second, 'selected', 'tab-' + manager)
                identity = quote(name, safe='')
                library = f'copy-catalog-{manager}-{identity}-{quote(version, safe="")}'
                drive(second, 'enabled', library)
                drive(second, 'press', 'catalog-refresh')
                drive(second, 'enabled', 'catalog-refresh')
                drive(second, 'enabled', library)
                drive(second, 'press', f'change-{manager}-{identity}')
                drive(second, 'wait-label', 'Run this package operation?\n' + command)
                drive(second, 'press-title', 'Cancel')
                drive(second, 'enabled', f'change-{manager}-{identity}')
                print(f'The {manager} catalog reported {name} {version} and cancelled its native operation.',
                      flush=True)
            assert {key: value[2] for key, value in nginx_package_sources().items()} == {
                key: value[2] for key, value in expected.items()
            }
            drive(second, 'press', 'tab-service')
            drive(second, 'selected', 'select-' + row)
            assert selected.read_bytes() == prefs and conf.read_text() == draft
        quit_app(second)
    print('Reopened with the exact Nginx selection and configuration, then exited normally.', flush=True)
    if check_window_drag:
        with launch_for_file_panels(helper, program, base) as app_pid:
            drive_pid(app_pid, 'wait', 'sidebar-exit')
            drive_pid(app_pid, 'drag-private-window', 'window-drag-region')
    if check_tab_keyboard:
        with launch_for_file_panels(helper, program, base) as app_pid:
            drive_pid(app_pid, 'press', 'nav-nginx')
            drive_pid(app_pid, 'press', 'tab-errorLog')
            drive_pid(app_pid, 'selected', 'tab-errorLog')
            drive_pid(app_pid, 'verify-tab-keyboard', 'nginx-tabs')
    if check_app_log_reveal:
        journal = home / 'app.log'
        original_journal = journal.read_bytes()
        assert f'nginx start: running (PID {pid})'.encode() in original_journal
        marker = home / ('FlyEnv-Finder-Witness-' + base.name)
        marker.write_text('Private application journal directory.\n')
        with launch_for_file_panels(helper, program, base) as app_pid:
            drive_pid(app_pid, 'press', 'sidebar-app-log')
            drive_pid(app_pid, 'wait', 'app-log-close')
            drive_pid(app_pid, 'enabled', 'log-reveal')
            drive_pid(app_pid, 'verify-finder-selection', str(journal))
            drive_pid(app_pid, 'press', 'app-log-close')
        assert journal.read_bytes() == original_journal
        print('Finder selected the private application journal containing the actual Nginx start.', flush=True)
    if check_folder_cancel:
        directory = base / 'Previously selected scan folder'
        directory.mkdir()
        prefs = json.loads(selected.read_text())
        prefs['dirs'] = [str(directory)]
        selected.write_text(json.dumps(prefs))
        original = selected.read_bytes()
        with launch_for_file_panels(helper, program, base) as pid:
            drive_pid(pid, 'press', 'nav-nginx')
            drive_pid(pid, 'press', 'tab-service')
            drive_pid(pid, 'press', 'service-directories')
            drive_pid(pid, 'wait', 'replace-scan-directory-0')
            for _ in range(2):
                drive_pid(pid, 'press', 'add-scan-directory')
                drive_pid(pid, 'cancel-folder-panel', 'Cancel')
                drive_pid(pid, 'enabled', 'add-scan-directory')
                drive_pid(pid, 'wait', 'replace-scan-directory-0')
                assert selected.read_bytes() == original
        assert selected.read_bytes() == original
        print('Two native folder cancellations preserved the existing scan settings.', flush=True)
    if check_scan_folders:
        prefs = json.loads(selected.read_text())
        prefs['dirs'] = []
        selected.write_text(json.dumps(prefs))
        first_folder = base / 'FlyEnv-Positive-first'
        next_folder = base / ('FlyEnv-Positive-replacement-' + base.name)
        for folder in (first_folder, next_folder):
            folder.mkdir()
            shutil.copy2(nginx, folder / 'nginx')
        first_row, next_row = ('select-' + quote(str(folder / 'nginx'), safe='')
                               for folder in (first_folder, next_folder))
        with launch_for_file_panels(helper, program, base) as pid:
            drive_pid(pid, 'press', 'nav-nginx')
            drive_pid(pid, 'press', 'tab-service')
            drive_pid(pid, 'press', 'service-directories')
            drive_pid(pid, 'press', 'add-scan-directory')
            drive_pid(pid, 'choose-private-folder', str(first_folder))
            drive_pid(pid, 'enabled', 'close-scan-directories')
            drive_pid(pid, 'press', 'close-scan-directories')
            drive_pid(pid, 'wait', first_row)
            assert json.loads(selected.read_text())['dirs'] == [str(first_folder)]
            drive_pid(pid, 'press', 'service-directories')
            drive_pid(pid, 'press', 'replace-scan-directory-0')
            drive_pid(pid, 'choose-private-folder', str(next_folder))
            drive_pid(pid, 'enabled', 'close-scan-directories')
            drive_pid(pid, 'press', 'close-scan-directories')
            drive_pid(pid, 'wait', next_row)
            drive_pid(pid, 'absent', first_row)
            assert json.loads(selected.read_text())['dirs'] == [str(next_folder)]
            marker = next_folder / ('FlyEnv-Finder-Witness-' + base.name)
            marker.write_text('Private installation folder.\n')
            with subprocess.Popen([helper, str(pid), bundle_id, 'watch-finder-installation', next_folder],
                                  stdout=subprocess.PIPE, text=True) as observer:
                try:
                    assert select.select([observer.stdout], [], [], 10)[0], 'Finder snapshot timed out'
                    assert observer.stdout.readline().strip() == 'Ready to observe Finder'
                    drive_pid(pid, 'press', 'open-installation-' + quote(str(next_folder / 'nginx'), safe=''))
                    output, _ = observer.communicate(timeout=21)
                    print(output, end='', flush=True)
                    assert observer.returncode == 0, 'Finder did not show the opened installation directory'
                finally:
                    if observer.poll() is None:
                        observer.terminate()
        with launch(program, nginx, base, home) as reopened:
            drive(reopened, 'press', 'nav-nginx')
            drive(reopened, 'press', 'tab-service')
            drive(reopened, 'wait', next_row)
            drive(reopened, 'absent', first_row)
            assert (first_folder / 'nginx').is_file() and (next_folder / 'nginx').is_file()
            assert json.loads(selected.read_text())['dirs'] == [str(next_folder)]
            quit_app(reopened)
        print('Native folder addition and replacement updated discovery and survived reopening.', flush=True)
    if check_config_panels:
        original = conf.read_bytes()
        logs = {prefix / ('logs/' + name): tab
                for name, tab in [('access.log', 'tab-accessLog'), ('error.log', 'tab-errorLog')]}
        original_logs = {path: path.read_bytes() for path in logs}
        for folder in (conf.parent, prefix / 'logs'):
            marker = folder / ('FlyEnv-Finder-Witness-' + base.name)
            marker.write_text('Private Finder verification folder.\n')
        with launch_for_file_panels(helper, program, base) as pid:
            drive_pid(pid, 'press', 'nav-nginx')
            drive_pid(pid, 'press', 'tab-config')
            drive_pid(pid, 'enabled', 'config-import')
            drive_pid(pid, 'absent', 'config-check')
            drive_pid(pid, 'enabled', 'config-search')
            drive_pid(pid, 'enabled', 'config-reload')
            drive_pid(pid, 'press', 'config-import')
            drive_pid(pid, 'cancel-open-panel', 'Cancel')
            drive_pid(pid, 'enabled', 'config-import')
            assert conf.read_bytes() == original
            drive_pid(pid, 'press', 'config-default')
            drive_pid(pid, 'enabled', 'config-save')
            drive_pid(pid, 'press', 'config-export')
            drive_pid(pid, 'cancel-save-panel', 'Cancel')
            drive_pid(pid, 'enabled', 'config-export')
            assert conf.read_bytes() == original
            drive_pid(pid, 'verify-finder-selection', str(conf))
            for path, tab in logs.items():
                drive_pid(pid, 'press', tab)
                drive_pid(pid, 'enabled', 'log-reveal')
                drive_pid(pid, 'verify-finder-selection', str(path))
        assert conf.read_bytes() == original
        assert all(path.read_bytes() == contents for path, contents in original_logs.items())
        print('Native configuration cancellation preserved the draft state and managed file.', flush=True)
    if check_config_export:
        original = conf.read_bytes()
        destination = base / ('FlyEnv-Config-Export-' + base.name)
        destination.mkdir()
        exported = destination / 'nginx-custom.conf'

        def prepare_export(pid):
            drive_pid(pid, 'press', 'nav-nginx')
            drive_pid(pid, 'press', 'tab-config')
            drive_pid(pid, 'enabled', 'config-default')
            drive_pid(pid, 'press', 'config-default')
            drive_pid(pid, 'enabled', 'config-save')
            assert conf.read_bytes() == original

        with launch_for_file_panels(helper, program, base) as pid:
            prepare_export(pid)
            created = destination / 'FlyEnv-Created-Config' / exported.name
            drive_pid(pid, 'press', 'config-export')
            drive_pid(pid, 'export-to-new-private-folder', str(destination))
            drive_pid(pid, 'enabled', 'config-export')
            assert created.read_bytes() == template.encode()
            assert conf.read_bytes() == original

        with launch_for_file_panels(helper, program, base) as pid:
            prepare_export(pid)
            drive_pid(pid, 'press', 'config-export')
            drive_pid(pid, 'export-private-config', str(destination))
            drive_pid(pid, 'enabled', 'config-export')
            assert exported.is_file(), sorted(path.name for path in destination.iterdir())
            assert exported.read_bytes() == template.encode()
            assert conf.read_bytes() == original

            existing = b'# Existing configuration in the private fixture\n'
            exported.write_bytes(existing)
            drive_pid(pid, 'press', 'config-export')
            drive_pid(pid, 'export-private-config', str(destination))
            drive_pid(pid, 'decide-config-overwrite', 'Cancel')
            drive_pid(pid, 'cancel-save-panel', 'Cancel')
            drive_pid(pid, 'enabled', 'config-export')
            assert exported.read_bytes() == existing

            drive_pid(pid, 'press', 'config-export')
            drive_pid(pid, 'export-private-config', str(destination))
            drive_pid(pid, 'decide-config-overwrite', 'Replace')
            drive_pid(pid, 'enabled', 'config-export')
            assert exported.read_bytes() == template.encode()
            assert conf.read_bytes() == original

            drive_pid(pid, 'enabled', 'config-save')
            drive_pid(pid, 'press', 'config-save')
            await_result(lambda: conf.read_bytes() == template.encode(), 'Explicit Save did not commit the draft')
        print('Verified native export, both overwrite decisions and explicit draft save.', flush=True)
    if check_config_import:
        original = conf.read_bytes()
        folder = base / ('FlyEnv-Config-Import-' + base.name)
        folder.mkdir()
        source = folder / 'FlyEnv-Input.conf'
        imported = original + b'\n# Private macOS native import proof\n'
        source.write_bytes(imported)
        with launch_for_file_panels(helper, program, base) as pid:
            drive_pid(pid, 'press', 'nav-nginx')
            drive_pid(pid, 'press', 'tab-config')
            drive_pid(pid, 'enabled', 'config-import')
            drive_pid(pid, 'absent', 'config-check')
            drive_pid(pid, 'enabled', 'config-search')
            drive_pid(pid, 'enabled', 'config-reload')
            drive_pid(pid, 'press', 'config-import')
            drive_pid(pid, 'import-private-config', str(source))
            drive_pid(pid, 'enabled', 'config-import')
            assert conf.read_bytes() == original
            drive_pid(pid, 'press', 'config-save')
            await_result(lambda: conf.read_bytes() == imported, 'Explicit Save did not commit the imported bytes')
            assert source.read_bytes() == imported
        print('Verified native import and explicit save of the exact file bytes.', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--app', required=True, type=Path)
    parser.add_argument('--nginx', required=True, type=Path)
    parser.add_argument('--check-folder-cancel', action='store_true',
                        help='Also cancel the real AppKit scan folder chooser twice')
    parser.add_argument('--check-scan-folders', action='store_true',
                        help='Also add and replace a scan directory through the native chooser')
    parser.add_argument('--check-config-panels', action='store_true',
                        help='Also verify native Open/Save cancellation and Finder selection')
    parser.add_argument('--check-config-export', action='store_true',
                        help='Also export an isolated configuration through the native Save panel')
    parser.add_argument('--check-config-import', action='store_true',
                        help='Also import an isolated configuration through the native Open panel')
    parser.add_argument('--check-app-log-reveal', action='store_true',
                        help='Also verify Finder selects the application journal')
    parser.add_argument('--check-window-drag', action='store_true',
                        help='Also drag the private macOS app window by its title strip')
    parser.add_argument('--check-tab-keyboard', action='store_true',
                        help='Also drive log tab focus and selection with native arrow keys')
    parser.add_argument('--check-package-sources', action='store_true',
                        help='Also verify the real Homebrew and MacPorts catalogs and cancel their operations')
    parser.add_argument('--check-live-log-clear', action='store_true',
                        help='Also verify permission recovery, cancel and clear while Nginx keeps writing its logs')
    parser.add_argument('--check-log-rotation', action='store_true',
                        help='Also rotate the active Nginx log during the native clear confirmation')
    args = parser.parse_args()
    app = args.app.resolve(strict=True)
    subprocess.run(['/usr/bin/codesign', '--verify', '--deep', '--strict', app], check=True)
    info = plistlib.loads((app / 'Contents/Info.plist').read_bytes())
    exe = app / 'Contents/MacOS' / info['CFBundleExecutable']
    with tempfile.TemporaryDirectory(prefix='flyenv-release-nginx-', dir='/tmp') as tmp:
        if args.check_package_sources:
            os.environ.update(HOMEBREW_NO_AUTO_UPDATE='1', HOMEBREW_NO_ANALYTICS='1')
            brew_cache = Path(subprocess.check_output(['brew', '--cache'], text=True, timeout=10).strip())
            private_cache = Path(tmp) / 'brew-cache'
            shutil.copytree(brew_cache / 'api', private_cache / 'api')
            os.environ['HOMEBREW_CACHE'] = str(private_cache)
        verify(exe, info['CFBundleIdentifier'], args.nginx.resolve(strict=True),
               Path(tmp).resolve(), check_folder_cancel=args.check_folder_cancel,
               check_scan_folders=args.check_scan_folders,
               check_config_panels=args.check_config_panels,
               check_config_export=args.check_config_export,
               check_config_import=args.check_config_import,
               check_app_log_reveal=args.check_app_log_reveal,
               check_window_drag=args.check_window_drag,
               check_tab_keyboard=args.check_tab_keyboard,
               check_package_sources=args.check_package_sources,
               check_live_log_clear=args.check_live_log_clear,
               check_log_rotation=args.check_log_rotation)


if __name__ == '__main__':
    main()
