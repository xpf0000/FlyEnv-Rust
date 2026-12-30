"""Run installed Erlang interpreters as independent loopback projects in App.tsx on macOS."""
import argparse
import json
import os
from pathlib import Path
import re
import runpy
import shlex
import socket
import subprocess
from tempfile import TemporaryDirectory
import time
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

ui = runpy.run_path(str(Path(__file__).with_name("verify-bun-deno.py")))
wait, press, label, action, ready, closed = (
    ui[key] for key in ("wait", "press", "label", "action", "ready", "closed"))

# No application build, epmd, distributed node or external listener. OTP 27+ supplies json.
# A bounded accept also retires this test fixture if its host disappears unexpectedly.
SERVER = r'''
false = erlang:is_alive(),
{ok, Cwd} = file:get_cwd(),
Port = list_to_integer(os:getenv("TEST_PORT")),
Label = os:getenv("TEST_LABEL"),
{ok, L} = gen_tcp:listen(Port, [binary, {ip, {127,0,0,1}}, {active, false}, {reuseaddr, true}]),
Values = [erlang:system_info(version), code:root_dir(), Cwd, Label],
Body = json:encode([list_to_integer(os:getpid()) | [unicode:characters_to_binary(V) || V <- Values]]),
io:format("Started ~s~n", [Label]),
Loop = fun Accept() ->
    case gen_tcp:accept(L, 90000) of
        {ok, S} ->
            case gen_tcp:recv(S, 0, 2000) of
                {ok, _} ->
                    gen_tcp:send(S, ["HTTP/1.0 200 OK\r\nContent-Type: application/json\r\n",
                                     "Content-Length: ", integer_to_list(iolist_size(Body)), "\r\n\r\n", Body]);
                _ -> ok
            end,
            gen_tcp:close(S), Accept();
        {error, timeout} -> halt(1)
    end
end,
Loop().
'''
COMMAND = "exec erl +S 2:2 -noshell -start_epmd false -eval " + shlex.quote(SERVER)


def release(binary, root):
    result = subprocess.run([binary, "-version"], check=True, timeout=10, cwd=root, capture_output=True,
                            text=True, env=dict(HOME=str(root), TMPDIR=str(root), PATH="/usr/bin:/bin"))
    version = re.search(r"version ([0-9]+(?:\.[0-9]+)+)\s*$", result.stdout + result.stderr)
    assert version, result
    return version.group(1)


def response(row):
    port = row["projectPort"]
    pid, version, runtime, cwd, name = ready(port)
    assert (version, runtime, cwd, name) == (row["binVersion"], row["binPath"], row["path"], row["id"]), row
    listeners = subprocess.check_output(
        ["/usr/sbin/lsof", "-a", "-nP", "-p", str(pid), "-iTCP", "-sTCP:LISTEN", "-Fn"], text=True)
    assert [s for s in listeners.splitlines() if s.startswith("n")] == [f"n127.0.0.1:{port}"], listeners
    print(name, "ERTS", version, "PID", pid, "port", port, "root", runtime, "cwd", cwd, flush=True)
    return pid


def retired(pids, ports, launchers=None):
    pending = set(pids)
    until = time.monotonic() + 12
    while time.monotonic() < until:
        for pid in list(pending):
            try:
                os.kill(pid, 0)
            except ProcessLookupError:
                pending.remove(pid)
        if not pending and not (launchers and launchers.is_dir() and any(launchers.iterdir())):
            for port in ports:
                closed(port)
            return
        time.sleep(.1)
    raise AssertionError(f"Unreleased Erlang processes or private launchers: {pending}, {launchers}")


def projects(base, bins):
    with socket.socket() as a, socket.socket() as b:
        for sock in (a, b):
            sock.bind(("127.0.0.1", 0))
        ports = [sock.getsockname()[1] for sock in (a, b)]
    rows = []
    for i, binary in enumerate(bins):
        executable = binary.resolve(strict=True)
        folder = base / "erlang" / ("api" if not i else "worker")
        folder.mkdir(parents=True)
        name = f"erlang-{i}"
        variables = f'TEST_PORT={ports[i]}\nTEST_LABEL={name}\nHOME="{folder}"\n'
        if i:
            (folder / "fixture.env").write_text(variables)
        rows.append(dict(
            id=name, path=str(folder), comment="CLI worker" if i else "Local API",
            binBin=str(executable), binVersion=release(executable, base), binPath=str(executable.parent.parent),
            commandType="command", runCommand=COMMAND, runFile="", isService=i == 0, projectPort=ports[i],
            additionalProjectPorts=[] if i else [4000, 5000], configPath=[], logPath=[], pidPath="",
            envVarType="file" if i else "specify", envVar="" if i else variables,
            envFile="fixture.env" if i else "", isSudo=False, runInTerminal=False,
        ))
    assert rows[0]["binVersion"] != rows[1]["binVersion"], "Supply two distinct ERTS releases"
    return rows


