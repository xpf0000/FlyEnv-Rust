"""Exercise extension sources in the normal app with a private keg, CLI and tap PTY."""
import argparse
import json
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window, root

ui = runpy.run_path(str(Path(__file__).with_name("verify-ruby-perl.py")))
wait, press = ui["wait"], ui["press"]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--fpm", type=Path, required=True, help="PHP 8.4 sbin/php-fpm with companion CLI")
parser.add_argument("--screenshots-dir", type=Path, required=True)
args = parser.parse_args()
out = args.screenshots_dir.resolve()
out.mkdir(parents=True, exist_ok=True)


def shot(name):
    return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(out / (name + ".png")))})\n'


def copied(*parts):
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        value = subprocess.check_output(["/usr/bin/pbpaste"], text=True)
        if (value == parts[0] if len(parts) == 1 else all(part in value for part in parts)):
            return
        time.sleep(.05)
    raise AssertionError("Expected PHP extension configuration on the macOS pasteboard")


def gone(name):
    return f'await app.waitUntil(()=>!app.count("id:{name}"),{{timeout:20000}})\n'


with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-php-ext-") as tmp:
    base = Path(tmp).resolve()
    home, env = ui["sandbox"](base, dict(module="php", brew=[]))
    env.update(PHPRC="/dev/null", PHP_INI_SCAN_DIR="")
    managers = base / "managers"
    for exe in ["port", "brew"]:
        shutil.copyfile(root / "tests/fixtures/server-catalog/php.py", managers / exe)
    (managers / "php-test").touch()
    (managers / "tap").touch()
    fpm = args.fpm.resolve(strict=True)
    version = subprocess.check_output([fpm, "-n", "-v"], env=env, text=True).splitlines()[0].split()[1]
    assert version.startswith("8.4.")
    keg = managers / "Cellar/php@8.4" / version
    for name in ["bin/php", "sbin/php-fpm"]:
        (keg / name).parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["cp", "-c", fpm.parent.parent / name, keg / name], check=True)
    extensions = keg / "extensions"
    extensions.mkdir()
    (extensions / "xdebug.so").write_text("sample")
    config = keg / "bin/php-config"
    config.write_text('#!/bin/sh\ntest "$1" = --extension-dir || exit 1\necho "$(dirname "$0")/../extensions"\n')
    config.chmod(0o700)
    bin_id = quote(str(keg / "sbin/php-fpm"), safe="")
    menu = (wait("select-" + bin_id) + f'await app.hover("id:details-{bin_id}")\n'
            + wait("php-open-extensions-" + bin_id) + press("php-open-extensions-" + bin_id)
            + wait("php-extensions-source") + wait("php-extension-core"))
    search = "php-packages-search"
    source = press("php-extensions-source")
    retry = "php-packages-tap"
    ready = wait("php-packages-copy-xdebug") + wait("php-packages-install-yaml")
    with live_window("App.tsx", home, env=env, startup_timeout=520) as steps:
        steps(press("nav-php") + wait("php-tabs") + press("tab-service") + menu + shot("loaded"))
        steps('app.onDialog(()=>"Cancel")\n' + source + wait(retry)
              + 'await app.waitUntil(()=>app.dialogs().some(d=>JSON.stringify(d).includes("brew tap shivammathur/extensions")))\n'
              + shot("missing-tap") + press("php-extensions-loaded") + wait("php-extension-core"))
        assert not (managers / "mutations").exists()
        # Refusal, failed tap, then explicit retry without leaving the source pane.
        enabled = 'await app.waitUntil(()=>app.count("id:php-packages-tap")>0 && app.enabled("id:php-packages-tap"),{timeout:15000})\n'
        attempt = ('app.onDialog(()=>"Confirm")\n' + enabled + press(retry)
                   + wait("terminal-hide") + press("terminal-hide"))
        (managers / "fail").touch()
        steps(source + wait(retry) + attempt + enabled + shot("failed-tap"))
        assert not (managers / "extensions-tap").exists()
        assert (managers / "mutations").read_text().splitlines() == ["brew tap shivammathur/extensions"]
        (managers / "fail").unlink()
        steps(attempt + gone(retry) + ready + shot("brew"))
        assert (managers / "mutations").read_text().splitlines() == ["brew tap shivammathur/extensions"] * 2
        steps(f'await app.type("id:{search}","XDEBUG-wide")\n' + gone("php-packages-row-yaml")
              + press("php-packages-copy-xdebug"))
        copied("zend_extension=xdebug.so")
        steps(press("php-packages-template-xdebug") + shot("xdebug") + press("php-extensions-close"))
        copied("FlyEnv-xdebug-ini-begin", "xdebug.client_port = 9003",
               str(home / "php/xdebug"), "FlyEnv-xdebug-ini-end")
        steps(menu + source + ready)
        assert (managers / "calls").read_text().count("brew search --formula") == 1
        (extensions / "http.so").write_text("sample")
        steps(press("php-extensions-refresh") + wait("php-packages-copy-pecl_http")
              + press("php-packages-copy-pecl_http")
              + shot("refresh") + press("php-extensions-loaded") + wait("php-extension-core"))
        copied("extension=http.so")
        (extensions / "http.so").unlink()
        steps(press("php-extensions-refresh") + 'await app.wait(800)\n' + source
              + wait("php-packages-install-pecl_http") + press("php-extensions-close"))
        assert (managers / "calls").read_text().count("brew search --formula") == 2
        assert (managers / "mutations").read_text().splitlines() == ["brew tap shivammathur/extensions"] * 2
        print("Private extension tap, per-bin reuse, directory refresh and Xdebug clipboard passed.", flush=True)
