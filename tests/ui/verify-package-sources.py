"""Verify read-only package catalogs and the system pasteboard through live macOS windows."""
import argparse
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window

root = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", required=True, type=Path)
parser.add_argument("--module", choices=["nginx", "redis"])
options = parser.parse_args()
screens = options.screenshots_dir.resolve()
screens.mkdir(parents=True, exist_ok=True)
env = dict(os.environ, HOMEBREW_NO_AUTO_UPDATE="1", HOMEBREW_NO_ANALYTICS="1", LC_ALL="C")


def cli(*args):
    return subprocess.run(args, check=True, env=env, text=True, stdout=subprocess.PIPE, timeout=45).stdout


def expected_row(module, manager):
    if manager == "brew":
        data = json.loads(cli("brew", "info", "--json=v2", "--formula", module))["formulae"][0]
        name, version = data["full_name"], data["versions"]["stable"]
        installed = [item["version"] for item in data["installed"]]
        command = f"brew {'uninstall' if installed else 'install'} {name}"
        inactive = False
    else:
        entries = cli("port", "search", "--name", "--line", "--regex", "^" + module + "[0-9]*$")
        name, version, *_ = next(line.split("\t") for line in entries.splitlines() if line.startswith(module + "\t"))
        local = [] if module == "nginx" else [line.split() for line in cli("port", "installed", name).splitlines() if line.strip().startswith(name + " @")]
        installed = [fields[1].lstrip("@") for fields in local]
        if module == "nginx" and (Path("/opt/local/sbin") / name).exists():
            installed = [version]
        inactive = module != "nginx" and bool(installed) and all("(active)" not in fields for fields in local)
        program = shutil.which("port", path=env["PATH"])
        prefix = "sudo port" if module == "nginx" or program == "/opt/local/bin/port" else shlex.quote(program)
        command = f"{prefix} clean -v {name}\n{prefix} {'uninstall --follow-dependents' if installed else 'install'} -v {name}"
    identity = "id:copy-catalog-" + manager + "-" + quote(name, safe="") + "-" + quote(version, safe="")
    print(module, manager, name, version, "installed", installed, "inactive", inactive, flush=True)
    return identity, installed, inactive, command


def catalog(steps, module, manager, home):
    identity, installed, inactive, command = expected_row(module, manager)
    js = f'''await app.press("id:tab-{manager}")
await app.waitFor({json.dumps(identity)},{{timeout:45000}})
await app.press("id:catalog-refresh")
await app.waitUntil(()=>app.enabled("id:catalog-refresh"),{{timeout:45000}})
'''
    if module == "nginx" and manager == "brew":
        js += 'await app.waitFor("id:brew-version",{timeout:45000})\n'
        if installed:
            js += 'await app.waitUntil(()=>app.shows("id:brew-installed-nginx") || app.texts().includes(' + json.dumps(", ".join(installed)) + '))\n'
    elif module == "nginx":
        js += f'await app.waitFor({json.dumps(identity)})\nexpect(app.count("id:port-installed-nginx")).toBe({int(bool(installed))})\n'
    elif installed:
        js += 'expect(app.texts()).toContain(' + json.dumps(", ".join(installed)) + ')\n'
    if inactive:
        js += 'await app.waitFor("text:Inactive")\n'
    if manager == "brew":
        if module == "nginx":
            js += 'await app.waitUntil(()=>["version","install","uninstall","shell"].every(action=>app.count("id:brew-"+action)===1),{timeout:45000})\n'
        for action in ([] if module == "nginx" else ["version", "install", "uninstall", "shell"]):
            js += f'expect(app.count("id:brew-{action}")).toBe(0)\n'
    # This marker makes an earlier run's identical button text an invalid result.
    subprocess.run(["pbcopy"], input=b"FlyEnv catalog verification", env=env, check=True)
    js += "await app.screenshot(" + json.dumps(str(Path(home) / f"catalog-{module}-{manager}.png")) + ")\n"
    js += "await app.press(" + json.dumps(identity) + ")\n"
    steps(js)
    assert cli("pbpaste") == command, f"System pasteboard differs from {module} {manager} command"
    print(module, manager, "system pasteboard confirmed", flush=True)


def verify(module, entry, home):
    executable = shutil.which("redis-server" if module == "redis" else "nginx")
    if not executable:
        raise SystemExit(f"An installed {module} executable must be discoverable on PATH")
    binary_candidates = [executable, str(Path(executable).resolve())]
    ids = json.dumps(["id:select-" + quote(path, safe="") for path in binary_candidates])
    wait_row = f'''const rows = {ids}
await app.waitUntil(()=>rows.some(id=>app.shows(id)),{{timeout:15000}})
const row = rows.find(id=>app.shows(id))
'''
    if module == "nginx":
        profile = Path(home) / "nginx-preferences.json"
        before = json.dumps({"dirs": [], "notes": {}, "selected": binary_candidates[-1]})
        profile.write_text(before)
    else:
        profile = Path(home) / "redis/preferences.json"

    with live_window(entry, home, env=dict(env, FLYENV_ARCH_REDIS="1")) as steps:
        if module == "nginx":
            steps('await app.press("id:tab-versions")\nawait app.waitUntil(()=>app.accessibility("id:tab-static")?.selected===true)')
        else:
            steps('await app.waitUntil(()=>app.accessibility("id:tab-versions")?.selected===true,{timeout:15000})\n'
                  'await app.waitUntil(()=>app.accessibility("id:tab-brew")?.selected===true,{timeout:10000})')
            assert not profile.exists() or not json.loads(profile.read_text())["selected"]
        for manager in ["brew", "port"]:
            catalog(steps, module, manager, home)
        steps('await app.press("id:tab-service")\nawait app.press("id:tab-versions")\n'
              'await app.waitUntil(()=>app.accessibility("id:tab-port")?.selected===true)')
        if module == "nginx":
            assert profile.read_text() == before, "Catalog navigation changed Nginx preferences"
            return
        steps('await app.press("id:tab-service")\n' + wait_row +
              'expect(app.accessibility(row)?.selected).toBe(false)\nawait app.press(row)\n'
              'await app.waitUntil(()=>app.accessibility(row)?.selected===true)\n'
              'await app.scroll("id:nav-redis",-3200)\nawait app.press("id:nav-nginx")\n'
              'await app.waitFor("id:nginx-tabs")\nawait app.scroll("id:nav-nginx",3200)\n'
              'await app.press("id:nav-redis")\nawait app.waitFor(row)\nexpect(app.accessibility(row)?.selected).toBe(true)')
    saved = json.loads(profile.read_text())
    assert saved["selected"] in binary_candidates, saved
    with live_window(entry, home, env=dict(env, FLYENV_ARCH_REDIS="1")) as steps:
        steps(wait_row + 'await app.waitUntil(()=>app.accessibility(row)?.selected===true)\n'
              'expect(app.accessibility("id:tab-service")?.selected).toBe(true)')
    print("Redis fresh root, explicit choice, module re-entry and application relaunch confirmed", flush=True)


for module, entry in [("nginx", "App.tsx"), ("redis", "tests/architecture/redis/RedisHarness.tsx")]:
    if options.module and module != options.module:
        continue
    with tempfile.TemporaryDirectory(prefix="flyenv-package-catalog-") as home:
        (Path(home) / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
        verify(module, entry, home)
        for manager in ["brew", "port"]:
            filename = f"catalog-{module}-{manager}.png"
            shutil.copyfile(Path(home) / filename, screens / filename)
