"""Exercise the pinned FlyEnv Unix startup shape and the distinct pg_upgrade operation."""

import argparse
from contextlib import contextmanager, ExitStack
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import time


def run(args, *, cwd, check=True, timeout=60):
    # Never inherit a shell's PostgreSQL connection, options, service or password file.
    env = {"PATH": "/usr/bin:/bin", "HOME": str(cwd), "LANG": "C", "LC_ALL": "C"}
    result = subprocess.run(list(map(str, args)), env=env, cwd=cwd, capture_output=True,
                            text=True, timeout=timeout)
    if check and result.returncode:
        raise RuntimeError(result.stdout + result.stderr)
    return result


def init(binaries, data, *extra):
    run([binaries / 'initdb', '-D', data, '-U', 'root', '--locale=C', '--encoding=UTF8', *extra], cwd=data.parent)
    config = data / 'postgresql.conf'
    shutil.copyfile(config, data / 'postgresql.conf.default')
    return (data / 'PG_VERSION').read_text().strip()


def sql(binaries, sock, port, query, *, check=True):
    return run([binaries / 'psql', '-XAtw', '-v', 'ON_ERROR_STOP=1', '-h', sock, '-p', port,
                '-U', 'root', '-d', 'postgres', '-c', query], cwd=sock, check=check)


@contextmanager
def server(binaries, data, sock, port):
    # Both postmasters use private Unix sockets. Opening TCP is unnecessary for this proof.
    with (data / 'pg.log').open('ab') as log:
        child = subprocess.Popen([binaries / 'postgres', '-D', data, '-c', 'listen_addresses=',
                                  '-k', sock, '-p', str(port)], stdout=log, stderr=log,
                                 env={'PATH': '/usr/bin:/bin', 'LANG': 'C', 'LC_ALL': 'C', 'HOME': str(sock)})
        try:
            deadline = time.monotonic() + 12
            while child.poll() is None and time.monotonic() < deadline:
                if sql(binaries, sock, port, 'SELECT 1', check=False).stdout.strip() == '1':
                    break
                time.sleep(.05)
            else:
                raise RuntimeError((data / 'pg.log').read_text()[-1800:])
            lines = (data / 'postmaster.pid').read_text().splitlines()
            assert int(lines[0]) == child.pid and Path(lines[1]).resolve() == data.resolve()
            yield lambda query: sql(binaries, sock, port, query).stdout.strip()
        finally:
            # The direct child handle also covers startup failures before a valid pg_ctl receipt exists.
            if child.poll() is None:
                if (data / 'postmaster.pid').exists():
                    run([binaries / 'pg_ctl', 'stop', '-D', data, '-m', 'fast', '-w', '-t', '10'],
                        cwd=sock, check=False)
                if child.poll() is None:
                    child.terminate()
                child.wait(timeout=12)
    assert not (data / 'postmaster.pid').exists()


def pinned_regressions(original, root):
    pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
    tree = root / 'original'
    tree.mkdir()
    with tempfile.TemporaryFile() as archive:
        subprocess.run(['git', '-C', original, 'archive', pin, '--', 'src', 'package.json', 'tsconfig.json',
                        'scripts/postgresql-startup-diagnosis-test.ts'], stdout=archive, check=True)
        archive.seek(0)
        subprocess.run(['tar', 'xf', '-', '-C', tree], stdin=archive, check=True)
    scripts = tree / 'scripts'
    historic = 'scripts/postgresql-stop-plan-test.ts'
    (tree / historic).write_bytes(subprocess.check_output(['git', '-C', original, 'show', f'885e2c2b^:{historic}']))
    (tree / 'node_modules').symlink_to(original / 'node_modules', target_is_directory=True)
    (scripts / 'review.ts').write_text("""
import assert from 'node:assert/strict'
import { mkdirSync, readdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import pg from '../src/fork/module/Postgresql/index'
const root = process.argv[2]
global.Server = { PostgreSqlDir: root, Local: 'C' }
const version = { version: '17.10', bin: '/unused/bin/pg_ctl' }
assert.deepEqual(pg.getConfigFiles(version), [{name:'main', path:join(root, 'postgresql17/postgresql.conf')}])
assert.deepEqual(pg.getLogFiles(version).map(x => x.name), ['log', 'pgadmin4', 'pgadmin4-start-out', 'pgadmin4-start-error'])
const custom = join(root, 'already populated')
mkdirSync(custom, {recursive: true})
writeFileSync(join(custom, 'keep'), 'original')
await assert.rejects(Promise.resolve(pg._startServer(version, custom)), /conf file not found/)
assert.deepEqual(readdirSync(custom), ['keep'])
console.log('Pinned manager resolves major documents and preserves unrelated nonempty data directory')
""")
    tsx = tree / 'node_modules/.bin/tsx'
    for test in ['scripts/postgresql-startup-diagnosis-test.ts', historic, 'scripts/review.ts']:
        subprocess.run([tsx, test, root], cwd=tree, check=True, timeout=30)


