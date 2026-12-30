"""Exercise actual SDKMAN candidate changes in the normal macOS application."""

import argparse
import json
from pathlib import Path
import runpy
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window
from runtime_catalog import reveal_candidate
from node_window import application_environment, show_node_navigation


baseline = runpy.run_path(str(Path(__file__).resolve().parents[1] / 'parity/verify-original-sdkman.py'))
VERSION = '3.9.11'
BUTTON = 'sdkman-maven-change-' + VERSION
JAVA_INSTALL = '8.0.512.0+8.1-amzn'


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:26000}})\n'


def press(id):
    return f'await app.press("id:{id}")\n'


def label(name, button=BUTTON):
    selector = 'id:' + button
    return (f'await app.waitUntil(()=>app.count("{selector}") > 0 && app.enabled("{selector}")'
            f' && app.accessibility("{selector}")?.label === "{name}",{{timeout:25000}})\n')


def verify_java_uninstall(manager, selections, home, env, shot):
    identifier = selections['java']
    candidate = baseline['clone_java_candidate'](manager, identifier)
    current = candidate.parent / 'current'
    maven = manager / 'candidates/maven'
    button = 'sdkman-java-change-' + identifier
    current_id = 'sdkman-java-current-' + identifier
    installed_row = 'select-' + quote(str(candidate / 'bin/java'), safe='')
    retained = (Path(env['JAVA_HOME']) / 'bin/java').resolve(strict=True)
    retained_row = 'select-' + quote(str(retained), safe='')
    enter = wait('nav-java') + press('nav-java') + wait('java-tabs')
    catalog = press('tab-versions') + wait('tab-sdkman') + press('tab-sdkman') + wait('sdkman-java-catalog')
    search = reveal_candidate('java', identifier)

    with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
        steps(enter + press('tab-service') + wait(installed_row) + wait(retained_row) + catalog + search + wait(current_id) +
              label('Uninstall', button) + 'app.onDialog(()=>"Cancel")\n' + press(button))
        assert candidate.is_dir() and current.readlink() == Path(identifier)
        steps('app.onDialog(()=>"Confirm")\n' + press(button) + wait('terminal-hide') +
              press('terminal-hide') + 'await app.waitFor("text:Package command exited with code 0.")\n' +
              f'expect(app.count("id:{current_id}")).toBe(0)\n' + shot('sdkman-java-uninstalled'))
        assert not candidate.exists() and not current.is_symlink()
        assert (maven / 'current').readlink() == Path(selections['maven'])
        # The success notification temporarily overlaps the service tab.
        steps('await app.waitUntil(()=>!app.texts().includes("Package command exited with code 0."))\n'
              + press('tab-service') + wait(retained_row) + f'expect(app.count("id:{installed_row}")).toBe(0)\n')

    with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
        steps(enter + press('tab-service') + wait(retained_row) + f'expect(app.count("id:{installed_row}")).toBe(0)\n')
    print(f'SDKMAN removed only {identifier} from a private installation, and Java stayed absent on reopen.')


