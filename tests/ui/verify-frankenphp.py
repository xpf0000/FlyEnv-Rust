"""Verify embedded PHP, per-version streams and exact row switching in the normal native window."""
import argparse
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import re
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--frankenphp", nargs=2, type=Path, required=True)
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()
bins = [p.resolve(strict=True) for p in args.frankenphp]
rows = [quote(str(p), safe="") for p in bins]
if args.screenshots_dir:
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)


def shot(name):
    if args.screenshots_dir:
        return '\nawait app.screenshot(' + json.dumps(str((args.screenshots_dir/name).resolve())) + ')'
    return ''


def request(port, path):
    connection = HTTPConnection("127.0.0.1", port, timeout=7)
    try:
        connection.request("GET", path)
        res = connection.getresponse()
        assert res.status == 200, res.status
        return res.read().decode()
    finally:
        connection.close()


enter = ('await app.waitFor("id:nav-frankenphp")\nawait app.press("id:nav-frankenphp")\n'
         'await app.waitFor("id:frankenphp-tabs")\nawait app.press("id:tab-service")\n')


def start(index):
    return (f'await app.waitFor("id:service-start-{rows[index]}")\n'
            f'await app.press("id:service-start-{rows[index]}")\n'
            f'await app.waitFor("id:service-stop-{rows[index]}")\n'
            f'await app.waitUntil(()=>app.enabled("id:service-stop-{rows[index]}"),{{timeout:30000}})\n')


def owner(port):
    return int(subprocess.check_output(["/usr/sbin/lsof", "-a", "-tiTCP:" + str(port), "-sTCP:LISTEN"], text=True))


with tempfile.TemporaryDirectory(prefix="flyenv-frankenphp-appkit-") as tmp:
    base = Path(tmp).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update({"frankenphp": True, "node": False})
    visibility.write_text(json.dumps(settings))
    private = base / 'php-probe'
    private.mkdir()
    probe_env = {k: str(private) for k in ["HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "TMPDIR", "PHPRC", "PHP_INI_SCAN_DIR"]}
    banners = [subprocess.check_output([b, "--version"], env=probe_env, text=True, stderr=subprocess.STDOUT) for b in bins]
    versions = [re.search(r"FrankenPHP v?([\d.]+).*? PHP v?([\d.]+) Caddy v?([\d.]+)", b).groups() for b in banners]
    assert versions[0] != versions[1]
    env = application_environment(base, base / "fnm", base / "nvm")
    env["PATH"] = os.pathsep.join([*(str(b.parent) for b in bins), env["PATH"]])
    with socket.socket() as reserve:
        reserve.bind(("127.0.0.1", 0))
        port = reserve.getsockname()[1]
    module = home/"frankenphp"
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + f'await app.waitFor("id:select-{rows[0]}")\nawait app.press("id:select-{rows[0]}")\n'
              f'await app.waitUntil(()=>app.accessibility("id:select-{rows[0]}")?.selected===true)\n'
              'await app.press("id:tab-config")\nawait app.waitFor("id:frankenphp-config-editor")')
        contents = (module/"Caddyfile.default").read_text().replace(":8181", f":{port}")
        steps('await app.paste("id:frankenphp-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
              'await app.paste("id:frankenphp-config-editor",{text:' + json.dumps(contents) + '})\n'
              'await app.keyboard.press("mod+s")\nawait app.waitUntil(()=>app.texts().some(v=>v.startsWith("Saved")))\n'
              'await app.press("id:notice-close")\nawait app.press("id:config-check")\n'
              'await app.waitUntil(()=>app.texts().some(v=>v.includes("Configuration check passed")))\n'
              'await app.press("id:notice-close")\nawait app.press("id:tab-service")')
        (module/"www/streams.php").write_text(
            "<?php file_put_contents('php://stdout', 'native-out-'.PHP_VERSION.PHP_EOL); "
            "file_put_contents('php://stderr', 'native-error-'.PHP_VERSION.PHP_EOL); echo PHP_SAPI;")
        owners = []
        for i, (version, php, caddy) in enumerate(versions):
            steps(start(i) + f'await app.waitUntil(()=>app.texts().includes("{php}") && app.texts().includes("{caddy}"))\n' + shot(f"frankenphp-{version}-service.png"))
            owners.append(owner(port))
            assert request(port, "/index.php").endswith(f"PHP {php} · frankenphp\n")
            assert request(port, "/streams.php") == "frankenphp"
            for channel in ["out", "error"]:
                marker = f"native-{channel}-{php}"
                assert marker in (module/f"frankenphp-{version}-start-{channel}.log").read_text()
                steps('await app.press("id:tab-logs")\n'
                      f'await app.press("id:tab-{channel}")\nawait app.waitFor("id:frankenphp-{channel}-log")\n'
                      'await app.waitUntil(()=>app.enabled("id:log-tools"))\n'
                      'await app.press("id:log-tools")\nawait app.waitFor("id:log-search")\n'
                      f'await app.paste("id:log-search",{{text:{json.dumps(marker)}}})\n'
                      'await app.press("text:Next match")\nawait app.press("id:log-tools")\n'
                      f'await app.waitUntil(()=>app.texts().join("").includes("{marker}"))'
                      + (shot(f"frankenphp-{version}-error.png") if channel == "error" else ""))
            steps('await app.press("id:tab-service")')
            print(f"Native FrankenPHP {version}, PHP {php}, Caddy {caddy}, pid {owners[-1]}, HTTP {port}", flush=True)
        assert owners[0] != owners[1]
        steps(f'await app.press("id:service-stop-{rows[1]}")\nawait app.waitFor("id:service-start-{rows[1]}")')
    with socket.socket() as probe:
        assert probe.connect_ex(("127.0.0.1", port)) != 0
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + f'await app.waitFor("id:select-{rows[1]}")\n'
              f'await app.waitUntil(()=>app.accessibility("id:select-{rows[1]}")?.selected===true)\n' + start(1))
        assert request(port, "/index.php").endswith(f"PHP {versions[1][1]} · frankenphp\n")
        steps(f'await app.press("id:service-stop-{rows[1]}")\nawait app.waitFor("id:service-start-{rows[1]}")')
    print("Selected exact FrankenPHP persisted through a fresh process.", flush=True)
