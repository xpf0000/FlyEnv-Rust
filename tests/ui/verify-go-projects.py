"""Open, bind and run two real private Go HTTP projects in the normal macOS app."""

import argparse
from http.client import HTTPException
import json
import os
from pathlib import Path
import runpy
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation


original = runpy.run_path(str(Path(__file__).resolve().parents[1] / 'parity/verify-original-go.py'))


def press(id):
    return f'await app.press("id:{id}")\n'


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:35000}})\n'


def text(value):
    return f'await app.waitFor({json.dumps("text:" + value)},{{timeout:35000}})\n'


def field(id, value):
    return f'await app.clear("id:{id}")\nawait app.type("id:{id}",{json.dumps(value)})\n'


def run_state(id, label):
    selector = json.dumps('id:project-run-' + id)
    return (f'await app.waitUntil(()=>app.count({selector}) > 0 && app.enabled({selector})'
            f' && app.accessibility({selector})?.label === "{label}",{{timeout:35000}})\n')


def ready(port):
    until = time.monotonic() + 100
    while time.monotonic() < until:
        try:
            return original['ready'](port)
        except (OSError, HTTPException):
            time.sleep(0.15)
    raise TimeoutError(f'Go worker did not answer on {port}')


def closed(port):
    with socket.socket() as client:
        assert client.connect_ex(('127.0.0.1', port)) != 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--go', nargs=2, type=Path, required=True)
    parser.add_argument('--screenshots-dir', type=Path)
    args = parser.parse_args()
    if args.screenshots_dir:
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)

    def shot(name):
        if not args.screenshots_dir:
            return ''
        return f'await app.screenshot({json.dumps(str((args.screenshots_dir / (name + ".png")).resolve()))})\n'

    with tempfile.TemporaryDirectory(prefix='flyenv-go-window-') as temporary:
        base = Path(temporary).resolve()
        home = base / 'app'
        home.mkdir()
        show_node_navigation(home)
        visibility = home / 'module-visibility.json'
        settings = json.loads(visibility.read_text())
        settings['showItem'].update({'golang': True, 'node': False})
        visibility.write_text(json.dumps(settings))
        env = application_environment(base, base / 'fnm', base / 'nvm')
        gvm = base / 'isolated gvm'
        stale = base / 'old removed toolchain'
        env.update(GVM_ROOT=str(gvm), GOROOT=str(stale), GOTOOLCHAIN='go99.0.0', GOENV='off',
                   GOWORK='off', GOMAXPROCS='2', GOTELEMETRY='off', GOPROXY='off', GOSUMDB='off',
                   CGO_ENABLED='0')
        bins = [path.resolve(strict=True) for path in args.go]
        versions, folders, records, addresses = [], [], [], []
        with socket.socket() as a, socket.socket() as b:
            for reserve in (a, b):
                reserve.bind(('127.0.0.1', 0))
            ports = [s.getsockname()[1] for s in (a, b)]
        for i, bin in enumerate(bins):
            version = subprocess.check_output([bin, 'version'], text=True,
                                              env={**env, 'GOROOT': str(bin.parent.parent),
                                                   'GOTOOLCHAIN': 'local'}).split()[2]
            versions.append(version)
            managed = gvm / 'gos' / version / 'bin'
            managed.mkdir(parents=True)
            (managed / 'go').symlink_to(bin)
            folder = base / f'Go project {i + 1}'
            folder.mkdir()
            folders.append(folder)
            for name in ('cache', 'gopath', 'tmp'):
                (folder / name).mkdir()
            (folder / 'main.go').write_text(original['PROGRAM'])
            (folder / 'fixture.env').write_text(
                f'PORT={ports[i]}\nFLYENV_FIXTURE=go-{i + 1}\nGOCACHE="{folder / "cache"}"\n'
                f'GOPATH="{folder / "gopath"}"\nGOTMPDIR="{folder / "tmp"}"\n'
                f'GOROOT="{stale}"\nGOTOOLCHAIN=go99.0.0\n')
        assert len(set(versions)) == 2

        enter = ('await app.setViewport(1360,900)\n' + wait('nav-golang') + press('nav-golang') +
                 wait('golang-tabs') + wait('project-add'))
        project_doc = home / 'golang/projects.json'
        with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
            steps(enter + press('tab-service') + ''.join(wait('select-' + quote(str(bin), safe='')) for bin in bins)
                  + shot('go-installed') + press('tab-projects'))
            for i, bin in enumerate(bins):
                option = versions[i][2:] + '-' + str(bin)
                note = f'Private Go HTTP {i + 1}'
                command = f'printf "%s\\n" "Go start {i + 1}"; exec go run main.go'
                steps(press('project-add') + field('project-directory', str(folders[i])) +
                      field('project-comment', note) + press('project-runtime') + text(option) +
                      f'await app.press({json.dumps("text:" + option)})\n' +
                      field('project-command', command) + 'await app.scroll("id:project-editor-fields",730)\n' + field('project-port', str(ports[i])) +
                      press('project-env-mode-file') +
                      field('project-env-file', 'fixture.env') + press('project-save') + text(note))
                record = next(row for row in json.loads(project_doc.read_text()) if row['comment'] == note)
                assert record["runCommand"] == command, record["runCommand"]
                assert record['binBin'] == str(bin) and record['binVersion'] == versions[i][2:]
                assert record['envVarType'] == 'file' and record['projectPort'] == ports[i]
                records.append(record)
            for i, project in enumerate(records):
                id = project['id']
                steps(run_state(id, 'Start') + press('project-run-' + id) + run_state(id, 'Stop'))
                try:
                    state = ready(ports[i])
                except TimeoutError:
                    raise RuntimeError((home / 'golang/project-logs' / f'{id}.err.log').read_text()[-4000:]) from None
                worker = state['pid']
                assert state == {'pid': worker, 'version': versions[i], 'cwd': str(folders[i]), 'value': f'go-{i + 1}'}
                assert int(subprocess.check_output(['/usr/sbin/lsof', '-anP', f'-tiTCP:{ports[i]}',
                                                    '-sTCP:LISTEN'], text=True).strip()) == worker
                owner = int(subprocess.check_output(['/bin/ps', '-o', 'ppid=', '-p', str(worker)], text=True))
                assert owner != worker and os.getpgid(owner) == os.getpgid(worker)
                steps(wait('project-restart-' + id))
                addresses.append(state)

            steps(shot('go-projects-running') + 'await app.scroll("id:project-scroll",940)\n' + press('project-more-' + records[0]['id']) +
                  press('project-logs-' + records[0]['id']) +
                  wait('project-log-editor') + shot('go-project-log') + 'await app.keyboard.press("escape")\n')
            assert 'Go start 1' in (home / 'golang/project-logs' / f'{records[0]["id"]}.out.log').read_text()
            steps(press('project-run-' + records[1]['id']) + run_state(records[1]['id'], 'Start'))
            closed(ports[1])
            assert ready(ports[0]) == addresses[0]
            steps(press('project-run-' + records[0]['id']) + run_state(records[0]['id'], 'Start'))
            closed(ports[0])

        with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
            steps(enter + wait('project-row-' + records[0]['id']) + wait('project-row-' + records[1]['id']))
            assert json.loads(project_doc.read_text()) == records[::-1]
            steps(press('project-run-' + records[0]['id']) + run_state(records[0]['id'], 'Stop'))
            assert ready(ports[0])['version'] == versions[0]
            steps(press('project-run-' + records[0]['id']) + run_state(records[0]['id'], 'Start'))

        for port in ports:
            closed(port)
        print(f'Normal Go projects {[(row["version"], row["pid"], port) for row, port in zip(addresses, ports)]}. '
              'Each used its bound toolchain, environment file and private logs. Both ports were reclaimed.')


if __name__ == '__main__':
    main()
