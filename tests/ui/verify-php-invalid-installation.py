"""Verify the directory action and process protection on a failed PHP probe."""
from pathlib import Path
import json
import runpy
import select
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window

HERE = Path(__file__).resolve().parent
panel = runpy.run_path(str(HERE / "verify-tools-json.py"))
ui = runpy.run_path(str(HERE / "verify-ruby-perl.py"))
press, wait = ui["press"], ui["wait"]

with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-php-invalid-") as temporary:
    base = Path(temporary).resolve()
    home, env = ui["sandbox"](base, dict(module="php", brew=[]))
    visibility = home / "module-visibility.json"
    prefs = json.loads(visibility.read_text())
    prefs["showItem"]["php-fpm"] = True
    visibility.write_text(json.dumps(prefs))
    folder = base / ("FlyEnv-Positive-replacement-" + base.name)
    executable = folder / "sbin/php-fpm"
    executable.parent.mkdir(parents=True)
    executable.write_text("#!/bin/sh\nprintf 'PHP probe refused\\n' >&2\nexit 9\n")
    executable.chmod(0o700)
    (folder / ("FlyEnv-Finder-Witness-" + base.name)).touch()
    env["PATH"] = str(executable.parent) + ":" + env["PATH"]
    helper = base / "finder"
    subprocess.run(["/usr/bin/swiftc", HERE / "packaged-application.swift", "-o", helper],
                   check=True, timeout=120)
    key = quote(str(executable), safe="")
    control = "open-invalid-" + key
    with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
        step(press("nav-php") + wait("php-tabs") + press("tab-service") + wait(control)
             + f'expect(app.count("id:service-start-{key}")).toBe(0)\n'
             + f'expect(app.count("id:details-{key}")).toBe(0)\n')
        with subprocess.Popen([helper, panel["host_pid"](), panel["HOST"],
                               "watch-finder-installation", folder],
                              stdout=subprocess.PIPE, text=True) as observer:
            try:
                assert select.select([observer.stdout], [], [], 15)[0]
                assert observer.stdout.readline().strip() == "Ready to observe Finder"
                step(press(control))
                output, _ = observer.communicate(timeout=25)
                print(output, end="", flush=True)
                assert observer.returncode == 0
            finally:
                if observer.poll() is None:
                    observer.terminate()
        step(press("nav-php-fpm") + wait(control)
             + 'await app.waitFor("label:Unrecognized")\n'
             + 'expect(app.enabled("label:Unrecognized")).toBe(false)\n'
             + f'expect(app.count("id:service-start-{key}")).toBe(0)\n'
             + press("nav-php") + wait(control))
        executable.rename(executable.with_suffix(".removed"))
        step(press(control) + 'await app.waitUntil(() => app.texts().some(text => '
             'text.includes("Installation directory changed; refresh the list")))\n')
    print("Invalid PHP row opened its exact directory and refused the stale path.")
