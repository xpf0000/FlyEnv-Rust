"""Reopen real legacy Consul and R-Nacos stores without touching a user's profile."""
import argparse
import fcntl
import json
import os
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import runpy
import signal
import socket
import subprocess
from tempfile import TemporaryDirectory
import time

from governance_window import checked_owner, key, live_fixture, press, stopped, wait
from migration_probes import top_error
from native_window import live_window

client = runpy.run_path(str(Path(__file__).with_name("verify-governance-persistence.py")))
DEFAULT = json.dumps(dict(server=True, bootstrap_expect=1, client_addr="127.0.0.1",
                          ui_config=dict(enabled=True)), indent=2)


def seed(base, folder, module, binary, ports):
    """Use the original fork's config, data and stdout paths with private ports."""
    env = client["upstream"]["private_environment"](base)
    if module == "consul":
        data = folder / "consul-2-data"
        config = folder / "consul-2.json"
        (folder / "consul-2.default").write_text(DEFAULT)
        args = [binary, "agent", "-bind=127.0.0.1", f"-config-file={config}", f"-data-dir={data}",
                f'-log-file={folder / "consul.log"}', f'-pid-file={folder / "consul.pid"}']
    else:
        data = folder / "data"
        config = folder / "rnacos.env"
        env.update(line.split("=", 1) for line in config.read_text().splitlines()
                   if "=" in line and not line.startswith("#"))
        env["RNACOS_DATA_DIR"] = str(data)
        args = [binary, "-e", config]
    prefix = f"{module}-{binary.parent.name}-start-"
    out, err = (folder / (prefix + channel + ".log") for channel in ("out", "error"))
    assert not data.exists()
    with out.open("ab") as stdout, err.open("ab") as stderr, subprocess.Popen(
            args, env=env, cwd=binary.parent, stdout=stdout, stderr=stderr) as process:
        try:
            def owned():
                if process.poll() is not None:
                    raise RuntimeError((out.read_text() + err.read_text())[-850:])
                return all(subprocess.run(["/usr/sbin/lsof", "-a", f"-tiTCP:{p}", "-sTCP:LISTEN"],
                                          capture_output=True, text=True).stdout.strip() == str(process.pid)
                           for p in ports)
            client["ready"](owned)
            assert client["record"](module, ports, base, binary, None, True) == b"retained"
        finally:
            if process.poll() is None:
                process.send_signal(signal.SIGINT)
                try:
                    process.wait(timeout=65)
                except subprocess.TimeoutExpired:
                    process.kill()
                    raise
    if module == "consul":
        assert "agent: shutdown complete" in out.read_text()
        folder.chmod(0o777)
    else:
        assert process.returncode == 0 and "rnacos started" in out.read_text()
    print("Seeded", module, binary.parent.name, process.pid, flush=True)
    return data, config, out


def enabled(name, timeout=45000):
    return wait(name, timeout) + f'await app.waitUntil(()=>app.enabled("id:{name}"),{{timeout:{timeout}}})\n'


def reject(step, start, label, reason="", capture=""):
    step(press(start) + top_error(reason, window_width=1200) + capture + press("message-close")
         + 'await app.waitUntil(()=>!app.count("id:message-error"))\n' + enabled(start))
    print("Refused", label, flush=True)


def negatives(step, start, m, data, log, port, marker):
    # No call in this block may start a server, rewrite the launch record or
    # establish permission to re-open the store on a later attempt.
    history = log.read_bytes()
    signature = b"==> Starting Consul agent..." if m == "consul" else b"version:0.8.6,"
    log.write_bytes(history + signature + b"\n")
    reject(step, start, "incomplete latest launch")
    log.write_bytes(history.replace(b"2.0.3", b"1.0.3") if m == "consul"
                    else history.replace(bytes(data), bytes(data) + b"-other"))
    reject(step, start, "foreign launch")
    log.write_bytes(history)
    lockfile = data / ("raft/wal/wal-meta.db" if m == "consul" else "db_lock")
    with lockfile.open("rb") as locked:
        fcntl.flock(locked, fcntl.LOCK_EX | fcntl.LOCK_NB)
        reject(step, start, "active store lock")
    segment = next((data / "raft/wal").glob("*.wal")) if m == "consul" else data / "log_1"
    outside = data.parent / "held"
    segment.rename(outside)
    try:
        reject(step, start, "missing segment")
        segment.write_bytes(bytes(64))
        reject(step, start, "zeroed segment")
        segment.unlink()
        segment.symlink_to(outside)
        reject(step, start, "linked segment")
        segment.unlink()
        os.link(outside, segment)
        reject(step, start, "hard-linked segment")
    finally:
        segment.unlink(missing_ok=True)
        outside.rename(segment)
    if m == "consul":
        metadata = data / "server_metadata.json"
        metadata.rename(outside)
        try:
            metadata.write_bytes(b"{}")
            reject(step, start, "invalid server metadata")
            metadata.unlink()
            metadata.symlink_to(data / "missing")
            reject(step, start, "dangling metadata link")
        finally:
            metadata.unlink(missing_ok=True)
            outside.rename(metadata)
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", port))
        listener.listen()
        reject(step, start, "occupied port", "Cannot bind")
    assert log.read_bytes() == history and not marker.exists()
    assert not list(data.rglob(".flyenv*"))


