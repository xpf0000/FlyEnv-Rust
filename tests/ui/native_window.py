"""Drive one isolated, background macOS development window without taking keyboard focus."""
from contextlib import contextmanager
import os
from pathlib import Path
import signal
import socket
import subprocess
import tempfile
import time

root = Path(__file__).resolve().parents[2]


@contextmanager
def live_window(entry, home, *, env=None, startup_timeout=150, reject_log=(), private_profile=False, background=True):
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    session_env = dict(os.environ if env is None else env, FLYENV_POC_HOME=str(home))
    if private_profile:
        # Exercise production root selection only inside a dedicated temporary HOME.
        test_home = Path(session_env["HOME"]).resolve(strict=True)
        if (test_home == Path.home().resolve() or test_home.parent != Path(tempfile.gettempdir()).resolve()
                or not test_home.name.startswith("flyenv-profile-") or str(test_home) != session_env.get("ZDOTDIR")
                or home != test_home / "Library/Application Support/FlyEnv-Native-PoC"):
            raise ValueError("A dedicated temporary profile is required")
        session_env.pop("FLYENV_POC_HOME")
    with tempfile.TemporaryFile(mode="w+") as log:
        host = subprocess.Popen(
            ["nsh", "run", entry, *(["--background"] if background else []), "--window-size", "1200x800", "--target", "macos", "--port", str(port)],
            cwd=root, env=session_env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True,
        )
        try:
            until = time.monotonic() + startup_timeout
            while time.monotonic() < until:
                # pread leaves the shared host log's write offset alone.
                output = os.pread(log.fileno(), os.fstat(log.fileno()).st_size, 0).decode(errors="replace")
                if " connected, build " in output:
                    break
                if host.poll() is not None:
                    raise RuntimeError(output)
                time.sleep(0.2)
            else:
                raise TimeoutError(output)

            def steps(source, *, expect_exit=False):
                result = subprocess.run(["nsh", "test", entry, f"--attach={port}"], input=source, text=True,
                               cwd=root, env=session_env, capture_output=expect_exit, timeout=100)
                if expect_exit and result.returncode and "the host left" in (result.stdout + result.stderr):
                    return
                if expect_exit and result.returncode:
                    print((result.stdout + result.stderr)[-2000:], flush=True)
                result.check_returncode()
            yield steps
            if reject_log:
                output = os.pread(log.fileno(), os.fstat(log.fileno()).st_size, 0).decode(errors="replace")
                for fragment in reject_log:
                    assert fragment not in output, f"Unexpected host log: {fragment}"
        except Exception:
            print(os.pread(log.fileno(), os.fstat(log.fileno()).st_size, 0).decode(errors="replace")[-4000:], flush=True)
            raise
        finally:
            if host.poll() is None:
                host.send_signal(signal.SIGINT)
                try:
                    host.wait(10)
                except subprocess.TimeoutExpired:
                    os.killpg(host.pid, signal.SIGTERM)
                    host.wait(10)
