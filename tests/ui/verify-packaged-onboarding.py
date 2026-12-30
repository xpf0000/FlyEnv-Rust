"""Verify first run and module settings using an unpacked, signed macOS app."""
import argparse
import fcntl
import json
from pathlib import Path
import plistlib
import subprocess
from tempfile import TemporaryDirectory

from packaged_window import await_result, launch_packaged


PREFERENCES = 'module-visibility.json'
INVENTORY = Path(__file__).resolve().parents[2] / 'docs/v1/INVENTORY.json'
NODE_PROFILE = {'startup-group', 'hosts', 'tools', 'node', 'nginx', 'mysql',
                'postgresql', 'mongodb', 'redis'}


def verify(app, root, *, check_language_write_rejection, check_appearance_load_recovery, check_about):
    info = plistlib.loads((app / 'Contents/Info.plist').read_bytes())
    program = app / 'Contents/MacOS' / info['CFBundleExecutable']
    helper = root / 'onboarding-controls'
    subprocess.run(['/usr/bin/swiftc', Path(__file__).with_name('packaged-application.swift'), '-o', helper],
                   check=True)

    def drive(child, action, identifier):
        subprocess.run([helper, str(child.pid), info['CFBundleIdentifier'], action, identifier],
                       check=True, timeout=20)

    def quit_app(child, confirmation='Confirm'):
        drive(child, 'press', 'sidebar-exit')
        drive(child, 'press-title', confirmation)
        assert child.wait(timeout=15) == 0

    def isolated_paths(name):
        base = root / name
        home = base / 'data'
        base.mkdir()
        for path in (home, base / 'user', base / 'legacy'):
            path.mkdir()
        return base, home

    def read_preferences(home):
        return json.loads((home / PREFERENCES).read_bytes())

    base, home = isolated_paths('apply')
    with launch_packaged(program, base, home) as child:
        drive(child, 'wait', 'onboarding-apply')
        drive(child, 'wait-label', '11 modules will be shown')
        drive(child, 'absent', 'nav-nginx')
        drive(child, 'absent', 'terminal-open')
        assert not (home / 'nginx').exists()
        assert read_preferences(home) == {'showItem': {}, 'onboardingVersion': 0}

    with launch_packaged(program, base, home) as child:
        drive(child, 'wait', 'onboarding-apply')
        drive(child, 'press', 'preset-node')
        drive(child, 'wait-label', '13 modules will be shown')
        drive(child, 'press', 'preset-php')
        drive(child, 'wait-label', '9 modules will be shown')
        preference_file = home / PREFERENCES
        started = preference_file.read_bytes()
        with (home / 'module-visibility.lock').open('r+') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            drive(child, 'press', 'onboarding-apply')
            drive(child, 'wait-label', 'Could not save your module selection. Please try again. '
                  'Module preferences are locked')
            drive(child, 'enabled', 'onboarding-apply')
            drive(child, 'wait-label', '9 modules will be shown')
            assert preference_file.read_bytes() == started and not (home / 'nginx').exists()
        drive(child, 'press', 'onboarding-apply')
        drive(child, 'wait', 'nginx-tabs')
        drive(child, 'absent', 'nav-java')
        saved = read_preferences(home)
        assert saved['onboardingVersion'] == 1
        assert {name for name, shown in saved['showItem'].items() if shown} == NODE_PROFILE
        quit_app(child)
    with launch_packaged(program, base, home) as child:
        drive(child, 'wait', 'nginx-tabs')
        drive(child, 'absent', 'onboarding-apply')
        drive(child, 'absent', 'nav-java')
        assert read_preferences(home) == saved
        quit_app(child)
    print('Fresh startup, multiselect, actual file-lock refusal, retry, and exact Node.js profile after reopen passed.',
          flush=True)

    base, home = isolated_paths('customize')
    preference_file = home / PREFERENCES
    preference_file.write_text('{')
    with launch_packaged(program, base, home) as child:
        drive(child, 'wait', 'visibility-reload')
        assert preference_file.read_text() == '{' and not (home / 'nginx').exists()
        hidden = {'nginx': False, 'future-plugin': False}
        preference_file.write_text(json.dumps({'showItem': hidden, 'onboardingVersion': 0}))
        drive(child, 'press', 'visibility-reload')
        drive(child, 'wait', 'onboarding-customize')
        drive(child, 'absent', 'nav-nginx')
        drive(child, 'press', 'onboarding-customize')
        drive(child, 'wait', 'visible-hosts')
        drive(child, 'selected', 'tab-module')
        assert read_preferences(home) == {'showItem': hidden, 'onboardingVersion': 1}
        assert not (home / 'nginx').exists()
        drive(child, 'press', 'visible-hosts')
        customized = {'showItem': {**hidden, 'hosts': False}, 'onboardingVersion': 1}
        await_result(lambda: read_preferences(home) == customized, 'Module Settings did not persist the exact change')
        drive(child, 'absent', 'nav-hosts')
        quit_app(child)
    with launch_packaged(program, base, home) as child:
        drive(child, 'wait', 'nav-settings')
        drive(child, 'absent', 'nav-nginx')
        drive(child, 'absent', 'nav-hosts')
        drive(child, 'absent', 'onboarding-apply')
        assert read_preferences(home) == customized
        quit_app(child)
    print('Malformed preferences survived, Customize opened Module Settings, and one visibility edit survived reopen.',
          flush=True)

    base, home = isolated_paths('all')
    with launch_packaged(program, base, home) as child:
        drive(child, 'press', 'onboarding-all')
        drive(child, 'wait', 'nginx-tabs')
        all_modules = read_preferences(home)
        assert all_modules['onboardingVersion'] == 1
        entries = json.loads(INVENTORY.read_bytes())['entries']
        expected = {entry['id'].removeprefix('module.'): True for entry in entries
                    if entry['id'].startswith('module.') and 'macOS' in entry.get('platforms', ['macOS'])}
        assert all_modules['showItem'] == expected
        quit_app(child)

    base, home = isolated_paths('existing')
    appearance = b'{"locale":"en","theme":"light","accent":"#409eff"}'
    settings = home / 'settings.json'
    settings.write_bytes(appearance)
    with launch_packaged(program, base, home) as child:
        drive(child, 'wait', 'nginx-tabs')
        drive(child, 'absent', 'onboarding-all')
        assert read_preferences(home) == {'showItem': {}, 'onboardingVersion': 1}
        assert settings.read_bytes() == appearance
        drive(child, 'press', 'nav-settings')
        drive(child, 'press', 'tab-base')
        if check_language_write_rejection:
            preserved = settings.with_suffix('.saved')
            settings.rename(preserved)
            settings.mkdir()
            try:
                drive(child, 'press-combo', 'Language')
                drive(child, 'end-language-menu', 'Language')
                drive(child, 'press-choice', 'zh - 中文-简体')
                drive(child, 'wait', 'message-text')
                assert settings.is_dir() and list(settings.iterdir()) == []
                assert preserved.read_bytes() == appearance
                drive(child, 'wait-label', 'Language')
            finally:
                settings.rmdir()
                preserved.rename(settings)
        drive(child, 'press-combo', 'Theme')
        drive(child, 'press-choice', 'Dark Theme')
        await_result(lambda: json.loads(settings.read_bytes())['theme'] == 'dark', 'Dark theme was not saved')
        drive(child, 'absent', 'accent-green')
        assert json.loads(settings.read_bytes())['accent'] == '#409eff'
        drive(child, 'press-combo', 'Language')
        drive(child, 'end-language-menu', 'Language')
        drive(child, 'press-choice', 'zh - 中文-简体')
        drive(child, 'wait-label', '语言')
        expected = {'locale': 'zh-CN', 'theme': 'dark', 'accent': '#409eff'}
        await_result(lambda: json.loads(settings.read_bytes()) == expected, 'Appearance preferences did not commit')
        quit_app(child, '确定')
    with launch_packaged(program, base, home) as child:
        drive(child, 'wait', 'nginx-tabs')
        drive(child, 'absent', 'onboarding-all')
        drive(child, 'press', 'nav-settings')
        drive(child, 'press', 'tab-base')
        drive(child, 'wait-label', '语言')
        drive(child, 'absent', 'accent-green')
        assert json.loads(settings.read_bytes()) == expected
        if check_about:
            drive(child, 'press', 'tab-about')
            drive(child, 'selected', 'tab-about')
            drive(child, 'wait-label', 'FlyEnv')
            drive(child, 'wait-label', 'Version ' + info['CFBundleShortVersionString'])
            for control in ('about-home', 'about-repository', 'about-support'):
                drive(child, 'wait', control)
            assert json.loads(settings.read_bytes()) == expected
            print(f"About shows the running package version {info['CFBundleShortVersionString']} and three links.",
                  flush=True)
        quit_app(child, '确定')
    print('Show All and existing settings followed their normal paths. Chinese, dark theme and the saved accent persisted.',
          flush=True)

    if check_appearance_load_recovery:
        base, home = isolated_paths('recover-appearance')
        (home / PREFERENCES).write_text('{"showItem":{},"onboardingVersion":1}')
        settings = home / 'settings.json'
        malformed = b'{incomplete'
        settings.write_bytes(malformed)
        with launch_packaged(program, base, home) as child:
            drive(child, 'wait', 'nginx-tabs')
            drive(child, 'press', 'notice-close')
            drive(child, 'press', 'nav-settings')
            drive(child, 'press', 'tab-base')
            drive(child, 'press-combo', 'Theme')
            drive(child, 'press-choice', 'Light Theme')
            drive(child, 'wait', 'notice-close')
            assert settings.read_bytes() == malformed
            drive(child, 'press', 'notice-close')
            restored = {'locale': 'zh-CN', 'theme': 'dark', 'accent': '#aa6520', 'trayStyle': 'classic'}
            settings.write_text(json.dumps(restored))
            drive(child, 'press-combo', 'Theme')
            drive(child, 'press-choice', 'Light Theme')
            drive(child, 'wait-label', '语言')
            expected = {**restored, 'theme': 'light'}
            assert json.loads(settings.read_bytes()) == expected
            quit_app(child, '确定')
        with launch_packaged(program, base, home) as child:
            drive(child, 'wait', 'nginx-tabs')
            drive(child, 'press', 'nav-settings')
            drive(child, 'wait-label', '语言')
            assert json.loads(settings.read_bytes()) == expected
            quit_app(child, '确定')
        print('Cold-load rejection preserved malformed bytes, then recovered language, theme, and tray style.',
              flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--app', type=Path, required=True)
    parser.add_argument('--check-language-write-rejection', action='store_true',
                        help='Require the current language to survive a rejected settings write')
    parser.add_argument('--check-appearance-load-recovery', action='store_true',
                        help='Check that edits wait for a readable settings baseline and preserve restored fields')
    parser.add_argument('--check-about', action='store_true',
                        help='Check the visible About version against Info.plist without opening links')
    args = parser.parse_args()
    app = args.app.resolve(strict=True)
    subprocess.run(['/usr/bin/codesign', '--verify', '--deep', '--strict', app], check=True)
    with TemporaryDirectory(prefix='flyenv-release-onboarding-', dir='/tmp') as folder:
        verify(app, Path(folder).resolve(), check_language_write_rejection=args.check_language_write_rejection,
               check_appearance_load_recovery=args.check_appearance_load_recovery, check_about=args.check_about)
