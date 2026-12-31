"""Exercise the original, bin-relative etcd store using only disposable desktop profiles."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import fcntl
import json
from pathlib import Path
import runpy
import signal
import shutil
import socket
import subprocess
from tempfile import TemporaryDirectory
from threading import Event

from governance_window import SIZES, checked_owner, key, live_fixture, press, stopped, wait
from native_window import live_window
from migration_probes import top_error

client = runpy.run_path(str(Path(__file__).with_name("verify-governance-persistence.py")))


def seed(base, binary, folder, ports):
    """Start like the original fork. Never copy a user's member, logs or configuration."""
    config = folder / "etcd.yaml"
    config.write_text(config.read_text().replace("0.0.0.0", "127.0.0.1"))
    output = folder / f"etcd-{binary.parent.name}-start-out.log"
    error = folder / f"etcd-{binary.parent.name}-start-error.log"
    member = binary.parent / "etcd-flyenv-test.etcd"
    assert not member.exists()
    with output.open("ab") as out, error.open("ab") as err, subprocess.Popen(
            [binary, "--config-file", config], cwd=binary.parent,
            env=client["upstream"]["private_environment"](base), stdout=out, stderr=err) as process:
        try:
            def owns_ports():
                if process.poll() is not None:
                    raise RuntimeError((output.read_text() + error.read_text())[-1500:])
                return all(subprocess.run(["/usr/sbin/lsof", "-a", f"-tiTCP:{port}", "-sTCP:LISTEN"],
                                          text=True, capture_output=True).stdout.strip() == str(process.pid)
                           for port in ports)
            client["ready"](owns_ports)
            assert client["record"]("etcd", ports, base, binary, None, True) == b"retained"
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=15)
                except subprocess.TimeoutExpired:
                    process.kill()
                    raise
    assert process.returncode in (0, -signal.SIGTERM), process.returncode
    assert '"closed etcd server"' in output.read_text(), output.read_text()[-1000:]
    print("Original layout seeded and closed", binary.parent.name, ports, flush=True)
    return member, output


def rejected(step, start, label, detail=""):
    step(press(start) + top_error(detail) + press("message-close")
         + 'await app.waitUntil(()=>!app.count("id:message-error"))\n'
         + f'await app.waitUntil(()=>app.enabled("id:{start}"))\n')
    print("Rejected", label, flush=True)


def before_first_launch(step, start, member, log, port, profile):
    store = member / "member/snap/db"
    previous = store.stat()
    history = log.read_bytes()
    log.write_bytes(history + b'{"msg":"Running: ","args":["other"]}\n')
    rejected(step, start, "later incomplete launch", "Cannot verify")
    log.write_bytes(history.replace(b'"etcd-version":"3.', b'"etcd-version":"4.'))
    rejected(step, start, "wrong release", "Cannot verify")
    log.write_bytes(history)
    with socket.socket() as occupied:
        occupied.bind(("127.0.0.1", port))
        occupied.listen()
        rejected(step, start, "occupied port", "Cannot bind")
        with socket.create_connection(occupied.getsockname(), timeout=2) as probe:
            occupied.settimeout(2)
            client_socket, remote = occupied.accept()
            with client_socket:
                assert remote == probe.getsockname()
    with store.open("rb") as handle:
        fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
        rejected(step, start, "locked database", "database is in use")
    segment = next((member / "member/wal").glob("*.wal"))
    with segment.open("rb") as handle:
        fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
        rejected(step, start, "locked WAL", "WAL is in use")
    with segment.open("r+b") as handle:
        header = handle.read(16)
        handle.seek(0)
        handle.write(bytes(16))
        handle.flush()
        log.write_bytes(history)
        rejected(step, start, "zeroed WAL header", "Cannot verify")
        handle.seek(0)
        handle.write(header)
    log.write_bytes(history)
    assert not list(profile.iterdir()) and log.read_bytes() == history
    assert (store.stat().st_ino, store.stat().st_mtime_ns) == (previous.st_ino, previous.st_mtime_ns)


