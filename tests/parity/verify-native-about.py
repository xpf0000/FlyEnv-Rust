"""Capture the production About component in two offline, privately owned AppKit windows."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = Path(__file__).with_name('about-native')
sys.path.insert(0, str(ROOT / 'tests/ui'))
from packaged_window import launch_packaged


def capture(source, output):
    manifest = json.loads((source / 'nsh.json').read_text())
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='flyenv-about-shell-') as temporary:
        space = Path(temporary)
        build = space / 'build'
        build.mkdir()
        for folder in ('src', 'assets'):
            shutil.copytree(source / folder, build / folder)
        (build / 'nsh.json').write_text(json.dumps({
            'name': 'FlyEnv About Review', 'id': 'com.flyenv.visual.about-review',
            **{key: manifest[key] for key in ('version', 'icon', 'theme')},
        }))
        measure = space / 'measure'
        subprocess.run(['swiftc', FIXTURE / 'measure.swift', '-o', measure], check=True)
        for theme, size in [('light', [1200, 800]), ('dark', [860, 640])]:
            fixture = (FIXTURE / 'App.tsx.in').read_text().replace('REVIEW_DARK', str(theme == 'dark').lower())
            (build / 'App.tsx').write_text(fixture)
            owner = space / theme
            (owner / 'user').mkdir(parents=True)
            (owner / 'app').mkdir()
            subprocess.run(['nsh', 'package', '--target', 'macos', '--arch', 'arm64', '-o', owner], cwd=build, check=True)
            bundle = owner / 'FlyEnv About Review.app'
            subprocess.run(['codesign', '--verify', '--strict', '--deep', bundle], check=True)
            version = subprocess.check_output(['plutil', '-extract', 'CFBundleShortVersionString',
                                               'raw', '-o', '-', bundle / 'Contents/Info.plist'], text=True).strip()
            program = bundle / 'Contents/MacOS/FlyEnvAboutReview'
            with launch_packaged(program, owner, owner / 'app') as process:
                deadline = time.monotonic() + 12
                while time.monotonic() < deadline:
                    result = subprocess.run([measure, str(process.pid)], capture_output=True)
                    if result.returncode == 0:
                        state = json.loads(result.stdout)
                        widgets = state['widgets']
                        links = {item['AXIdentifier']: item for item in widgets
                                 if item.get('AXIdentifier', '').startswith('about-')}
                        if len(links) == 3:
                            break
                    time.sleep(0.15)
                else:
                    raise AssertionError('Private About window did not expose its three links')
                assert state['size'] == size
                assert any(item.get('AXValue') == f'Version {version}' for item in widgets)
                for key, label in {
                    'about-home': 'FlyEnv - https://flyenv.com',
                    'about-repository': 'https://github.com/xpf0000/FlyEnv',
                    'about-support': 'https://flyenv.com/license.html',
                }.items():
                    item = links[key]
                    assert (item['role'], item['enabled'], item['AXDescription']) == ('AXLink', True, label)
                    assert 'AXPress' in item['actions']
                    assert item['frame'][2] > 0 and item['frame'][3] > 0
                (output / f'{theme}-ax.json').write_text(json.dumps(state, ensure_ascii=False, indent=2))
                subprocess.run(['/usr/sbin/screencapture', '-x', '-o', '-l', str(state['id']),
                                output / f'{theme}-window.png'], check=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source', type=Path, default=ROOT)
    parser.add_argument('--output', type=Path, required=True)
    options = parser.parse_args()
    capture(options.source.resolve(), options.output.resolve())