def verify_java_install(manager, selections, home, env, shot):
    java = manager / 'candidates/java'
    candidate = java / JAVA_INSTALL
    current = java / 'current'
    executable = candidate / 'bin/java'
    compiler = candidate / 'bin/javac'
    button = 'sdkman-java-change-' + JAVA_INSTALL
    current_id = 'sdkman-java-current-' + JAVA_INSTALL
    installed_row = 'select-' + quote(str(executable), safe='')
    enter = wait('nav-java') + press('nav-java') + wait('java-tabs')
    catalog = press('tab-versions') + wait('tab-sdkman') + press('tab-sdkman') + wait('sdkman-java-catalog')
    search = reveal_candidate('java', JAVA_INSTALL)

    with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
        steps(enter + catalog + search + label('Install', button) +
              'app.onDialog(()=>"Cancel")\n' + press(button))
        assert not candidate.exists() and current.readlink() == Path(selections['java'])
        steps('app.onDialog(()=>"Confirm")\n' + press(button) + wait('terminal-hide') + press('terminal-hide'))
        until = time.monotonic() + 600
        while not compiler.is_file() and time.monotonic() < until:
            time.sleep(1)
        assert compiler.is_file(), f'SDKMAN did not publish {JAVA_INSTALL}'
        steps(label('Uninstall', button) + wait(current_id) + shot('sdkman-java-installed'))
        assert current.readlink().name == JAVA_INSTALL and (java / selections['java'] / 'bin/java').is_file()
        maven = manager / 'candidates/maven'
        assert (maven / 'current').readlink() == Path(selections['maven'])
        runtime = subprocess.check_output([executable, '-version'], env=env, stderr=subprocess.STDOUT,
                                          text=True, timeout=20)
        assert '1.8.0_512' in runtime and 'Corretto' in runtime, runtime
        proof = home / 'SDKMANTest.java'
        proof.write_text('class SDKMANTest { public static void main(String[] args) { '
                         'System.out.print("JDK installed"); } }\n')
        subprocess.run([compiler, proof.name], cwd=home, env=env, check=True, timeout=25)
        assert subprocess.check_output([executable, 'SDKMANTest'], cwd=home, env=env, text=True,
                                       timeout=15) == 'JDK installed'
        steps('await app.waitUntil(()=>!app.texts().includes("Package command exited with code 0."))\n'
              + press('tab-service') + wait(installed_row))
    with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
        steps(enter + press('tab-service') + wait(installed_row) + catalog + search + wait(current_id))
    print(f'SDKMAN downloaded {JAVA_INSTALL}; its actual javac and JVM worked and the UI recovered it on reopen.')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--sdkman', required=True, type=Path)
    parser.add_argument('--java-home', required=True, type=Path)
    java_action = parser.add_mutually_exclusive_group()
    java_action.add_argument('--java-uninstall', action='store_true')
    java_action.add_argument('--java-install', action='store_true')
    parser.add_argument('--apache-maven', type=Path, help='extracted Apache 3.9.11 archive verified separately')
    parser.add_argument('--screenshots-dir', type=Path)
    args = parser.parse_args()
    if args.screenshots_dir:
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)

    def shot(name):
        if not args.screenshots_dir:
            return ''
        return f'await app.screenshot({json.dumps(str((args.screenshots_dir / (name + ".png")).resolve()))})\n'

    with tempfile.TemporaryDirectory(prefix='flyenv-sdkman-action-window-') as tmp:
        base = Path(tmp).resolve()
        manager, selections = baseline['prepare'](args.sdkman.resolve(strict=True), base)
        for name in ('tmp', 'archives', 'var/metadata'):
            (manager/name).mkdir()
        config = manager/'etc/config'
        config.write_text(config.read_text().replace('sdkman_auto_answer=false','sdkman_auto_answer=true'))
        home, user = base/'app', base/'user'
        home.mkdir()
        user.mkdir()
        show_node_navigation(home)
        visibility = home/'module-visibility.json'
        settings = json.loads(visibility.read_text())
        settings['showItem'].update({'java':True,'node':False})
        visibility.write_text(json.dumps(settings))
        env = application_environment(base, base/'fnm', base/'nvm')
        env.update(HOME=str(user), SDKMAN_DIR=str(manager), JAVA_HOME=str(args.java_home.resolve(strict=True)),
                   LC_ALL='en_US.UTF-8')
        if args.java_uninstall:
            verify_java_uninstall(manager, selections, home, env, shot)
            return
        if args.java_install:
            config.write_text(config.read_text().replace('sdkman_curl_max_time=35', 'sdkman_curl_max_time=580'))
            verify_java_install(manager, selections, home, env, shot)
            return
        maven = manager/'candidates/maven'
        dest = maven/VERSION
        before = maven/selections['maven']
        java = manager/'candidates/java'
        installed_row = 'select-' + quote(str(dest/'bin/mvn'), safe='')
        previous_row = 'select-' + quote(str((before/'bin/mvn').resolve(strict=True)), safe='')
        enter = wait('nav-java') + press('nav-java') + wait('java-tabs') + press('tab-maven')
        catalog = (press('tab-maven-sdkman') + wait('sdkman-maven-catalog')
                   + f'for(let i=0;i<15 && !app.count("id:{BUTTON}");i++){{'
                   + 'await app.scroll("id:sdkman-maven-catalog",390);await app.wait(120)}\n'
                   + wait(BUTTON))

        with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
            steps(enter + catalog
                  + label('Install') + 'app.onDialog(()=>"Cancel")\n' + press(BUTTON))
            assert not dest.exists() and (maven/'current').readlink() == Path(selections['maven'])
            steps('app.onDialog(()=>"Confirm")\n' + press(BUTTON) + wait('terminal-hide') + press('terminal-hide'))
            try:
                # A real download can exceed the native step runner's 30 second limit.
                until = time.monotonic() + 85
                while not (dest/'bin/mvn').is_file() and time.monotonic() < until:
                    time.sleep(0.25)
                assert (dest/'bin/mvn').is_file(), 'SDKMAN did not publish the Maven executable'
                steps(label('Uninstall') + wait('sdkman-maven-current-' + VERSION) + shot('sdkman-action-installed'))
            finally:
                if args.screenshots_dir:
                    steps(press('terminal-open') + f'await app.press("label:sdk install maven {VERSION}")\n' +
                          wait('terminal-hide') + shot('sdkman-action-terminal') + press('terminal-hide'))
            actual = subprocess.check_output([dest/'bin/mvn','--version'],text=True,env=env,timeout=15)
            assert 'Apache Maven 3.9.11' in actual
            assert (maven/'current').readlink().name == VERSION
            if args.apache_maven:
                for relative in ['bin/mvn', f'lib/maven-core-{VERSION}.jar']:
                    assert (dest/relative).read_bytes() == (args.apache_maven/relative).read_bytes(), relative
            steps(press('tab-local') + wait(installed_row) + wait(previous_row) + catalog)
            steps('app.onDialog(()=>"Confirm")\n' + press(BUTTON) + wait('terminal-hide') +
                  press('terminal-hide') + label('Install'))
            assert not dest.exists() and not (maven/'current').is_symlink()
            assert (before/'bin/mvn').is_file() and (java/'current').readlink() == Path(selections['java'])
            steps(press('tab-local') + wait(previous_row) +
                  f'await app.waitUntil(()=>app.count("id:{installed_row}") === 0)\n')

        with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
            steps(enter + catalog + label('Install'))
            steps('await app.scroll("id:sdkman-maven-catalog",-6400)\n'
                  + wait('sdkman-maven-row-' + selections['maven']))
        print('SDKMAN installed and removed Maven 3.9.11 through the native shared PTY, preserving Java and Maven 4.')


if __name__ == '__main__':
    main()