def truncated(step, start, module, data, log, marker):
    """Keep the same file inode, nominal magic and launch log, shorten the payload."""
    registered = marker.is_file()
    saved = marker.read_bytes() if registered else None
    history = log.read_bytes()
    if module == "consul":
        wal = data / "raft/wal"
        segment = next(wal.glob("*.wal"))
        samples = [(wal / "wal-meta.db", 8192), (segment, 32), (segment, 48)]
    else:
        samples = [(data / "index", 20), (data / "index", 21), (data / "log_1", 32),
                   (data / "log_1", 4096)]
    for path, limit in samples:
        before = path.read_bytes()
        partial = before[:limit]
        if path.name == "index" and limit == 20:
            # A plausible short protobuf must not trigger automatic initialization.
            partial = partial[:8] + bytes([11]) + partial[9:]
        inode = path.stat().st_ino
        try:
            path.write_bytes(partial)
            reject(step, start, f"{'registered' if registered else 'original'} {path.name} at {limit} bytes")
            assert path.read_bytes() == partial and path.stat().st_ino == inode
            assert log.read_bytes() == history
            assert (marker.read_bytes() if marker.exists() else None) == saved
        finally:
            path.write_bytes(before)


def claim_pid(step, start, home, run, marker, ports):
    """Place a same-number PID file after the real child starts but before readiness."""
    folder = home / "rnacos"
    private = folder / "rnacos.pid"

    def compete():
        until = time.monotonic() + 30
        while time.monotonic() < until:
            for receipt in (folder / "runtime").glob("*/launched.pid"):
                text = receipt.read_text().strip()
                if text.isdigit():
                    with private.open("x") as borrowed:
                        borrowed.write(text + "\n")
                    return int(text), private.stat().st_ino
            time.sleep(.02)
        raise TimeoutError("Missing R-Nacos launch receipt")

    # Keep the toast and its close action in the same native test step.
    with ThreadPoolExecutor(max_workers=1) as worker:
        competing = worker.submit(compete)
        step(press(start) + top_error("") + press("message-close") + enabled(start))
        pid, inode = competing.result()
    stopped(run, "rnacos", pid, ports)
    assert not marker.exists() and private.stat().st_ino == inode and int(private.read_text()) == pid
    private.unlink()
    print("Refused same-number PID race, no receipt, competing PID preserved", flush=True)


def aged(step, start, data, home, log, capture):
    metadata = data / "server_metadata.json"
    previous = json.dumps({"last_seen_unix": int(time.time()) - 10 * 24 * 3600}).encode()
    metadata.write_bytes(previous)
    starts = log.read_text().count("==> Starting Consul agent...")
    # A scripted NSH step expires after 30 s. Consul can spend a minute
    # rejecting a stale agent. Keep the same window and wait on its real log.
    step(press(start))
    expires = time.monotonic() + 90
    while True:
        current = log.read_text().split("==> Starting Consul agent...")
        if len(current) == starts + 2 and "server_rejoin_age_max" in current[-1]:
            break
        assert time.monotonic() < expires, "No refusal from this Consul process"
        time.sleep(.1)
    launched, = (home / "consul/runtime").glob("*/launched.pid")
    pid = int(launched.read_text())
    assert pid > 1
    while time.monotonic() < expires:
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            break
        assert metadata.read_bytes() == previous and not (home / "consul/storage.json").exists()
        time.sleep(.15)
    else:
        raise TimeoutError(f"Expired server {pid} was not reaped")
    step(top_error("server_rejoin_age_max") + capture + press("message-close") + enabled(start))
    assert log.read_text().count("==> Starting Consul agent...") == starts + 1
    assert metadata.read_bytes() == previous
    assert not (home / "consul/storage.json").exists()
    assert not (data.parent / "consul.pid").exists()
    assert not (data.parent.parent / "pid/consul.pid").exists()
    assert not list(data.rglob(".flyenv*"))
    # Simulate the operator's one-off recovery, outside the application's code.
    backup = metadata.rename(home.parent / "consul-previous-metadata")
    assert backup.read_bytes() == previous
    print("Expired server refused, one launch, no PID or receipt, operator backup verified", flush=True)