def prove(original, old, new):
    if os.getuid() == 0:
        raise SystemExit('Run as a regular user. PostgreSQL initdb rejects root.')
    with tempfile.TemporaryDirectory(dir='/tmp', prefix='flyenv-pg-') as tmp:
        root = Path(tmp).resolve()
        pinned_regressions(original, root)
        a, b, upgrade = (root / name for name in ['postgresql17', 'postgresql18', 'upgrade-copy'])
        sock = root / 's'
        sock.mkdir(mode=0o700)
        with ExitStack() as stack:
            leases = [stack.enter_context(socket.socket()) for _ in range(2)]
            for lease in leases:
                lease.bind(('127.0.0.1', 0))
            p, q = [lease.getsockname()[1] for lease in leases]
        assert init(old, a) == '17' and init(new, b) == '18'
        with server(old, a, sock, p) as one:
            with server(new, b, sock, q) as two:
                for query, major, data in [(one, '17', a), (two, '18', b)]:
                    assert query('SHOW server_version').startswith(major + '.')
                    assert Path(query('SHOW data_directory')).resolve() == data
                    query(f"CREATE TABLE profile (value text); INSERT INTO profile VALUES ('{major}')")
                    print(f'{major}: {query("SHOW server_version")}, checksums {query("SHOW data_checksums")}, SELECT {query("SELECT value FROM profile")}')
                assert one('SELECT value FROM profile') == '17' and two('SELECT value FROM profile') == '18'
            # A second postmaster cannot take the existing private socket or stop the first.
            conflict = run([new / 'postgres', '-D', b, '-c', 'listen_addresses=', '-k', sock, '-p', p],
                           cwd=root, check=False)
            assert conflict.returncode and 'already exists' in conflict.stderr, conflict.stderr
            assert one('SELECT value FROM profile') == '17'
            print('stopping 18 and retrying its start on the occupied socket preserved the 17 connection')
        # Proof of incompatibility uses the foreign executable without touching a live cluster.
        wrong = run([new / 'postgres', '-D', a, '-c', 'listen_addresses=', '-k', sock, '-p', p], cwd=root, check=False)
        assert wrong.returncode and 'database files are incompatible with server' in wrong.stderr, wrong.stderr
        with server(old, a, sock, p) as one:
            assert one('SELECT value FROM profile') == '17'
        print('18 rejected unmodified 17 PGDATA; 17 restarted and read its original row')
        common = [new / 'pg_upgrade', '-b', old, '-B', new, '-d', a, '-s', sock, '-p', p, '-P', q, '-U', 'root']
        # Fresh PG18 enables checksums by default; PG17 initdb did not. This target is intentionally empty.
        bad = root / 'mismatched-checksums'
        init(new, bad)
        result = run([*common, '-D', bad, '--check'], cwd=root, check=False)
        assert result.returncode and 'checksum' in (result.stderr + result.stdout).lower(), result.stdout + result.stderr
        print('pg_upgrade --check rejected incompatible checksum settings')
        init(new, upgrade, '--no-data-checksums')
        run([*common, '-D', upgrade, '--check'], cwd=root)
        run([*common, '-D', upgrade, '--copy'], cwd=root)
        with server(new, upgrade, sock, q) as migrated, server(old, a, sock, p) as source:
            assert migrated('SELECT value FROM profile') == source('SELECT value FROM profile') == '17'
            migrated("UPDATE profile SET value='upgraded'")
            assert source('SELECT value FROM profile') == '17'
        with server(new, b, sock, q) as untouched:
            assert untouched('SELECT value FROM profile') == '18'
        print('pg_upgrade --copy produced a writable 18 database; original 17 and separate fresh 18 retained their rows')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--original-checkout', type=Path, required=True)
    parser.add_argument('--old-bin', type=Path, required=True)
    parser.add_argument('--new-bin', type=Path, required=True)
    args = parser.parse_args()
    prove(args.original_checkout.resolve(strict=True), args.old_bin.resolve(strict=True), args.new_bin.resolve(strict=True))
