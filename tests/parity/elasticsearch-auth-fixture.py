"""Exercise the desktop provider with the same private TLS fixture as the Vue baseline."""
import http.client
import json
import os
from pathlib import Path
import runpy
import socket
import ssl
import subprocess
import sys
import time

ELASTIC = runpy.run_path(str(Path(__file__).with_name('verify-original-elasticsearch-auth.py')))
BASE = ELASTIC['BASELINE']


def prepare(distribution, workspace):
    home, http, transport = BASE['setup'](distribution, workspace, 0)
    credentials = ELASTIC['enable_authentication'](home, *ELASTIC['make_certificate'](home))
    # The caller captures the pipe. Nothing sensitive is passed on the command line.
    print(json.dumps(dict(http=http, transport=transport, password=credentials)))


def verify(home, launcher, version, mode):
    settings = json.load(sys.stdin)
    port, transport = settings['http'], settings['transport']
    config = home / 'config'
    trust = ssl.create_default_context(cafile=config / 'fixture-ca.pem')
    peer = ssl.create_default_context(cafile=config / 'fixture-ca.pem')
    peer.load_cert_chain(config / 'node.pem', config / 'node.key')
    query = ELASTIC['query']

    def request(method, path, body=None):
        return query(port, method, path, trust, settings['password'], body, timeout=25)

    until = time.monotonic() + 120
    while True:
        try:
            status, product, about = request('GET', '/')
            if (status == 200 and product == 'Elasticsearch'
                    and request('GET', '/_cluster/health?wait_for_status=yellow&timeout=1s')[2].get('status')
                    in ('green', 'yellow')):
                break
        except ssl.SSLCertVerificationError:
            raise
        except (OSError, ValueError, http.client.HTTPException):
            pass
        assert time.monotonic() < until, "Elasticsearch did not become available"
        time.sleep(.35)
    assert about['version']['number'] == version
    process = next(iter(request('GET', '/_nodes/_local/process')[2]['nodes'].values()))
    pid = process['process']['id']
    assert os.getpgid(pid) == os.getpgid(launcher)
    for endpoint in (port, transport):
        owned = subprocess.run(['/usr/sbin/lsof', '-anP', '-p', str(pid), f'-iTCP:{endpoint}',
                                '-sTCP:LISTEN', '-Fn'], capture_output=True, text=True, check=True)
        assert f'n127.0.0.1:{endpoint}' in owned.stdout.splitlines()
    try:
        query(port, 'GET', '/', ssl.create_default_context())
    except ssl.SSLCertVerificationError:
        pass
    else:
        raise AssertionError('HTTPS unexpectedly trusted this temporary CA')
    assert query(port, 'GET', '/', trust)[0] == 401
    assert query(port, 'GET', '/', trust, 'wrong-password')[0] == 401
    with socket.create_connection(('127.0.0.1', transport), timeout=3) as sock:
        with peer.wrap_socket(sock, server_hostname='127.0.0.1') as verified:
            assert verified.getpeercert()['subjectAltName']
    if mode == 'create':
        assert request('PUT', '/private-auth/_doc/1?refresh=true', {'title': version})[0] == 201
    assert request('GET', '/private-auth/_doc/1')[2]['_source'] == {'title': version}
    assert settings['password'] not in (home / 'logs/elasticsearch.log').read_text()
    print(f'{version} {mode}: HTTPS {port}, transport TLS {transport}, launcher {launcher}, JVM {pid}')


if __name__ == '__main__':
    if sys.argv[1] == 'prepare':
        prepare(Path(sys.argv[2]), Path(sys.argv[3]))
    else:
        verify(Path(sys.argv[2]), int(sys.argv[3]), sys.argv[4], sys.argv[1])
