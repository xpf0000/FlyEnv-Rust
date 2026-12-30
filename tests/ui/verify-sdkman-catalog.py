"""Check real Java and Maven SDKMAN catalog rows in the normal macOS application."""

import argparse
import json
from pathlib import Path
import runpy
import tempfile

from native_window import live_window
from runtime_catalog import reveal_candidate
from node_window import application_environment, show_node_navigation


baseline = runpy.run_path(str(Path(__file__).resolve().parents[1] / 'parity/verify-original-sdkman.py'))


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:26000}})\n'


def press(id):
    return f'await app.press("id:{id}")\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--sdkman', required=True, type=Path)
    parser.add_argument('--java-home', required=True, type=Path)
    parser.add_argument('--screenshots-dir', type=Path)
    args = parser.parse_args()
    if args.screenshots_dir:
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)

    def shot(name):
        if not args.screenshots_dir:
            return ''
        return f'await app.screenshot({json.dumps(str((args.screenshots_dir / (name + ".png")).resolve()))})\n'

    with tempfile.TemporaryDirectory(prefix='flyenv-sdkman-window-') as tmp:
        base = Path(tmp).resolve()
        manager, selections = baseline['prepare'](args.sdkman.resolve(strict=True), base)
        home, user = base/'app', base/'user'
        home.mkdir()
        user.mkdir()
        show_node_navigation(home)
        visibility = home/'module-visibility.json'
        settings = json.loads(visibility.read_text())
        settings['showItem'].update({'java':True,'node':False})
        visibility.write_text(json.dumps(settings))
        env = application_environment(base, base/'fnm', base/'nvm')
        env.update(HOME=str(user), SDKMAN_DIR=str(manager), JAVA_HOME=str(args.java_home.resolve(strict=True)))

        enter = wait('nav-java') + press('nav-java') + wait('java-tabs')
        selections_link = {family: (manager/'candidates'/family/'current').readlink() for family in selections}
        def snapshot():
            return {path.relative_to(manager):path.stat().st_size for path in manager.rglob('*') if path.is_file()}
        files = snapshot()
        with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
            steps(enter + press('tab-versions') + wait('tab-sdkman') + press('tab-sdkman') + wait('sdkman-java-catalog') +
                  reveal_candidate('java', selections['java']) + wait('sdkman-java-current-' + selections['java']) +
                  wait('sdkman-java-installed-' + selections['java']) + 'await app.waitFor("text:Corretto")\n' + shot('sdkman-java'))
            steps(press('tab-maven') + press('tab-maven-sdkman') + wait('sdkman-maven-catalog') +
                  wait('sdkman-maven-current-' + selections['maven']) +
                  wait('sdkman-maven-installed-' + selections['maven']) +
                  f'await app.waitFor("text:maven-{selections["maven"]}")\n'
                  'expect(app.texts().includes("Vendor")).toBe(false)\n' +
                  shot('sdkman-maven'))
            steps(press('tab-versions') + reveal_candidate('java', selections['java']) + wait('sdkman-java-current-' + selections['java']))
        assert files == snapshot()
        assert all((manager/'candidates'/family/'current').readlink() == link for family, link in selections_link.items())
        print('Actual SDKMAN catalogs displayed Java local/current and Maven installed/current markers in native tabs.')


if __name__ == '__main__':
    main()
