"""Download, reopen, and uninstall an official Go archive in the normal macOS window."""

import argparse
import hashlib
import shutil
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time

from native_window import live_window
from node_window import application_environment, show_node_navigation


VERSION = '1.26.2'
SHA256 = '32af1522bf3e3ff3975864780a429cc0b41d190ec7bf90faa661d6d64566e7af'


def press(id):
    return f'await app.press("id:{id}")\n'


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:25000}})\n'


def action(name):
    selector = f'id:package-{VERSION}'
    return (f'await app.waitUntil(()=>app.count("{selector}")>0 && app.enabled("{selector}") && '
            f'app.accessibility("{selector}")?.label==="{name} Go-{VERSION}",{{timeout:25000}})\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--screenshots-dir', type=Path)
    parser.add_argument('--archive', type=Path, help='Optional original go1.26.2.darwin-arm64.tar.gz')
    args = parser.parse_args()
    if args.screenshots_dir:
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)

    def shot(name):
        if not args.screenshots_dir:
            return ''
        return f'await app.screenshot({json.dumps(str((args.screenshots_dir / (name + ".png")).resolve()))})\n'

    enter = wait('nav-golang') + press('nav-golang') + wait('golang-tabs')
    versions = enter + press('tab-versions') + wait('static-catalog')
    reveal = ('for (let i=0; i<7 && !app.count("id:package-' + VERSION + '"); i++) {'
              ' await app.scroll("id:static-catalog", 390) }\n')
    with tempfile.TemporaryDirectory(prefix='flyenv-go-static-') as tmp:
        base = Path(tmp).resolve()
        home, private_home = base / 'app', base / 'user'
        home.mkdir()
        private_home.mkdir()
        show_node_navigation(home)
        visibility = home / 'module-visibility.json'
        settings = json.loads(visibility.read_text())
        settings['showItem'].update({'golang': True, 'node': False})
        visibility.write_text(json.dumps(settings))
        env = application_environment(base, base / 'fnm', base / 'nvm')
        env.update(HOME=str(private_home), GVM_ROOT=str(base/'gvm'),
                   GOENV='off', GOTOOLCHAIN='local', GOPROXY='off', GOTELEMETRY='off')
        destination = home / 'golang/packages' / ('go-' + VERSION)
        receipt = destination / '.flyenv-install.json'
        bin = destination / 'bin/go'
        cache = home / "golang/cache"
        cache.mkdir(parents=True)
        (cache.parent / "initialized").touch()
        url = f"https://go.dev/dl/go{VERSION}.darwin-arm64.tar.gz"
        (cache / "versions-mac-arm64.json").write_text(json.dumps([dict(version=VERSION,url=url)]))
        saved = cache / f"go-{VERSION}.tar.gz"
        if args.archive:
            with args.archive.open("rb") as stream:
                assert hashlib.file_digest(stream, "sha256").hexdigest() == SHA256
            shutil.copyfile(args.archive, saved)
        row = 'select-poc-' + VERSION
        with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
            steps(versions + reveal + action('Install') + press('package-' + VERSION))
            deadline = time.monotonic() + 360
            while not receipt.is_file() and time.monotonic() < deadline:
                time.sleep(0.25)
            if not receipt.is_file():
                steps('throw Error("Official archive did not publish. " + app.texts().join(" · "))')
            assert json.loads(receipt.read_text())['url'] == url
            with saved.open("rb") as stream:
                assert hashlib.file_digest(stream,"sha256").hexdigest() == SHA256
            output = subprocess.check_output([bin, 'tool', 'compile', '-V'],
                                             env={**env, 'GOROOT': str(destination)}, text=True, timeout=15)
            assert 'compile version go' + VERSION in output, output
            steps(reveal + action('Uninstall') + shot('go-static-installed') + press('tab-service') + wait(row)
                  + f'expect(app.accessibility("id:{row}").label.includes({json.dumps(str(bin))})).toBe(true)\n'
                  + shot('go-static-service'))

        with socket.socket() as closed_proxy:
            # Reserve a loopback port without accepting TCP. The reopened window can use the saved catalog.
            closed_proxy.bind(('127.0.0.1', 0))
            proxy = f'http://127.0.0.1:{closed_proxy.getsockname()[1]}'
            offline = {**env, 'HTTPS_PROXY': proxy, 'https_proxy': proxy}
            with live_window('App.tsx', home, env=offline, startup_timeout=900) as steps:
                steps(versions + reveal + action('Uninstall') + press('package-' + VERSION)
                      + wait('version-delete-force') + shot('go-static-delete') + press('version-delete-cancel')
                      + action('Uninstall'))
                assert bin.is_file()
                steps(press('package-' + VERSION) + wait('version-delete-force') + press('version-delete-force')
                      + wait('version-delete-input') + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
                      + press("version-delete-confirm") + action('Install'))
                assert not destination.exists()
                steps(press('tab-service') + f'expect(app.count("id:{row}")).toBe(0)')
        print(f'Normal Go static window installed go{VERSION}, verified its SHA256 and real compiler, '
              'rediscovered the same executable after launch, and removed only its owned directory.')


if __name__ == '__main__':
    main()
