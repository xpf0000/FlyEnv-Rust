"""Exercise macOS .NET project ownership and three version sources in the real desktop window.

Supply two different unpacked Microsoft macOS SDK launchers. The probe clones both
SDK directories into a disposable profile. The projects query the SDK version,
write a process receipt, and occupy a bounded foreground process.
"""
import argparse
from contextlib import ExitStack
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import socket
import subprocess
from tempfile import TemporaryDirectory
import time
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment, show_node_navigation


ui = runpy.run_path(str(root / "tests/ui/verify-bun-deno.py"))
wait, press, label, action = (ui[name] for name in ("wait", "press", "label", "action"))

# Keep the PID after the launcher verifies the SDK. Neither project builds code.
COMMAND = r'''version="$(dotnet --version)" || exit 1
printf '%s\n' "$$" "$version" "$PWD" "$TEST_LABEL" > run.tmp && /bin/mv run.tmp run.txt || exit 1
printf 'Started %s %s\n' "$TEST_LABEL" "$version"
exec /bin/sleep 60'''

STATIC_SDKS = ("9.0.303", "8.0.409")

MENU = (
    "open", "edit", "terminal", "environment", "copy", "logs", "open-Terminal",
    "open-VSCode", "open-PhpStorm", "open-WebStorm", "open-Sublime",
    "open-extra-VSCode", "sort", "remove",
)


def clone_sdk(base, supplied):
    copied = []
    for index, path in enumerate(supplied):
        src = path.resolve(strict=True)
        if src.name != "dotnet" or not src.is_file() or not (src.parent / "sdk").is_dir():
            raise ValueError(f"Supply an unpacked SDK's dotnet executable: {path}")
        target = base / "toolchains" / str(index)
        target.parent.mkdir(exist_ok=True)
        subprocess.run(["/bin/cp", "-cR", str(src.parent), str(target)], check=True)
        copied.append(target / "dotnet")
    return copied


def release(binary, base, env):
    version = subprocess.check_output(
        [binary, "--version"], cwd=base, env=env, timeout=20, text=True,
    ).strip()
    if not re.fullmatch(r"[0-9]+(?:\.[0-9]+){2}", version):
        raise ValueError(f"Supply a stable unpacked SDK, which returned version {version!r}")
    return version


def port_candidates():
    with ExitStack() as stack:
        sockets = [stack.enter_context(socket.socket()) for _ in range(4)]
        for listener in sockets:
            listener.bind(("127.0.0.1", 0))
        return [listener.getsockname()[1] for listener in sockets]


def projects(base, sdk):
    ports = port_candidates()
    rows = []
    for index, (binary, version) in enumerate(sdk):
        folder = base / "projects" / ("worker" if index else "api")
        folder.mkdir(parents=True)
        project_id = f"dotnet-{index}"
        variables = f'TEST_LABEL={project_id}\nDOTNET_CLI_HOME="{folder}"'
        if index:
            (folder / "fixture.env").write_text(variables + "\n")
        rows.append(dict(
            id=project_id, path=str(folder), comment="CLI worker" if index else "Local API",
            binBin=str(binary), binVersion=version, binPath=str(binary.parent),
            commandType="command", runCommand=COMMAND, runFile="", isService=not index,
            projectPort=ports[index], additionalProjectPorts=ports[2:] if not index else [],
            configPath=[], logPath=[], pidPath="", envVarType="file" if index else "specify",
            envVar="" if index else variables, envFile="fixture.env" if index else "",
            isSudo=False, runInTerminal=False,
        ))
    return rows


