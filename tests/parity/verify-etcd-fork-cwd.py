"""Exercise the pinned etcd fork's spawn with disposable *copied* installation directories."""
import argparse
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import signal
import tempfile
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--original', type=Path, required=True)
    parser.add_argument('--etcd', nargs=2, type=Path, required=True)
    parser.add_argument('--node', required=True, type=Path)
    args = parser.parse_args()
    parity = Path(__file__).parent.resolve()
    helpers = runpy.run_path(str(parity / 'verify-original-etcd.py'))
    with tempfile.TemporaryDirectory(prefix='fe-etcd-', dir='/tmp') as tmp:
        root = Path(tmp).resolve()
        tree = root / 'original'
        helpers['checkout'](args.original.resolve(strict=True), tree)
        harness = tree / 'etcd-proof.mts'
        shutil.copyfile(parity / 'original-etcd-fork.mts', harness)
        for source in args.etcd:
            workspace = root / source.parent.name
            install = workspace / 'separate installer with spaces'
            install.mkdir(parents=True)
            binary = install / 'etcd'
            shutil.copy2(source, binary)
            env = {'HOME':str(workspace), 'TMPDIR':str(workspace), 'PATH':f'{args.node.parent}:/usr/bin:/bin', 'NO_PROXY':'*'}
            version = subprocess.check_output([binary, '--version'], env=env, text=True)
            version = re.search(r'(?m)^etcd Version: (\d+\.\d+\.\d+)$', version)[1]
            listeners = helpers['ports']()
            expected = str(binary) + ' --config-file ' + str(workspace / 'managed files/etcd/etcd.yaml')
            try:
                with subprocess.Popen([*helpers['SANDBOX'], args.node, '--import', 'tsx', harness, workspace,
                                       binary, source.with_name('etcdctl'), version, *map(str, listeners)],
                                      env=env, cwd=tree) as node:
                    deadline = time.monotonic() + 50
                    while node.poll() is None and time.monotonic() < deadline:
                        for request in workspace.glob('observe-*.request'):
                            ack = request.with_suffix('.ack')
                            if ack.exists():
                                continue
                            pid = request.read_text()
                            command = subprocess.check_output(['/bin/ps', '-p', pid, '-o', 'command='], text=True).strip()
                            assert command == expected, command
                            owned = subprocess.check_output(['/usr/sbin/lsof', '-anP', '-p', pid, '-iTCP', '-sTCP:LISTEN', '-Fn'], text=True).splitlines()
                            assert all(f'n127.0.0.1:{port}' in owned for port in listeners), owned
                            ack.touch()
                        time.sleep(0.05)
                    if node.poll() is None:
                        node.terminate()
                        raise TimeoutError('pinned spawn did not finish')
                    assert node.returncode == 0, node.returncode
            finally:
                # If the harness failed after the original fork detached its child, retire
                # only the PID whose live command still matches our private bin and config.
                receipt = workspace / 'managed files/etcd/etcd.pid'
                if receipt.is_file() and (pid := receipt.read_text().strip()).isdecimal():
                    current = subprocess.run(['/bin/ps', '-p', pid, '-o', 'command='], capture_output=True, text=True)
                    if current.returncode == 0 and current.stdout.strip() == expected:
                        os.kill(int(pid), signal.SIGTERM)
                        deadline = time.monotonic() + 10
                        while time.monotonic() < deadline:
                            try:
                                os.kill(int(pid), 0)
                            except ProcessLookupError:
                                break
                            time.sleep(0.05)
                        else:
                            raise RuntimeError('private etcd did not exit after TERM')



if __name__ == '__main__':
    main()
