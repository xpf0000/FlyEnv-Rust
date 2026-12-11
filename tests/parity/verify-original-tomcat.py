"""Replay the original catalina.sh run contract with two verified private distributions."""

import argparse
from contextlib import contextmanager
from hashlib import sha512
from http.client import HTTPConnection, HTTPException
from pathlib import Path
import re
import shutil
import socket
import subprocess
import tarfile
import tempfile
import time
import xml.etree.ElementTree as ET


SANDBOX = ('/usr/bin/sandbox-exec', '-p',
           '(version 1)(allow default)(deny network-outbound)(allow network-outbound (remote ip "localhost:*"))')


def extract_distribution(archive, checksum, root):
    with archive.open('rb') as file:
        assert sha512(file.read()).hexdigest() == checksum.lower(), archive.name
    expected = re.fullmatch(r'apache-tomcat-(\d+\.\d+\.\d+)\.tar\.gz', archive.name)[1]
    with tarfile.open(archive, 'r:gz') as package:
        package.extractall(root, filter='data')
    return root / f'apache-tomcat-{expected}', expected


def stage(archive, checksum, java, root):
    dist, expected = extract_distribution(archive, checksum, root)
    base = root / 'private catalina base'
    base.mkdir()
    shutil.copytree(dist / 'conf', base / 'conf')
    for name in ['logs', 'temp', 'work', 'webapps', 'home']:
        (base / name).mkdir()
    app = base / 'webapps/ROOT'
    app.mkdir()
    (app / 'index.jsp').write_text(f'private-{expected} <%= application.getServerInfo() %>')
    hosts = base / 'temp/hosts'
    hosts.write_text('127.0.0.1 localhost\n::1 localhost\n')
    env = {
        'PATH': '/usr/bin:/bin', 'HOME': str(base / 'home'), 'JAVA_HOME': str(java),
        'CATALINA_HOME': str(dist), 'CATALINA_BASE': str(base), 'LANG': 'en_US.UTF-8',
        'CATALINA_OPTS': f'-Xms64m -Xmx128m -XX:ActiveProcessorCount=2 -Djdk.net.hosts.file="{hosts}"',
    }
    version = subprocess.check_output([*SANDBOX, dist / 'bin/version.sh'], env=env, text=True, timeout=15)
    assert re.search(rf'^Server version: Apache Tomcat/{re.escape(expected)}\s*$', version, re.M)
    with socket.socket() as held:
        held.bind(('127.0.0.1', 0))
        port = held.getsockname()[1]
    configuration = base / 'conf/server.xml'
    xml = ET.parse(configuration)
    # Exercise server.xml's portOffset as well as a plain connector port.
    offset = 15 if expected.startswith('10.') else 0
    xml.getroot().set('port', '-1')
    xml.getroot().set('portOffset', str(offset))
    connectors = xml.findall('./Service/Connector')
    assert len(connectors) == 1
    connectors[0].set('port', str(port - offset))
    connectors[0].set('address', '127.0.0.1')
    xml.write(configuration, encoding='utf-8', xml_declaration=True)
    return dist, base, env, port, expected


def request(port):
    conn = HTTPConnection('127.0.0.1', port, timeout=2)
    try:
        conn.request('GET', '/index.jsp')
        response = conn.getresponse()
        return response.status, response.read().decode()
    finally:
        conn.close()


@contextmanager
def foreground(dist, base, env, port):
    log_path = base / 'logs/catalina.out'
    with log_path.open('ab') as diagnostic:
        process = subprocess.Popen([*SANDBOX, dist / 'bin/catalina.sh', 'run'], cwd=base, env=env,
                                   stdout=diagnostic, stderr=diagnostic, stdin=subprocess.DEVNULL,
                                   start_new_session=True)
        try:
            end = time.monotonic() + 35
            while process.poll() is None and time.monotonic() < end:
                lsof = subprocess.run(['/usr/sbin/lsof', '-aPn', '-p', str(process.pid), f'-iTCP:{port}',
                                       '-sTCP:LISTEN', '-Fn'], capture_output=True, text=True, timeout=5)
                if lsof.returncode == 0 and f'n127.0.0.1:{port}' in lsof.stdout.splitlines():
                    yield process.pid
                    return
                time.sleep(0.1)
            raise RuntimeError(log_path.read_text(errors='replace')[-3000:])
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=12)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(timeout=5)
    with socket.socket() as sock:
        assert sock.connect_ex(('127.0.0.1', port)) != 0, port


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--archive', nargs=2, type=Path, required=True)
    parser.add_argument('--sha512', nargs=2, required=True)
    parser.add_argument('--java-home', nargs=2, type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix='flyenv-private-tomcat-') as tmp:
        for i, (archive, checksum, java) in enumerate(zip(args.archive, args.sha512, args.java_home)):
            root = Path(tmp).resolve() / str(i)
            root.mkdir()
            dist, base, env, port, version = stage(archive, checksum, java.resolve(strict=True), root)
            for attempt in range(2):
                with foreground(dist, base, env, port) as pid:
                    until = time.monotonic() + 20
                    while time.monotonic() < until:
                        try:
                            if request(port) == (200, f'private-{version} Apache Tomcat/{version}'):
                                break
                        except (OSError, HTTPException):
                            pass
                        time.sleep(0.2)
                    else:
                        raise AssertionError(f'Tomcat {version} did not render its private JSP')
                    print(f'Tomcat {version}, start {attempt + 1}, owned JVM {pid}, HTTP {port}: private JSP rendered',
                          flush=True)
            assert any('GET /index.jsp' in path.read_text() for path in (base / 'logs').glob('*access_log*'))
            assert 'Server startup' in (base / 'logs/catalina.out').read_text()


if __name__ == '__main__':
    main()
