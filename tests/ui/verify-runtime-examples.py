"""Run local FlyEnv example projects through RoadRunner and Swoole CLI.

The source checkout's ignored test/ directories must include the sample
projects and the worker's Composer vendor directory. Only copies are run.
"""
import argparse
import hashlib
from http.client import HTTPConnection, HTTPException
import json
import os
from pathlib import Path
import runpy
import shutil
import socket
import tempfile
import time
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

ui = runpy.run_path(str(Path(__file__).with_name("verify-bun-deno.py")))
press, wait, field, label, action, closed = (ui[k] for k in ("press", "wait", "field", "label", "action", "closed"))


def get(port, path):
    deadline = time.monotonic() + 15
    while True:
        client = HTTPConnection("127.0.0.1", port, timeout=1)
        try:
            client.request("GET", path)
            response = client.getresponse()
            body = response.read()
            assert response.status == 200, (path, response.status)
            print(port, path, response.status, body.decode().strip(), flush=True)
            return body
        except (HTTPException, OSError):
            if time.monotonic() >= deadline:
                raise
            time.sleep(.1)
        finally:
            client.close()


def project_copy(samples, base, name):
    source = samples / name
    assert not any(p.is_symlink() for p in source.rglob("*"))
    result = shutil.copytree(source, base / name, ignore=shutil.ignore_patterns(".flyenv", ".git", ".DS_Store"))
    for file in (".rr.yaml", "worker.php", "public/health.json", "server.php", "composer.lock"):
        if (result / file).is_file():
            print(name, file, hashlib.sha256((result / file).read_bytes()).hexdigest(), flush=True)
    return result


def verify(base, args):
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    visible = home / "module-visibility.json"
    prefs = json.loads(visible.read_text())
    prefs["showItem"].update({"node": False, "roadrunner": True, "swoole-cli": True})
    visible.write_text(json.dumps(prefs))
    (home / "settings.json").write_text(json.dumps(dict(locale="en", theme="light", accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base),
               PHPRC=os.devnull, PHP_INI_SCAN_DIR=str(base / "no-ini"))
    # The CLI is used solely by the sample worker. No PHP module or manager
    # participates in saving or starting the project.
    launchers = base / "worker-tools"
    launchers.mkdir()
    (launchers / "php").symlink_to(args.php.resolve(strict=True))
    env["PATH"] = str(launchers) + os.pathsep + env["PATH"]
    for module, source, filename in [("roadrunner", args.rr, "rr"), ("swoole-cli", args.swoole, "swoole-cli")]:
        slot = home / module
        runtime = base / "versions" / module
        runtime.mkdir(parents=True)
        shutil.copy2(source, runtime / filename)
        slot.mkdir()
        (slot / "initialized").touch()
        (slot / "preferences.json").write_text(json.dumps(dict(dirs=[str(runtime)], notes={}, selected="")))

    cases = [
        ("roadrunner", "roadrunner", "fileserver", "rr", "2025.1.15", 3000),
        ("roadrunner", "roadrunner-php", "php-worker", "rr", "2025.1.15", 3001),
        ("swoole-cli", "swoole-cli-native", "native", "swoole-cli", "5.1.8", 3000),
    ]
    with live_window("App.tsx", home, env=env, startup_timeout=1500) as step:
        for module, name, preset, filename, version, port in cases:
            with socket.socket() as check:
                check.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
                check.bind(("127.0.0.1", port))
            folder = project_copy(args.samples, base, name)
            binary = base / "versions" / module / filename
            if preset == "php-worker":
                assert (folder / "vendor/autoload.php").is_file()
            option = "text:" + version + "-" + str(binary)
            step(press("nav-" + module) + wait("project-add") + press("tab-service")
                 + wait("select-" + quote(str(binary), safe="")) + press("tab-projects")
                 + press("project-add") + wait("project-script")
                 + field("project-directory", folder) + field("project-comment", "Example " + preset)
                 + press("project-runtime") + f'await app.waitFor({json.dumps(option)})\n'
                 + f'await app.press({json.dumps(option)})\n' + press("project-preset-" + preset)
                 + field("project-port", port) + press("project-save") + label("Example " + preset))
            rows = json.loads((home / module / "projects.json").read_text())
            row, = [r for r in rows if r["path"] == str(folder)]
            assert row["launchPreset"] == preset and row["projectPort"] == port, row
            assert row["binBin"] == str(binary) and row["binVersion"] == version
            if module == "roadrunner":
                config = (folder / ".rr.yaml").read_text()
                assert f"address: 127.0.0.1:{port}" in config
                assert row["runCommand"] == "rr serve -c .rr.yaml -w ."
                if preset == "php-worker":
                    assert all(part in config for part in (
                        "php -d display_startup_errors=0 -d display_errors=stderr worker.php",
                        "relay: pipes", "num_workers: 2", "max_jobs: 64"))
            else:
                assert row["runCommand"] == f"swoole-cli server.php {port}"
            key = "project-run-" + row["id"]
            step(action(key, "Start") + press(key) + action(key, "Stop"))
            if preset == "fileserver":
                assert json.loads(get(port, "/health.json")) == {"service": "roadrunner-test", "status": "ok"}
            elif preset == "php-worker":
                assert get(port, "/health") == b"ok"
                result = json.loads(get(port, "/json"))
                assert result.pop("time")
                assert result == dict(service="roadrunner-php-test", status="ok", method="GET", path="/json")
            else:
                assert json.loads(get(port, "/health")) == {"ok": True, "runtime": "swoole-cli"}
            if args.screenshots_dir:
                path = args.screenshots_dir.resolve() / (name + ".png")
                path.parent.mkdir(exist_ok=True, parents=True)
                step(f'await app.screenshot({json.dumps(str(path))})')
            step(press(key) + action(key, "Start"))
            closed(port)
            print(name, port, "stopped", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--samples", required=True, type=Path)
    parser.add_argument("--php", required=True, type=Path)
    parser.add_argument("--rr", required=True, type=Path)
    parser.add_argument("--swoole", required=True, type=Path)
    parser.add_argument("--screenshots-dir", type=Path)
    options = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="flyenv-rr-swoole-", dir="/private/tmp") as directory:
        verify(Path(directory), options)
