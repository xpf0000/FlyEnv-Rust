"""Exercise Erlang, Ruby and Perl catalog confirmations and managed PTYs using private macOS manager fixtures."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import runpy
import shlex
import shutil
from tempfile import TemporaryDirectory
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

ui = runpy.run_path(str(Path(__file__).with_name("verify-bun-deno.py")))
wait, press, action = (ui[key] for key in ("wait", "press", "action"))

MANAGER = Path(__file__).resolve().parents[1] / "fixtures/language-runtime/package-manager.py"
CASES = {
    "erlang": dict(formula="erlang@26", version="26.2.5", stable="27.3.4", executable="erl",
                   search="brew search -q --formula /^erlang@[0-9.]+$/", info="brew info --json --formula erlang erlang@26",
                   arg="-version", banner="BEAM emulator version 14.2.5", detected="14.2.5",
                   port="erlang", port_version="27.3.4", port_search="port search --name --line --regex ^erlang[0-9]*$",
                   category="lang", description="The Erlang Programming Language", ignored="erlang26",
                   system="/opt/local/lib/erlang/bin/erl"),
    "ruby": dict(formula="ruby@3.3", version="3.3.5", stable="3.4.5", executable="ruby",
                 search="brew search -q --formula /^ruby@[0-9.]+$/", info="brew info --json --formula ruby ruby@3.3",
                 arg="-v", banner="ruby 3.3.5 (release) [arm64-darwin]", detected="3.3.5",
                 port="ruby33", port_version="3.3.5", port_search="port search --name --line --regex ^ruby[0-9]*$",
                 category="lang ruby", description="Powerful and clean object-oriented scripting language",
                 ignored="ruby32"),
    "perl": dict(formula="perl", version="5.42.0", stable="5.42.0", executable="perl", info="brew info --json --formula perl",
                 arg="--version", banner="This is perl 5, version 42, subversion 0 (v5.42.0) built for darwin", detected="5.42.0",
                 port="perl5.38", port_version="5.38.2", port_search="port search --name --line --regex ^perl[0-9.]+$",
                 category="lang", description="Practical Extraction and Report Language", ignored="perl5.34",
                 system="/opt/local/bin/perl5.38"),
}


def decision(command, confirm):
    # Check the complete pinned command *before* allowing the application to open a PTY.
    message = json.dumps("Run this package operation?\n" + command)
    reply = "Confirm" if confirm else "Cancel"
    return f'''let shown=null
app.onDialog(d=>{{
  shown=d.message
  return shown==={message} ? "{reply}" : "Cancel"
}})
'''


def launcher_identity(path):
    if not path or not path.exists():
        return None
    # Reading a real launcher can advance its access time.
    meta = path.stat()
    return meta.st_dev, meta.st_ino, meta.st_mode, meta.st_mtime_ns, hashlib.sha256(path.read_bytes()).digest()


def verify(base, shots, module="erlang"):
    data = dict(CASES[module], module=module)
    formula, tool = data["formula"], data["port"]
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update({"node": False, module: True})
    visibility.write_text(json.dumps(settings))
    (home / "settings.json").write_text(json.dumps(dict(locale="en", theme="light", accent="#409eff")))
    user = base / "user"
    user.mkdir()
    env = application_environment(base, base / "fnm", base / "nvm")
    managers = base / "private managers"
    cellar = managers / "Cellar"
    cellar.mkdir(parents=True)
    (managers / "catalog-fixture.json").write_text(json.dumps(data))
    env.update(PATH=str(managers) + os.pathsep + env["PATH"], HOME=str(user), ZDOTDIR=str(user),
               CFFIXED_USER_HOME=str(user), HOMEBREW_CELLAR=str(cellar), HOMEBREW_CACHE=str(base / "cache"))
    for name in ("brew", "port"):
        path = managers / name
        shutil.copyfile(MANAGER, path)
        path.chmod(0o700)
        assert shutil.which(name, path=env["PATH"]) == str(path)
    pty = managers / "pty"
    calls = managers / "calls"
    runtime = cellar / formula / data["version"] / "bin" / data["executable"]
    selected = "select-" + quote(str(runtime), safe="")
    encoded = quote(formula, safe="")
    brew = "change-brew-" + encoded
    port = "change-port-" + tool
    # Erlang and Perl use the real launcher as a read-only marker. Ruby
    # consults a per-port installation list, supplied by the private fixture.
    system = Path(data["system"]) if "system" in data else None
    identity = launcher_identity(system)
    present = module == "ruby" or bool(identity)
    verb = "uninstall --follow-dependents" if present else "install"
    port_label = "Uninstall" if present else "Install"

    def shot(state):
        return f'await app.screenshot({json.dumps(str(shots / (module + "-" + state + ".png")))})\n'

    def request(button, command, confirm=True):
        expected = json.dumps("Run this package operation?\n" + command)
        return (decision(command, confirm) + press(button)
                + 'await app.waitUntil(()=>shown!==null)\n' + f'expect(shown).toBe({expected})\n')

    def finish(button, expected, code, screenshot):
        history = (press("sidebar-activity") +
                   f'await app.waitUntil(()=>app.texts().some(s=>s.includes("Exited ({code})")))\n'
                   + 'await app.keyboard.press("escape")\n') if code else ""
        return (wait("brew-task-terminal")
                + 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:24000})\n'
                + press("brew-task-end") + action(button, expected) + history + shot(screenshot))

    def cancel(button, command, expected):
        before = pty.read_bytes() if pty.exists() else b""
        steps(request(button, command, False) + action(button, expected)
              + 'expect(app.count("id:brew-task-terminal")).toBe(0)\n')
        assert (pty.read_bytes() if pty.exists() else b"") == before

    def refreshed(after, query):
        records = calls.read_text().splitlines()
        assert query in records[len(records) - records[::-1].index(after):], records

    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(press("nav-" + module) + wait(module + "-tabs")
              + 'expect(app.texts().some(text=>text.includes("missing field"))).toBe(false)\n'
              + press("tab-service") + wait("service-refresh")
              + press("tab-versions") + wait("tab-brew") + wait("tab-port")
              + 'expect(app.count("id:tab-static")).toBe(0)\n' + wait("copy-catalog-brew-" + module + "-" + data["stable"])
              + wait("copy-catalog-brew-" + encoded + "-" + data["version"]) + action(brew, "Install"))
        expected_pty = []
        for operation, next_action in (("install", "Uninstall"), ("uninstall", "Install")):
            args = operation + " --formula --verbose homebrew/core/" + formula
            command = shlex.quote(str(managers / "brew")) + " " + args
            if operation == "uninstall":
                cancel(brew, command, "Uninstall")
                assert runtime.exists()
            start = (request(brew, command) if operation == "uninstall" else
                     'app.onDialog(()=>"Cancel")\n' + press(brew))
            steps(start + wait("brew-task-terminal") + shot("brew-pty-" + operation)
                  + finish(brew, next_action, 0, "brew-" + operation))
            expected_pty.append("brew " + args)
            assert pty.read_text().splitlines() == expected_pty
            refreshed(expected_pty[-1], data["info"])
            assert runtime.is_file() == (operation == "install")
            installed = (wait(selected) + f'expect(app.accessibility("id:{selected}").label.includes("{data["detected"]}")).toBe(true)\n'
                         if operation == "install" else f'expect(app.count("id:{selected}")).toBe(0)\n')
            steps(press("tab-service") + wait("service-refresh") + installed + shot("service-" + operation)
                  + press("tab-versions") + action(brew, next_action))

        prefix = shlex.quote(str(managers / "port"))
        command = f"{prefix} clean -v {tool}\n{prefix} {verb} -v {tool}"
        steps(press("tab-port") + action(port, port_label) + wait("copy-catalog-port-" + tool + "-" + data["port_version"])
              + f'expect(app.count("id:change-port-{data["ignored"]}")).toBe(0)\n'
              + (ui["label"]("3.3.5_0") + ui["label"]("Active · 3.3.5_0") if module == "ruby" else
                 f'expect(app.count("id:port-installed-{tool}")).toBe({int(present)})\n'))
        if present:
            cancel(port, command, port_label)
        def port_start():
            return request(port, command) if present else 'app.onDialog(()=>"Cancel")\n' + press(port)
        failure = managers / "fail-clean"
        failure.touch()
        steps(port_start() + finish(port, port_label, 23, "port-clean-failed"))
        expected_pty.append(f"port clean -v {tool}")
        assert pty.read_text().splitlines() == expected_pty and not (managers / "port-action").exists()
        refreshed(expected_pty[-1], data["port_search"])
        failure.unlink()
        steps(port_start() + finish(port, port_label, 0, "port-retry"))
        expected_pty.extend([f"port clean -v {tool}", f"port {verb} -v {tool}"])
        assert pty.read_text().splitlines() == expected_pty
        assert (managers / "port-action").read_text() == verb.split()[0]
        refreshed(expected_pty[-1], data["port_search"])
    assert launcher_identity(system) == identity
    if module == "ruby":
        assert "port installed ruby33" in calls.read_text().splitlines()
    else:
        assert "port installed" not in calls.read_text()
    if "search" not in data:
        assert "brew search " not in calls.read_text()
    print(module, "private PTYs, catalog and installed refresh, cancel, clean failure and retry passed:", expected_pty)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--module", choices=CASES, default="erlang")
    args = parser.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(exist_ok=True, parents=True)
    with TemporaryDirectory(prefix="flyenv-" + args.module + "-catalog-", dir="/tmp") as tmp:
        verify(Path(tmp).resolve(), output, args.module)
