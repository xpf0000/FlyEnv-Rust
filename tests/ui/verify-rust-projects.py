"""Exercise Rust projects and version pages with two existing macOS Rust toolchains."""
import argparse
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
from tempfile import TemporaryDirectory
import time
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment, show_node_navigation


dotnet = runpy.run_path(str(root / "tests/ui/verify-dotnet-projects.py"))
wait, press, label, action, absent, port_candidates, retired = (
    dotnet[key] for key in ("wait", "press", "label", "action", "absent", "port_candidates", "retired")
)

MENU = (
    "open", "edit", "terminal", "environment", "copy", "logs", "open-Terminal",
    "open-VSCode", "open-PhpStorm", "open-WebStorm", "open-Sublime",
    "open-RustRover", "sort", "remove",
)

# An actual rustc reports the bound version, then the launcher stays in the
# foreground. Neither rustc nor cargo builds any source code in this test.
COMMAND = r'''version="$(rustc --version)" || exit 1
version="${version#rustc }"
version="${version%% *}"
version="${version%%-*}"
printf '%s\n' "$$" "$version" "$PWD" "$TEST_LABEL" > run.tmp && /bin/mv run.tmp run.txt || exit 1
printf 'Started %s %s\n' "$TEST_LABEL" "$version"
exec /bin/sleep 60'''


def release(binary, base, env):
    out = subprocess.check_output([binary, "--version"], cwd=base, env=env, timeout=15, text=True)
    match = re.search(r"rustc ([0-9]+(?:\.[0-9]+){1,4})", out)
    assert match, out
    return match[1]


def copies(base, supplied):
    bins = []
    for i, path in enumerate(supplied):
        src = path.resolve(strict=True)
        toolchain = src.parent.parent
        assert src.name == "rustc" and src.parent.name == "bin" and (toolchain / "lib").is_dir(), path
        # APFS clones preserve Rust's relative paths to its libraries.
        dst = base / "toolchains" / str(i)
        dst.parent.mkdir(exist_ok=True)
        subprocess.run(["/bin/cp", "-cR", str(toolchain), str(dst)], check=True)
        bins.append(dst / "bin/rustc")
    return bins


def running_pid(row, previous=None):
    path = Path(row["path"]) / "run.txt"
    until = time.monotonic() + 15
    while time.monotonic() < until:
        if path.is_file():
            pid, version, cwd, identity = path.read_text().splitlines()
            assert (version, cwd, identity) == (row["binVersion"], row["path"], row["id"])
            pid = int(pid)
            assert pid > 1
            if pid != previous:
                proc = subprocess.run(["/bin/ps", "-p", str(pid), "-o", "comm="],
                                      text=True, capture_output=True)
                if proc.returncode == 0 and Path(proc.stdout.strip()).name == "sleep":
                    print(identity, "Rust", version, "PID", pid, "cwd", cwd, flush=True)
                    return pid
        time.sleep(0.1)
    raise AssertionError(f"No live Rust project at {path}, previous PID {previous}")


def managers(base, env, version):
    directory = base / "package-managers"
    keg = directory / "Cellar/rust" / version
    keg.mkdir(parents=True)
    (keg / "INSTALL_RECEIPT.json").write_text(json.dumps({"source": {"tap": "homebrew/core"}}))
    formula = dict(name="rust", full_name="rust", tap="homebrew/core", outdated=False,
                   versions=dict(stable=version), installed=[dict(version=version)])
    brew = directory / "brew"
    brew.write_text(
        '#!/bin/sh\nprintf "%s\\n" "$*" >> "$0.calls"\n'
        'case "$*" in\n'
        '  "--cellar") printf "%s/Cellar\\n" "${0%/*}" ;;\n'
        '  "--prefix") printf "%s\\n" "${0%/*}" ;;\n'
        f'  "info --json --formula rust"|"info rust --json --formula") echo \'{json.dumps([formula])}\' ;;\n'
        '  "info --json=v2 --formula homebrew/core/rust"|"info --json=v2 --installed --formula") '
        f'echo \'{json.dumps(dict(formulae=[formula]))}\' ;;\n'
        '  "outdated --json=v2 --formula homebrew/core/rust") echo \'{"formulae":[]}\' ;;\n'
        '  *) exit 2 ;;\nesac\n'
    )
    brew.chmod(0o700)
    env["PATH"] = str(directory) + os.pathsep + env["PATH"]
    assert shutil.which("brew", path=env["PATH"]) == str(brew)
    proxy = "http://127.0.0.1:1"
    env.update(HTTPS_PROXY=proxy, https_proxy=proxy, HTTP_PROXY=proxy, http_proxy=proxy,
               ALL_PROXY=proxy, all_proxy=proxy, NO_PROXY="localhost,127.0.0.1",
               no_proxy="localhost,127.0.0.1")
    return directory


