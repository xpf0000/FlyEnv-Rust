"""Verify Java's Maven tab with two actual executables and the MacPorts version library."""

import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation


def press(id):
    return f'await app.press("id:{id}")\n'


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:25000}})\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--maven', type=Path, nargs=2, required=True)
    parser.add_argument('--java-home', type=Path, required=True)
    parser.add_argument('--screenshots-dir', type=Path)
    parser.add_argument('--brew', action='store_true')
    parser.add_argument('--brew-cache', type=Path)
    args = parser.parse_args()
    if args.screenshots_dir:
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)

    def shot(name):
        if not args.screenshots_dir:
            return ''
        return f'await app.screenshot({json.dumps(str((args.screenshots_dir / (name + ".png")).resolve()))})\n'

    with tempfile.TemporaryDirectory(prefix='flyenv-maven-window-') as tmp:
        base = Path(tmp).resolve()
        home, user_home = base/'app', base/'user'
        home.mkdir()
        user_home.mkdir()
        show_node_navigation(home)
        visibility = home / 'module-visibility.json'
        settings = json.loads(visibility.read_text())
        settings['showItem'].update({'java':True, 'node':False})
        visibility.write_text(json.dumps(settings))
        sdkman = base/'isolated sdkman'
        maven_candidates = sdkman/'candidates/maven'
        maven_candidates.mkdir(parents=True)
        legacy = base/'legacy/app'
        legacy.mkdir(parents=True)
        env = application_environment(base, base/'fnm', base/'nvm')
        env.update(HOME=str(user_home), JAVA_HOME=str(args.java_home.resolve(strict=True)),
                   SDKMAN_DIR=str(sdkman), MAVEN_SKIP_RC='true', HOMEBREW_CACHE=str(base/'brew-cache'),
                   HOMEBREW_LOGS=str(base/'brew-logs'), HOMEBREW_NO_AUTO_UPDATE='1', HOMEBREW_NO_ANALYTICS='1',
                   LC_ALL='C')
        if args.brew:
            current_cache = (args.brew_cache or Path.home()/'Library/Caches/Homebrew')/'api'
            if current_cache.is_dir():
                shutil.copytree(current_cache, Path(env['HOMEBREW_CACHE'])/'api')

        bins = [path.resolve(strict=True) for path in args.maven]
        names = []
        for i, binary in enumerate(bins):
            output = subprocess.check_output([binary, '--version'], text=True, env=env, cwd=user_home, timeout=15)
            name = next(row.split()[2] for row in output.splitlines() if row.startswith('Apache Maven '))
            directory = legacy if i == 0 else maven_candidates
            (directory / f'maven-{name}').symlink_to(binary.parent.parent, target_is_directory=True)
            names.append(name)
        assert len(set(names)) == 2

        rows = ['select-' + quote(str(bin), safe='') for bin in bins]
        enter = (wait('nav-java') + press('nav-java') + wait('java-tabs') +
                 press('tab-maven') + wait('maven-source') + ''.join(wait(row) for row in rows))
        with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
            steps(enter + shot('maven-installed') + press(rows[1]) +
                  f'await app.waitUntil(()=>app.accessibility("id:{rows[1]}")?.selected===true)\n' +
                  'expect(app.count("id:tab-library")).toBe(0)\n' + wait('tab-port') + press('tab-port') + wait('change-port-maven3') +
                  shot('maven-macports'))
            if args.brew:
                steps(press('tab-brew') + wait('change-brew-maven') + shot('maven-homebrew'))
            steps(press('tab-local') + wait(rows[0]) + wait(rows[1]))
        saved = home/'maven/preferences.json'
        assert json.loads(saved.read_text())['selected'] == str(bins[1])
        with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
            steps(enter + f'expect(app.accessibility("id:{rows[1]}").selected).toBe(true)\n')
        assert not (user_home / '.m2').exists() and all(binary.is_file() for binary in bins)
        print(f'Maven tab discovered {names}, read the actual package catalog and restored the selected release.')


if __name__ == '__main__':
    main()
