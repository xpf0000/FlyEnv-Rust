"""Check Zig's macOS App.tsx pages and project ownership with two unpacked toolchains."""
import argparse
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
from tempfile import TemporaryDirectory
import time
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

ui = runpy.run_path(str(Path(__file__).with_name("verify-bun-deno.py")))
wait, press, label, action = (ui[key] for key in ("wait", "press", "label", "action"))

# exec preserves the PID recorded here. The bounded process owns no socket or compiler cache.
COMMAND = r'''version="$(zig version)" || exit 1
printf '%s\n' "$$" "$version" "$PWD" "$TEST_LABEL" > run.tmp && /bin/mv run.tmp run.txt || exit 1
printf 'Started %s %s\n' "$TEST_LABEL" "$version"
exec /bin/sleep 60'''


def projects(base, bins):
    versions = {}
    for binary in bins:
        binary = binary.resolve(strict=True)
        assert binary.name == "zig" and binary.is_file(), binary
        version = subprocess.check_output(
            [binary, "version"], cwd=binary.parent, timeout=10, text=True,
            env=dict(HOME=str(base), TMPDIR=str(base), PATH="/usr/bin:/bin")).strip()
        assert re.fullmatch(r"\d+\.\d+\.\d+(?:-dev\.\d+\+[0-9a-fA-F]+)?", version), version
        versions["-dev." in version] = (binary, version)
    assert len(versions) == 2, "Supply one stable and one dev Zig executable"
    rows = []
    for i, (binary, version) in enumerate((versions[True], versions[False])):
        folder = base / "zig" / ("worker" if i else "api")
        folder.mkdir(parents=True)
        name = f"zig-{i}"
        variables = f'TEST_LABEL={name}\nHOME="{folder}"'
        if i:
            (folder / "fixture.env").write_text(variables + "\n")
        rows.append(dict(
            id=name, path=str(folder), comment="CLI worker" if i else "Local API",
            binBin=str(binary), binVersion=version, binPath=str(binary.parent),
            commandType="command", runCommand=COMMAND, runFile="", isService=not i, projectPort=3000 + i,
            additionalProjectPorts=[] if i else [4000, 5000], configPath=[], logPath=[], pidPath="",
            envVarType="file" if i else "specify", envVar="" if i else variables,
            envFile="fixture.env" if i else "", isSudo=False, runInTerminal=False,
        ))
    return rows


def running_pid(row, previous=None):
    record = Path(row["path"]) / "run.txt"
    until = time.monotonic() + 12
    while time.monotonic() < until:
        if record.is_file():
            pid, version, cwd, name = record.read_text().splitlines()
            assert (version, cwd, name) == (row["binVersion"], row["path"], row["id"]), row
            pid = int(pid)
            assert pid > 1
            if pid != previous:
                proc = subprocess.run(["/bin/ps", "-p", str(pid), "-o", "comm="], text=True, capture_output=True)
                if proc.returncode == 0 and Path(proc.stdout.strip()).name == "sleep":
                    print(name, "Zig", version, "PID", pid, "cwd", cwd, flush=True)
                    return pid
        time.sleep(.1)
    raise AssertionError(f"No live Zig project for {record}, previous PID {previous}")


def retired(pids, launchers=None):
    pending = set(pids)
    until = time.monotonic() + 12
    while time.monotonic() < until:
        for pid in list(pending):
            try:
                os.kill(pid, 0)
            except ProcessLookupError:
                pending.remove(pid)
        if not pending and not (launchers and launchers.is_dir() and any(launchers.iterdir())):
            return
        time.sleep(.1)
    raise AssertionError(f"Unreleased Zig project processes or private launchers: {pending}, {launchers}")


def catalogs(base, owner, env):
    # Read-only runtime-pages-profiles.mjs catalog fixtures. No installation or network request.
    cache = owner / "cache"
    cache.mkdir()
    (cache / "versions-mac-arm64.json").write_text(json.dumps(["0.15.2", "0.14.1"]))
    managers = base / "managers"
    keg = managers / "Cellar/zig/0.15.2"
    keg.mkdir(parents=True)
    (keg / "INSTALL_RECEIPT.json").write_text(json.dumps(dict(source=dict(tap="homebrew/core"))))
    formula = dict(name="zig", full_name="zig", tap="homebrew/core", outdated=False,
                   versions=dict(stable="0.15.2"), installed=[dict(version="0.15.2")])
    for name, cases in {
        "brew": f'''
            "--cellar") dirname "$0" | sed 's,$,/Cellar,' ;;
            "--prefix") dirname "$0" ;;
            "search -q --formula "*) exit 0 ;;
            "info --json=v2 --formula homebrew/core/zig"|"info --json=v2 --installed --formula") echo '{json.dumps(dict(formulae=[formula]))}' ;;
            "outdated --json=v2 --formula homebrew/core/zig") echo '{json.dumps(dict(formulae=[]))}' ;;
            "info --json --formula zig") echo '{json.dumps([formula])}' ;;
        ''',
        "port": '''
            "search --name --line --regex ^zig$") printf 'zig\\t0.15.2\\tlang\\tZig programming language\\n' ;;
            "installed zig") echo '  zig @0.15.2_0 (active)' ;;
        ''',
    }.items():
        path = managers / name
        path.write_text('#!/bin/sh\ncase "$*" in\n' + cases + '\n*) exit 2 ;;\nesac\n')
        path.chmod(0o700)
    env["PATH"] = str(managers) + os.pathsep + env["PATH"]