def launch(step, binary):
    start, stop = ("service-" + action + "-" + key(binary) for action in ("start", "stop"))
    step(enabled(start) + press(start)
         + f'await app.waitUntil(()=>app.shows("id:message-error")||app.shows("id:{stop}"),{{timeout:80000}})\n'
         + 'if(app.shows("id:message-error"))throw new Error(app.accessibility("id:message-error").label)\n'
         + enabled(stop, 15000))
    return stop


def exercise(base, module, opt):
    consul = module == "consul"
    switching = opt.switch and not consul
    versions = ("2.0.3",) if consul else ("0.8.6", "0.8.9" if switching else "0.7.10")
    home, run, env, bins, ports = live_fixture(base, module, (1200, "zh", "light"), opt.releases,
                                              versions=versions)
    binary = bins[0]
    folder = run / "server" / module
    data, config, log = seed(base, folder, module, binary, ports)
    marker = home / module / ("storage.json" if consul else "data.identity")
    files = [config, folder / "consul-2.default"] if consul else [config]
    before = {p: (p.read_bytes(), p.stat().st_mode) for p in files}
    anchor = data / ("node-id" if consul else "index")
    ids = [data, anchor, data / ("raft/wal/wal-meta.db" if consul else "log_1")]
    original = {p: p.stat().st_ino for p in ids}
    node = anchor.read_bytes() if consul else None
    start = "service-start-" + key(binary)

    def shot(name):
        if not opt.screenshots_dir:
            return ""
        dest = opt.screenshots_dir / (module + "-" + name + ".png")
        return f"await app.wait(240)\nawait app.screenshot({json.dumps(str(dest))})\n"

    def verify(active):
        pid = checked_owner(run, module, active, ports)
        assert client["record"](module, ports, base, active, None, False) == b"retained"
        assert all(p.stat().st_ino == ino for p, ino in original.items())
        assert all((p.read_bytes(), p.stat().st_mode) == saved for p, saved in before.items())
        assert marker.is_file() and not list(data.rglob(".flyenv*"))
        if consul:
            assert anchor.read_bytes() == node
            entry = json.loads(marker.read_bytes())["records"][str(data)]
            assert entry["node_id"].encode() == node and entry["wal"] and entry["original"]
        print("Reopened", module, active.parent.name, pid, "same store, client value and config", flush=True)
        return pid

    for attempt in range(2):
        with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
            step(press("nav-" + module) + press("tab-service") + enabled(start))
            if attempt == 0:
                step('await app.wait(480)\nexpect(app.count("id:message-error")).toBe(0)\n'
                     + 'expect(app.count("id:consul-choose")).toBe(0)\n'
                     + press("tab-config") + wait("config-overview") + enabled("config-reveal")
                     + 'expect(app.layout("id:config-save").y).toBeGreaterThan(680)\n'
                     + shot("original-config") + press("tab-service") + enabled(start))
                assert not marker.exists()
                if consul:
                    assert folder.stat().st_mode & 0o7777 == 0o755
                if opt.negative:
                    negatives(step, start, module, data, log, ports[0], marker)
                    truncated(step, start, module, data, log, marker)
                    if not consul:
                        claim_pid(step, start, home, run, marker, ports)
                if consul and opt.expired:
                    aged(step, start, data, home, log, shot("expired"))
            else:
                if opt.negative:
                    truncated(step, start, module, data, log, marker)
                saved = anchor.rename(data.parent / "held")
                try:
                    anchor.write_bytes(saved.read_bytes())
                    reject(step, start, "replaced registered identity")
                finally:
                    anchor.unlink(missing_ok=True)
                    saved.rename(anchor)
            stop = launch(step, binary)
            pid = verify(binary)
            step(shot("reopen-" + str(attempt + 1)) + 'expect(app.count("id:message-error")).toBe(0)\n')
            if switching and attempt == 0:
                step(press(stop) + enabled(start))
                stopped(run, module, pid, ports)
                stop = launch(step, bins[1])
                pid = verify(bins[1])
            step(press(stop) + enabled(start, 65000))
            stopped(run, module, pid, ports)
            if attempt == 0:
                for history in folder.glob("*-start-out.log"):
                    history.write_bytes(b"")


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--releases", type=Path, required=True)
    args.add_argument("--module", choices=("consul", "rnacos"), action="append")
    args.add_argument("--screenshots-dir", type=Path)
    args.add_argument("--negative", action="store_true")
    args.add_argument("--expired", action="store_true")
    args.add_argument("--switch", action="store_true", help="Also reopen on R-Nacos 0.8.9")
    options = args.parse_args()
    if options.screenshots_dir:
        options.screenshots_dir = options.screenshots_dir.resolve()
        options.screenshots_dir.mkdir(exist_ok=True, parents=True)
    for name in options.module or ("rnacos", "consul"):
        with TemporaryDirectory(prefix="flyenv-profile-") as tmp:
            exercise(Path(tmp).resolve(), name, options)
