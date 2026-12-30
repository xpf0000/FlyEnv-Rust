"""Run, stop, and reopen two actual private Java projects in a normal macOS window."""

import argparse
from http.client import HTTPException
import json
from pathlib import Path
import runpy
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation


original = runpy.run_path(str(Path(__file__).resolve().parents[1] / 'parity/verify-original-java.py'))
ui = runpy.run_path(str(Path(__file__).with_name('verify-go-projects.py')))
press, wait, text, field, run_state, closed = (
    ui[key] for key in ('press', 'wait', 'text', 'field', 'run_state', 'closed'))


def ready(port):
    until = time.monotonic() + 30
    while time.monotonic() < until:
        try:
            return original['fetch'](port)
        except (OSError, HTTPException):
            time.sleep(0.1)
    raise TimeoutError(f'Java worker did not answer on {port}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--java-home', nargs=2, type=Path, required=True)
    parser.add_argument('--screenshots-dir', type=Path)
    args = parser.parse_args()
    if args.screenshots_dir:
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)

    def shot(name):
        if not args.screenshots_dir:
            return ''
        return f'await app.screenshot({json.dumps(str((args.screenshots_dir / (name + ".png")).resolve()))})\n'

    with tempfile.TemporaryDirectory(prefix='flyenv-java-window-') as tmp:
        base = Path(tmp).resolve()
        home, sandbox = base / 'app', base / 'user'
        home.mkdir()
        sandbox.mkdir()
        show_node_navigation(home)
        visibility = home / 'module-visibility.json'
        settings = json.loads(visibility.read_text())
        settings['showItem'].update({'java': True, 'node': False})
        visibility.write_text(json.dumps(settings))
        sdkman = base / 'test sdkman' / 'candidates/java'
        sdkman.mkdir(parents=True)
        stale = base / 'old JDK'
        env = application_environment(base, base / 'fnm', base / 'nvm')
        env.update(HOME=str(sandbox), SDKMAN_DIR=str(sdkman.parent.parent), JAVA_HOME=str(stale))
        roots = [value.resolve(strict=True) for value in args.java_home]
        bins = [root / 'bin/java' for root in roots]
        folders = [base / f'Java project {i + 1}' for i in range(2)]
        versions, records, replies = [], [], []
        with socket.socket() as a, socket.socket() as b:
            for reserve in (a,b):
                reserve.bind(('127.0.0.1',0))
            ports = [s.getsockname()[1] for s in (a,b)]
        for i, (root, bin, folder) in enumerate(zip(roots, bins, folders)):
            version = subprocess.check_output([bin,'--version'], text=True,
                                              env={**env,'JAVA_HOME':str(root)}).splitlines()[0].split()[1]
            versions.append(version)
            (sdkman / ('jdk-' + version)).symlink_to(root, target_is_directory=True)
            folder.mkdir()
            (folder/'Main.java').write_text(original['SOURCE'].replace(
                'System.getenv("FLYENV_FIXTURE"),', 'System.getenv("FLYENV_FIXTURE"), System.getenv("JAVA_HOME"),'))
            (folder/'fixture.env').write_text(
                f'PORT={ports[i]}\nFLYENV_FIXTURE=java-{i + 1}\nJAVA_HOME="{stale}"\n')
        assert len(set(versions)) == 2

        enter = ('await app.setViewport(1360,900)\n' + wait('nav-java') + press('nav-java') +
                 wait('java-tabs') + wait('project-add'))
        project_doc = home / 'java/projects.json'
        with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
            steps(enter + press('tab-service') + ''.join(wait('select-' + quote(str(bin), safe='')) for bin in bins)
                  + shot('java-installed') + press('tab-projects'))
            for i, bin in enumerate(bins):
                option = versions[i] + '-' + str(bin)
                note = f'Private Java HTTP {i + 1}'
                command = f'printf "%s\\n" "Java start {i + 1}"; exec java --add-modules jdk.httpserver Main.java'
                steps(press('project-add') + field('project-directory', str(folders[i])) +
                      field('project-comment', note) + press('project-runtime') + text(option) +
                      f'await app.press({json.dumps("text:" + option)})\n' +
                      field('project-command', command) + 'await app.scroll("id:project-editor-fields",730)\n' + field('project-port', str(ports[i])) +
                      press('project-env-mode-file') +
                      field('project-env-file', 'fixture.env') + press('project-save') + text(note))
                record = next(row for row in json.loads(project_doc.read_text()) if row['comment'] == note)
                assert record["runCommand"] == command, record["runCommand"]
                assert record['binBin'] == str(bin) and record['binVersion'] == versions[i]
                assert record['envVarType'] == 'file' and record['projectPort'] == ports[i]
                records.append(record)
            for i, project in enumerate(records):
                id = project['id']
                steps(run_state(id,'Start') + press('project-run-' + id) + run_state(id,'Stop'))
                result = ready(ports[i])
                expected = [versions[i], str(folders[i]), f'java-{i + 1}', str(roots[i])]
                assert result[:-1] == expected, result
                worker = result[-1]
                assert subprocess.check_output(['/usr/sbin/lsof','-anP',f'-tiTCP:{ports[i]}',
                                                '-sTCP:LISTEN'], text=True).strip() == worker
                steps(wait('project-restart-' + id))
                replies.append(result)
            id = records[0]['id']
            steps(shot('java-projects-running') + 'await app.scroll("id:project-scroll",940)\n' + press('project-more-' + id) +
                  press('project-logs-' + id) +
                  wait('project-log-editor') + text('Java start 1') + shot('java-project-log') +
                  # Escape dismisses active toasts before it closes the log drawer.
                  'await app.waitUntil(()=>!app.count("id:notice-icon") && !app.count("id:message-icon"),{timeout:12000})\n' +
                  'await app.keyboard.press("escape")\nawait app.waitUntil(()=>!app.count("id:project-file-tabs"))\n')
            assert 'Java start 1' in (home / 'java/project-logs' / f'{id}.out.log').read_text()
            steps(press('project-run-' + records[1]['id']) + run_state(records[1]['id'], 'Start'))
            closed(ports[1])
            assert ready(ports[0]) == replies[0]

            steps(press('project-run-' + id) + run_state(id, 'Start'))

        with live_window('App.tsx', home, env=env, startup_timeout=900) as steps:
            id = records[0]['id']
            steps(enter + wait('project-row-' + id) + wait('project-row-' + records[1]['id']) +
                  press('project-run-' + id) + run_state(id, 'Stop'))
            assert json.loads(project_doc.read_text()) == records[::-1]
            assert ready(ports[0])[:-1] == replies[0][:-1]
            steps(press('project-run-' + id) + run_state(id, 'Start'))
        for port in ports:
            closed(port)
        print(f'Normal Java projects {[(row[0], row[-1], port) for row, port in zip(replies, ports)]}. '
              'Each process used its selected JAVA_HOME, directory, environment and log, and both ports were reclaimed.')


if __name__ == '__main__':
    main()
