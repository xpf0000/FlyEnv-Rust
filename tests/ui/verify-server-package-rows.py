"""Drive server package rows in normal macOS windows with read-only or private managers."""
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

from migration_probes import nginx_brew_table
from native_window import live_window, root
from postgresql_fixture import prepare_cluster
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", required=True, type=Path)
parser.add_argument("--mode", choices=["system", "controlled", "both"], default="both")
parser.add_argument("--modules", nargs="+", choices=["nginx", "redis", "postgresql", "etcd"], default=["nginx", "redis"])
parser.add_argument("--pg-ctl", type=Path, default=Path("/opt/homebrew/opt/postgresql@17/bin/pg_ctl"))
parser.add_argument("--etcd", type=Path, help="Private copy source for the controlled Etcd selection test")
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
        formula = json.loads(read("info", "--json", "--formula", "postgresql@17" if module == "postgresql" else module))[0]
        return formula["full_name"], formula["versions"]["stable"], bool(formula["installed"])
    output = read("search", "--name", "--line", "--regex", "^" + module + "[0-9]*$")
    port = "postgresql17" if module == "postgresql" else module
    name, version, _, _ = next(line.split("\t", 3) for line in output.splitlines() if line.startswith(port + "\t"))
    if module == "nginx":
        return name, version, (Path("/opt/local/sbin") / name).exists()
    installed = any(line.strip().startswith(name + " @") for line in read("installed", name).splitlines())
    return name, version, installed


