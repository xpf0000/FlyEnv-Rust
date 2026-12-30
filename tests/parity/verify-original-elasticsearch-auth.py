"""Verify authenticated HTTPS and transport TLS with installed macOS Elasticsearch releases."""

import argparse
import base64
import http.client
import json
from pathlib import Path
import runpy
import secrets
import socket
import ssl
import subprocess
import tempfile


BASELINE = runpy.run_path(str(Path(__file__).with_name('verify-original-elasticsearch.py')))
USER = 'flyenv-proof'


def make_certificate(home):
    profile = home / 'config'
    issuer = home / 'temporary-authority'
    issuer.mkdir(mode=0o700)
    authority = issuer / 'authority.cnf'
    authority.write_text('[req]\ndistinguished_name=dn\n[dn]\n[authority]\n'
                         'basicConstraints=critical,CA:TRUE\nkeyUsage=critical,keyCertSign,cRLSign\n'
                         'subjectKeyIdentifier=hash\n')
    extension = issuer / 'node.ext'
    extension.write_text('subjectAltName=IP:127.0.0.1,DNS:localhost\n'
                         'extendedKeyUsage=serverAuth,clientAuth\nbasicConstraints=critical,CA:FALSE\n'
                         'keyUsage=critical,digitalSignature,keyEncipherment\n'
                         'subjectKeyIdentifier=hash\nauthorityKeyIdentifier=keyid:always\n')
    ca, key, cert = [profile / n for n in ('fixture-ca.pem', 'node.key', 'node.pem')]
    signer, csr = issuer / 'authority.key', issuer / 'node.csr'

    def openssl(*args):
        subprocess.run(['/usr/bin/openssl', *args], cwd=issuer, check=True, capture_output=True, timeout=15)

    openssl('req', '-new', '-x509', '-nodes', '-newkey', 'rsa:2048', '-days', '1', '-config', authority,
            '-extensions', 'authority', '-keyout', signer, '-out', ca, '-subj', '/CN=FlyEnv isolated CA')
    openssl('req', '-new', '-nodes', '-newkey', 'rsa:2048', '-keyout', key, '-out', csr, '-subj', '/CN=localhost')
    openssl('x509', '-req', '-days', '1', '-in', csr, '-CA', ca, '-CAkey', signer, '-set_serial', '1',
            '-extfile', extension, '-out', cert)
    key.chmod(0o600)
    return ca, key, cert


def enable_authentication(home, ca, key, cert):
    config = home / 'config'
    settings = config / 'elasticsearch.yml'
    text = settings.read_text().replace('xpack.security.enabled: false', 'xpack.security.enabled: true')
    for protocol in ('http', 'transport'):
        tls = f'xpack.security.{protocol}.ssl'
        text += (f'{tls}.enabled: true\n{tls}.key: {key.name}\n{tls}.certificate: {cert.name}\n'
                 f'{tls}.certificate_authorities: [{ca.name}]\n')
    settings.write_text(text)
    for name in ('users', 'users_roles'):
        (config / name).touch(mode=0o600)
    secret = secrets.token_urlsafe(18)
    env = {'HOME': str(home / 'user'), 'TMPDIR': str(home / 'tmp'), 'ES_PATH_CONF': str(config),
           'PATH': '/usr/bin:/bin', 'LANG': 'en_US.UTF-8', 'ES_JAVA_OPTS': '-Xms256m -Xmx256m'}
    user = subprocess.run([home / 'bin/elasticsearch-users', 'useradd', USER, '-r', 'superuser'],
                          input=f'{secret}\n{secret}\n', cwd=home, env=env, capture_output=True, text=True, timeout=35)
    assert user.returncode == 0, user.stderr
    assert secret not in (config / 'users').read_text()
    return secret


def query(port, method, path, trust, password=None, body=None, *, timeout=2):
    client = http.client.HTTPSConnection('127.0.0.1', port, timeout=timeout, context=trust)
    headers = {'Content-Type': 'application/json'}
    if password is not None:
        token = base64.b64encode(f'{USER}:{password}'.encode()).decode('ascii')
        headers['Authorization'] = f'Basic {token}'
    try:
        client.request(method, path, headers=headers, body=json.dumps(body) if body is not None else None)
        response = client.getresponse()
        return response.status, response.getheader('X-Elastic-Product'), json.loads(response.read())
    finally:
        client.close()


def exercise(distribution, workspace, index):
    home, http, transport = BASELINE['setup'](distribution, workspace, index)
    ca, key, cert = make_certificate(home)
    secret = enable_authentication(home, ca, key, cert)
    trust = ssl.create_default_context(cafile=ca)
    peer = ssl.create_default_context(cafile=ca)
    peer.load_cert_chain(cert, key)

    def request(port, method, path, body=None):
        return query(port, method, path, trust, secret, body)

    pids = []
    for restarted in (False, True):
        with BASELINE['server'](home, http, transport, request) as (version, pid, launcher):
            pids.append((launcher, pid))
            try:
                query(http, 'GET', '/', ssl.create_default_context())
            except ssl.SSLCertVerificationError:
                pass
            else:
                raise AssertionError('HTTPS accepted the temporary CA without explicit trust')
            assert query(http, 'GET', '/', trust)[0] == 401
            assert query(http, 'GET', '/', trust, 'incorrect-fixture-password')[0] == 401
            with socket.create_connection(('127.0.0.1', transport), timeout=3) as sock:
                with peer.wrap_socket(sock, server_hostname='127.0.0.1') as verified:
                    assert verified.getpeercert()['subjectAltName']
            if not restarted:
                assert request(http, 'PUT', '/private-auth/_doc/1?refresh=true', {'title': version})[0] == 201
            assert request(http, 'GET', '/private-auth/_doc/1')[2]['_source'] == {'title': version}
        for endpoint in (http, transport):
            with socket.socket() as probe:
                assert probe.connect_ex(('127.0.0.1', endpoint)) != 0
    assert pids[0][1] != pids[1][1]
    assert secret not in (home / 'logs/elasticsearch.log').read_text()
    print(f'Elasticsearch {version}: HTTPS {http}, transport TLS {transport}, PIDs {pids}. '
          'Rejected untrusted CA and invalid credentials; retained the authenticated index.', flush=True)
    return version


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--distribution', nargs='+', type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix='flyenv-elastic-auth-') as temp:
        versions = {exercise(path.resolve(strict=True), Path(temp).resolve(), index)
                    for index, path in enumerate(args.distribution)}
        assert len(versions) == len(args.distribution)
