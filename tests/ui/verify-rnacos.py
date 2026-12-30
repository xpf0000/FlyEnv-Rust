"""Exercise the macOS R-Nacos controls with a private 0.8.6 binary and loopback ports."""
import argparse
import hashlib
from contextlib import ExitStack
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--bin", type=Path, required=True)
parser.add_argument("--archive", type=Path, help="Official arm64 0.8.9 release, preloaded in the private cache")
parser.add_argument("--screenshots-dir", type=Path, required=True)
args = parser.parse_args()
shots = args.screenshots_dir.resolve()
shots.mkdir(parents=True, exist_ok=True)


def shot(name):
    return f'await app.screenshot({json.dumps(str(shots / ("rnacos-" + name + ".png")))})\n'


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:25000}})\n'


def press(name):
    return wait(name) + f'await app.press("id:{name}")\n'


def action(name, label):
    return (f'await app.waitUntil(()=>app.count("id:{name}")>0 && app.enabled("id:{name}") && '
            f'app.accessibility("id:{name}")?.label==="{label}",{{timeout:80000}})\n')


def copied(expected):
    deadline = time.monotonic() + 5
    while subprocess.check_output(["/usr/bin/pbpaste"], text=True) != expected:
        assert time.monotonic() < deadline, expected
        time.sleep(0.05)


def change(name, command, completed):
    steps('app.onDialog(()=>"Confirm")\n' + press(name) + wait("brew-task-terminal")
          + 'expect(app.dialogs().some(d=>Object.values(d).some(v=>typeof v==="string" && v.includes('
          + json.dumps(command) + ')))).toBe(true)\n'
          + 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:30000})\n'
          + press("brew-task-end") + completed)


def fetch(port, path, *extra):
    return subprocess.check_output(["/usr/bin/curl", "-q", "--noproxy", "*", "-fsS", "--max-time", "4",
                                    *extra, f"http://127.0.0.1:{port}{path}"], text=True)