def run(mode):
    nginx_port = Path("/opt/local/sbin/nginx").exists()
    with tempfile.TemporaryDirectory(prefix="flyenv-server-rows-") as directory:
        base = Path(directory).resolve()
        home = base / "data"
        home.mkdir()
        show_node_navigation(home)
        visible = home / "module-visibility.json"
        settings = json.loads(visible.read_text())
        settings["showItem"].update({module: module in opts.modules for module in ("nginx", "redis", "postgresql", "etcd")})
        settings["showItem"]["node"] = False
        visible.write_text(json.dumps(settings))
        zh = mode == "system" and opts.modules == ["postgresql"]
        if zh:
            (home / "settings.json").write_text(json.dumps(dict(locale="zh-CN", theme="light", accent="#409eff")))
        env = application_environment(base, base/"fnm", base/"nvm")
        (base/"user").mkdir()
        env.update(HOME=str(base/"user"), HOMEBREW_CACHE=str(base/"cache"),
                   HOMEBREW_NO_AUTO_UPDATE="1", HOMEBREW_NO_ANALYTICS="1", HOMEBREW_NO_ENV_HINTS="1", LC_ALL="C")
        if "postgresql" in opts.modules and mode == "controlled":
            env["PATH"] = str(opts.pg_ctl.resolve(strict=True).parent) + os.pathsep + env["PATH"]
        if "etcd" in opts.modules and mode == "controlled":
            assert opts.etcd, "Provide --etcd to test preservation of an installed Etcd server"
            directory = base / "legacy/app/etcd/local"
            directory.mkdir(parents=True)
            shutil.copy2(opts.etcd.resolve(strict=True), directory / "etcd")
            env["PATH"] = str(directory) + os.pathsep + env["PATH"]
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
        documents = {}
        with live_window("App.tsx", home, env=env, startup_timeout=600) as steps:
            for module in opts.modules:
                if module == "postgresql":
                    steps('await app.setViewport(1448,949)\nawait app.waitFor("id:sidebar")\n'
                          'if(!app.count("id:nav-postgresql")) await app.scroll("id:sidebar",650)')
                steps(wait("nav-" + module) + press("nav-" + module) + wait(module + "-tabs"))
                if mode == "controlled":
                    tools = {"nginx": "nginx", "redis": "redis-server", "postgresql": "pg_ctl", "etcd": "etcd"}
                    exe = shutil.which(tools[module], path=env["PATH"])
                    assert exe, "A real installed service is required to check selection preservation"
                    ids = ["id:select-" + quote(str(path), safe="") for path in [exe, Path(exe).resolve()]]
                    steps(press("tab-service") + 'const ids=' + json.dumps(ids) + '\n'
                          + 'await app.waitUntil(()=>ids.some(id=>app.shows(id)),{timeout:25000})\n'
                          + 'const selected=ids.find(id=>app.shows(id))\nawait app.press(selected)\n'
                          + 'await app.waitUntil(()=>app.accessibility(selected)?.selected===true)\n')
                    profile = home/("nginx-preferences.json" if module == "nginx" else module + "/preferences.json")
                    deadline = time.monotonic() + 8
                    while time.monotonic() < deadline:
                        if profile.exists():
                            saved = json.loads(profile.read_text())
                            if saved.get("selected") in [exe, str(Path(exe).resolve())]:
                                preserved[profile] = saved
                                break
                        time.sleep(0.05)
                    assert profile in preserved, "The explicit service selection did not reach disk"
                    if module == "postgresql":
                        steps(wait("postgresql-data-directory"))
                        version = subprocess.check_output([exe, "--version"], text=True).split()[2]
                        directory = home / module / (module + version.split(".")[0])
                        prepare_cluster(Path(exe), directory)
                        for path in [directory / "PG_VERSION", directory / "postgresql.conf", directory / "global" / "pg_control"]:
                            documents[path] = path.read_bytes()
                elif module == "nginx":
                    profile = home/"nginx-preferences.json"
                    deadline = time.monotonic() + 15
                    while not profile.exists():
                        assert time.monotonic() < deadline, "Missing automatic Nginx selection"
                        time.sleep(0.05)
                    preserved[profile] = json.loads(profile.read_text())
                    assert Path(preserved[profile]["selected"]).is_file()
                steps(press("tab-versions"))
                for source in (["brew"] if module == "etcd" else ["brew", "port"]):
                    if mode == "system":
                        name, version, installed = system_row(module, source, env)
                    elif module == "etcd":
                        name, version, installed = module, "3.7.4", False
                    elif module == "nginx":
                        name, version, installed = module, "1.28.0", source == "port" and nginx_port
                    elif module == "postgresql":
                        name = "postgresql@17" if source == "brew" else "postgresql17"
                        version, installed = "17.10", False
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
                            target = name if "/" in name else "homebrew/core/" + name
                            return f"{executable} {verb} --formula --verbose {target}"
                        if remove:
                            verb += " --follow-dependents"
                        return f"{executable} clean -v {name}\n{executable} {verb} -v {name}"
                    def inspect(command):
                        return ('expect(app.dialogs().some(d=>Object.values(d).some(value=>'
                                'typeof value==="string" && value.includes('+json.dumps(command)+')))).toBe(true)\n')
                    inline = module == "postgresql" and source == "brew"
                    # Inline Homebrew installs start immediately. Never press Install on a system manager.
                    steps(press("tab-" + source) + wait(identity) + wait("copy-catalog-" + source + "-" + quote(name, safe="") + "-" + version))
                    if module == "postgresql":
                        label = ("卸载" if installed else "安装") if zh else ("Uninstall" if installed else "Install")
                        steps('await app.wait(400)\n'
                              + f'expect(app.accessibility("id:{identity}")?.label).toBe("{label}")\n'
                              + 'const names=app.texts().filter(t=>/^postgresql@?[0-9]+$/.test(t))\n'
                              + f'const rows=names.map(t=>app.layout("id:change-{source}-"+encodeURIComponent(t)))\n'
                              + 'expect(rows.length>0).toBe(true)\n'
                              'for(let i=1;i<rows.length;i++){\n'
                              '  if(names[i].includes("@")) expect(Number(names[i-1].split("@")[1])>Number(names[i].split("@")[1])).toBe(true)\n'
                              '  expect(Math.abs(rows[i].y-rows[0].y-i*55.2)<1).toBe(true)\n'
                              '}')
                    if not inline or installed:
                        cancel = "取消" if zh else "Cancel"
                        steps(f'app.onDialog(()=>"{cancel}")\n' + press(identity) + inspect(command(installed)))
                    if module == "etcd":
                        steps('expect(app.count("id:tab-port")).toBe(0)\n'
                              + press("copy-catalog-brew-etcd-" + version))
                        expected_copy = "brew " + ("uninstall" if installed else "install") + " etcd"
                        deadline = time.monotonic() + 5
                        while subprocess.check_output(["/usr/bin/pbpaste"], text=True) != expected_copy:
                            assert time.monotonic() < deadline, "Etcd command not found on macOS pasteboard"
                            time.sleep(0.05)
                    if module == "nginx" and source == "brew":
                        steps(wait("tab-static") + nginx_brew_table())
                    if mode == "system":
                        steps('await app.screenshot(' + json.dumps(str(images/f"{module}-{source}-row.png")) + ')')
                        if inline and installed:
                            update = "upgrade-brew-" + quote(name, safe="")
                            steps(f'if(app.count("id:{update}") && app.enabled("id:{update}")){{\n'
                                  + press(update) + wait("brew-upgrade-dialog")
                                  + 'await app.screenshot(' + json.dumps(str(images/"postgresql-update.png")) + ')\n'
                                  + press("brew-upgrade-cancel") + 'expect(app.count("id:brew-task-terminal")).toBe(0)\n}')
                        print("Read-only", module, source, name, version, "installed", installed, flush=True)
                    else:
                        marker = managers/(source+"-"+name.split("/")[-1])
                        assert not marker.exists()
                        # The isolated manager cannot change /opt/local/sbin. Test the
                        # action for this host and verify its private PTY independently.
                        presence = module == "nginx" and source == "port"
                        if presence and installed:
                            marker.touch()
                        for remove in ([installed] if presence else [False, True]):
                            next_action = "Install" if remove else "Uninstall"
                            if presence:
                                next_action = "Uninstall" if installed else "Install"
                            if inline:
                                steps('app.onDialog(()=>"Confirm")\n' + press(identity) + wait("brew-task-terminal") +
                                      'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:45000})\n'
                                      + press("brew-task-end") + wait(identity))
                            else:
                                steps('app.onDialog(()=>"Confirm")\n' + press(identity) +
                                      wait("terminal-hide") + inspect(command(remove)) + press("terminal-hide"))
                            if presence:
                                deadline = time.monotonic() + 10
                                while marker.exists() == remove:
                                    assert time.monotonic() < deadline, "Missing private MacPorts operation"
                                    time.sleep(0.05)
                                assert Path("/opt/local/sbin/nginx").exists() == installed
                            steps('await app.waitUntil(()=>app.accessibility("id:'+identity+'")?.label==="' + next_action + '",{timeout:40000})\n')
                            assert marker.exists() != remove
                        print("Private PTY", module, source, name, "presence checked" if presence else "installed and removed", flush=True)
        if mode == "controlled":
            calls = (managers/"calls").read_text().splitlines()
            assert all(not line.startswith("brew tap") for line in calls)
            expected = {"etcd": ["brew install --formula --verbose homebrew/core/etcd",
                                 "brew uninstall --formula --verbose homebrew/core/etcd"],
                        "nginx": ["brew install --formula --verbose homebrew/core/nginx", "brew uninstall --formula --verbose homebrew/core/nginx", "port clean -v nginx",
                                  "port uninstall --follow-dependents -v nginx" if nginx_port else "port install -v nginx"],
                        "redis": ["brew uninstall --formula --verbose fixture/cache/redis@7", "port install -v redis7"],
                        "postgresql": ["brew install --formula --verbose homebrew/core/postgresql@17", "brew uninstall --formula --verbose homebrew/core/postgresql@17",
                                       "port clean -v postgresql17", "port install -v postgresql17",
                                       "port uninstall --follow-dependents -v postgresql17"]}
            for module in opts.modules:
                for command in expected[module]:
                    times = 2 if command.startswith("port clean") and module != "nginx" else 1
                    assert calls.count(command) == times, command
            for path, contents in documents.items():
                assert path.read_bytes() == contents, path
        for module in opts.modules:
            profile = home/("nginx-preferences.json" if module == "nginx" else module + "/preferences.json")
            if profile.exists():
                if profile in preserved:
                    assert json.loads(profile.read_text()) == preserved[profile], profile
                else:
                    assert not json.loads(profile.read_text()).get("selected"), profile
        print("Passed normal package rows", ", ".join(opts.modules), mode, flush=True)


for mode in (["system", "controlled"] if opts.mode == "both" else [opts.mode]):
    run(mode)
