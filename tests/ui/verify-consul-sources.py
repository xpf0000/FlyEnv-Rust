"""Exercise Consul prebuilt ZIP and manager rows on macOS without changing system packages."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile
import time

from native_window import live_window, root
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--archive", type=Path, required=True)
parser.add_argument("--other-bin", type=Path, required=True)
parser.add_argument("--screenshots-dir", type=Path, required=True)
args = parser.parse_args()
shots = args.screenshots_dir.resolve()
shots.mkdir(parents=True, exist_ok=True)
version = args.archive.stem.removeprefix("consul-")
assert all(n.isdigit() for n in version.split(".")) and args.archive.name == f"consul-{version}.zip"
package = "package-" + version
brew = "change-brew-hashicorp%2Ftap%2Fconsul"


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:30000}})\n'


def click(name):
    return wait(name) + f'await app.press("id:{name}")\n'


def action(name, label):
    return (f'await app.waitUntil(()=>app.count("id:{name}")>0 && app.enabled("id:{name}") && '
            f'app.accessibility("id:{name}")?.label==="{label}",{{timeout:80000}})\n')


def archive_action(verb):
    return action(package, f"{verb} Consul-{version}")


def shot(name):
    return ('if(app.count("id:notice-close")) await app.press("id:notice-close")\n'
            + f'await app.screenshot({json.dumps(str(shots / ("consul-versions-" + name + ".png")))})\n')


def copied(expected):
    deadline = time.monotonic() + 5
    while subprocess.check_output(["/usr/bin/pbpaste"], text=True) != expected:
        assert time.monotonic() < deadline, expected
        time.sleep(0.05)


def change(name, command, completed):
    steps('app.onDialog(()=>"Confirm")\n' + click(name) + wait("terminal-hide")
          + 'expect(app.dialogs().some(d=>Object.values(d).some(v=>typeof v==="string" && v.includes('
          + json.dumps(command) + ')))).toBe(true)\n' + click("terminal-hide") + completed)


with tempfile.TemporaryDirectory(prefix="consul-sources-", dir="/tmp") as tmp:
    base = Path(tmp).resolve()
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    visible = home / "module-visibility.json"
    settings = json.loads(visible.read_text())
    settings["showItem"].update(consul=True, node=False)
    visible.write_text(json.dumps(settings))
    env = application_environment(base, base / "fnm", base / "nvm")
    manager = base / "private managers"
    manager.mkdir()
    (manager / "isolated-test").touch()
    (manager / "Cellar").mkdir()
    for name in ("brew", "port"):
        path = manager / name
        shutil.copyfile(root / "tests/fixtures/server-catalog/manager.py", path)
        path.chmod(0o700)
    env["PATH"] = str(manager) + os.pathsep + env["PATH"]
    for name in ("brew", "port"):
        assert shutil.which(name, path=env["PATH"]) == str(manager / name)
    owner = home / "consul"
    preferences = owner / "preferences.json"
    installed = owner / "packages" / ("consul-" + version)
    binary = installed / "consul"
    cache = owner / "cache" / args.archive.name
    enter = click("nav-consul")
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(enter + archive_action("Install") + 'expect(app.accessibility("id:tab-static").selected).toBe(true)\n'
              + shot("catalog") + click("copy-package-" + version))
        arch = "arm64" if os.uname().machine == "arm64" else "amd64"
        copied(f"https://releases.hashicorp.com/consul/{version}/consul_{version}_darwin_{arch}.zip")
        shutil.copyfile(args.archive, cache)
        steps(click(package) + archive_action("Uninstall") + shot("installed"))
        assert binary.is_file() and not binary.is_symlink()
        assert "Consul v" + version in subprocess.check_output([binary, "version"], text=True, env={"HOME":tmp})
        print("Official ZIP installed, release URL verified on system pasteboard", flush=True)
        selected = "select-poc-" + version
        steps(click("tab-service") + wait(selected))
        held = base / "held-package"
        installed.rename(held)
        steps(click("service-refresh") + f'await app.waitUntil(()=>app.count("id:{selected}")===0)\n'
              + click("tab-versions") + archive_action("Install"))
        assert held.is_dir()
        held.rename(installed)
        steps(click("tab-service") + click("service-refresh") + wait(selected)
              + click("tab-versions") + archive_action("Uninstall"))
        print("Service refresh and re-entry reflect a missing and restored executable", flush=True)
        steps(click("tab-brew") + wait("catalog-add-tap") + 'app.onDialog(()=>"Cancel")\n' + click("catalog-add-tap"))
        assert not (manager / "tapped").exists()
        change("catalog-add-tap", "brew tap hashicorp/tap", wait(brew))
        steps(shot("brew") + click("copy-catalog-brew-hashicorp%2Ftap%2Fconsul-2.1.1"))
        copied("brew install hashicorp/tap/consul")
        for verb, after in [("install", "Uninstall"), ("uninstall", "Install")]:
            command = f"{shlex.quote(str(manager / 'brew'))} {verb} --formula --verbose hashicorp/tap/consul"
            change(brew, command, action(brew, after))
            assert (manager / "brew-consul").exists() == (verb == "install")
        steps(click("tab-port") + wait("change-port-consul") + shot("port")
              + click("copy-catalog-port-consul-1.22.7"))
        prefix = shlex.quote(str(manager / "port"))
        copied(f"{prefix} clean -v consul\n{prefix} install -v consul")
        steps('app.onDialog(()=>"Cancel")\n' + click("change-port-consul")
              + click("tab-service") + click("tab-versions")
              + 'expect(app.accessibility("id:tab-port").selected).toBe(true)\n')
        calls = (manager / "calls").read_text().splitlines()
        assert calls.count("brew tap hashicorp/tap") == 1
        assert not any(line.startswith(("brew search", "port installed", "port clean")) for line in calls)
        change("change-port-consul", f"{prefix} clean -v consul\n{prefix} install -v consul",
               'await app.waitUntil(()=>app.texts().some(s=>s.includes("Package command exited with code 0")))\n')
        calls = (manager / "calls").read_text().splitlines()
        assert calls.count("port clean -v consul") == calls.count("port install -v consul") == 1
        assert (manager / "port-consul").is_file()
        assert any(line.startswith("port search ") for line in calls[calls.index("port install -v consul")+1:])
        # The isolated command cannot create a system binary. Its success alone must not light the row.
        steps(action("change-port-consul", "Install"))
        print("Controlled tap, install, uninstall, MacPorts cancel, clean, install and live recheck passed", flush=True)
    saved = json.loads(preferences.read_text())
    assert saved["selected"] == str(binary), saved
    other = base / "legacy/app/consul/other/consul"
    other.parent.mkdir(parents=True)
    shutil.copy2(args.other_bin, other)
    saved["notes"] = {str(binary): "Release test", str(other): "Keep"}
    preferences.write_text(json.dumps(saved))
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(enter + click("tab-versions") + archive_action("Uninstall") + click(package)
              + 'await app.waitUntil(()=>app.texts().some(s=>s.includes("Release test")))\n'
              + shot("manual") + click("version-delete-force") + wait("version-delete-input") + shot("empty")
              + 'await app.paste("id:version-delete-input",{text:"Force Delete "})\n'
              + 'expect(app.enabled("id:version-delete-confirm")).toBe(false)\n'
              + click("version-delete-back") + click("version-delete-cancel"))
        assert binary.is_file()
        steps(click(package) + click("version-delete-force") + wait("version-delete-input")
              + 'expect(app.value("id:version-delete-input")).toBe("")\n'
              + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
              + 'expect(app.enabled("id:version-delete-confirm")).toBe(true)\n'
              + shot("confirmed") + click("version-delete-confirm") + archive_action("Install"))
        assert not installed.exists()
        assert hashlib.sha256(cache.read_bytes()).digest() == hashlib.sha256(args.archive.read_bytes()).digest()
        saved = json.loads(preferences.read_text())
        assert saved["selected"] == str(other) and saved["notes"] == {str(other): "Keep"}, saved
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(enter + wait("tab-service") + click("tab-versions") + archive_action("Install"))
        assert json.loads(preferences.read_text()) == saved
    print("Both delete dialogs, selection fallback, retained note, archive and application reopen passed")