def verify(base, bins, shots):
    home = base / "app"
    owner = home / "zig"
    owner.mkdir(parents=True)
    (owner / "initialized").touch()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update(node=False, zig=True)
    visibility.write_text(json.dumps(settings))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base))
    catalogs(base, owner, env)
    rows = projects(base, bins)
    env["PATH"] += os.pathsep + rows[1]["binPath"]
    first_bin = rows[0]["binBin"]
    (owner / "preferences.json").write_text(json.dumps(dict(
        dirs=[row["binPath"] for row in rows], selected=first_bin, notes={first_bin: "Local"})))
    doc = owner / "projects.json"
    doc.write_text(json.dumps(rows))
    launchers = owner / "project-runtimes"
    scroll = 'await app.scroll("id:project-scroll",940)\n' * 2
    enter = press("nav-zig") + wait("zig-tabs") + wait("project-row-zig-0") + wait("project-row-zig-1")
    menu = "".join(wait("project-" + name + "-zig-0") for name in (
        "open", "edit", "terminal", "environment", "copy", "logs", "open-Terminal", "open-VSCode",
        "open-PhpStorm", "open-WebStorm", "open-Sublime", "sort", "remove"))
    check = ""
    for row in rows:
        key = quote(row["binBin"], safe="")
        check += (wait("select-" + key) + f'expect(app.count("id:select-{key}")).toBe(1)\n'
                  + f'expect(app.count("id:service-start-{key}")).toBe(0)\n'
                  + f'expect(app.accessibility("id:select-{key}").label.includes("{row["binVersion"]}")).toBe(true)\n')

    def shot(state):
        file = shots / f"{locale}-zig-{state}.png"
        return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(file))})\n'

    def running(index, active):
        start, stop = ("启动", "停止") if locale == "zh" else ("Start", "Stop")
        return action("project-run-zig-" + str(index), stop if active else start)

    def toggle_worker(active):
        steps(scroll + press("project-edit-zig-1") + press("project-service")
              + (wait("project-command") if active else "") + press("project-save")
              + 'await app.waitUntil(()=>!app.count("id:project-save"))\n'
              + 'await app.scroll("id:project-scroll",-940)\n' * 2)
        rows[1]["isService"] = active
        assert json.loads(doc.read_text()) == rows

    for locale in ("en", "zh"):
        zh = locale == "zh"
        (home / "settings.json").write_text(json.dumps(dict(
            locale="zh-CN" if zh else "en", theme="dark" if zh else "light", accent="#409eff")))
        with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
            if zh:
                # Start both persisted projects from the cold sidebar before entering Zig.
                steps(wait("switch-zig") + 'await app.waitUntil(()=>app.enabled("id:switch-zig"))\n'
                      + press("switch-zig"))
                reopened = [running_pid(row, pid) for row, pid in zip(rows, final)]
                assert reopened[0] != reopened[1]
                steps(enter + running(0, True) + running(1, True) + press("switch-zig")
                      + running(0, False) + running(1, False))
                retired(reopened, launchers)
                assert json.loads(doc.read_text()) == rows
                toggle_worker(False)
            steps(f'await app.setViewport({900 if zh else 1200},800)\n' + ("" if zh else enter)
                  + label("Zig项目" if zh else "Zig Projects")
                  + 'expect(app.count("id:tab-create")).toBe(0)\n' + running(0, False) + shot("list")
                  + scroll + 'await app.hover("id:project-more-zig-0")\n' + menu
                  + 'expect(app.count("id:project-package-zig-0")).toBe(0)\n'
                  + 'expect(app.count("id:project-open-RubyMine-zig-0")).toBe(0)\n'
                  + shot("menu") + 'await app.keyboard.press("escape")\n'
                  + press("tab-service") + check + shot("service"))
            steps(press("tab-versions") + wait("tab-static") + wait("tab-brew") + wait("tab-port")
                  + wait("copy-package-0.15.2") + wait("copy-package-0.14.1") + label("是否安装" if zh else "Installed") + shot("static")
                  + press("tab-brew") + wait("copy-catalog-brew-zig-0.15.2") + shot("homebrew")
                  + press("tab-port") + wait("copy-catalog-port-zig-0.15.2") + shot("macports")
                  + press("tab-projects") + wait("project-row-zig-1"))
            if zh:
                continue

            toggle_worker(True)
            steps(running(1, False) + press("project-run-zig-0") + running(0, True)
                  + press("project-run-zig-1") + running(1, True) + shot("running"))
            first, second = [running_pid(row) for row in rows]
            assert first != second
            steps(press("project-logs-zig-0") + wait("project-log-editor") + shot("log")
                  + 'await app.keyboard.press("escape")\n'  + press("project-restart-zig-0") + running(0, True))
            assert "Started zig-0 " + rows[0]["binVersion"] in (owner / "project-logs/zig-0.out.log").read_text()
            replacement = running_pid(rows[0], first)
            retired([first])
            assert running_pid(rows[1]) == second
            steps(press("project-run-zig-0") + running(0, False) + running(1, True))
            retired([replacement])
            assert running_pid(rows[1]) == second
            steps(press("project-run-zig-0") + running(0, True) + press("nav-nginx") + wait("nginx-tabs"))
            final = [running_pid(rows[0], replacement), running_pid(rows[1])]
            assert final[1] == second
            steps('let confirmed=false\napp.onDialog(()=>{confirmed=true;return "Confirm"})\n'
                  + press("sidebar-exit") + 'await app.waitUntil(()=>confirmed)\nawait app.wait(1500)\n',
                  expect_exit=True)
            # Process cleanup must finish before live_window sends SIGINT to the host.
            retired(final, launchers)
    print("Zig stable and dev projects, private catalogs, confirmed exit and cold sidebar restart passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--zig", type=Path, nargs=2, required=True, help="Stable and dev Zig executables")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-", dir="/tmp") as temporary:
        verify(Path(temporary).resolve(), args.zig, output)