with tempfile.TemporaryDirectory(prefix="rnacos-window-", dir="/tmp") as tmp:
    base = Path(tmp).resolve()
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    visible = home / "module-visibility.json"
    prefs = json.loads(visible.read_text())
    prefs["showItem"].update(rnacos=True, node=False, consul=False)
    visible.write_text(json.dumps(prefs))
    env = application_environment(base, base / "fnm", base / "nvm")
    managers = base / "managers"
    managers.mkdir()
    (managers / "isolated-test").touch()
    (managers / "Cellar").mkdir()
    (managers / "rnacos-tapped").touch()
    shutil.copyfile(root / "tests/fixtures/server-catalog/manager.py", managers / "brew")
    (managers / "brew").chmod(0o700)
    env["PATH"] = str(managers) + os.pathsep + env["PATH"]
    assert shutil.which("brew", path=env["PATH"]) == str(managers / "brew")
    location = base / "legacy/app/rnacos/0.8.6"
    location.mkdir(parents=True)
    binary = location / "rnacos"
    shutil.copy2(args.bin, binary)
    banner = subprocess.check_output([binary, "--version"], cwd=base, env={"HOME": str(base)}, text=True)
    assert banner.strip().lower() in ["rnacos 0.8.6", "rnacos v0.8.6"], banner
    suffix = quote(str(binary), safe="")
    select, start, stop = [op + "-" + suffix for op in ("select", "service-start", "service-stop")]
    owner = home / "rnacos"
    document = owner / "rnacos.env"
    pid_file = owner / "rnacos.pid"
    api = "/nacos/v1/cs/configs?dataId=window&group=DEFAULT_GROUP"
    with ExitStack() as ports:
        listeners = [ports.enter_context(socket.socket()) for _ in range(3)]
        for item in listeners:
            item.bind(("127.0.0.1", 0))
        http, grpc, console = [item.getsockname()[1] for item in listeners]
    config = (f"# R-Nacos Environment Variables\nRNACOS_HTTP_PORT={http}\nRNACOS_GRPC_PORT={grpc}\n"
              f"RNACOS_HTTP_CONSOLE_PORT={console}\nRNACOS_SDK_HOST=127.0.0.1\nRNACOS_CONSOLE_HOST=127.0.0.1\n"
              "RUST_LOG=info\n")
    for reopen in [False, True]:
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
            steps(press("nav-rnacos") + press("tab-service") + wait(select)
                  + 'expect(app.count("id:rnacos-web")).toBe(0)\n' + shot("stopped"))
            assert json.loads((owner / "preferences.json").read_text())["selected"] == str(binary)
            if not reopen:
                steps(press("tab-config") + wait("rnacos-config-editor") + wait("config-documentation"))
                assert str(owner / "data") in document.read_text()
                steps('await app.paste("id:rnacos-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                      + 'await app.paste("id:rnacos-config-editor",{text:' + json.dumps(config) + '})\n'
                      + 'await app.keyboard.press("mod+s")\nawait app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")))\n'
                      + press("notice-close") + shot("config") + press("tab-service"))
            assert document.read_text() == config
            steps(press(start) + wait(stop) + wait("rnacos-web") + shot("running"))
            pid = int(pid_file.read_text())
            assert fetch(http, "/nacos/v1/console/health/readiness").strip() == "OK"
            assert fetch(console, "/rnacos/", "-o", "/dev/null", "-w", "%{http_code}") in ("200", "302")
            with socket.create_connection(("127.0.0.1", grpc), timeout=2):
                pass
            if not reopen:
                assert fetch(http, api, "-d", "content=retained") == "true"
            assert fetch(http, api) == "retained"
            print("R-Nacos PID", pid, "ports", http, grpc, console, "reopen", reopen, flush=True)
            if not reopen:
                steps(press("tab-logs") + wait("rnacos-out-log") + shot("out")
                      + press("tab-error") + wait("rnacos-error-log") + shot("error") + press("tab-service"))
                fixtures = shots / "fixtures"
                fixtures.mkdir(exist_ok=True)
                for file in [document, *(owner / f"rnacos-0.8.6-start-{name}.log" for name in ("out", "error"))]:
                    shutil.copyfile(file, fixtures / file.name)
                profile = {"version":"0.8.6", "path":str(location), "bin":str(binary), "enable":True}
                (fixtures / "rnacos-profiles.json").write_text(json.dumps({"rows":[profile], "baseDir":str(home), "path":[]}))
            steps(press(stop) + wait(start) + 'await app.waitUntil(()=>app.count("id:rnacos-web")===0)\n')
            assert not pid_file.exists()
            for port in [http, grpc, console]:
                with socket.socket() as probe:
                    assert probe.connect_ex(("127.0.0.1", port)) != 0
            assert document.read_text() == config
            if not reopen:
                steps(press("tab-versions") + wait("package-0.8.9")
                      + 'expect(app.count("id:tab-port")).toBe(0)\n' + shot("static")
                      + press("tab-brew") + wait("copy-catalog-brew-r-nacos-0.8.6") + shot("brew")
                      + press("copy-catalog-brew-r-nacos-0.8.6"))
                copied("brew install r-nacos")
                assert "brew info --json --formula r-nacos" in (managers / "calls").read_text()
                (managers / "rnacos-tapped").unlink()
                if args.archive:
                    package = "package-0.8.9"
                    install = action(package, "Install R-Nacos-0.8.9")
                    cache = owner / "cache/rnacos-0.8.9.tgz"
                    installed = owner / "packages/rnacos-0.8.9"
                    steps(press("tab-static") + install + press("copy-package-0.8.9"))
                    copied("https://github.com/nacos-group/r-nacos/releases/download/v0.8.9/"
                           "rnacos-aarch64-apple-darwin-v0.8.9.tar.gz")
                    shutil.copyfile(args.archive, cache)
                    steps(press(package) + action(package, "Uninstall R-Nacos-0.8.9") + shot("installed"))
                    assert (installed / ".env").is_file()
                    assert "0.8.9" in subprocess.check_output([installed / "rnacos", "--version"],
                                                             cwd=base, env={"HOME":str(base)}, text=True)
                    steps(press("tab-service") + wait("select-poc-0.8.9") + wait(select) + press("tab-versions")
                          + action(package, "Uninstall R-Nacos-0.8.9")
                          + press(package) + press("version-delete-force") + wait("version-delete-input")
                          + 'await app.paste("id:version-delete-input",{text:"Force Delete "})\n'
                          + 'expect(app.enabled("id:version-delete-confirm")).toBe(false)\n'
                          + press("version-delete-back") + press("version-delete-cancel"))
                    assert installed.is_dir()
                    steps(press(package) + press("version-delete-force") + wait("version-delete-input")
                          + 'expect(app.value("id:version-delete-input")).toBe("")\n'
                          + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
                          + shot("confirmed") + press("version-delete-confirm") + install)
                    assert not installed.exists()
                    assert hashlib.sha256(cache.read_bytes()).digest() == hashlib.sha256(args.archive.read_bytes()).digest()
                    assert document.read_text() == config and binary.is_file()
                    print("R-Nacos real cached archive installed, confirmed deletion retained archive and configuration", flush=True)
            else:
                brew = "change-brew-r-nacos%2Fr-nacos%2Fr-nacos"
                steps(press("tab-versions") + press("tab-brew") + wait("catalog-add-tap")
                      + 'app.onDialog(()=>"Cancel")\n' + press("catalog-add-tap"))
                assert not (managers / "rnacos-tapped").exists()
                change("catalog-add-tap", "brew tap r-nacos/r-nacos", wait(brew))
                for verb, after in [("install", "Uninstall"), ("uninstall", "Install")]:
                    command = f"{managers / 'brew'} {verb} --formula --verbose r-nacos/r-nacos/r-nacos"
                    change(brew, command, action(brew, after))
                    assert (managers / "brew-r-nacos").exists() == (verb == "install")
                calls = (managers / "calls").read_text().splitlines()
                assert calls.count("brew tap r-nacos/r-nacos") == 1
                assert not any(line.startswith("brew search") for line in calls)
                print("R-Nacos isolated official tap cancel, add, install and uninstall passed")
    print("R-Nacos native stop, files, version sources, configuration persistence and reopen passed")