def running_pid(row, previous=None):
    record = Path(row["path"]) / "run.txt"
    deadline = time.monotonic() + 15
    while time.monotonic() < deadline:
        if record.is_file():
            pid, version, cwd, name = record.read_text().splitlines()
            assert (version, cwd, name) == (row["binVersion"], row["path"], row["id"]), row
            pid = int(pid)
            assert pid > 1
            if pid != previous:
                proc = subprocess.run(["/bin/ps", "-p", str(pid), "-o", "comm="],
                                      text=True, capture_output=True)
                if proc.returncode == 0 and Path(proc.stdout.strip()).name == "sleep":
                    print(name, ".NET", version, "PID", pid, "cwd", cwd, flush=True)
                    return pid
        time.sleep(0.1)
    raise AssertionError(f"No live .NET project for {record}. Previous PID {previous}")


def retired(pids, launchers=None):
    pending = set(pids)
    deadline = time.monotonic() + 12
    while time.monotonic() < deadline:
        for pid in list(pending):
            try:
                os.kill(pid, 0)
            except ProcessLookupError:
                pending.remove(pid)
        if not pending and not (launchers and launchers.is_dir() and any(launchers.iterdir())):
            return
        time.sleep(0.1)
    raise AssertionError(f"Unreleased .NET projects or launchers: {pending}, {launchers}")


def catalogs(base, owner, env, brew_version):
    # Match the original desktop capture's catalog and include the shared older SDK.
    first, second = STATIC_SDKS
    channels = [
        {"channel-version": "1.0", "latest-sdk": "1.1.14"},
        {"channel-version": ".".join(second.split(".")[:2]), "latest-sdk": second},
        {"channel-version": "1.1", "latest-sdk": "1.1.14"},
        {"channel-version": ".".join(first.split(".")[:2]), "latest-sdk": first},
        {"channel-version": "99.0", "latest-sdk": None},
    ]
    cache = owner / "cache"
    cache.mkdir()
    (cache / "releases-index.json").write_text(json.dumps({"releases-index": channels}))

    managers = base / "managers"
    keg = managers / "Cellar" / "dotnet" / brew_version
    keg.mkdir(parents=True)
    (keg / "INSTALL_RECEIPT.json").write_text(json.dumps({"source": {"tap": "homebrew/core"}}))
    formula = dict(name="dotnet", full_name="dotnet", tap="homebrew/core", outdated=False,
                   versions=dict(stable=brew_version), installed=[dict(version=brew_version)])
    brew = managers / "brew"
    brew.write_text(
        '#!/bin/sh\nprintf "%s\\n" "$*" >> "$0.calls"\n'
        'case "$*" in\n'
        '  "--cellar") printf "%s/Cellar\\n" "${0%/*}" ;;\n'
        '  "--prefix") printf "%s\\n" "${0%/*}" ;;\n'
        '  "search -q --formula /^dotnet$/") '
        'if [ -f "${0%/*}/brew-fail" ]; then echo ".NET test search failed" >&2; exit 23; fi; echo dotnet ;;\n'
        f'  "info --json --formula dotnet") echo \'{json.dumps([formula])}\' ;;\n'
        '  "info --json=v2 --formula homebrew/core/dotnet"|"info --json=v2 --installed --formula") '
        f'echo \'{json.dumps(dict(formulae=[formula]))}\' ;;\n'
        '  "outdated --json=v2 --formula homebrew/core/dotnet") echo \'{"formulae":[]}\' ;;\n'
        '  *) exit 2 ;;\n'
        'esac\n'
    )
    port = managers / "port"
    port.write_text('#!/bin/sh\nprintf "%s\\n" "$*" >> "$0.calls"\nexit 2\n')
    brew.chmod(0o700)
    port.chmod(0o700)
    env["PATH"] = str(managers) + os.pathsep + env["PATH"]
    for name, path in (("brew", brew), ("port", port)):
        assert shutil.which(name, path=env["PATH"]) == str(path)
    # Cache miss must fail locally. The test never reaches a live SDK index.
    proxy = "http://127.0.0.1:1"
    env.update(HTTPS_PROXY=proxy, https_proxy=proxy, HTTP_PROXY=proxy, http_proxy=proxy,
               ALL_PROXY=proxy, all_proxy=proxy, NO_PROXY="localhost,127.0.0.1",
               no_proxy="localhost,127.0.0.1")
    return managers


