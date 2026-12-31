"""Write through real publishers' clients and read the same record after reopening App.tsx."""
import argparse
from http.client import HTTPConnection
import json
from pathlib import Path
import runpy
import signal
import subprocess
from tempfile import TemporaryDirectory
import time
from urllib.parse import urljoin, urlsplit

from governance_window import (CONFIG, PROFILES, SIZES, checked_owner, installed, key, live_fixture,
                               press, stopped, wait)
from native_window import live_window


upstream = runpy.run_path(str(Path(__file__).with_name("verify-temporal-upstream.py")))


def http(port, path, method="GET", body=None, redirects=3):
    connection = HTTPConnection("127.0.0.1", port, timeout=3)
    try:
        headers = {"Content-Type": "application/x-www-form-urlencoded"} if body else {}
        connection.request(method, path, body=body, headers=headers)
        reply = connection.getresponse()
        data = reply.read()
        if method == "GET" and redirects and reply.status in (301, 302, 303, 307, 308):
            url = urlsplit(urljoin(f"http://127.0.0.1:{port}{path}", reply.getheader("Location")))
            if url.scheme != "http" or url.netloc != f"127.0.0.1:{port}":
                raise ValueError("expected a redirect within this private listener")
            target = url.path + ("?" + url.query if url.query else "")
            return http(port, target, redirects=redirects-1)
        if reply.status != 200:
            raise OSError((path, reply.status))
        return data
    finally:
        connection.close()


def ready(check):
    deadline = time.monotonic() + 35
    while True:
        try:
            if check():
                return
        except (OSError, subprocess.SubprocessError, ValueError):
            if time.monotonic() > deadline:
                raise
        if time.monotonic() > deadline:
            raise TimeoutError("no client response from private service")
        time.sleep(.3)


def record(module, ports, root, binary, cli, write):
    port = ports[0]
    if module == "consul":
        ready(lambda: b":" in http(port, "/v1/status/leader"))
        assert b"<html" in http(port, "/ui/").lower()
        path = "/v1/kv/governance/reopen"
        if write:
            assert http(port, path, "PUT", b"retained").strip() == b"true"
        return http(port, path + "?raw")
    if module == "etcd":
        def ctl(*args):
            return subprocess.check_output([
                binary.with_name("etcdctl"), f"--endpoints=http://127.0.0.1:{port}",
                "--dial-timeout=2s", "--command-timeout=3s", *args,
            ], cwd=root, env=upstream["private_environment"](root), timeout=7).strip()
        ready(lambda: json.loads(ctl("endpoint", "health", "-w", "json"))[0]["health"] is True)
        if write:
            assert ctl("put", "/governance/reopen", "retained") == b"OK"
        return ctl("get", "/governance/reopen", "--print-value-only")
    if module == "rnacos":
        path = "/nacos/v1/cs/configs?dataId=private&group=DEFAULT_GROUP"
        ready(lambda: http(port, "/nacos/v1/console/health/readiness").strip() == b"OK")
        ready(lambda: b"<html" in http(ports[2], "/rnacos/").lower())
        if write:
            assert http(port, path, "POST", b"content=retained").strip() == b"true"
        return http(port, path)
    if module == "temporal-cli":
        ready(lambda: b"<html" in http(ports[2], "/").lower())
    # The standalone server must have bootstrapped its own namespace, even
    # when no one has navigated to the CLI page or selected a CLI binary.
    ready(lambda: "default" in upstream["call"](cli, root, port, "operator", "namespace", "describe",
                                              "--namespace", "default"))
    history = upstream["start_workflow" if write else "workflow_history"]
    return history(cli, root, port, module + "-reopen")[0]


def external_record(module, ports, base, binary, config):
    # Reopen the previously authorized store with an independent executable,
    # with no app host running. Only this process writes the client marker.
    if module == "consul":
        data = config.parent / "consul-2-data"
        assert (data / "node-id").is_file()
        command = [binary, "agent", "-bind=127.0.0.1", f"-config-file={config}", f"-data-dir={data}"]
    else:
        [profile] = base.glob("**/etcd/profiles/" + binary.parent.name)
        assert (profile / "data/member/snap/db").is_file() and (profile / "wal").is_dir()
        launch = base / "independent.yaml"
        launch.write_text(config.read_text().replace("0.0.0.0", "127.0.0.1")
                          + f'\ndata-dir: "{profile}/data"\nwal-dir: "{profile}/wal"\n'
                          + f'initial-cluster: "etcd-flyenv-test=http://127.0.0.1:{ports[1]}"\n')
        command = [binary, "--config-file", launch]
    with (base / "independent.log").open("wb") as log, subprocess.Popen(
            command, cwd=binary.parent, env=upstream["private_environment"](base),
            stdout=log, stderr=log) as process:
        try:
            def owns_ports():
                if process.poll() is not None:
                    detail = (base / "independent.log").read_bytes()[-1500:].decode(errors="replace")
                    raise RuntimeError(f"independent release exited {process.returncode} {detail}")
                for port in ports:
                    result = subprocess.run(["/usr/sbin/lsof", "-a", "-tiTCP:" + str(port), "-sTCP:LISTEN"],
                                            text=True, capture_output=True)
                    if result.stdout.strip() != str(process.pid):
                        return False
                return True
            ready(owns_ports)
            value = record(module, ports, base, binary, None, True)
            assert value == b"retained"
            print(module, "client marker written by independent PID", process.pid, flush=True)
            return value
        finally:
            if process.poll() is None:
                process.send_signal(signal.SIGINT if module == "consul" else signal.SIGTERM)
                try:
                    process.wait(timeout=65)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(timeout=5)
                    raise


