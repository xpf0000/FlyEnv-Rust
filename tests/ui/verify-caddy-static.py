"""Cold Caddy Static transfer and receipt-bound deletion through App.tsx."""
import argparse
import hashlib
import json
from pathlib import Path
import tempfile
import platform
import socket
import time

from native_window import live_window
from node_window import application_environment, show_node_navigation
from migration_probes import download_frames, top_error

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--version", default="2.11.9")
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--failure-toast", action="store_true")
args = parser.parse_args()
shots = args.screenshots_dir.resolve()
shots.mkdir(parents=True, exist_ok=True)


def press(name):
    return f'await app.waitFor("id:{name}",{{timeout:30000}})\nawait app.press("id:{name}")\n'


def shot(name):
    return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(shots/(name+".png")))})\n'


with tempfile.TemporaryDirectory(prefix="flyenv-caddy-static-") as tmp:
    base = Path(tmp).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update(caddy=True, node=False)
    visibility.write_text(json.dumps(flags))
    env = application_environment(base, base / "fnm", base / "nvm")
    package = home / "caddy/packages" / ("caddy-" + args.version)
    receipt = package / ".flyenv-install.json"
    cache = home / "caddy/cache" / (package.name + ".tar.gz")
    if args.failure_toast:
        # Keep the catalog available, then fail the actual HTTPS request in this window only.
        arch = "arm64" if platform.machine() == "arm64" else "amd64"
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            proxy = f"http://127.0.0.1:{sock.getsockname()[1]}"
        env.update(HTTPS_PROXY=proxy, https_proxy=proxy, NO_PROXY="localhost,127.0.0.1", no_proxy="localhost,127.0.0.1")
    button = "package-" + args.version
    with live_window("App.tsx", home, env=env, startup_timeout=300,
                     reject_log=("rebuilt App.tsx", "connected, build 2", "hot reload", "Rust code changed")) as step:
        try:
            if args.failure_toast:
                step(press("nav-caddy") + press("tab-service"))
                cache.parent.mkdir(parents=True, exist_ok=True)
                (cache.parent / f"versions-mac-{arch}.json").write_text(json.dumps([args.version]))
                step(press("tab-versions") + press("tab-static") + press(button)
                     + top_error(args.version, window_width=1200) + shot("download-error")
                     + 'expect(app.texts().includes("Retry")).toBe(true)\n'
                     + press("message-close") + press("tab-service") + press("tab-versions")
                     + 'await app.wait(600)\nexpect(app.count("id:message-error")).toBe(0)\n'
                     + press(button) + press("tab-service") + top_error(args.version, window_width=1200)
                     + 'await app.hover("id:message-error")\nawait app.hover("id:nav-caddy")\n'
                     + 'await app.wait(6200)\nexpect(app.count("id:message-error")).toBe(0)\n'
                     + 'expect(app.count("id:notice-close")).toBe(0)\n')
                assert not package.exists()
                print("One global error per attempt, Retry, cross-tab expiry, no publication")
                raise SystemExit(0)
            step(press("nav-caddy") + press("tab-versions") + press("tab-static") +
                 f'await app.waitFor("id:{button}",{{timeout:35000}})\n' + shot("catalog"))
            step(press(button) + 'await app.waitUntil(()=>app.texts().includes("Downloading 0 B"))\n'
                 + press("tab-service") + press("tab-versions") + press(button)
                 + 'await app.waitUntil(()=>app.texts().includes("Cancelled"),{timeout:15000})\n' + shot("cancelled"))
            assert not package.exists()
            print("cancelled across tabs, no publication", flush=True)
            step(press(button) + download_frames(shots, "Downloading"))
            deadline = time.monotonic() + 70
            while not receipt.exists() and time.monotonic() < deadline:
                time.sleep(.2)
            assert receipt.exists()
            digest = json.loads(receipt.read_text())["sha256"]
            assert hashlib.sha256(cache.read_bytes()).hexdigest() == digest
            print("published", args.version, digest, flush=True)
            step(shot("installed") + press(button) + press("version-delete-force") +
                 press("version-delete-back") + press("version-delete-cancel"))
            assert receipt.exists()
            config = home / "caddy/Caddyfile"
            assert not config.exists()
            config.write_bytes(b"# keep across uninstall\n")
            before = config.read_bytes()
            step(press(button) + press("version-delete-force") +
                 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n' +
                 press("version-delete-confirm") + shot("removed"))
            assert not package.exists() and config.read_bytes() == before
            print("cancel retained package, confirmation removed only package", flush=True)
        except Exception:
            step(shot("failure"))
            raise
