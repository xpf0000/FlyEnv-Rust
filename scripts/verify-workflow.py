"""Run the native macOS workflow and verify its effects in an independent data directory."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import threading
from urllib.request import urlopen

root = Path(__file__).resolve().parents[1]
evidence = root / "docs/evidence"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, default=Path("docs/screenshots"))
parser.add_argument("--common-fields-only", action="store_true", help="Exercise configuration editing offline")
args = parser.parse_args()
screens = root / args.screenshots_dir
screens.mkdir(parents=True, exist_ok=True)


def run_steps(lines, env, title):
    # An explicit suite deadline is needed for actual catalog and release downloads.
    suite = (
        'import { expect, open, test } from "nsh/test"\n'
        + f'test({json.dumps(title)}, async () => {{\n'
        + 'const app = await open("./App.tsx", { width: 1519, height: 934, platform: "macos" })\n'
        + lines.replace('"docs/screenshots/', json.dumps(str(screens) + "/")[:-1]) + '\n}, 180000)\n'
    )
    with tempfile.NamedTemporaryFile(mode="w", prefix="VerifyWorkflow", suffix=".test.tsx",
                                     dir=root) as entry:
        entry.write(suite)
        entry.flush()
        subprocess.run(["nsh", "test", "--target", "macos", Path(entry.name).name],
                       cwd=root, env=env, check=True)


with tempfile.TemporaryDirectory(prefix="flyenv-ui-") as directory:
    home = Path(directory)
    config = home / "nginx/common/conf/nginx.conf"
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    template = (root / "crates/modules/nginx/src/nginx.conf").read_text()
    draft = "# UI verification\n" + template.replace(":18088", f":{port}")
    env = dict(os.environ, FLYENV_POC_HOME=str(home))
    run_steps((evidence / "common-fields.steps").read_text(), env, "Nginx common configuration")
    assert config.read_text() == template.replace("keepalive_timeout 60;", "keepalive_timeout 137;"), (
        "Editing one common field must save exactly that directive"
    )
    print("Verified the common field and all surrounding file contents on disk.", flush=True)
    if args.common_fields_only:
        raise SystemExit(0)
    received = threading.Event()
    done = threading.Event()

    def visit():
        while not done.wait(0.15):
            try:
                with urlopen(f"http://127.0.0.1:{port}/flyenv-ui-proof", timeout=1) as resp:
                    if resp.status == 200 and resp.read() == b"FlyEnv Native PoC\n":
                        received.set()
                        return
            except OSError:
                pass

    client = threading.Thread(target=visit, daemon=True)
    client.start()
    try:
        lines = (evidence / "workflow.steps").read_text().replace("UI_CONFIG_TEXT", json.dumps(draft))
        print(f"Starting AppKit workflow in empty data directory {home}", flush=True)
        run_steps(lines, env, "download, configure, serve HTTP, inspect logs, switch appearance")
        assert received.is_set(), "No HTTP response from the isolated Nginx"
        assert draft == config.read_text(), "Saved Nginx configuration differs from editor input"
        assert "/flyenv-ui-proof" in (home / "nginx/common/logs/access.log").read_text()
        saved = json.loads((home / "settings.json").read_text())
        assert saved == {"locale": "zh-CN", "theme": "dark", "accent": "#07855c"}, saved
        print("Verified HTTP 200 and body, saved configuration, access log and preference JSON.", flush=True)
        selected = json.loads((home / "nginx-preferences.json").read_text())["selected"]
        assert Path(selected).is_file() and Path(selected).is_relative_to(home.resolve())
        run_steps('''await app.waitFor("id:details-poc-1.28.0")
await app.press("id:details-poc-1.28.0")
await app.waitFor("text:PoC")
await app.type("label:备注", "A8 installed remark")
await app.press("text:保存")
await app.waitFor("text:A8 installed remark")
await app.press("id:service-refresh")
await app.waitFor("id:select-poc-1.28.0")
await app.press("id:nav-settings")
await app.waitFor("text:暗色")
await app.waitFor("text:简体中文")
await app.screenshot("docs/screenshots/poc-relaunch-zh.png")''',
                  env, "relaunch, inspect source, save remark and refresh")
        profile = json.loads((home / "nginx-preferences.json").read_text())
        assert profile["selected"] == selected
        assert profile["notes"][selected] == "A8 installed remark"
        print("Verified persisted selection and remark, package source, Chinese and dark mode.", flush=True)
    finally:
        done.set()
        client.join()
