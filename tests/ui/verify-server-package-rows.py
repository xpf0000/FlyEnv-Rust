"""Drive Nginx and Redis package rows in normal macOS windows with real read-only or private managers."""
import argparse
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", required=True, type=Path)
parser.add_argument("--mode", choices=["system", "controlled", "both"], default="both")
opts = parser.parse_args()
images = opts.screenshots_dir.resolve()
images.mkdir(parents=True, exist_ok=True)


def press(identity):
    return f'await app.press("id:{identity}")\n'


def wait(identity):
    return f'await app.waitFor("id:{identity}",{{timeout:60000}})\n'


def system_row(module, source, env):
    bin = shutil.which(source, path=env["PATH"])
    def read(*args):
        return subprocess.check_output([bin, *args], env=env, text=True, timeout=50)
    if source == "brew":
        formula = json.loads(read("info", "--json", "--formula", module))[0]
        return formula["full_name"], formula["versions"]["stable"], bool(formula["installed"])
    output = read("search", "--name", "--line", "--regex", "^" + module + "[0-9]*$")
    name, version, _, _ = next(line.split("\t", 3) for line in output.splitlines() if line.startswith(module + "\t"))
    installed = any(line.strip().startswith(name + " @") for line in read("installed", name).splitlines())
    return name, version, installed


def run(mode):
    with tempfile.TemporaryDirectory(prefix="flyenv-server-rows-") as directory:
        base = Path(directory).resolve()
        home = base / "data"
        home.mkdir()
        show_node_navigation(home)
        visible = home / "module-visibility.json"
        settings = json.loads(visible.read_text())
        settings["showItem"].update({"nginx": True, "redis": True, "node": False})
        visible.write_text(json.dumps(settings))
        env = application_environment(base, base/"fnm", base/"nvm")
        (base/"user").mkdir()
        env.update(HOME=str(base/"user"), HOMEBREW_CACHE=str(base/"cache"),
                   HOMEBREW_NO_AUTO_UPDATE="1", HOMEBREW_NO_ANALYTICS="1", HOMEBREW_NO_ENV_HINTS="1", LC_ALL="C")
        managers = base / "manager tools"
        if mode == "controlled":
            managers.mkdir()
            (managers/"isolated-test").touch()
            (managers/"Cellar").mkdir()
            for source in ["brew", "port"]:
                path = managers/source
                shutil.copyfile(root/"tests/fixtures/server-catalog/manager.py", path)
                path.chmod(0o700)
            env["PATH"] = str(managers) + os.pathsep + env["PATH"]
        preserved = {}
        with live_window("App.tsx", home, env=env, startup_timeout=600) as steps:
            for module in ["nginx", "redis"]:
                steps(wait("nav-" + module) + press("nav-" + module) + wait(module + "-tabs"))
                if mode == "controlled":
                    exe = shutil.which("redis-server" if module == "redis" else "nginx", path=env["PATH"])
                    assert exe, "A real installed service is required to check selection preservation"
                    ids = ["id:select-" + quote(str(path), safe="") for path in [exe, Path(exe).resolve()]]
                    steps(press("tab-service") + 'const ids=' + json.dumps(ids) + '\n'
                          + 'await app.waitUntil(()=>ids.some(id=>app.shows(id)),{timeout:25000})\n'
                          + 'const selected=ids.find(id=>app.shows(id))\nawait app.press(selected)\n'
                          + 'await app.waitUntil(()=>app.accessibility(selected)?.selected===true)\n')
                    profile = home/("nginx-preferences.json" if module == "nginx" else "redis/preferences.json")
                    deadline = time.monotonic() + 8
                    while time.monotonic() < deadline:
                        if profile.exists():
                            saved = json.loads(profile.read_text())
                            if saved.get("selected") in [exe, str(Path(exe).resolve())]:
                                preserved[profile] = saved
                                break
                        time.sleep(0.05)
                    assert profile in preserved, "The explicit service selection did not reach disk"
                steps(press("tab-versions"))
                for source in ["brew", "port"]:
                    if mode == "system":
                        name, version, installed = system_row(module, source, env)
                    elif module == "nginx":
                        name, version, installed = module, "1.28.0", False
                    else:
                        name = "fixture/cache/redis@7" if source == "brew" else "redis7"
                        version, installed = "7.4.7", False
                    identity = "change-" + source + "-" + quote(name, safe="")
                    executable = shlex.quote(shutil.which(source, path=env["PATH"]))
                    if source == "port" and executable == "/opt/local/bin/port":
                        executable = "/usr/bin/sudo " + executable
                    def command(remove):
                        verb = "uninstall" if remove else "install"
                        if source == "brew":
                            return f"{executable} {verb} {name}"
                        if remove:
                            verb += " --follow-dependents"
                        return f"{executable} clean -v {name}\n{executable} {verb} -v {name}"
                    def inspect(command):
                        return ('expect(app.dialogs().some(d=>Object.values(d).some(value=>'
                                'typeof value==="string" && value.includes('+json.dumps(command)+')))).toBe(true)\n')
                    steps(press("tab-" + source) + wait(identity) + wait("copy-catalog-" + source + "-" + quote(name, safe="") + "-" + version)
                          + 'app.onDialog(()=>"Cancel")\n' + press(identity) + inspect(command(installed)))
                    if module == "nginx" and source == "brew":
                        steps(wait("brew-shell") + wait("brew-install") + wait("tab-static"))
                    if mode == "system":
                        steps('await app.screenshot(' + json.dumps(str(images/f"{module}-{source}-row.png")) + ')')
                        print("Read-only", module, source, name, version, "installed", installed, flush=True)
                    else:
                        marker = managers/(source+"-"+name.split("/")[-1])
                        assert not marker.exists()
                        for remove in [False, True]:
                            next_action = "Install" if remove else "Uninstall"
                            steps('app.onDialog(()=>"Confirm")\n' + press(identity) +
                                  wait("terminal-hide") + inspect(command(remove)) + press("terminal-hide") +
                                  'await app.waitUntil(()=>app.accessibility("id:'+identity+'")?.label==="' + next_action + '",{timeout:40000})\n')
                            assert marker.exists() != remove
                        print("Private PTY", module, source, name, "installed and removed", flush=True)
        if mode == "controlled":
            calls = (managers/"calls").read_text().splitlines()
            assert all(not line.startswith("brew tap") for line in calls)
            for command in ["brew install nginx", "brew uninstall fixture/cache/redis@7",
                            "port uninstall --follow-dependents -v nginx", "port install -v redis7"]:
                assert calls.count(command) == 1, command
        for profile in [home/"nginx-preferences.json", home/"redis/preferences.json"]:
            if profile.exists():
                if mode == "controlled":
                    assert json.loads(profile.read_text()) == preserved[profile], profile
                else:
                    assert not json.loads(profile.read_text()).get("selected"), profile
        print("Passed normal Nginx and Redis package rows", mode, flush=True)


for mode in (["system", "controlled"] if opts.mode == "both" else [opts.mode]):
    run(mode)
