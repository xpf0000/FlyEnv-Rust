"""Exercise an official macOS Swoole CLI runtime in isolated AppKit windows."""
import argparse
import json
from pathlib import Path
import runpy
import shutil
import socket
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

ui = runpy.run_path(str(Path(__file__).with_name("verify-bun-deno.py")))
press, wait, field, label, action = (ui[k] for k in ("press", "wait", "field", "label", "action"))
SERVER = """<?php
$server = new Swoole\\Http\\Server('127.0.0.1', (int)$argv[1], SWOOLE_BASE);
$server->set(['worker_num' => 1]);
$server->on('request', function ($req, $res) {
    $res->end(json_encode([swoole_version(), getcwd(), getenv("PHPRC"), getenv("SSL_CERT_FILE"), getenv("CURL_CA_BUNDLE")]));
});
$server->start();
"""


def verify(base, binary, shots):
    home = base / "app"
    owner = home / "swoole-cli"
    (owner / "cache").mkdir(parents=True)
    (owner / "initialized").touch()
    (owner / "cache/versions-mac-arm64.json").write_text(json.dumps(["6.2.5", "6.1.7", "5.1.8"]))
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    prefs = json.loads(visibility.read_text())
    prefs["showItem"].update({"node": False, "swoole-cli": True})
    visibility.write_text(json.dumps(prefs))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base))
    folder = base / "Local API"
    folder.mkdir()
    (folder / "server.php").write_text(SERVER)
    runtime = base / "runtime"
    runtime.mkdir()
    bin_path = runtime / "swoole-cli"
    shutil.copy2(binary, bin_path)
    (runtime / "php.ini").write_text("date.timezone=UTC\n")
    (runtime / "cacert.pem").touch()
    (owner / "preferences.json").write_text(json.dumps({"dirs": [str(runtime)], "notes": {}, "selected": ""}))
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]

    def capture(state):
        return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(shots / (locale + "-" + state + ".png")))})\n'

    for locale, width, theme in [("en", 1200, "light"), ("zh-CN", 900, "dark")]:
        (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff")))
        if locale == "zh-CN":
            # Exercise the previous Vue data keys and a stale generated command on cold reentry.
            legacy = json.loads((owner / "projects.json").read_text())
            legacy[0]["swooleCliPreset"] = legacy[0].pop("launchPreset")
            legacy[0]["swooleCliScriptPath"] = legacy[0].pop("launchScript")
            legacy[0]["runCommand"] = "swoole-cli stale.php 3000"
            (owner / "projects.json").write_text(json.dumps(legacy))
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(f'await app.setViewport({width},800)\n' + press("nav-swoole-cli") + wait("project-add")
                 + label("Swoole CLI Project" if locale == "en" else "Swoole CLI 项目")
                 + capture("projects") + press("tab-service") + wait("select-" + quote(str(bin_path), safe=""))
                 + capture("service") + press("tab-versions") + wait("copy-package-5.1.8")
                 + 'expect(app.count("id:tab-brew")).toBe(0)\nexpect(app.count("id:tab-port")).toBe(0)\n'
                 + capture("static") + press("tab-projects"))
            if locale == "en":
                option = "5.1.8-" + str(bin_path)
                step(press("project-add") + wait("project-script") + capture("add")
                     + field("project-directory", folder) + field("project-comment", "Local API")
                     + press("project-runtime") + label(option) + f'await app.press({json.dumps("text:" + option)})\n'
                     + press("project-preset-hyperf") + 'await app.waitUntil(()=>!app.count("id:project-script"))\n'
                     + press("project-preset-native") + wait("project-script")
                     + field("project-port", port) + capture("add-filled")
                     + 'await app.scroll("id:project-editor-fields",1600)\n' + press("project-env-mode-specify")
                     + field("project-env", "APP_ENV=development")
                     + press("project-save") + label("Local API"))
            rows = json.loads((owner / "projects.json").read_text())
            assert len(rows) == 1
            row = rows[0]
            if locale == "en":
                assert row["launchPreset"] == "native" and row["runCommand"] == f"swoole-cli server.php {port}", row
            else:
                assert row["swooleCliPreset"] == "native" and row["runCommand"] == "swoole-cli stale.php 3000", row
            assert row["binBin"] == str(bin_path) and row["binVersion"] == "5.1.8"
            assert row["configPath"][0]["path"] == str(folder / "server.php")
            key = "project-run-" + row["id"]
            start, stop = ("Start", "Stop") if locale == "en" else ("启动", "停止")
            step(action(key, start) + press(key) + action(key, stop) + capture("running"))
            cert = str(runtime / "cacert.pem")
            assert ui["ready"](port) == ["5.1.8", str(folder), str(runtime), cert, cert]
            step(press(key) + action(key, start))
            ui["closed"](port)
            step(press("project-edit-" + row["id"]) + wait("project-script") + capture("edit")
                     + 'await app.scroll("id:project-editor-fields",1600)\n' + capture("lower") + press("project-cancel"))
            if locale == "zh-CN":
                assert json.loads((owner / "projects.json").read_text()) == legacy
    print("PASS Swoole CLI native preset, static catalog, config, HTTP, runtime environment, stop and reopen")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path, help="Official arm64 5.1.8 swoole-cli")
    parser.add_argument("--screenshots-dir", required=True, type=Path)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-swoole-appkit-") as directory:
        verify(Path(directory).resolve(), args.binary.resolve(strict=True), args.screenshots_dir.resolve())
