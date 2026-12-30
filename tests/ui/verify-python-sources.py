"""Verify Python versions in the normal macOS window using real read-only commands and a controlled PTY."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from native_window import live_window, root
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
args = parser.parse_args()
screens = args.screenshots_dir.resolve()
screens.mkdir(exist_ok=True, parents=True)


def press(id):
    return f'await app.press("id:{id}")\n'


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:40000}})\n'


def shot(file):
    return "await app.screenshot(" + json.dumps(str(screens / file)) + ")\n"


def prepare(base):
    data = base / "data"
    data.mkdir()
    show_node_navigation(data, python=True)
    env = application_environment(base, base / "fnm", base / "nvm")
    local = base / "home"
    local.mkdir()
    env.update(HOME=str(local), HOMEBREW_CACHE=str(base / "cache"), HOMEBREW_LOGS=str(base / "logs"),
               HOMEBREW_NO_AUTO_UPDATE="1", HOMEBREW_NO_ANALYTICS="1", LC_ALL="C")
    return data, env


with tempfile.TemporaryDirectory(prefix="flyenv-python-sources-") as tmp:
    base = Path(tmp).resolve()
    data, env = prepare(base)
    brew = subprocess.run(["brew", "search", "-q", "--formula", "/^python(@[0-9][0-9.]*)?$/"],
                          text=True, capture_output=True, env=env, check=True, timeout=40)
    assert any(name == "python" or name.startswith("python@") for name in brew.stdout.split())
    port = subprocess.check_output(["port", "search", "--name", "--line", "--regex", "^python[0-9]*$"],
                                   env=env, text=True, timeout=30)
    assert "python313\t" in port and "An interpreted, object-oriented programming language" in port
    with live_window("App.tsx", data, env=env, startup_timeout=420) as steps:
        steps(wait("nav-python") + press("nav-python") + wait("python-tabs") + press("tab-versions")
              + press("tab-brew") + 'await app.waitUntil(()=>app.texts().some(s=>/^python(@[0-9].*)?$/.test(s)),{timeout:40000})\n'
              + shot("python-brew-versions.png") + press("tab-port") + wait("change-port-python313")
              + shot("python-port-versions.png"))
    print("Native window displayed real Homebrew and MacPorts Python rows.", flush=True)

with tempfile.TemporaryDirectory(prefix="flyenv-python-port-") as tmp:
    base = Path(tmp).resolve()
    data, env = prepare(base)
    manager = base / "a test manager's prefix"
    manager.mkdir()
    (manager / "isolated-test").touch()
    framework = Path("/opt/local/Library/Frameworks/Python.framework/Versions")
    releases = [p.parent.name for p in framework.glob("*.*/Python")
                if p.parent.name.replace(".", "").isdigit()]
    assert releases and not (framework / "3.999/Python").exists(), "Needs a MacPorts Python Framework"
    (manager / "installed-release").write_text(releases[0] + ".0")
    executable = manager / "port"
    shutil.copyfile(root / "tests/fixtures/python-catalog/port", executable)
    executable.chmod(0o700)
    env["PATH"] = str(manager) + os.pathsep + env["PATH"]
    assert shutil.which("port", path=env["PATH"]) == str(executable)
    (data / "settings.json").write_text(json.dumps(dict(locale="en",theme="light",accent="#409eff")))
    row = "change-port-python313"
    with live_window("App.tsx", data, env=env, startup_timeout=420) as steps:
        steps(wait("nav-python") + press("nav-python") + wait("python-tabs") + press("tab-versions")
              + press("tab-port") + wait(row))
        assert not (manager / "port-installed").exists()
        for verb, expected in [("install", "Uninstall"), ("uninstall --follow-dependents", "Install")]:
            prefix = "'" + str(executable).replace("'", "'\\''") + "'"
            command = f"{prefix} clean -v python313 py313-pip\n{prefix} {verb} -v python313 py313-pip"
            # The Port page starts installs directly. Only uninstall asks for confirmation.
            if expected == "Install":
                message = json.dumps("Run this package operation?\n" + command)
                cancel = ('let shown=null\napp.onDialog(d=>{shown=d.message;return "Cancel"})\n'
                          + press(row) + f'await app.waitUntil(()=>shown==={message})\n'
                          + 'expect(app.count("id:brew-task-terminal")).toBe(0)\n')
                steps(cancel)
                assert (manager / "port-installed").exists()
                decision = f'app.onDialog(d=>d.message==={message} ? "Confirm":"Cancel")\n'
            else:
                decision = 'app.onDialog(()=>"Cancel")\n'
            steps(decision + press(row) + wait("brew-task-terminal")
                  + 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:24000})\n'
                  + press("brew-task-end") + f'await app.waitUntil(()=>app.accessibility("id:{row}")?.label==="{expected}",{{timeout:30000}})\n')
            assert (manager / "port-installed").exists() == (expected == "Uninstall")
        calls = (manager / "calls").read_text().splitlines()
        assert not any(line.startswith("port installed ") for line in calls)
        assert calls.count("port clean -v python313 py313-pip") == 2
        assert calls.count("port install -v python313 py313-pip") == 1
        assert calls.count("port uninstall --follow-dependents -v python313 py313-pip") == 1
    print("Controlled MacPorts install and uninstall each checked the full interpreter and pip argv.", flush=True)
