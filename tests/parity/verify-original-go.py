"""Observe two installed Go toolchains and their own go run HTTP workers in isolated projects."""

import argparse
from contextlib import contextmanager
from http.client import HTTPConnection, HTTPException
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import tempfile
import time


PROGRAM = '''package main
import (
    "encoding/json"
    "net/http"
    "os"
    "runtime"
)
func main() {
    cwd, _ := os.Getwd()
    http.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {
        json.NewEncoder(w).Encode(map[string]any{
            "pid": os.Getpid(), "version": runtime.Version(), "cwd": cwd, "value": os.Getenv("FLYENV_FIXTURE"),
        })
    })
    if err := http.ListenAndServe("127.0.0.1:" + os.Getenv("PORT"), nil); err != nil { panic(err) }
}
'''
SANDBOX = ('/usr/bin/sandbox-exec', '-p',
           '(version 1)(allow default)(deny network-outbound)(allow network-outbound (remote ip "localhost:*"))')


def ready(port):
    client = HTTPConnection('127.0.0.1', port, timeout=2)
    try:
        client.request('GET', '/')
        received = client.getresponse()
        assert received.status == 200
        return json.loads(received.read())
    finally:
        client.close()


@contextmanager
def project(bin, folder, port, value):
    folder.mkdir()
    for name in ['home', 'cache', 'gopath', 'tmp']:
        (folder / name).mkdir()
    (folder / 'main.go').write_text(PROGRAM)
    env = {'HOME': str(folder / 'home'), 'TMPDIR': str(folder / 'tmp'), 'PATH': '/usr/bin:/bin',
           'GOROOT': str(bin.parent.parent), 'GOENV': 'off', 'GOWORK': 'off', 'GOMAXPROCS': '2',
           'GOTOOLCHAIN': 'local', 'GOTELEMETRY': 'off', 'GOPROXY': 'off', 'CGO_ENABLED': '0',
           'GOCACHE': str(folder / 'cache'), 'GOPATH': str(folder / 'gopath'),
           'FLYENV_FIXTURE': value, 'PORT': str(port)}
    version = subprocess.check_output([*SANDBOX, bin, 'version'], env=env, cwd=folder, text=True, timeout=8).split()[2]
    stale = subprocess.run([*SANDBOX, bin, 'version'], env={**env, 'GOROOT': str(folder / 'missing-old-go')},
                           cwd=folder, text=True, capture_output=True, timeout=8)
    assert stale.returncode != 0 and 'GOROOT' in stale.stderr
    with (folder / 'output.log').open('w') as log:
        process = subprocess.Popen([*SANDBOX, bin, 'run', 'main.go'], cwd=folder, env=env,
                                   stdout=log, stderr=log, start_new_session=True)
        try:
            until = time.monotonic() + 100
            while process.poll() is None and time.monotonic() < until:
                try:
                    state = ready(port)
                    break
                except (OSError, HTTPException):
                    time.sleep(0.15)
            else:
                raise RuntimeError((folder / 'output.log').read_text(errors='replace')[-3000:])
            pid = state['pid']
            assert state == {'pid': pid, 'version': version, 'cwd': str(folder), 'value': value}
            assert pid != process.pid and os.getpgid(pid) == process.pid
            owner = subprocess.check_output(['/usr/sbin/lsof', '-anP', f'-tiTCP:{port}', '-sTCP:LISTEN'], text=True)
            assert int(owner.strip()) == pid
            yield state
        finally:
            if process.poll() is None:
                os.killpg(process.pid, signal.SIGTERM)
                try:
                    process.wait(10)
                except subprocess.TimeoutExpired:
                    os.killpg(process.pid, signal.SIGKILL)
                    process.wait(5)
    with socket.socket() as probe:
        assert probe.connect_ex(('127.0.0.1', port)) != 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--go', nargs=2, type=Path, required=True)
    args = parser.parse_args()
    bins = [path.resolve(strict=True) for path in args.go]
    with socket.socket() as a, socket.socket() as b:
        for hold in [a, b]:
            hold.bind(('127.0.0.1', 0))
        ports = [hold.getsockname()[1] for hold in [a, b]]
    with tempfile.TemporaryDirectory(prefix='flyenv-original-go-') as tmp:
        root = Path(tmp).resolve()
        with project(bins[0], root / 'first project', ports[0], 'first') as first:
            with project(bins[1], root / 'second project', ports[1], 'second') as second:
                assert first['version'] != second['version'] and ready(ports[0]) == first
                print([(first['version'], first['pid'], ports[0]), (second['version'], second['pid'], ports[1])],
                      flush=True)
            assert ready(ports[0]) == first


if __name__ == '__main__':
    main()