def absent(*names):
    return "".join(f'expect(app.count("id:{name}")).toBe(0)\n' for name in names)


def verify(base, supplied, shots):
    home = base / "Library/Application Support/FlyEnv"
    owner = home / "dotnet"
    owner.mkdir(parents=True)
    (owner / "initialized").touch()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update(node=False, dotnet=True)
    visibility.write_text(json.dumps(settings))

    env = application_environment(base, base / "fnm", base / "nvm")
    for key in list(env):
        if key.startswith(("DOTNET_", "MSBUILD_", "MSBuild", "COREHOST_", "CORECLR_")):
            del env[key]
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base),
               TMPDIR=str(base), DOTNET_CLI_HOME=str(base), DOTNET_CLI_TELEMETRY_OPTOUT="1",
               DOTNET_NOLOGO="1", DOTNET_CLI_UI_LANGUAGE="en")
    sdk = sorted(((binary, release(binary, base, env)) for binary in clone_sdk(base, supplied)),
                 key=lambda entry: tuple(map(int, entry[1].split("."))), reverse=True)
    versions = [entry[1] for entry in sdk]
    if versions[0] == versions[1]:
        raise ValueError("Supply two different stable macOS SDK versions")
    managers = catalogs(base, owner, env, versions[0])
    rows = projects(base, sdk)
    env["PATH"] += os.pathsep + rows[1]["binPath"]
    prefs = owner / "preferences.json"
    # DotNet/index.ts uses the numeric directory name when both probes fail.
    # The label cannot grant service, binding, environment or alias rights.
    invalid = base / "toolchains/12.0.101-preview/dotnet"
    invalid.parent.mkdir()
    invalid.write_text("#!/bin/sh\nexit 3\n")
    invalid.chmod(0o700)
    bad_key = quote(str(invalid), safe="")
    prefs.write_text(json.dumps(dict(dirs=[row["binPath"] for row in rows]+[str(invalid.parent)],
                                    selected=rows[1]["binBin"], notes={})))
    doc = owner / "projects.json"
    doc.write_text(json.dumps(rows))
    launchers = owner / "project-runtimes"
    scroll = 'await app.scroll("id:project-scroll", 940)\n' * 2
    enter = press("nav-dotnet") + wait("dotnet-tabs") + wait("project-row-dotnet-0") + wait("project-row-dotnet-1")
    keys = [quote(row["binBin"], safe="") for row in rows]
    confirm = 'app.onDialog(()=>"Confirm")\n'

    def shot(state):
        file = shots / f"{locale}-dotnet-{state}.png"
        return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(file))})\n'

    def running(index, active):
        start, stop = ("启动", "停止") if locale == "zh" else ("Start", "Stop")
        return action(f"project-run-dotnet-{index}", stop if active else start)

    def toggle_worker(steps, active):
        # Only approve the disposable worker directory if saving requests shell trust.
        trust = ('app.onDialog(d=>d.message.includes(' + json.dumps(rows[1]["path"])
                 + ')? "Confirm":"Cancel")\n')
        steps(trust + scroll + press("project-edit-dotnet-1") + press("project-service")
              + (wait("project-command") if active else "") + press("project-save")
              + 'await app.waitUntil(()=>!app.count("id:project-save"))\n'
              + 'await app.scroll("id:project-scroll", -940)\n' * 2)
        rows[1]["isService"] = active
        assert json.loads(doc.read_text()) == rows

    for locale in ("en", "zh"):
        zh = locale == "zh"
        (home / "settings.json").write_text(json.dumps(dict(
            locale="zh-CN" if zh else "en", theme="dark" if zh else "light", accent="#409eff")))
        with live_window("App.tsx", home, env=env, startup_timeout=900, private_profile=True) as steps:
            viewport = f'await app.setViewport({900 if zh else 1200},800)\n'
            if zh:
                # Exercise cold sidebar group startup before entering the module or loading service rows.
                steps(wait("switch-dotnet") + 'await app.waitUntil(()=>app.enabled("id:switch-dotnet"))\n'
                      + press("switch-dotnet"))
                reopened = [running_pid(row, pid) for row, pid in zip(rows, final)]
                assert reopened[0] != reopened[1]
                steps(enter + running(0, True) + running(1, True) + press("switch-dotnet")
                      + running(0, False) + running(1, False))
                retired(reopened, launchers)
                assert json.loads(doc.read_text()) == rows
                toggle_worker(steps, False)
                steps(viewport)
            else:
                steps(viewport + enter)

            menu = "".join(wait(f"project-{name}-dotnet-0") for name in MENU)
            common = "id:project-open-VSCode-dotnet-0"
            additional = "id:project-open-extra-VSCode-dotnet-0"
            title = "进入 Visual Studio Code 编辑器" if zh else "Open In Visual Studio Code"
            project_title = ".NET项目" if zh else ".NET Projects"
            steps(label(project_title) + absent("tab-create", "tab-config", "tab-logs")
                  + running(0, False) + absent("project-run-dotnet-1") + shot("list") + scroll
                  + 'await app.hover("id:project-more-dotnet-0")\n' + menu
                  + f'expect(app.accessibility("{common}").label).toBe({json.dumps(title)})\n'
                  + f'expect(app.accessibility("{additional}").label).toBe({json.dumps(title)})\n'
                  + absent("project-package-dotnet-0", "project-configs-dotnet-0")
                  + shot("menu") + 'await app.keyboard.press("escape")\n')

            columns = ("版本", "路径", "备注", "环境变量", "别名", "操作") if zh else (
                "Version", "Path", "Remark", "Env", "Alias", "Action")
            steps(press("tab-service") + "".join(label(heading) for heading in columns)
                  + "".join(wait(f"select-{key}") + absent(f"service-start-{key}") for key in keys))
            steps(wait("invalid-version-" + bad_key) + label("12.0.101-preview")
                  + absent("select-" + bad_key) + absent("service-start-" + bad_key)
                  + f'expect(app.enabled("id:environment-{bad_key}")).toBe(false)\n' + shot("unverified"))
            for key, version in zip(keys, versions):
                steps(f'expect(app.accessibility("id:select-{key}").label.includes("{version}")).toBe(true)\n')
            key = keys[0]
            if not zh:
                steps(press("service-directories") + wait("add-scan-directory") + shot("directories")
                      + press("close-scan-directories") + f'expect(app.enabled("id:select-{key}")).toBe(false)\n' + press("note-" + key)
                      + f'await app.type("id:edit-note-{key}", "Local")\nawait app.submit("id:edit-note-{key}")\n'
                      + label("Local") + confirm + press("environment-" + key)
                      + f'await app.waitUntil(()=>app.accessibility("id:environment-{key}")?.label==="Environment variables set by FlyEnv")\n'
                      + 'await app.wait(4200)\n')
                assert (home / "command-env/env/dotnet").resolve(strict=True) == Path(rows[0]["binPath"])
                steps(f'await app.hover("id:details-{key}")\n' + press("command-alias-" + key)
                      + press("alias-add") + wait("alias-name") + 'await app.type("id:alias-name","dotnettest")\n'
                      + confirm + press("alias-save") + label("dotnettest") + 'await app.wait(4200)\n'
                      + shot("alias") + press("alias-close"))

            steps(label("Local") + label("dotnettest") + shot("service"))
            assert release(home / "command-env/alias/dotnettest", base, env) == versions[0]
            saved = json.loads(prefs.read_text())
            identity = json.dumps(["dotnet", versions[0], rows[0]["binBin"], rows[0]["binPath"]], separators=(",", ":"))
            assert saved["selected"] == rows[1]["binBin"] and saved["notes"] == {identity: "Local"}, saved
            for name in [".bashrc", ".zshrc"]:
                text = (base / name).read_text()
                assert text.count("# >>> FlyEnv managed commands >>>") == 1
                assert "DOTNET_ROOT" not in text

            expected = json.dumps([".NET-" + version for version in [*STATIC_SDKS, "1.1.14", "1.1.14"]])
            static_rows = (wait("static-catalog") + wait("copy-package-" + STATIC_SDKS[0])
                           + wait("copy-package-" + STATIC_SDKS[1])
                           + 'await app.waitUntil(()=>JSON.stringify(app.texts().filter(text=>text.startsWith(".NET-")))'
                             f'===JSON.stringify({expected}),{{timeout:20000}})\n')
            brew_row = wait("copy-catalog-brew-dotnet-" + versions[0])
            steps(press("tab-versions") + wait("tab-static") + wait("tab-brew") + wait("tab-port")
                  + absent("tab-local", "tab-sdkman") + static_rows
                  + label("是否安装" if zh else "Installed") + shot("static")
                  + press("tab-brew") + brew_row + shot("homebrew"))
            if not zh:
                failure = managers / "brew-fail"
                failure.touch()
                steps(press("catalog-refresh") + label("Showing the last successful result.") + brew_row
                      + shot("homebrew-error") + press("tab-static") + static_rows)
                failure.unlink()
                steps(press("tab-brew") + press("catalog-refresh") + brew_row
                      + 'await app.waitUntil(()=>!app.texts().includes("Showing the last successful result."))\n')
            steps(press("tab-port") + label("无可用版本" if zh else "No available version")
                  + absent("copy-catalog-port-dotnet-" + versions[0]) + shot("macports")
                  + press("tab-projects") + wait("project-row-dotnet-1"))
            if zh:
                continue

            toggle_worker(steps, True)
            steps(running(1, False) + press("project-run-dotnet-0") + running(0, True)
                  + press("project-run-dotnet-1") + running(1, True) + shot("running"))
            first, second = [running_pid(row) for row in rows]
            assert first != second
            steps(press("project-logs-dotnet-0") + wait("project-log-editor") + shot("log")
                  + 'await app.keyboard.press("escape")\n'  + press("project-restart-dotnet-0") + running(0, True))
            assert f"Started dotnet-0 {versions[0]}" in (owner / "project-logs/dotnet-0.out.log").read_text()
            replacement = running_pid(rows[0], first)
            retired([first])
            assert running_pid(rows[1]) == second
            steps(press("project-run-dotnet-0") + running(0, False) + running(1, True))
            retired([replacement])
            assert running_pid(rows[1]) == second
            steps(press("project-run-dotnet-0") + running(0, True)
                  + press("nav-nginx") + wait("nginx-tabs"))
            final = [running_pid(rows[0], replacement), running_pid(rows[1])]
            assert final[1] == second
            steps('let confirmed=false\napp.onDialog(()=>{confirmed=true;return "Confirm"})\n'
                  + press("sidebar-exit") + 'await app.waitUntil(()=>confirmed)\nawait app.wait(1500)\n',
                  expect_exit=True)
            retired(final, launchers)

    brew = (managers / "brew.calls").read_text().splitlines()
    assert "search -q --formula /^dotnet$/" in brew
    assert all(call == "search -q --formula /^dotnet$/" for call in brew if call.startswith("search"))
    assert not (managers / "port.calls").exists(), "The original .NET MacPorts page never calls port"
    assert not any(call.startswith(("install ", "uninstall ", "upgrade ")) for call in brew)
    print(".NET dual SDKs, duplicate VSCode and SDK rows, project restart and cleanup, "
          "command environment, Homebrew exact query and empty MacPorts verified", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dotnet", type=Path, nargs=2, required=True, help="Two unpacked stable macOS SDKs")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    options = parser.parse_args()
    output = options.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-profile-") as temporary:
        verify(Path(temporary).resolve(), options.dotnet, output)
