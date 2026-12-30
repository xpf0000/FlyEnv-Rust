"""Exercise the registered Nginx sources and a failing private Homebrew PTY."""
import os
from pathlib import Path
import tempfile
import time

from migration_probes import nginx_brew_table
from native_window import live_window, root
from node_window import application_environment

with tempfile.TemporaryDirectory(prefix="nginx-source-") as tmp:
    base = Path(tmp).resolve()
    home = base / "data"
    home.mkdir()
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    managers = base / "manager tools"
    managers.mkdir()
    (managers / "isolated-test").touch()
    (managers / "Cellar").mkdir()
    for name in ["brew", "port"]:
        executable = managers / name
        executable.write_bytes((root / "tests/fixtures/server-catalog/manager.py").read_bytes())
        executable.chmod(0o700)
    env = application_environment(base, base/"fnm", base/"nvm")
    (base/"user").mkdir()
    env.update(HOME=str(base/"user"), HOMEBREW_CACHE=str(base/"cache"),
               PATH=str(managers)+os.pathsep+env["PATH"], HOMEBREW_NO_AUTO_UPDATE="1")
    failure = managers/"nginx-query-fails"
    failure.touch()
    (managers / "port-notices").touch()
    calls = managers/"calls"
    with live_window("App.tsx", home, env=env, startup_timeout=600) as step:
        step('''await app.waitUntil(()=>app.accessibility("id:tab-versions")?.selected===true)
await app.waitUntil(()=>app.accessibility("id:tab-static")?.selected===true)
expect(app.accessibility("id:catalog-homepage")?.label).toBe("nginx.org")
await app.press("id:tab-brew")
await app.waitUntil(()=>app.texts().some(t=>t.includes("private-query-failure")),{timeout:30000})
expect(app.count("id:change-brew-nginx")).toBe(0)
await app.press("id:tab-port")
await app.waitFor("id:change-port-nginx")
await app.waitFor("text:Warning: private catalog diagnostic")
expect(app.texts().some(t=>t.includes("port selfupdate"))).toBe(false)''')
        (managers / "port-empty").touch()
        step('''await app.press("id:catalog-refresh")
await app.waitFor("text:No available version")
expect(app.texts().some(t=>t.includes("port selfupdate"))).toBe(false)''')
        (managers / "port-empty").unlink()
        (managers / "port-failure").touch()
        step('''await app.press("id:catalog-refresh")
await app.waitUntil(()=>app.texts().some(t=>t.includes("private-port-failure")))''')
        (managers / "port-failure").unlink()
        step('''await app.press("id:catalog-refresh")
await app.waitFor("id:change-port-nginx")
await app.press("id:tab-service")
await app.press("id:tab-versions")
await app.waitUntil(()=>app.accessibility("id:tab-port")?.selected===true)
await app.press("id:tab-brew")''')
        failure.unlink()
        step('''await app.press("id:catalog-refresh")
''' + nginx_brew_table() + '''
app.onDialog(()=>"Cancel")
await app.press("id:change-brew-nginx")
expect(app.count("id:brew-task-terminal")).toBe(0)''')
        assert "brew install" not in calls.read_text()
        assert "brew info --json --formula nginx" in calls.read_text()
        assert "brew tap" not in calls.read_text()
        (managers/"nginx-install-fails").touch()
        step('''app.onDialog(()=>"Confirm")
await app.press("id:change-brew-nginx")
await app.waitFor("id:brew-task-terminal")
expect(app.count("id:terminal-hide")).toBe(0)
await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:30000})
await app.press("id:brew-task-end")''')
        deadline = time.monotonic()+20
        while not (managers/"failed-pty").exists():
            assert time.monotonic()<deadline
            time.sleep(.1)
        step('''await app.waitUntil(()=>app.accessibility("id:change-brew-nginx")?.label==="Install")
await app.press("id:catalog-refresh")
await app.waitUntil(()=>app.enabled("id:catalog-refresh"),{timeout:30000})
expect(app.accessibility("id:change-brew-nginx")?.label).toBe("Install")''')
        log = calls.read_text().split("brew install --formula --verbose homebrew/core/nginx")
        assert len(log)==2 and "brew info --json --formula nginx" in log[1]
        assert not (managers/"brew-nginx").exists()
        print("Private query failure, MacPorts, refresh, cancel, exit 23 and re-read passed")
