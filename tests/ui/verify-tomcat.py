"""Exercise normal macOS Tomcat windows with private JSP applications and genuine distributions."""

import argparse
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import runpy
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation


extract_distribution = runpy.run_path(str(Path(__file__).resolve().parents[1] /
                                          'parity/verify-original-tomcat.py'))['extract_distribution']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--archive', nargs=2, type=Path, required=True)
    parser.add_argument('--sha512', nargs=2, required=True)
    parser.add_argument('--java-home', nargs=2, type=Path, required=True)
    parser.add_argument('--screenshots-dir', type=Path)
    args = parser.parse_args()
    if args.screenshots_dir:
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)

    def shot(name):
        return ('' if not args.screenshots_dir else
                f'await app.screenshot({json.dumps(str((args.screenshots_dir / (name + ".png")).resolve()))})\n')

    def fetch(port):
        client = HTTPConnection('127.0.0.1', port, timeout=10)
        try:
            client.request('GET', '/index.jsp')
            result = client.getresponse()
            return result.status, result.read().decode()
        finally:
            client.close()

    def button(action, row):
        selector = f'id:service-{action}-{row}'
        return f'await app.waitUntil(()=>app.count("{selector}") > 0 && app.enabled("{selector}"),{{timeout:35000}})\n'

    with tempfile.TemporaryDirectory(prefix='flyenv-tomcat-window-') as temp:
        base = Path(temp).resolve()
        home = base / 'app'
        home.mkdir()
        show_node_navigation(home)
        visibility = home / 'module-visibility.json'
        settings = json.loads(visibility.read_text())
        settings['showItem'].update({'tomcat': True, 'node': False})
        visibility.write_text(json.dumps(settings))
        rows = [extract_distribution(path, checksum, base) for path, checksum in zip(args.archive, args.sha512)]
        env = application_environment(base, base / 'fnm', base / 'nvm')
        env['PATH'] = os.pathsep.join([*(str(root / 'bin') for root, _ in rows), env['PATH']])
        reserved = [socket.socket(), socket.socket()]
        for hold in reserved:
            hold.bind(('127.0.0.1', 0))
        ports = [hold.getsockname()[1] for hold in reserved]
        for hold in reserved:
            hold.close()
        verified = []
        enter = ('await app.waitFor("id:nav-tomcat")\nawait app.press("id:nav-tomcat")\n'
                 'await app.waitFor("id:tomcat-tabs")\nawait app.press("id:tab-service")\n')

        first = max(rows, key=lambda r: tuple(map(int, r[1].split("."))))[0]
        first_row = quote(str(first / "bin/catalina.sh"), safe="")
        for i, (root, version) in enumerate(rows):
            row = quote(str(root / 'bin/catalina.sh'), safe='')
            data = home / 'tomcat/profiles' / ('tomcat' + version.split('.')[0])
            window_env = {**env, 'JAVA_HOME': str(args.java_home[i].resolve(strict=True))}
            with live_window('App.tsx', home, env=window_env, startup_timeout=900) as steps:
                steps(enter)
                if i == 0:
                    steps(f'await app.waitUntil(()=>app.accessibility("id:select-{first_row}")?.selected===true,{{timeout:35000}})\n'
                          'await app.waitFor("id:tomcat-choose")\n'
                          'expect(app.enabled("id:tomcat-choose")).toBe(true)\n' + shot("tomcat-first"))
                steps(f'await app.waitFor("id:select-{row}",{{timeout:35000}})\n'
                      f'await app.press("id:select-{row}")\n'
                      f'await app.waitUntil(()=>app.accessibility("id:select-{row}")?.selected===true)\n'
                      'await app.waitFor("id:tomcat-base-directory")\nawait app.press("id:tab-server")\n'
                      'await app.waitFor("id:tomcat-server-xml")')
                config = (data / 'conf/server.xml').read_text()
                updated = config.replace('port="8080"', f'port="{ports[i]}"')
                assert updated != config
                jsp = data / 'webapps/ROOT/index.jsp'
                jsp.parent.mkdir()
                jsp.write_text(f'ordinary-{i} <%= application.getServerInfo() %>')
                steps('await app.paste("id:tomcat-server-xml",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                      f'await app.paste("id:tomcat-server-xml",{{text:{json.dumps(updated)}}})\n'
                      'await app.keyboard.press("mod+s")\n'
                      'await app.waitUntil(()=>app.texts().some(value=>value.startsWith("Saved")))\n'
                      'await app.press("id:notice-close")\n' + (shot('tomcat-server') if i == 0 else '') +
                      'await app.press("id:tab-web")\nawait app.waitFor("id:tomcat-web-xml")\n'
                      'await app.press("id:tab-service")\n' + button('start', row) +
                      f'await app.press("id:service-start-{row}")\n' + button('stop', row) +
                      shot('tomcat-running-' + str(i + 1)))
                assert fetch(ports[i]) == (200, f'ordinary-{i} Apache Tomcat/{version}')
                pid = int(subprocess.check_output(['/usr/sbin/lsof', '-anP', f'-tiTCP:{ports[i]}',
                                                   '-sTCP:LISTEN'], text=True).strip())
                steps('await app.press("id:tab-logs")\nawait app.waitFor("id:tomcat-console-log")\n'
                      'expect(app.count("id:tomcat-log-stream")).toBe(0)\n'
                      'expect(app.count("id:tomcat-access-log")).toBe(0)\n'
                      'await app.waitUntil(()=>app.texts().some(text=>text.includes("org.apache.catalina")))\n'
                      + (shot('tomcat-console') if i == 0 else '') + 'await app.press("id:tab-service")\n'
                      f'await app.press("id:service-stop-{row}")\n' + button('start', row))
                assert any('GET /index.jsp' in entry.read_text() for entry in (data / 'logs').glob('*access_log*'))
                verified.append((version, pid, ports[i]))
            with socket.socket() as peer:
                assert peer.connect_ex(('127.0.0.1', ports[i])) != 0

        for i, (root, version) in enumerate(rows):
            row = quote(str(root / 'bin/catalina.sh'), safe='')
            window_env = {**env, 'JAVA_HOME': str(args.java_home[i].resolve(strict=True))}
            with live_window('App.tsx', home, env=window_env, startup_timeout=900) as steps:
                steps(enter + f'await app.waitFor("id:select-{row}")\nawait app.press("id:select-{row}")\n'
                      + button('start', row) + f'await app.press("id:service-start-{row}")\n' + button('stop', row))
                assert fetch(ports[i]) == (200, f'ordinary-{i} Apache Tomcat/{version}')
                steps(f'await app.press("id:service-stop-{row}")\n' + button('start', row))
            with socket.socket() as peer:
                assert peer.connect_ex(('127.0.0.1', ports[i])) != 0
        print(f'Normal Tomcat windows {verified}; private JSP survived reopening and ports were reclaimed.')


if __name__ == '__main__':
    main()
