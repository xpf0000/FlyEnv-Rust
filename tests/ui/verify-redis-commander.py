"""Check the Commander action in a normal macOS app with an isolated Redis instance."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--redis", type=Path, required=True)
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()
binary = args.redis.resolve(strict=True)
major = subprocess.check_output([binary, "-v"], text=True).split("v=")[1].split(".")[0]
suffix = quote(str(binary), safe="")
if args.screenshots_dir:
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)

with tempfile.TemporaryDirectory(prefix="flyenv-commander-ui-") as temp:
    root = Path(temp).resolve()
    data = root / "data"
    data.mkdir()
    (data / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    env = application_environment(root, root / "fnm", root / "nvm")
    env["PATH"] = os.pathsep.join([str(binary.parent), env["PATH"]])
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    with live_window("App.tsx", data, env=env) as steps:
        steps('await app.waitFor("id:nav-nginx")\nawait app.scroll("id:nav-nginx",1800)\n'
              'await app.press("id:nav-redis")\nawait app.waitFor("id:redis-tabs")\n'
              'await app.press("id:tab-service")\n'
              + f'await app.waitFor("id:select-{suffix}")\nawait app.press("id:select-{suffix}")\n'
              + 'expect(app.count("id:redis-commander-open")).toBe(0)\n'
              'await app.press("id:tab-config")\nawait app.waitFor("id:redis-config-editor")\n'
              'await app.press("id:tab-common")\nawait app.waitFor("id:common-port")\n'
              'await app.type("id:common-port","9")\nawait app.clear("id:common-port")\n'
              + f'await app.type("id:common-port","{port}")\n'
              + 'await app.press("id:config-save")\nawait app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")))\n'
              'await app.press("id:notice-close")\nawait app.press("id:tab-service")\n'
              + f'await app.press("id:service-start-{suffix}")\nawait app.waitFor("id:redis-commander-open")')
        assert f"port {port}\n" in (data / "redis" / f"redis-{major}.conf").read_text()
        assert subprocess.check_output(["redis-cli", "-h", "127.0.0.1", "-p", str(port), "PING"], text=True).strip() == "PONG"
        steps('await app.press("id:redis-commander-open")\n'
              'await app.waitUntil(()=>app.texts().some(s=>s.includes("Select an installed version in NodeJS")),{timeout:20000})\n'
              'expect(app.enabled("id:redis-commander-open")).toBe(true)\n'
              + ('await app.screenshot('+json.dumps(str((args.screenshots_dir/"redis-commander-selection.png").resolve()))+')\n' if args.screenshots_dir else '')
              + 'await app.press("id:notice-close")\n'
              + f'await app.press("id:service-stop-{suffix}")\nawait app.waitFor("id:service-start-{suffix}")\n'
              + 'expect(app.count("id:redis-commander-open")).toBe(0)')
    with socket.socket() as probe:
        assert probe.connect_ex(("127.0.0.1", port)) != 0
    print("Verified running-only native toolbar, actual RESP, missing Node, button recovery, Redis exit")
