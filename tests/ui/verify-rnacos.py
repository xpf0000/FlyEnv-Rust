"""Exercise the macOS R-Nacos controls with a private 0.8.6 binary and loopback ports."""
import argparse
import hashlib
from contextlib import ExitStack
import json
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
from urllib.parse import quote

from governance_window import catalog, controlled_managers, key, press, wait
from native_window import live_window
from node_window import application_environment
from search_window import show_search_navigation, verify_system_copy

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--bin", type=Path, required=True)
parser.add_argument("--archive", type=Path, help="Official arm64 0.8.9 release, preloaded in the private cache")
parser.add_argument("--screenshots-dir", type=Path, required=True)
args = parser.parse_args()
shots = args.screenshots_dir.resolve()
shots.mkdir(parents=True, exist_ok=True)


def shot(name):
    return f'await app.screenshot({json.dumps(str(shots / ("rnacos-" + name + ".png")))})\n'


def action(name, label):
    return (f'await app.waitUntil(()=>app.count("id:{name}")>0 && app.enabled("id:{name}") && '
            f'app.accessibility("id:{name}")?.label==="{label}",{{timeout:80000}})\n')


def fetch(port, path, *extra):
    return subprocess.check_output(["/usr/bin/curl", "-q", "--noproxy", "*", "-fsS", "--max-time", "4",
                                    *extra, f"http://127.0.0.1:{port}{path}"], text=True)


with tempfile.TemporaryDirectory(prefix="rnacos-window-", dir="/tmp") as tmp:
    base = Path(tmp).resolve()
    home = base / "app"
    home.mkdir()
    show_search_navigation(home, "rnacos")
    # The public index rolls forward. Keep the archive scenario tied to its original release.
    catalog(home, "rnacos", ["0.8.9", "0.8.6"])
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base), HOMEBREW_NO_AUTO_UPDATE="1")
    managers = controlled_managers(base, env)
    (managers / "rnacos-tapped").write_text("official")
    formula = "r-nacos/r-nacos/r-nacos"
    copy = "copy-catalog-brew-" + key(formula) + "-0.8.6"
    brew = "change-brew-" + key(formula)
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
                      + 'await app.keyboard.press("mod+s")\nawait app.waitFor("id:message-success")\n'
                      + press("message-close") + shot("config") + press("tab-service"))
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
                      + press("tab-brew") + wait(copy) + shot("brew"))
                verify_system_copy(steps, press(copy) + wait("message-success"), "brew install " + formula)
                steps(press("message-close"))
                assert "brew info --json --formula r-nacos" in (managers / "calls").read_text().splitlines()
                (managers / "rnacos-tapped").unlink()
                if args.archive:
                    package = "package-0.8.9"
                    install = action(package, "Install R-Nacos-0.8.9")
                    cache = owner / "cache/rnacos-0.8.9.tgz"
                    installed = owner / "packages/rnacos-0.8.9"
                    steps(press("tab-static") + install)
                    verify_system_copy(steps, press("copy-package-0.8.9") + wait("message-success"),
                                       "https://github.com/nacos-group/r-nacos/releases/download/v0.8.9/"
                                       "rnacos-aarch64-apple-darwin-v0.8.9.tar.gz")
                    steps(press("message-close"))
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
                steps('app.onDialog(()=>"Cancel")\n' + press("tab-versions") + press("tab-brew")
                      + wait("catalog-add-tap") + press("catalog-add-tap")
                      + 'await app.waitUntil(()=>JSON.stringify(app.dialogs()).includes("brew tap r-nacos/r-nacos"))\n')
                assert not (managers / "rnacos-tapped").exists()
                steps('app.onDialog(()=>"Confirm")\n' + press("catalog-add-tap") + press("terminal-hide")
                      + action(brew, "Install"))
                for verb, after in [("install", "Uninstall"), ("uninstall", "Install")]:
                    steps('app.onDialog(()=>"Confirm")\nconst count=app.dialogs().length\n'
                          + press(brew) + wait("brew-task-terminal")
                          + f'expect(app.dialogs().length - count).toBe({int(verb == "uninstall")})\n'
                          + 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:25000})\n'
                          + press("brew-task-end") + action(brew, after))
                    assert (managers / "brew-r-nacos").exists() == (verb == "install")
                    assert (managers / "calls").read_text().splitlines().count(
                        f"brew {verb} --formula --verbose {formula}") == 1
                calls = (managers / "calls").read_text().splitlines()
                assert calls.count("brew tap r-nacos/r-nacos") == 1
                assert "brew info --json=v2 --formula " + formula in calls
                assert not any(line.startswith("brew search") for line in calls)
                print("R-Nacos isolated official tap cancel, add, install and uninstall passed")
    print("R-Nacos native stop, files, version sources, configuration persistence and reopen passed")