def after_stop(step, start, member, receipt):
    saved = receipt.read_bytes()
    store = member / "member/snap/db"
    shadow = store.with_name("saved")
    original = store.stat()
    store.rename(shadow)
    try:
        shutil.copy2(shadow, store)
        rejected(step, start, "replaced database", "Cannot verify")
        store.unlink()
        store.symlink_to(shadow)
        rejected(step, start, "redirected database")
        store.unlink()
    finally:
        shadow.rename(store)
    member.rename(member.with_suffix(".saved"))
    try:
        rejected(step, start, "missing original", "Restore the original")
        assert not member.exists()
    finally:
        member.with_suffix(".saved").rename(member)
    receipt.write_text("altered")
    rejected(step, start, "altered receipt", "Cannot verify")
    receipt.unlink()
    rejected(step, start, "lost receipt after clearing logs", "Cannot verify")
    receipt.write_bytes(saved)
    receipt.chmod(0o600)
    assert store.stat().st_ino == original.st_ino and store.stat().st_mtime_ns == original.st_mtime_ns
    # Truncate the disposable store in place. The existing registration
    # still matches its inode, so only the pre-launch validation can catch it.
    segment = next((member / "member/wal").glob("*.wal"))
    with store.open("rb") as handle:
        page = int.from_bytes(handle.read(28)[24:], "little")
    with segment.open("rb") as handle:
        for _ in range(2):
            size = int.from_bytes(handle.read(8)[:7], "little")
            handle.seek((size + 7) // 8 * 8, 1)
        metadata_end = handle.tell()
    for path, size, label in [(store, 2 * page, "only two metadata pages"), (segment, metadata_end, "metadata-only WAL")]:
        data = path.read_bytes()
        assert 0 < size < len(data)
        try:
            path.write_bytes(data[:size])
            rejected(step, start, label, "Cannot verify")
            assert receipt.read_bytes() == saved and path.stat().st_size == size
        finally:
            path.write_bytes(data)
    assert not (receipt.parent / "data").exists() and not (receipt.parent / "wal").exists()


def changed_executable(base, releases):
    home, run, env, bins, ports = live_fixture(base, "etcd", SIZES[0], releases)
    binary = bins[0]
    member, log = seed(base, binary, run / "server/etcd", ports)
    original_size = log.stat().st_size
    start = "service-start-" + key(binary)
    profile = home / "etcd/profiles" / binary.parent.name
    replacement = base / "replacement"
    shutil.copy2(binary, replacement)
    done = Event()

    def swap_on_launch():
        while log.stat().st_size == original_size:
            if done.wait(.01):
                raise AssertionError("No new process invocation in the log")
        assert not (profile / ".flyenv-legacy-member").exists()
        replacement.replace(binary)

    with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
        # Observe the toast on the same connection as the click. A second
        # attach can wait on a Cargo lock longer than the toast's lifetime.
        with ThreadPoolExecutor(max_workers=1) as pool:
            swap = pool.submit(swap_on_launch)
            try:
                step(press("nav-etcd") + press("tab-service") + wait(start)
                     + f'await app.waitUntil(()=>app.enabled("id:{start}"))\n' + press(start)
                     + top_error("installation changed since") + press("message-close") + wait(start))
            finally:
                done.set()
            swap.result()
        assert not list(profile.iterdir())
        assert not (run / "server/pid/etcd.pid").exists()
        assert not (run / "server/etcd/etcd.pid").exists()
        assert (member / "member/snap/db").stat().st_size > 0
        for port in ports:
            with socket.socket() as check:
                assert check.connect_ex(("127.0.0.1", port)) != 0
        print("Rejected replacement after spawn, no receipt, PID records or listeners", flush=True)
        failed_size = log.stat().st_size
        rejected(step, start, "retry before rescan", "executable changed")
        step(press("service-refresh")
             + 'await app.waitUntil(()=>app.enabled("id:service-refresh"))\n'
             + f'await app.waitUntil(()=>app.enabled("id:{start}"))\n')
        rejected(step, start, "unregistered retry after rescan", "Cannot verify")
        assert log.stat().st_size == failed_size and not list(profile.iterdir())


def verify(base, releases, index_of_bin, negative, shots):
    home, run, env, bins, ports = live_fixture(base, "etcd", SIZES[0], releases)
    folder = run / "server/etcd"
    binary = bins[index_of_bin]
    version = binary.parent.name
    profile = home / "etcd/profiles" / version
    receipt = profile / ".flyenv-legacy-member"
    initial = (folder / "etcd.yaml").read_bytes()
    member, log = seed(base, binary, folder, ports)
    (folder / "etcd.yaml").write_bytes(initial)
    if negative:
        other = home / "etcd/profiles" / bins[1-index_of_bin].parent.name / "other"
        other.parent.mkdir(parents=True)
        other.write_bytes(b"preserve")

    identities = {p: p.stat().st_ino for p in (member, member / "member/wal", member / "member/snap/db")}
    originals = {p: p.read_bytes() for p in (folder / "etcd.yaml", folder / "etcd.yaml.default")}
    start, stop = ("service-" + action + "-" + key(binary) for action in ("start", "stop"))
    for index in range(2):
        with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
            step(press("nav-etcd") + press("tab-service") + wait(start)
                 + f'await app.waitUntil(()=>app.enabled("id:{start}"))\n')
            if negative and not index:
                before_first_launch(step, start, member, log, ports[0], profile)
            step(press(start)
                 + f'await app.waitUntil(()=>app.shows("id:message-error")||app.shows("id:{stop}"),{{timeout:50000}})\n'
                 + 'if (app.shows("id:message-error")) throw new Error(app.texts().join(" | "))\n'
                 + f'await app.waitUntil(()=>app.enabled("id:{stop}"),{{timeout:20000}})\n')
            pid = checked_owner(run, "etcd", binary, ports)
            assert client["record"]("etcd", ports, base, binary, None, False) == b"retained"
            assert all(p.stat().st_ino == ino for p, ino in identities.items())
            assert all(p.read_bytes() == original for p, original in originals.items())
            assert not list(member.rglob(".flyenv*"))
            assert list(profile.iterdir()) == [receipt]
            assert json.loads(receipt.read_text())["version"] == version
            if shots:
                step(f'await app.screenshot({json.dumps(str(shots / (version + "-reopened.png")))})\n')
            if negative and index:
                step(press("tab-versions") + press("package-" + version) + press("version-delete-force")
                     + wait("version-delete-input") + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
                     + 'await app.waitUntil(()=>app.enabled("id:version-delete-confirm"))\n'
                     + press("version-delete-confirm") + top_error("Preserve etcd member data")
                     + press("message-close") + press("tab-service"))
                assert checked_owner(run, "etcd", binary, ports) == pid and binary.exists()
                print("Uninstall refused before stopping the running member", flush=True)
            print("Reopened original DB and WAL", binary.parent.name, pid, ports, flush=True)
            step(press(stop) + wait(start, 65000))
            stopped(run, "etcd", pid, ports)
            if not index:
                step(press("tab-out") + wait("etcd-out-log")
                     + 'await app.waitUntil(()=>app.value("id:etcd-out-log").includes("closed etcd server"))\n'
                     + 'app.onDialog(()=>"Confirm")\n' + press("log-clear")
                     + 'await app.waitUntil(()=>app.value("id:etcd-out-log")==="")\n' + press("message-close"))
                assert not log.read_bytes()
                if negative:
                    step(press("tab-service") + wait(start))
                    after_stop(step, start, member, receipt)
            if negative:
                assert other.read_bytes() == b"preserve"
            step('app.onDialog(()=>"Confirm")\n' + press("sidebar-exit"), expect_exit=True)


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--releases", required=True, type=Path)
    args.add_argument("--older", action="store_true")
    args.add_argument("--swap", action="store_true")
    args.add_argument("--negative", action="store_true")
    args.add_argument("--screenshots-dir", type=Path)
    options = args.parse_args()
    if options.screenshots_dir:
        options.screenshots_dir = options.screenshots_dir.resolve()
        options.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-profile-") as temp:
        if options.swap:
            changed_executable(Path(temp).resolve(), options.releases.resolve())
        else:
            verify(Path(temp).resolve(), options.releases.resolve(), int(options.older),
                   options.negative, options.screenshots_dir)
