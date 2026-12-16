"""Capture the unmodified c39c72d FRP renderers in a private macOS Electron session."""
import argparse
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
PIN = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'


def capture(original, output):
    if sys.platform != 'darwin':
        raise RuntimeError('A macOS graphical session and the original Electron installation are required')
    with tempfile.TemporaryDirectory(prefix='flyenv-frp-view-') as temp:
        root = Path(temp).resolve()
        home = root / 'sandbox-home'
        (home / 'tmp').mkdir(parents=True)
        env = dict(HOME=str(home), CFFIXED_USER_HOME=str(home), TMPDIR=str(home/'tmp')+'/',
                   PATH='/usr/bin:/bin', TZ='Asia/Shanghai')
        with subprocess.Popen(['git','-C',original,'archive',PIN,'src','plugins/frpc','plugins/frps','plugins/frp-shared',
                               'package.json','postcss.config.mjs','tailwind.config.ts'],
                              stdout=subprocess.PIPE) as archive:
            subprocess.run(['tar','-xf','-','-C',root], stdin=archive.stdout, check=True)
            assert archive.wait() == 0
        (root / 'node_modules').symlink_to(original / 'node_modules', target_is_directory=True)
        for source in ('renderer.mjs','adapters.mjs','captures.cjs','vite.mjs'):
            shutil.copyfile(HERE/source, root/source)
        # Reuse the isolated Electron session and editor preference fixture.
        shutil.copyfile(HERE.parent/'ai-memory-window/host.cjs',root/'host.cjs')
        shutil.copyfile(HERE.parent/'original-renderer/fixture-adapters.mjs',root/'fixture-adapters.mjs')
        shutil.copyfile(HERE.parent/'original-renderer/index.html',root/'index.html')
        electron = original/'node_modules/electron/dist/Electron.app/Contents/MacOS/Electron'
        profile = '(version 1)(allow default)(deny network*)(deny file-write*)(allow file-write* (subpath (param "STAGE"))(literal "/dev/null"))'
        subprocess.run(['/usr/bin/sandbox-exec','-D',f'STAGE={root}','-p',profile,electron,'vite.mjs'],
                       env={**env,'ELECTRON_RUN_AS_NODE':'1'},cwd=root,check=True,timeout=160)
        subprocess.run([electron, f'--user-data-dir={home/"userData"}', '--disable-background-networking',
                        '--no-first-run','host.cjs'],cwd=root,env=env,check=True,timeout=200)
        shots=root/'shots'
        files=sorted(shots.glob('*.png'))
        assert files and (shots/'receipts.jsonl').is_file()
        (shots/'sha256.txt').write_text(''.join(
            f'{hashlib.sha256(item.read_bytes()).hexdigest()}  {item.name}\n' for item in files))
        shutil.copytree(shots,output,dirs_exist_ok=True)


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--original-checkout',type=Path,default=REPO.parent/'FlyEnv')
    parser.add_argument('--screenshots-dir',type=Path,default=REPO/'docs/v1/evidence/macos/original/frp-plugin/shots')
    args=parser.parse_args()
    capture(args.original_checkout.resolve(),args.screenshots_dir.resolve())
