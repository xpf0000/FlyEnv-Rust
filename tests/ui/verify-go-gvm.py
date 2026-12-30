"""Exercise Go Version Manager in the normal macOS app with real GVM and Go archives."""

import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation


baseline = runpy.run_path(str(Path(__file__).resolve().parents[1] / 'parity/verify-original-gvm.py'))
versions = list(baseline['SHA256'])


def press(id):
    return f'await app.press("id:{id}")\n'


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:40000}})\n'


def action_label(name, label):
    selector = f'id:gvm-change-{name}'
    return (f'await app.waitUntil(()=>app.count("{selector}") > 0 && app.enabled("{selector}")'
            f' && app.accessibility("{selector}")?.label === "{label}",{{timeout:45000}})\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--gvm', type=Path, required=True)
    parser.add_argument('--screenshots-dir', type=Path)
    parser.add_argument('--verify-online', action='store_true')
    args = parser.parse_args()
    if args.screenshots_dir:
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)

    def shot(name):
        if not args.screenshots_dir:
            return ''
        return f'await app.screenshot({json.dumps(str((args.screenshots_dir / (name + ".png")).resolve()))})\n'

    with tempfile.TemporaryDirectory(prefix='flyenv-gvm-window-') as tmp:
        base = Path(tmp).resolve()
        gvm = baseline['prepare'](args.gvm.resolve(strict=True), base)
        home, private_home = base / 'app', base / 'user'
        home.mkdir()
        private_home.mkdir()
        show_node_navigation(home)
        visibility = home / 'module-visibility.json'
        settings = json.loads(visibility.read_text())
        settings['showItem'].update({'golang': True, 'node': False})
        visibility.write_text(json.dumps(settings))
        env = application_environment(base, base / 'fnm', base / 'nvm')
        env.update(HOME=str(private_home), GVM_ROOT=str(gvm), GOTELEMETRY='off',
                   GOENV='off', GOTOOLCHAIN='local', GOPROXY='off')
        if not args.verify_online:
            # Keep the original listall parser and replace just its remote Git transport.
            git = base / "git"
            git.write_text("""#!/bin/sh
if [ "$*" = "ls-remote -t https://github.com/golang/go" ]; then
  printf '%s\\n' 'x refs/tags/go1.26.5' 'x refs/tags/go1.26.2' 'x refs/tags/go1.27rc1' 'x refs/tags/go1.9.2'
else
  exec /usr/bin/git "$@"
fi
""")
            git.chmod(0o755)
            env["PATH"] = str(base) + os.pathsep + env["PATH"]
        default = gvm / 'environments/default'
        first, second = versions

        def focus(name):
            return ('await app.clear("id:gvm-search")\n' +
                    f'await app.type("id:gvm-search",{json.dumps(name)})\n')

        def shell_version():
            return subprocess.check_output(['/bin/bash', '--noprofile', '--norc', '-c',
                                            '. "$1" && go version', 'verify-gvm',
                                            gvm / 'scripts/gvm'], env=env, text=True, timeout=10)

        def change(steps, name, before, after, capture=''):
            steps(focus(name) + action_label(name, before) +
                  press('gvm-change-' + name) + wait('gvm-terminal') + capture +
                  wait('gvm-confirm') + press('gvm-confirm') + action_label(name, after))

        def make_default(name):
            return (f'await app.hover("id:gvm-row-{name}")\n' + press('gvm-set-default-' + name) +
                    wait('gvm-terminal') + wait('gvm-confirm') + press('gvm-confirm') + wait('gvm-default-' + name))

        enter = (wait('nav-golang') + press('nav-golang') + wait('golang-tabs') + press('tab-gvm') + wait('gvm-search'))
        with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
            steps(enter + action_label(first, 'Install') + action_label(second, 'Install') +
                  'expect(app.count("id:gvm-row-go1.27rc1")).toBe(0)\n' + shot("go-gvm-releases"))
            assert not (gvm / 'gos' / first).exists()
            change(steps, first, 'Install', 'Uninstall', shot('go-gvm-terminal'))
            steps(make_default(first))
            assert first in shell_version() and default.read_bytes() == (gvm / 'environments' / first).read_bytes()

            # Existing GVM may still load the name of a version whose saved root no longer exists.
            default.write_text(default.read_text().replace('GOROOT="$GVM_ROOT/gos/' + first + '"',
                                                           'GOROOT="' + str(base / 'missing Go') + '"'))
            assert 'missing Go' in default.read_text()
            change(steps, second, 'Install', 'Uninstall')
            assert not default.exists()
            steps(make_default(second) + shot('go-gvm-default'))
            assert second in shell_version() and default.read_bytes() == (gvm / 'environments' / second).read_bytes()

            # A separate directory that stock GVM's fuzzy grep could choose first must remain.
            unrelated = gvm / 'gos/a-go1X26Y5'
            unrelated.mkdir()
            (unrelated / 'preserve').write_text('independent directory\n')
            change(steps, second, 'Uninstall', 'Install')
            assert not (gvm / 'gos' / second).exists() and not default.exists()
            assert (unrelated / 'preserve').read_text() == 'independent directory\n'
            assert (gvm / 'gos' / first / 'bin/go').is_file()
            if args.verify_online:
                steps(focus('go1.25.0') + action_label('go1.25.0', 'Install') + shot('go-gvm-online'))

        with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
            steps(enter + focus(first) + action_label(first, 'Uninstall') +
                  make_default(first))
            assert first in shell_version()
        assert not (private_home / '.gvm').exists()
        print(f'Normal GVM page installed {first} and {second}, used both as default, repaired the stale '
              f'default and removed only {second}. Reopening selected {first} and real go version matched.')


if __name__ == '__main__':
    main()
