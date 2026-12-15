"""Exercise an official macOS RoadRunner runtime in isolated AppKit windows."""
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

def verify(base, binary, shots, archive):
    home = base / "app"
    owner = home / "roadrunner"
    (owner / "cache").mkdir(parents=True)
    (owner / "initialized").touch()
    (owner / "cache/versions-mac-arm64.json").write_text(json.dumps(["2025.1.15", "2025.1.14", "2025.1.13"]))
    if archive:
        shutil.copyfile(archive, owner / "cache/rr-2025.1.15.tar.gz")
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    prefs = json.loads(visibility.read_text())
    prefs["showItem"].update({"node": False, "roadrunner": True})
    visibility.write_text(json.dumps(prefs))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base))
    folder = base / "Local API"
    folder.mkdir()
    (folder / "index.html").write_text("private-fileserver")
    config = folder / ".rr.yaml"
    runtime = base / "runtime"
    runtime.mkdir()
    bin_path = runtime / "rr"
    shutil.copy2(binary, bin_path)
    (owner / "preferences.json").write_text(json.dumps({"dirs": [str(runtime)], "notes": {}, "selected": ""}))
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]

    def capture(state):
        return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(shots / (locale + "-" + state + ".png")))})\n'

    for locale, width, theme in [("en", 1200, "light"), ("zh-CN", 900, "dark")]:
        (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff")))
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(f'await app.setViewport({width},800)\n' + press("nav-roadrunner") + wait("project-add")
                 + label("RoadRunner Project" if locale == "en" else "RoadRunner 项目")
                 + capture("projects") + press("tab-service") + wait("select-" + quote(str(bin_path), safe=""))
                 + capture("service") + press("tab-versions") + wait("copy-package-2025.1.15")
                 + 'expect(app.count("id:tab-brew")).toBe(0)\nexpect(app.count("id:tab-port")).toBe(0)\n'
                 + capture("static") + press("tab-projects"))
            if locale == "en":
                option = "2025.1.15-" + str(bin_path)
                step(press("project-add") + wait("project-script") + capture("add")
                     + field("project-directory", folder) + field("project-comment", "Local API")
                     + press("project-runtime") + label(option) + f'await app.press({json.dumps("text:" + option)})\n'
                     + wait("project-secondary-runtime") + capture("worker")
                     + press("project-preset-laravel-octane") + wait("project-secondary-runtime")
                     + 'await app.waitUntil(()=>!app.count("id:project-script"))\n' + capture("octane")
                     + press("project-preset-custom") + capture("custom")
                     + press("project-preset-existing") + wait("project-script") + capture("existing")
                     + press("project-preset-fileserver") + field("project-port", port)
                     + 'await app.scroll("id:project-editor-fields",360)\n' + capture("fileserver")
                     + press("project-config-create") + 'await app.wait(500)\n')
                assert f"address: 127.0.0.1:{port}" in config.read_text()
                step(press("project-save") + label("Local API"))
            rows = json.loads((owner / "projects.json").read_text())
            assert len(rows) == 1
            row = rows[0]
            assert row["launchPreset"] == "fileserver" and row["runCommand"] == "rr serve -c .rr.yaml -w .", row
            assert row["binBin"] == str(bin_path) and row["binVersion"] == "2025.1.15"
            assert row["configPath"][0]["path"] == str(config)
            assert "launchRevision" not in row
            key = "project-run-" + row["id"]
            start, stop = ("Start", "Stop") if locale == "en" else ("启动", "停止")
            step(action(key, start) + press(key) + action(key, stop) + capture("running"))
            serve(port)
            if locale == "en":
                with socket.socket() as sock:
                    sock.bind(("127.0.0.1", 0))
                    other = sock.getsockname()[1]
                step(press("project-edit-" + row["id"]) + wait("project-script") + capture("edit")
                     + field("project-port", other) + press("project-save")
                     + 'await app.waitUntil(()=>!app.count("id:project-save"),{timeout:30000})\n'
                     + action(key, stop))
                serve(other)
                ui["closed"](port)
                port = other
                assert f"address: 127.0.0.1:{port}" in config.read_text()
            step(press(key) + action(key, start))
            ui["closed"](port)
            if locale == "en":
                step(press("project-edit-" + row["id"]) + wait("project-script") + 'await app.wait(400)\n')
                external = config.read_text() + "# external change\n"
                config.write_text(external)
                step(press("project-save") + wait("project-reload") + capture("revision-conflict"))
                assert config.read_text() == external
                step('app.onDialog(()=>"Confirm")\n' + press("project-reload") + 'await app.wait(400)\n'
                     + press("project-save") + 'await app.waitUntil(()=>!app.count("id:project-save"))\n')
                assert config.read_text() == external
                config.unlink()
                step(press("project-edit-" + row["id"]) + wait("project-script") + 'await app.wait(300)\n'
                     + press("project-save") + 'await app.waitUntil(()=>!app.count("id:project-save"))\n')
                assert f"address: 127.0.0.1:{port}" in config.read_text()
                if archive:
                    package = "package-2025.1.15"
                    folder_rr = owner / "packages/rr-2025.1.15"
                    install = action(package, "Install RoadRunner-2025.1.15")
                    uninstall = action(package, "Uninstall RoadRunner-2025.1.15")
                    step(press("tab-versions") + install + press(package) + uninstall + capture("installed")
                         + press("tab-service") + wait("select-poc-2025.1.15") + capture("managed"))
                    assert (folder_rr / "rr").is_file()
                    step(press("tab-versions") + uninstall + press(package) + wait("version-delete-force")
                         + capture("removal") + press("version-delete-cancel") + uninstall)
                    assert (folder_rr / "rr").is_file()
                    step(press(package) + press("version-delete-force") + wait("version-delete-input")
                         + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
                         + press("version-delete-confirm") + install)
                    assert not folder_rr.exists() and bin_path.is_file()
            else:
                step(press("project-edit-" + row["id"]) + wait("project-script") + capture("edit")
                     + 'await app.scroll("id:project-editor-fields",1600)\n' + capture("lower") + press("project-cancel"))
    print("PASS RoadRunner presets, create, HTTP, running port switch, stop, config recovery and reopen")


def serve(port):
    from http.client import HTTPConnection, HTTPException
    import time
    for attempt in range(100):
        client = HTTPConnection("127.0.0.1", port, timeout=1)
        try:
            client.request("GET", "/index.html")
            response = client.getresponse()
            assert response.status == 200 and response.read() == b"private-fileserver"
            return
        except (OSError, HTTPException):
            if attempt == 99:
                raise
            time.sleep(0.1)
        finally:
            client.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path, help="Official arm64 2025.1.15 rr")
    parser.add_argument("--archive", type=Path, help="Optional official 2025.1.15 arm64 tar.gz")
    parser.add_argument("--screenshots-dir", required=True, type=Path)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-roadrunner-appkit-") as directory:
        verify(Path(directory).resolve(), args.binary.resolve(strict=True), args.screenshots_dir.resolve(), args.archive)