def catalogs(base, env):
    # Mirror runtime-pages-profiles.mjs OTP catalog rows without invoking a real package manager.
    managers = base / "managers"
    (managers / "Cellar").mkdir(parents=True)
    brew = [dict(full_name=name, versions=dict(stable=version), installed=[dict(version=version)] if name == "erlang" else [])
            for name, version in (("erlang", "27.3.4"), ("erlang@26", "26.2.5"))]
    keg = managers / "Cellar/erlang/27.3.4"
    keg.mkdir(parents=True)
    (keg / "INSTALL_RECEIPT.json").write_text(json.dumps(dict(source=dict(tap="homebrew/core"))))
    metadata = dict(formulae=[dict(brew[0], name="erlang", tap="homebrew/core", outdated=False)])
    for name, cases in {
        "brew": f'''
            "--cellar") dirname "$0" | sed 's,$,/Cellar,' ;;
            "--prefix") dirname "$0" ;;
            "search -q --formula "*) echo erlang@26 ;;
            "info --json=v2 --formula homebrew/core/erlang"|"info --json=v2 --installed --formula") echo '{json.dumps(metadata)}' ;;
            "outdated --json=v2 --formula homebrew/core/erlang") echo '{json.dumps(dict(formulae=[]))}' ;;
            "info --json --formula erlang erlang@26") echo '{json.dumps(brew)}' ;;
        ''',
        "port": '''
            "search --name --line --regex "*) printf 'erlang\\t27.3.4\\tlang\\tThe Erlang Programming Language\\n' ;;
            "installed erlang") echo 'None of the specified ports are installed.' ;;
        ''',
    }.items():
        path = managers / name
        path.write_text('#!/bin/sh\ncase "$*" in\n' + cases + '\n*) exit 2 ;;\nesac\n')
        path.chmod(0o700)
    env["PATH"] = str(managers) + os.pathsep + env["PATH"]


