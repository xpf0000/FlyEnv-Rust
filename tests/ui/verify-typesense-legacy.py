"""Reopen a real unmarked index from the macOS FlyEnv layout, without importing it."""
import argparse
import json
from pathlib import Path
import runpy
import secrets
import signal
import socket
import subprocess
from tempfile import TemporaryDirectory
import time
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment

helpers = runpy.run_path(str(Path(__file__).with_name("verify-typesense.py")))
api, owner = helpers["api"], helpers["owner"]
search = "/collections/proof/documents/search?q=narwhal&query_by=title"


def seed(binary, config, log, data, port, peer, key, version):
    # Use the distribution directly as in the original host. The only writable
    # database, log, HOME and temporary files belong to the disposable profile.
    with subprocess.Popen([binary, "--config=" + str(config), "--log-dir=" + str(log)],
                          cwd=data.parent, env={"HOME": str(data.parent), "TMPDIR": str(data.parent),
                                                "PATH": "/usr/bin:/bin"},
                          stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) as process:
        try:
            until = time.monotonic() + 30
            while time.monotonic() < until and process.poll() is None:
                try:
                    if (owner(port) == owner(peer) == process.pid and
                            api(port, "/health")[1].get("ok") is True):
                        break
                except (OSError, ValueError):
                    pass
                time.sleep(.25)
            else:
                raise AssertionError("Private writer did not become ready")
            assert api(port, "/debug", key)[1]["version"] == version
            assert api(port, "/collections", key, {
                "name": "proof", "fields": [{"name": "title", "type": "string"}]})[0] == 201
            assert api(port, "/collections/proof/documents", key, {
                "id": "one", "title": "narwhal " + version})[0] == 201
        finally:
            if process.poll() is None:
                process.send_signal(signal.SIGINT)
                try:
                    process.wait(timeout=20)
                except subprocess.TimeoutExpired:
                    process.kill()
                    raise
    assert process.returncode == 0 and not owner(port) and not owner(peer)
    assert (data / "db/CURRENT").is_file() and (data / "meta/CURRENT").is_file()
    assert not (data / ".flyenv-release").exists()