def verify(base, supplied, output):
    home = base / "Library/Application Support/FlyEnv"
    owner = home / "rust"
    (owner / "cache").mkdir(parents=True)
    (owner / "initialized").touch()
    (owner / "cache/versions-mac-arm64.json").write_text(json.dumps(["1.85.0", "1.84.0", "1.83.0"]))
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update(node=False, rust=True)
    visibility.write_text(json.dumps(settings))

    # Keep actual build-tool paths for the NSH host. A separate native provider
    # test runs only the discovery process with custom CARGO_HOME/RUSTUP_HOME.
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base))
    bins = copies(base, supplied)
    versions = [release(binary, base, env) for binary in bins]
    assert versions[0] != versions[1]
    brew = managers(base, env, versions[0])
    prefs = owner / "preferences.json"
    prefs.write_text(json.dumps(dict(dirs=[str(p.parent.parent) for p in bins],
                                    selected=str(bins[1]), notes={})))
    project_ports = port_candidates()
    rows = []
    for i, (binary, version) in enumerate(zip(bins, versions)):
        folder = base / "projects" / ("worker" if i else "api")
        folder.mkdir(parents=True)
        identity = f"rust-{i}"
        rows.append(dict(
            id=identity, path=str(folder), comment="Worker" if i else "API",
            binBin=str(binary), binVersion=version, binPath=str(binary.parent),
            commandType="command", runCommand=COMMAND, runFile="", isService=True,
            projectPort=project_ports[i], additionalProjectPorts=[] if i else project_ports[2:],
            configPath=[], logPath=[], pidPath="", envVarType="specify", envVar=f"TEST_LABEL={identity}",
            envFile="", isSudo=False, runInTerminal=False,
        ))
    (owner / "projects.json").write_text(json.dumps(rows))
    enter = press("nav-rust") + wait("rust-tabs") + wait("project-row-rust-0") + wait("project-row-rust-1")
    launchers = owner / "project-runtimes"
    key = quote(str(bins[0]), safe="")
    for locale in ("en", "zh"):
        zh = locale == "zh"
        (home / "settings.json").write_text(json.dumps(dict(
            locale="zh-CN" if zh else "en", theme="dark" if zh else "light", accent="#409eff")))

        def shot(state):
            path = output / f"{locale}-rust-{state}.png"
            return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(path))})\n'

        def running(index, live):
            start, stop = ("启动", "停止") if zh else ("Start", "Stop")
            return action(f"project-run-rust-{index}", stop if live else start)

        with live_window("App.tsx", home, env=env, startup_timeout=1200, private_profile=True) as steps:
            if zh:
                # Start the saved pair from the sidebar before the module scans in this host.
                steps(wait("switch-rust") + 'await app.waitUntil(()=>app.enabled("id:switch-rust"))\n'
                      + press("switch-rust"))
                reopened = [running_pid(r, p) for r, p in zip(rows, final)]
                assert reopened[0] != reopened[1]
                steps(enter + running(0, True) + running(1, True) + press("switch-rust")
                      + running(0, False) + running(1, False))
                retired(reopened, launchers)
            else:
                steps(enter)
            steps(f'await app.setViewport({900 if zh else 1200},800)\n')

            steps(label("Rust项目" if zh else "Rust Projects") + wait("tab-rustup")
                  + absent("tab-create", "tab-config", "tab-logs") + running(0, False) + shot("list")
                  + 'await app.scroll("id:project-scroll",940)\n' * 2
                  + 'await app.hover("id:project-more-rust-0")\n'
                  + "".join(wait("project-" + name + "-rust-0") for name in MENU)
                  + absent("project-open-extra-VSCode-rust-0", "project-configs-rust-0")
                  + shot("menu") + 'await app.keyboard.press("escape")\n')

            columns = ("版本", "路径", "备注", "环境变量", "别名", "操作") if zh else (
                "Version", "Path", "Remark", "Env", "Alias", "Action")
            steps(press("tab-service") + "".join(label(heading) for heading in columns)
                  + "".join(wait("select-" + quote(str(p), safe="")) for p in bins)
                  + absent("service-start-" + key) + shot("service"))
            if not zh:
                steps(f'expect(app.enabled("id:select-{key}")).toBe(false)\n' + press("note-" + key)
                      + f'await app.type("id:edit-note-{key}", "Local")\nawait app.submit("id:edit-note-{key}")\n'
                      + label("Local") + 'app.onDialog(()=>"Confirm")\n' + press("environment-" + key)
                      + f'await app.waitUntil(()=>app.accessibility("id:environment-{key}")?.label==="Environment variables set by FlyEnv")\n')
                assert (home / "command-env/env/rust").resolve(strict=True) == bins[0].parent.parent
                steps(f'await app.hover("id:details-{key}")\n' + press("command-alias-" + key)
                      + press("alias-add") + wait("alias-name") + 'await app.type("id:alias-name","rustctest")\n'
                      + 'app.onDialog(()=>"Confirm")\n' + press("alias-save") + label("rustctest")
                      + 'await app.wait(4200)\n' + shot("alias") + press("alias-close"))
            assert release(home / "command-env/alias/rustctest", base, env) == versions[0]
            steps(label("Local") + label("rustctest") + shot("service")
                  + press("tab-versions") + wait("tab-static") + wait("tab-brew")
                  + absent("tab-port", "tab-sdkman") + wait("copy-package-1.85.0")
                  + label("是否安装" if zh else "Installed") + shot("static")
                  + press("tab-brew") + wait("copy-catalog-brew-rust-" + versions[0]) + shot("homebrew"))
            if zh:
                continue
            steps(press("tab-projects") + press("project-run-rust-0") + running(0, True)
                  + press("project-run-rust-1") + running(1, True) + shot("running"))
            first, second = [running_pid(row) for row in rows]
            assert first != second
            steps(press("project-logs-rust-0") + wait("project-log-editor") + shot("log")
                  + 'await app.keyboard.press("escape")\n'  + press("project-restart-rust-0") + running(0, True))
            replacement = running_pid(rows[0], first)
            retired([first])
            assert running_pid(rows[1]) == second
            assert f"Started rust-0 {versions[0]}" in (owner / "project-logs/rust-0.out.log").read_text()
            final = [replacement, second]
            steps('let confirmed=false\napp.onDialog(()=>{confirmed=true;return "Confirm"})\n'
                  + press("sidebar-exit") + 'await app.waitUntil(()=>confirmed)\nawait app.wait(1500)\n',
                  expect_exit=True)
            retired(final, launchers)

    calls = (brew / "brew.calls").read_text().splitlines()
    assert any("info" in call and "rust" in call for call in calls)
    assert not any(call.startswith(("search", "install ", "uninstall ", "upgrade ")) for call in calls)
    print("Rust dual compiler binding, RustRover menu, static and direct Homebrew sources, and exit verified",
          flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rustc", type=Path, nargs=2, required=True, help="Two full Rust toolchains' bin/rustc")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    options = parser.parse_args()
    output = options.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-profile-") as temporary:
        verify(Path(temporary).resolve(), options.rustc, output)
