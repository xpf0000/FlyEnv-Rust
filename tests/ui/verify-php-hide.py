"""Hide PHP and PHP-FPM separately with two managed macOS pools in an isolated profile."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation
from packaged_window import await_result

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--fpm", type=Path, nargs=2, required=True)
bins = [path.resolve(strict=True) for path in parser.parse_args().fpm]
assert bins[0] != bins[1]
ids = [quote(str(path), safe="") for path in bins]


def alive(pid):
    return subprocess.run(["/bin/ps", "-p", str(pid)], capture_output=True).returncode == 0


def toggle(name, visible):
    checked = "true" if visible else "false"
    return (f'await app.press("id:visible-{name}")\n'
            f'await app.waitUntil(()=>app.accessibility("id:visible-{name}").checked==="{checked}",'
            '{timeout:25000})\n')


with tempfile.TemporaryDirectory(prefix="flyenv-php-hide-") as tmp:
    base = Path(tmp).resolve()
    home, private = base / "data", base / "user"
    home.mkdir()
    private.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update({"php": True, "php-fpm": True, "node": False, "mongodb": False})
    visibility.write_text(json.dumps(settings))
    env = application_environment(base, base / "fnm", base / "nvm")
    env["PATH"] = os.pathsep.join([*(str(path.parent) for path in bins), env["PATH"]])
    env.update(HOME=str(private), ZDOTDIR=str(private))
    pidfiles = [home / "php" / ("php-" + hashlib.sha256(os.fsencode(path)).hexdigest()[:16])
                / "var/run/php-fpm.pid" for path in bins]
    with live_window("App.tsx", home, env=env, startup_timeout=520) as steps:
        steps('await app.waitFor("id:nav-php-fpm")\nawait app.press("id:nav-php-fpm")\n')
        for row in ids:
            steps(f'await app.waitFor("id:select-{row}",{{timeout:25000}})\n'
                  f'await app.hover("id:select-{row}")\nawait app.waitFor("id:service-start-{row}")\n'
                  f'await app.press("id:service-start-{row}")\n'
                  f'await app.waitFor("id:service-stop-{row}",{{timeout:25000}})\n')
        pids = [int(path.read_text()) for path in pidfiles]
        assert len(set(pids)) == 2 and all(map(alive, pids))
        steps('await app.press("id:nav-settings")\nawait app.press("id:tab-module")\n'
              'await app.waitFor("id:visible-hosts")\nawait app.scroll("id:visible-hosts",820)\n'
              'await app.waitFor("id:visible-nginx")\nawait app.scroll("id:visible-nginx",420)\n'
              'await app.waitFor("id:visible-php-fpm")\n' + toggle("php", False)
              + 'expect(app.count("id:nav-php")).toBe(0)\nawait app.waitFor("id:nav-php-fpm")\n')
        assert [int(path.read_text()) for path in pidfiles] == pids and all(map(alive, pids))
        steps(toggle("php", True) + toggle("php-fpm", False)
              + 'expect(app.count("id:nav-php-fpm")).toBe(0)\nawait app.waitFor("id:nav-php")\n')
        flags = json.loads(visibility.read_text())["showItem"]
        assert flags["php"] and not flags["php-fpm"]
        await_result(lambda: not any(map(alive, pids)), "Hiding PHP-FPM left owned master processes alive")
        steps('await app.press("id:nav-php")\nawait app.press("id:tab-service")\n'
              + "".join(f'await app.waitFor("id:select-{row}")\n' for row in ids))
        print(f"CLI hide kept both PIDs {pids}. FPM hide retired both and preserved the PHP rows.")
