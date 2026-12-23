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
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    config = home / "nginx/common/conf/nginx.conf"
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    sample = (root / "crates/modules/nginx/src/nginx.conf").read_text()
    template = (root / "crates/modules/nginx/src/macos/nginx.conf").read_text()
    draft = "# UI verification\n" + sample.replace(":18088", f":{port}")
    env = dict(os.environ, FLYENV_POC_HOME=str(home))
    run_steps((evidence / "common-fields.steps").read_text(), env, "Nginx common configuration")
    assert config.read_text() == template.replace("keepalive_timeout 120;", "keepalive_timeout 137;"), (
        "Editing one common field must save exactly that directive"
    )
    print("Verified the common field and all surrounding file contents on disk.", flush=True)
    run_steps('''await app.press("id:tab-config")
await app.waitFor("id:common-keepalive_timeout")
expect(app.value("id:common-keepalive_timeout")).toBe("137")
await app.press("id:config-default")
await app.waitUntil(() => app.value("id:common-keepalive_timeout") === "120")
await app.press("id:config-save")
await app.waitUntil(() => app.texts().some(v => v.startsWith("Saved")))
await app.press("id:notice-close")
await app.press("id:tab-code")
await app.waitFor("id:nginx-config-editor")
await app.waitFor("id:config-overview")''', env, "restore common view and save the default template")
    assert config.read_text() == template, "Default template was not persisted"
    if args.common_fields_only:
        # Values visible in the supplied Common screenshot, isolated from application defaults.
        fixture = sample.replace("    keepalive_timeout 60;", "\n".join([
            "    keepalive_timeout 600;", "    gzip on;", "    client_max_body_size 500m;",
            "    server_names_hash_bucket_size 128;", "    server_names_hash_max_size 512;",
        ]))
        config.write_text(fixture)
        run_steps('''await app.setViewport(1519, 934)
await app.press("id:tab-config")
await app.press("id:tab-common")
await app.waitUntil(() => app.value("id:common-keepalive_timeout") === "600")
expect(app.value("id:common-client_max_body_size")).toBe("500m")
expect(app.enabled("id:common-gzip_min_length")).toBe(false)
await app.screenshot("docs/screenshots/v1-common-wide.png")
await app.setViewport(860, 640)
await app.screenshot("docs/screenshots/v1-common-narrow.png")
await app.setViewport(1519, 934)
await app.press("id:nav-settings")
await app.press("id:settings-theme")
await app.press("text:Dark Theme")
await app.press("id:settings-language")
await app.press("text:简体中文")
await app.press("id:nav-nginx")
await app.press("id:tab-config")
await app.waitFor("id:common-keepalive_timeout")
await app.screenshot("docs/screenshots/v1-common-dark-zh.png")''', env, "compare common configuration with a shared data fixture")
        assert config.read_text() == fixture, "Appearance and viewport changes modified the file"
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
        assert saved == {
            "locale": "zh-CN", "theme": "dark", "accent": "#07855c",
            "editorConfig": {"theme": "vs-dark", "fontSize": 16, "lineHeight": 2},
        }, saved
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
await app.waitUntil(() => app.enabled("id:service-refresh"))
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
