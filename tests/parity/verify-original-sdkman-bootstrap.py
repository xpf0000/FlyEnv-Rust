"""Run the publisher's SDKMAN installer in an isolated macOS arm64 home."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--installer', required=True, type=Path)
    parser.add_argument('--sha256', required=True)
    parser.add_argument('--bash', required=True, type=Path)
    parser.add_argument('--profile-mode', choices=('initialize', 'preserve'), required=True)
    args = parser.parse_args()
    installer = args.installer.resolve(strict=True)
    bash = args.bash.resolve(strict=True)
    assert hashlib.sha256(installer.read_bytes()).hexdigest() == args.sha256, 'Installer digest mismatch'

    with tempfile.TemporaryDirectory(prefix='flyenv-sdkman-bootstrap-') as directory:
        base = Path(directory).resolve()
        home, manager, scratch = base / 'user', base / 'sdkman', base / 'tmp'
        home.mkdir()
        scratch.mkdir()
        profiles = {home / name: f'# SDKMAN test profile {name}\n'.encode()
                    for name in ('.bashrc', '.bash_profile', '.profile', '.zshrc')}
        for path, content in profiles.items():
            path.write_bytes(content)

        network_vars = {'http_proxy', 'https_proxy', 'all_proxy', 'no_proxy', 'ssl_cert_file', 'ssl_cert_dir'}
        env = {name: value for name, value in os.environ.items() if name.lower() in network_vars}
        env.update(HOME=str(home), CFFIXED_USER_HOME=str(home), SDKMAN_DIR=str(manager),
                   TMPDIR=str(scratch), XDG_CACHE_HOME=str(home / '.cache'), ZDOTDIR=str(home),
                   PATH='/usr/bin:/bin:/usr/sbin:/sbin', LANG='en_US.UTF-8', LC_ALL='en_US.UTF-8')
        jail = ('(version 1) (allow default) (deny file-write*) '
                f'(allow file-write* (subpath {json.dumps(str(base))}) (literal "/dev/null"))')
        command = ['/usr/bin/sandbox-exec', '-p', jail, bash, '--noprofile', '--norc']
        child = subprocess.Popen([*command, installer], cwd=base, env=env, start_new_session=True)
        try:
            assert child.wait(timeout=180) == 0
        finally:
            if child.poll() is None:
                os.killpg(child.pid, signal.SIGKILL)
                child.wait(5)

        init = manager / 'bin/sdkman-init.sh'
        assert init.is_file() and (manager / 'var/platform').read_text().strip() == 'darwinarm64'
        changed = []
        for path, content in profiles.items():
            after = path.read_bytes()
            if after != content:
                assert after.startswith(content) and str(init).encode() in after, path.name
                changed.append(path.name)
        assert bool(changed) == (args.profile_mode == 'initialize'), changed
        assert {path.name for path in home.glob('.*rc')} == {'.bashrc', '.zshrc'}

        version = subprocess.check_output([*command, '-c', '. "$SDKMAN_DIR/bin/sdkman-init.sh" && sdk version'],
                                          cwd=base, env=env, text=True, timeout=25)
        core = (manager / 'var/version').read_text().strip()
        native = (manager / 'var/version_native').read_text().strip()
        assert core and native and core in version and native in version and 'macos aarch64' in version, version
        print(version.strip())
        print(f'Initialized shell profiles: {", ".join(changed) if changed else "none"}.')


if __name__ == '__main__':
    main()
