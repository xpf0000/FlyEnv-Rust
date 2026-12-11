"""Run two genuine installed JDKs against private Java source-file HTTP projects."""

import argparse
from contextlib import contextmanager
from http.client import HTTPConnection, HTTPException
from pathlib import Path
import socket
import subprocess
import tempfile
import time


SOURCE = '''import com.sun.net.httpserver.HttpServer;
import java.net.InetSocketAddress;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;

class Main {
    public static void main(String[] args) throws Exception {
        var server = HttpServer.create(new InetSocketAddress("127.0.0.1", Integer.parseInt(System.getenv("PORT"))), 0);
        server.createContext("/", exchange -> {
            var result = String.join("\\n", System.getProperty("java.version"),
                Path.of("").toAbsolutePath().normalize().toString(), System.getenv("FLYENV_FIXTURE"),
                Long.toString(ProcessHandle.current().pid())).getBytes(StandardCharsets.UTF_8);
            exchange.sendResponseHeaders(200, result.length);
            try (var out = exchange.getResponseBody()) { out.write(result); }
        });
        server.start();
    }
}
'''


def fetch(port):
    connection = HTTPConnection('127.0.0.1', port, timeout=2)
    try:
        connection.request('GET', '/')
        response = connection.getresponse()
        assert response.status == 200
        return response.read().decode().splitlines()
    finally:
        connection.close()


@contextmanager
def start(jdk, folder, port, token):
    folder.mkdir()
    (folder/'Main.java').write_text(SOURCE)
    env = {'PATH': '/usr/bin:/bin', 'JAVA_HOME': str(jdk), 'HOME': str(folder), 'PORT': str(port),
           'FLYENV_FIXTURE': token, 'LANG': 'C'}
    binary = jdk/'bin/java'
    version = subprocess.check_output([binary, '--version'], env=env, text=True, timeout=15).splitlines()[0].split()[1]
    with (folder/'java.log').open('w') as output:
        process = subprocess.Popen([binary, '--add-modules', 'jdk.httpserver', 'Main.java'], cwd=folder, env=env,
                                   stdout=output, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            deadline = time.monotonic() + 25
            while time.monotonic() < deadline and process.poll() is None:
                try:
                    result = fetch(port)
                    break
                except (OSError, HTTPException):
                    time.sleep(0.08)
            else:
                raise RuntimeError((folder/'java.log').read_text()[-3000:])
            assert result == [version, str(folder), token, str(process.pid)]
            owner = subprocess.check_output(['/usr/sbin/lsof','-anP',f'-tiTCP:{port}','-sTCP:LISTEN'], text=True)
            assert owner.strip() == str(process.pid)
            yield result
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(7)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(3)
    with socket.socket() as probe:
        assert probe.connect_ex(('127.0.0.1', port)) != 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--java-home', nargs=2, type=Path, required=True)
    args = parser.parse_args()
    with socket.socket() as a, socket.socket() as b:
        for s in (a,b):
            s.bind(('127.0.0.1',0))
        ports = [s.getsockname()[1] for s in (a,b)]
    with tempfile.TemporaryDirectory(prefix='flyenv-java-baseline-') as temp:
        base = Path(temp).resolve()
        first, second = (p.resolve(strict=True) for p in args.java_home)
        with start(first, base/'first Java project', ports[0], 'first') as x:
            with start(second, base/'second Java project', ports[1], 'second') as y:
                assert x[0] != y[0] and fetch(ports[0]) == x
                print([(port, row[0], row[3]) for port, row in zip(ports, (x,y))], flush=True)
            assert fetch(ports[0]) == x


if __name__ == '__main__':
    main()