def verify(base, module, releases, relative_sqlite=False):
    home, run, env, bins, ports = live_fixture(base, module, SIZES[0], releases)
    binary = bins[0]
    cli = installed(run, "temporal-cli", releases)[0] if module == "temporal" else binary
    # The files describe private loopback listeners. No client record, data
    # file, selected release or bootstrapped namespace is pre-populated.
    root = run / "server" / module
    config = root / CONFIG[module][0]
    original = config.read_bytes()
    db_names = ["dev.db"] if module == "temporal-cli" else ["default.db", "visibility.db"]
    program_data = binary.parent / "data"
    if relative_sqlite:
        # Let a misplaced relative path actually open a second database.
        # Verify that restarting with a relative spelling reads the first one.
        program_data.mkdir()
    templates = {root / file for file in CONFIG[module][:2] if file}
    if module.startswith("temporal"):
        older = bins[1].parent.name
        templates.update(root / file.replace(binary.parent.name, older) for file in CONFIG[module][:2])
        if module == "temporal":
            templates.update(root / ("config/temporal-ui.yaml" + suffix) for suffix in ["", ".default"])
    elif module == "rnacos":
        templates.add(root / "rnacos.conf")
    assert {p for p in root.rglob("*") if p.is_file()} == templates
    start, stop = ("service-" + action + "-" + key(binary) for action in ("start", "stop"))
    external = module in {"consul", "etcd"}
    first = None
    pids = []
    for index in range(2):
        if index and relative_sqlite:
            for name in db_names:
                path = root / "data" / name
                assert path.stat().st_size and bytes(path) in original
                original = original.replace(bytes(path), bytes(Path("data") / name))
            config.write_bytes(original)
        with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
            step(press("nav-" + module) + press("tab-service") + wait(start)
                 + f'await app.waitUntil(()=>app.enabled("id:{start}"))\n' + press(start)
                 + wait(stop, 60000) + f'await app.waitUntil(()=>app.enabled("id:{stop}"),{{timeout:20000}})\n'
                 + f'expect(app.accessibility("id:select-{key(binary)}")?.selected).toBe(true)\n')
            pid = checked_owner(run, module, binary, ports)
            if relative_sqlite:
                cwd = subprocess.check_output(
                    ["/usr/sbin/lsof", "-a", "-p", str(pid), "-d", "cwd", "-Fn"], text=True)
                expected = root if index else binary.parent
                assert "n" + str(expected) in cwd.splitlines(), (expected, cwd)
                assert not list(program_data.iterdir())
                print(module, "database working directory", expected, flush=True)
            assert pid not in pids
            pids.append(pid)
            if index or not external:
                value = record(module, ports, base, binary, cli, index == 0)
                assert value and (value == b"retained" or module.startswith("temporal"))
                if index:
                    assert value == first
                else:
                    first = value
            assert checked_owner(run, module, binary, ports) == pid
            if index:
                step(press(stop) + wait(start, 65000))
            assert config.read_bytes() == original
            prefs = json.loads((home / "user.json").read_text())["server"]
            assert prefs[module]["current"]["bin"] == str(binary)
            if module == "temporal":
                assert not prefs.get("temporal-cli", {}).get("current", {}).get("bin")
                assert not (run / "server/pid/temporal-cli.pid").exists()
            if not index:
                step('app.onDialog(()=>"Confirm")\n' + press("sidebar-exit"), expect_exit=True)
            stopped(run, module, pid, ports)
            if index and relative_sqlite:
                assert not list(program_data.iterdir())
                before = {name: (root / "data" / name).stat() for name in db_names}
                step(press("tab-versions") + press("package-" + binary.parent.name)
                     + wait("version-delete-reveal") + press("version-delete-force") + wait("version-delete-input")
                     + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
                     + 'await app.waitUntil(()=>app.enabled("id:version-delete-confirm"))\n'
                     + press("version-delete-confirm")
                     + f'await app.waitUntil(()=>app.accessibility("id:package-{binary.parent.name}")?.label?.startsWith("Install "),{{timeout:15000}})\n')
                assert not binary.parent.exists() and config.read_bytes() == original
                for name, info in before.items():
                    after = (root / "data" / name).stat()
                    assert (after.st_ino, after.st_size, after.st_mtime_ns) == (info.st_ino, info.st_size, info.st_mtime_ns)
                print(module, "relative databases preserved across removal", db_names, flush=True)
        if not index and external:
            first = external_record(module, ports, base, binary, config)
    print(module, binary.parent.name, "app exit and reopen", *pids, ports,
          "same first workflow event" if module.startswith("temporal") else "retained", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--releases", type=Path, required=True)
    parser.add_argument("--module", action="append", choices=PROFILES)
    parser.add_argument("--relative-sqlite", action="store_true",
                        help="Reopen the Temporal databases through relative paths, then remove the binary")
    args = parser.parse_args()
    temporal = ("temporal", "temporal-cli")
    for name in args.module or (temporal if args.relative_sqlite else PROFILES):
        if args.relative_sqlite and name not in temporal:
            parser.error("--relative-sqlite requires Temporal or Temporal CLI")
        with TemporaryDirectory(prefix="flyenv-profile-") as temp:
            verify(Path(temp).resolve(), name, args.releases.resolve(strict=True), args.relative_sqlite)