def verify(base, bins, shots):
    home = base / "Library/Application Support/FlyEnv"
    owner = home / "erlang"
    owner.mkdir(parents=True)
    (owner / "initialized").touch()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update(node=False, erlang=True)
    visibility.write_text(json.dumps(settings))
    env = application_environment(base, base / "fnm", base / "nvm")
    for key in list(env):
        if key.startswith(("ERL_", "ERLZ_")):
            del env[key]
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base))
    catalogs(base, env)
    rows = projects(base, bins)
    doc = owner / "projects.json"
    doc.write_text(json.dumps(rows))
    ports = [row["projectPort"] for row in rows]
    launchers = owner / "project-runtimes"
    scroll = 'await app.scroll("id:project-scroll",940)\n' * 2
    enter = press("nav-erlang") + wait("erlang-tabs") + wait("project-row-erlang-0") + wait("project-row-erlang-1")
    check = ""
    for row in rows:
        key = quote(row["binBin"], safe="")
        check += (wait("select-" + key) + f'expect(app.count("id:select-{key}")).toBe(1)\n'
                  + f'expect(app.count("id:service-start-{key}")).toBe(0)\n'
                  + f'expect(app.accessibility("id:select-{key}").label.includes("{row["binVersion"]}")).toBe(true)\n')

    def shot(state):
        file = shots / f"{locale}-erlang-{state}.png"
        return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(file))})\n'

    def running(index, active):
        start, stop = ("启动", "停止") if locale == "zh" else ("Start", "Stop")
        return action("project-run-erlang-" + str(index), stop if active else start)

    # Production profile requests permission before adding this disposable directory to zsh.
    trust = ('app.onDialog(d=>d.message.includes(' + json.dumps(rows[1]["path"])
             + ')? "Confirm":"Cancel")\n')
    for locale in ("en", "zh"):
        zh = locale == "zh"
        (home / "settings.json").write_text(json.dumps(dict(
            locale="zh-CN" if zh else "en", theme="dark" if zh else "light", accent="#409eff")))
        with live_window("App.tsx", home, env=env, startup_timeout=900, private_profile=True) as steps:
            if zh:
                # Before visiting the module or its service tab, the sidebar must load both bindings.
                steps(wait("switch-erlang") + 'await app.waitUntil(()=>app.enabled("id:switch-erlang"))\n'
                      + press("switch-erlang"))
                reopened = [response(row) for row in rows]
                steps(enter + running(0, True) + running(1, True) + press("switch-erlang")
                      + running(0, False) + running(1, False))
                retired(reopened, ports, launchers)
                assert json.loads(doc.read_text()) == rows
                # Restore the second non-service row in the Vue comparison after the cold group check.
                steps(trust + scroll + press("project-edit-erlang-1") + wait("project-command")
                      + press("project-service") + press("project-save")
                      + 'await app.waitUntil(()=>!app.count("id:project-save"),{timeout:20000})\n'
                      + 'await app.scroll("id:project-scroll",-940)\n' * 2)
                rows[1]["isService"] = False
                assert json.loads(doc.read_text()) == rows
            steps(f'await app.setViewport({900 if zh else 1200},800)\n' + ("" if zh else enter)
                  + label("Erlang 项目" if zh else "Erlang Project")
                  + 'expect(app.count("id:tab-create")).toBe(0)\n' + running(0, False) + shot("list")
                  + scroll + 'await app.hover("id:project-more-erlang-0")\n' + wait("project-sort-erlang-0")
                  + wait("project-open-Sublime-erlang-0") + wait("project-terminal-erlang-0")
                  + 'expect(app.count("id:project-package-erlang-0")).toBe(0)\n'
                  + 'expect(app.count("id:project-open-RubyMine-erlang-0")).toBe(0)\n'
                  + shot("menu") + 'await app.keyboard.press("escape")\n'
                  + press("tab-service") + check
                  + label("备注" if zh else "Remark") + label("环境变量" if zh else "Env")
                  + label("别名" if zh else "Alias"))
            key = quote(rows[0]["binBin"], safe="")
            confirm = 'app.onDialog(()=>"Confirm")\n'
            if not zh:
                steps(press("service-directories") + wait("add-scan-directory")
                      + shot("directories") + press("close-scan-directories")
                      + f'expect(app.enabled("id:select-{key}")).toBe(false)\n' + press("note-" + key)
                      + f'await app.type("id:edit-note-{key}", "Local")\nawait app.submit("id:edit-note-{key}")\n'
                      + label("Local") + confirm + press("environment-" + key)
                      + f'await app.waitUntil(()=>app.accessibility("id:environment-{key}")?.label==="Environment variables set by FlyEnv",{{timeout:20000}})\n'
                      + 'await app.wait(4200)\n')
                assert (home / "command-env/env/erlang").resolve(strict=True) == Path(rows[0]["binPath"])
            steps(label("Local") + shot("service"))
            if not zh:
                steps(f'await app.hover("id:details-{key}")\n' + press("command-alias-" + key)
                      + press("alias-add") + wait("alias-name") + 'await app.type("id:alias-name","erltest")\n'
                      + confirm + press("alias-save") + label("erltest") + 'await app.wait(4200)\n'
                      + shot("alias") + press("alias-close"))
                wrapper = home / "command-env/alias/erltest"
                assert release(wrapper, base) == rows[0]["binVersion"]
                for filename in [".bashrc", ".zshrc"]:
                    assert (base / filename).read_text().count("# >>> FlyEnv managed commands >>>") == 1
            else:
                steps(label("erltest"))
            steps(press("tab-versions") + wait("tab-brew") + wait("tab-port")
                  + 'expect(app.count("id:tab-static")).toBe(0)\n'
                  + label("是否安装" if zh else "Installed")
                  + wait("copy-catalog-brew-erlang-27.3.4") + wait("copy-catalog-brew-erlang%4026-26.2.5")
                  + 'await app.waitUntil(()=>app.texts().filter(text=>text==="27.3.4").length>=2)\n' + shot("homebrew") + press("tab-port") + wait("copy-catalog-port-erlang-27.3.4")
                  + label("是否安装" if zh else "Installed") + shot("macports") + press("tab-projects"))
            if zh:
                continue

            # The shared project action opens the row menu before pressing Edit.
            steps(trust + scroll + press("project-edit-erlang-1")
                  + press("project-service") + wait("project-command") + press("project-save")
                  + 'await app.waitUntil(()=>!app.count("id:project-save"),{timeout:20000})\n' + running(1, False))
            rows[1]["isService"] = True
            assert json.loads(doc.read_text()) == rows
            steps(press("project-run-erlang-0") + running(0, True) + press("project-run-erlang-1")
                  + running(1, True) + shot("running"))
            first, second = [response(row) for row in rows]
            assert first != second
            steps(press("project-logs-erlang-0") + wait("project-log-editor") + shot("log")
                  + 'await app.keyboard.press("escape")\n'  + press("project-restart-erlang-0") + running(0, True))
            assert "Started erlang-0" in (owner / "project-logs/erlang-0.out.log").read_text()
            replacement = response(rows[0])
            assert replacement != first and response(rows[1]) == second
            retired([first], [])
            steps(press("project-run-erlang-0") + running(0, False) + running(1, True))
            retired([replacement], ports[:1])
            assert response(rows[1]) == second
            steps(press("project-run-erlang-0") + running(0, True) + press("nav-nginx") + wait("nginx-tabs"))
            final = [response(row) for row in rows]
            assert final[1] == second
            steps('let confirmed=false\napp.onDialog(()=>{confirmed=true;return "Confirm"})\n'
                  + press("sidebar-exit") + 'await app.waitUntil(()=>confirmed)\nawait app.wait(1500)\n',
                  expect_exit=True)
            # Check before live_window sends SIGINT to the development host.
            retired(final, ports, launchers)
        print("Erlang confirmed application exit released both services", flush=True)
    retired([], ports, launchers)
    print("Erlang projects, two ERTS releases, isolated catalogs, independent restart and sidebar reopen passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--erl", type=Path, nargs=2, default=[
        Path("/opt/homebrew/opt/erlang@28/bin/erl"), Path("/opt/local/bin/erl")])
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-profile-") as temporary:
        verify(Path(temporary).resolve(), args.erl, output)
