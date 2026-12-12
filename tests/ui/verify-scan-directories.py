"""Verify directory persistence, retry and refresh through normal macOS module pages."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--phar", type=Path, required=True, help="Composer 2.8.7")
args = parser.parse_args()
assert hashlib.sha256(args.phar.read_bytes()).hexdigest() == "2528507840901565fe6cecd19c7e9f8983b8d91b5eb4bab1599b14254401e675"


def press(name):
    return f'await app.waitFor("id:{name}")\nawait app.press("id:{name}")\n'


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:18000}})\n'


def dismiss():
    return ('await app.waitUntil(()=>app.enabled("id:close-scan-directories"))\n'
            + press("close-scan-directories") + 'await app.waitUntil(()=>!app.count("id:scan-directories"))\n')


with tempfile.TemporaryDirectory(prefix="flyenv-dirs-", dir="/tmp") as tmp:
    base = Path(tmp).resolve()
    home, user = base / "app", base / "user"
    home.mkdir()
    user.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    prefs = json.loads(visibility.read_text())
    prefs["showItem"].update(node=False, redis=True, php=True, nginx=True)
    visibility.write_text(json.dumps(prefs))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(user), ZDOTDIR=str(user), LC_ALL="en_US.UTF-8")
    # Let the product acquire its private directories before seeding a closed profile.
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(press("nav-redis") + wait("redis-tabs") + press("tab-service")
              + press("service-directories") + wait("add-scan-directory")
              + 'await app.waitUntil(()=>app.enabled("id:add-scan-directory"))\n' + dismiss()
              + press("nav-php") + wait("php-tabs") + press("tab-composer")
              + press("service-directories") + 'await app.waitUntil(()=>app.enabled("id:add-scan-directory"))\n'
              + dismiss())
    nginx = home / "nginx-preferences.json"
    nginx.write_text("{")
    entries = {}
    for name, file, binary in [("redis", shutil.which("redis-server"), "redis-server"),
                               ("composer", args.phar, "composer")]:
        assert file, name + " executable required"
        folder = base / ("previous " + name)
        path = folder / "bin" / binary
        path.parent.mkdir(parents=True)
        shutil.copy2(file, path)
        profile = home / name / "preferences.json"
        assert (profile.parent / "initialized").is_file()
        profile.write_text(json.dumps(dict(dirs=[str(folder)] * 2, selected="", notes={})))
        entries[name] = path, profile

    def enter(name):
        return (press("nav-redis") + wait("redis-tabs") + press("tab-service") if name == "redis" else
                press("nav-php") + wait("php-tabs") + press("tab-composer"))

    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        # A failed initial preference read must not let an empty profile overwrite a saved directory.
        steps(press("nav-nginx") + wait("nginx-tabs") + press("service-directories") + wait("directory-retry")
              + 'expect(app.enabled("id:add-scan-directory")).toBe(false)\n')
        assert nginx.read_text() == "{"
        nginx.write_text(json.dumps(dict(dirs=[str(user)], notes={}, selected="")))
        steps(press("directory-retry") + wait("remove-scan-directory-0") + dismiss() + wait("service-directories"))
        assert json.loads(nginx.read_text())["dirs"] == [str(user)]
        print("Verified Nginx retry with no selected version stays on Service.", flush=True)
        for name, (path, profile) in entries.items():
            row = "service-version-" + quote(str(path), safe="")
            steps(enter(name) + wait(row) + press("service-directories") + wait("remove-scan-directory-1")
                  + press("remove-scan-directory-0") + 'await app.waitUntil(()=>!app.count("id:remove-scan-directory-1"))\n')
            assert json.loads(profile.read_text())["dirs"] == [str(path.parent.parent)]
            steps(dismiss() + wait(row) + press("service-directories") + press("remove-scan-directory-0")
                  + 'await app.waitUntil(()=>!app.count("id:remove-scan-directory-0"))\n')
            assert json.loads(profile.read_text())["dirs"] == []
            steps(dismiss() + f'await app.waitUntil(()=>!app.count("id:{row}"))\n')
            assert path.is_file()
            print("Verified", name, "duplicate registrations, immediate save, refresh on close and file preservation", flush=True)
