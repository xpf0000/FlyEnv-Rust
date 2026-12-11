"""Exercise the actual GVM 1.0.22 in a disposable root with authenticated Go archives."""

import argparse
import hashlib
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile

SHA256 = {
    'go1.26.2': '32af1522bf3e3ff3975864780a429cc0b41d190ec7bf90faa661d6d64566e7af',
    'go1.26.5': 'efb87ff28af9a188d0536ef5d42e63dd52ba8263cd7344a993cc48dd11dedb6a',
}


def prepare(source, work):
    gvm = work / 'gvm'
    gvm.mkdir()
    for folder in ('scripts', 'bin'):
        shutil.copytree(source / folder, gvm / folder)
    shutil.copyfile(source / 'VERSION', gvm / 'VERSION')
    for directory in ('archive', 'gos', 'environments', 'logs', 'pkgsets'):
        (gvm / directory).mkdir()
    # The GVM installer emits a host-specific script. Regenerate only this root locator.
    (gvm / 'scripts/gvm').write_text(
        f'export GVM_ROOT={shlex.quote(str(gvm))}\n. "$GVM_ROOT/scripts/gvm-default"\n')
    for version, checksum in SHA256.items():
        filename = f'{version}.darwin-arm64.tar.gz'
        archive = source / 'archive' / filename
        with archive.open('rb') as data:
            assert hashlib.file_digest(data, 'sha256').hexdigest() == checksum, filename
        # Copy so the manager never has write access through a shared inode.
        shutil.copyfile(archive, gvm / 'archive' / filename)
    return gvm


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--gvm', type=Path, required=True)
    args = parser.parse_args()
    gvm_source = args.gvm.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix='flyenv-gvm-baseline-') as tmp:
        work = Path(tmp).resolve()
        gvm = prepare(gvm_source, work)
        home = work / 'home'
        home.mkdir()
        env = {'HOME': str(home), 'TMPDIR': str(work), 'PATH': '/opt/homebrew/bin:/opt/local/bin:/usr/bin:/bin',
               'GOROOT': str(work / 'missing'), 'GOENV': 'off', 'GOTOOLCHAIN': 'local',
               'GOTELEMETRY': 'off', 'GOPROXY': 'off'}
        policy = f'(version 1)(allow default)(deny network-outbound)(deny file-write*)' \
                 f'(allow file-write* (subpath "{work}")(literal "/dev/null"))'
        commands = ('. "$1" && shift && "$@"')
        def call(*args):
            result = subprocess.run(['/usr/bin/sandbox-exec', '-p', policy, '/bin/bash', '--noprofile',
                                     '--norc', '-c', commands, 'flyenv-gvm-verify',
                                     gvm / 'scripts/gvm', *args], env=env, cwd=work,
                                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=80)
            if result.returncode:
                raise RuntimeError(result.stdout + '\n' + '\n'.join(
                    path.read_text(errors='replace')[-1500:] for path in (gvm / 'logs').glob('*')
                    if path.is_file()))
            return result.stdout
        for version in SHA256:
            print(call('gvm', 'install', version, '-B').strip(), flush=True)
            assert version in call('gvm', 'list')
            assert version in call(str(gvm / 'gos' / version / 'bin/go'), 'version')
        for version in SHA256:
            print(call('gvm', 'use', version, '--default').strip(), flush=True)
            assert f'=> {version}' in call('gvm', 'list')
            assert version in call('go', 'version')
        last = list(SHA256)[-1]
        # Replay the original UI's default-uninstall tail with a fixed owned path.
        print(call('gvm', 'uninstall', last).strip(), flush=True)
        (gvm / 'environments/default').unlink(missing_ok=True)
        assert not (gvm / 'gos' / last).exists()
        assert last not in call('gvm', 'list') and 'go1.26.2' in call('gvm', 'list')
        assert not (home / '.gvm').exists()
        print('Both authenticated archives installed offline; the default switched and uninstalled in the private root.')


if __name__ == '__main__':
    main()
