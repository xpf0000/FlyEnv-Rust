"""Launch a packaged app with private data and reap the process when a check ends."""

from contextlib import contextmanager
import os
import subprocess
import time


def await_result(check, message, timeout=15):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if check():
            return
        time.sleep(0.15)
    raise AssertionError(message)


@contextmanager
def launch_packaged(program, base, home, *, path_dirs=()):
    user = base / 'user'
    env = {**os.environ, 'HOME': str(user), 'CFFIXED_USER_HOME': str(user),
           'FLYENV_POC_HOME': str(home), 'FLYENV_DATA_ROOT': str(base / 'legacy'),
           'XDG_CONFIG_HOME': str(user / 'config'), 'LANG': 'en_US.UTF-8', 'LC_ALL': 'en_US.UTF-8'}
    if path_dirs:
        env['PATH'] = os.pathsep.join([*map(str, path_dirs), env.get('PATH', os.defpath)])
    log = base / 'host.log'
    with log.open('a') as output:
        child = subprocess.Popen([program, '-ApplePersistenceIgnoreState', 'YES'], env=env, cwd=base,
                                 stdout=output, stderr=output, start_new_session=True)
        try:
            time.sleep(1)
            yield child
        except Exception:
            print(log.read_text(errors='replace')[-3000:], flush=True)
            raise
        finally:
            if child.poll() is None:
                child.terminate()
                try:
                    child.wait(5)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait(5)