def verify(base, binary, other, out, split):
    out.mkdir(parents=True, exist_ok=True)
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base), CARGO_NET_OFFLINE="true")
    for name in ("FLYENV_DATA_ROOT", "PORTABLE_EXECUTABLE_DIR"):
        env.pop(name, None)
    home = base / "Library/Application Support/PhpWebStudy"
    run = base / "Library/PhpWebStudy"
    home.mkdir(parents=True)
    server = run / "server/typesense"
    log = server / "log"
    log.mkdir(parents=True)
    config = server / "typesense-server.ini"
    versions = [binary.parent.name, other.parent.name]
    version = versions[0]
    assert set(versions) == {"30.2", "29.1"}
    entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
    show = {e["id"][7:]: False for e in entries if e["id"].startswith("module.")}
    show["typesense"] = True
    settings = {"setup": {"lang": "zh", "hosts": {"write": False}, "common": {"showItem": show},
                          "typesense": {"dirs": [str(p.parent) for p in (binary, other)]}},
                "server": {"typesense": {"current": {"bin": str(binary), "version": version,
                                                    "path": str(binary.parent)}}}}
    (home / "user.json").write_text(json.dumps(settings))
    with socket.socket() as a, socket.socket() as b:
        for s in (a, b):
            s.bind(("127.0.0.1", 0))
        port, peer = a.getsockname()[1], b.getsockname()[1]
    data = server / ("nested/custom index" if split else "data")
    data.mkdir(parents=True)
    key = secrets.token_hex(24)
    ini = (f"[server]\napi-key = {key}\ndata-dir = {data}\napi-port = {port}\npeering-port = {peer}\n"
           "thread-pool-size = 2\napi-address = 127.0.0.1\npeering-address = 127.0.0.1\n")
    config.write_text(ini)
    seed(binary, config, log, data, port, peer, key, version)
    side = data.with_name("customindex") if split else data

    def identity():
        if split:
            assert sorted(p.name for p in side.iterdir()) == ["state"]
            assert not (data / "state").exists()
        return (data.stat().st_ino, (data / "meta/IDENTITY").read_bytes(),
                side.stat().st_ino, (side / "state").stat().st_ino)

    lineage = identity()
    row = quote(str(binary), safe="")
    wrong = quote(str(other), safe="")
    start, stop = ("id:service-" + op + "-" + row for op in ("start", "stop"))
    for reopen in (False, True):
        with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=900) as steps:
            steps('await app.waitFor("id:nav-typesense")\nawait app.press("id:nav-typesense")\n'
                  f'await app.waitFor("{start}",{{timeout:20000}})\n'
                  f'await app.waitFor("id:service-version-{wrong}")\n'
                  f'await app.waitUntil(()=>app.accessibility("id:select-{row}")?.selected===true)\n')
            marker = data / ".flyenv-release"
            if split:
                # A second spelling would silently replay the original Raft state.
                # It must be rejected even on the marked, log-free second open.
                collision = data.with_name("cust omindex")
                collision.mkdir()
                steps(f'await app.press("{start}")\nawait app.waitFor("id:message-error")\n'
                      'expect(app.texts().some(v=>v.includes("verified release ownership"))).toBe(true)\n'
                      'await app.press("id:message-close")\n')
                assert not owner(port) and not owner(peer) and marker.exists() == reopen
                assert identity() == lineage
                collision.rmdir()
            if not reopen:
                assert not marker.exists()
                with socket.socket() as busy:
                    busy.bind(("127.0.0.1", port))
                    busy.listen()
                    steps(f'await app.press("{start}")\nawait app.waitFor("id:message-error")\n'
                          'expect(app.texts().some(v=>v.includes("Cannot bind"))).toBe(true)\n'
                          'await app.press("id:message-close")\n')
                assert not marker.exists() and not owner(peer)
            target = "id:switch-typesense" if reopen else start
            steps(f'await app.press("{target}")\n'
                  f'await app.waitUntil(()=>app.shows("{stop}")||app.shows("id:message-error"),{{timeout:45000}})\n'
                  'if(app.shows("id:message-error")) console.log(app.texts().filter(t=>t.includes("失败")))\n'
                  f'expect(app.shows("{stop}")).toBe(true)\n'
                  f'await app.waitUntil(()=>app.enabled("{stop}"))\n'
                  f'await app.screenshot({json.dumps(str(out / (version + ("-again" if reopen else "") + ".png")))})\n')
            assert owner(port) and owner(port) == owner(peer)
            assert api(port, "/debug", key)[1]["version"] == version
            assert api(port, search, key)[1]["hits"][0]["document"]["title"] == "narwhal " + version
            assert marker.read_text().strip() == version
            if split:
                # Substitute a structurally valid private directory while the
                # disposable writer is running. A fresh path check alone would
                # accept it. The running PID must survive both kinds of open.
                same = owner(port)
                parked = data.parent / "parked"
                side.rename(parked)
                side.mkdir()
                (parked / "state").rename(side / "state")
                try:
                    steps(f'await app.press("id:service-restart-{row}")\nawait app.waitFor("id:message-error")\n'
                          'expect(app.texts().some(v=>v.includes("verified release ownership"))).toBe(true)\n'
                          'await app.press("id:message-close")\n'
                          f'await app.waitUntil(()=>app.enabled("{stop}"))\n')
                    assert owner(port) == same == owner(peer)
                finally:
                    (side / "state").rename(parked / "state")
                    side.rmdir()
                    parked.rename(side)
                assert identity() == lineage and marker.read_text().strip() == version
                assert api(port, search, key)[1]["hits"][0]["document"]["title"] == "narwhal " + version
                print(version, "replaced state parent rejected before stop", flush=True)
            if not reopen:
                same = owner(port)
                steps(f'await app.press("id:service-start-{wrong}")\nawait app.waitFor("id:message-error")\n'
                      'expect(app.texts().some(v=>v.includes("separate data directory"))).toBe(true)\n'
                      'await app.press("id:message-close")\n')
                assert owner(port) == same and api(port, "/debug", key)[1]["version"] == version
                # A clear after the first good launch must not lock out a
                # subsequent config check or save-triggered restart.
                assert config.read_text() == ini
                (log / "typesense.log").write_text("")
                ini += "# Save and restart the same index\n"
                masked = ini.replace(key, "<stored-api-key>")
                steps('await app.press("id:tab-config")\nawait app.waitFor("id:typesense-config-editor")\n'
                      'await app.waitUntil(()=>app.enabled("id:config-save"))\n'
                      'await app.paste("id:typesense-config-editor",{text:" "})\n'
                      'await app.keyboard.press("mod+a")\n'
                      'await app.paste("id:typesense-config-editor",{text:' + json.dumps(masked) + '})\n'
                      'await app.keyboard.press("mod+s")\nawait app.waitFor("id:message-success")\n'
                      'await app.press("id:message-close")\nawait app.press("id:tab-service")\n')
                deadline = time.monotonic() + 45
                while time.monotonic() < deadline:
                    after = owner(port)
                    if after and after != same and after == owner(peer):
                        break
                    time.sleep(.2)
                else:
                    raise AssertionError("Saving did not restart the original index")
                steps(f'await app.waitFor("{stop}",{{timeout:20000}})\n'
                      f'await app.waitUntil(()=>app.enabled("{stop}"),{{timeout:20000}})\n')
                assert api(port, "/debug", key)[1]["version"] == version
                assert api(port, search, key)[1]["hits"][0]["document"]["title"] == "narwhal " + version
                assert marker.read_text().strip() == version
                print(version, "active save after log clear restarted and read the document", flush=True)
            steps(f'await app.press("{stop}")\nawait app.waitFor("{start}",{{timeout:20000}})\n'
                  f'await app.waitUntil(()=>app.enabled("{start}"),{{timeout:20000}})\n')
            assert marker.read_text().strip() == version
        assert not owner(port) and not owner(peer)
        if not reopen:
            (log / "typesense.log").write_text("")
        assert config.read_text() == ini
        assert identity() == lineage
        assert not (server / "typesense-server.ini.default").exists()
        print(version, "split" if split else "default", "sidebar" if reopen else "row",
              "original index and document verified", flush=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--server", nargs=2, type=Path, required=True)
    cli.add_argument("--screenshots-dir", type=Path, required=True)
    args = cli.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    bins = [path.resolve(strict=True) for path in args.server]
    for split in (True, False):
        out = args.screenshots_dir.resolve() / ("split" if split else "default")
        for i in range(2):
            with TemporaryDirectory(prefix="flyenv-profile-") as tmp:
                verify(Path(tmp).resolve(), bins[i], bins[1-i], out, split)
