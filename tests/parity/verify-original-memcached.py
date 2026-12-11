"""Exercise the upstream foreground command, with networking confined to a private loopback port."""
import argparse
from pathlib import Path
import socket
import subprocess
import tempfile
import time


def verify(bin):
    version = subprocess.check_output([bin, "-V"], text=True).strip().split()[1]
    with tempfile.TemporaryDirectory(prefix="flyenv-memcached-") as tmp:
        root = Path(tmp)
        with socket.socket() as reservation:
            reservation.bind(("127.0.0.1", 0))
            port = reservation.getsockname()[1]
        pid = root / "memcached.pid"
        with (root / "startup.log").open("wb") as log:
            child = subprocess.Popen(
                [bin, "-P", pid, "-vv", "-l", "127.0.0.1", "-p", str(port), "-U", "0"],
                cwd=root, env={"PATH": "/usr/bin:/bin"}, stdout=log, stderr=log)
            try:
                until = time.monotonic() + 4
                while time.monotonic() < until:
                    try:
                        conn = socket.create_connection(("127.0.0.1", port), timeout=1)
                        break
                    except OSError:
                        if child.poll() is not None:
                            raise RuntimeError("foreground command exited before accepting connections")
                        time.sleep(.03)
                else:
                    raise RuntimeError("foreground command timed out")
                with conn, conn.makefile("rwb", buffering=0) as session:
                    session.write(b"version\r\nstats\r\n")
                    assert session.readline() == f"VERSION {version}\r\n".encode()
                    stats = {}
                    for line in iter(session.readline, b"END\r\n"):
                        prefix, key, value = line.rstrip().split(b" ", 2)
                        assert prefix == b"STAT"
                        stats[key] = value
                    assert int(stats[b"pid"]) == child.pid
                    session.write(b"set proof 0 0 5\r\nvalue\r\nget proof\r\ndelete proof\r\n")
                    assert [session.readline() for _ in range(5)] == [
                        b"STORED\r\n", b"VALUE proof 0 5\r\n", b"value\r\n", b"END\r\n", b"DELETED\r\n"]
                writes_pid = pid.exists()
                if writes_pid:
                    assert int(pid.read_text()) == child.pid
            finally:
                if child.poll() is None:
                    child.terminate()
                    child.wait(timeout=5)
        assert b"proof" in (root / "startup.log").read_bytes()
        print(f"Memcached {version}: TCP version/stats.pid, set/get/delete, foreground -P file={writes_pid}, verbose journal and shutdown verified")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bin", type=Path)
    verify(parser.parse_args().bin.resolve(strict=True))
