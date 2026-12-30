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
    (managers / "extensions-updates").touch()
    for path in ("xdebug@8.4/1.0", "xdebug@8.4/1.1", "pecl_http@8.4/1.1"):
        receipt = managers / "Cellar" / path / "INSTALL_RECEIPT.json"
        receipt.parent.mkdir(parents=True)
        receipt.write_text(json.dumps({"source": {"tap": "shivammathur/extensions"}}))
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
        ini, = (home / "php").glob("php-*/php.ini")
        original = ini.read_bytes()
        toggle = "php-packages-toggle-xdebug"
        steps(press(toggle) + 'await app.wait(900)\n')
        assert f'zend_extension="{extensions.resolve()}/xdebug.so"' in ini.read_text().splitlines()
        steps(press(toggle) + 'await app.wait(900)\n')
        assert ini.read_bytes() == original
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

        def finished():
            return (wait("brew-task-terminal")
                    + 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:40000})\n'
                    + 'expect(app.count("id:brew-task-status")).toBe(0)\n')

        changes = managers / "mutations"
        library = extensions / "xdebug.so"
        upgrade = "php-packages-upgrade-xdebug"
        cleanup = "php-packages-cleanup-xdebug"
        install = "php-packages-install-yaml"
        confirm = "brew-upgrade-confirm"
        end = press("brew-task-end") + gone("brew-task-terminal")
        steps(menu + source + wait(upgrade) + wait(cleanup) + shot("updates")
              + press(upgrade) + wait(confirm) + shot("preview")
              + press("brew-upgrade-keep") + wait("brew-upgrade-cleanup")
              + press("brew-upgrade-cancel") + gone(confirm)
              + press(cleanup) + wait("brew-cleanup-cancel") + shot("cleanup")
              + press("brew-cleanup-cancel") + gone("brew-cleanup-confirm"))
        assert len(changes.read_text().splitlines()) == 2 and library.read_text() == "sample"
        steps(press(upgrade) + wait(confirm) + press(confirm)
              + finished()
              + shot("upgraded") + end + gone(upgrade) + wait(cleanup))
        assert library.read_text() == "xdebug@8.4 2.0"
        library.write_text("preserve")
        steps(press(cleanup) + press("brew-cleanup-confirm") + finished()
              + end + gone(cleanup) + wait(install))
        assert library.read_text() == "preserve"
        assert not (managers / "Cellar/xdebug@8.4/1.1").exists()
        (managers / "extensions-no-library").touch()
        partial = finished() + 'await app.waitFor("text:Homebrew finished, but no extension library was found")\n'
        steps('app.onDialog(()=>"Confirm")\n' + press(install)
              + 'await app.waitUntil(()=>app.dialogs().some(d=>JSON.stringify(d).includes("brew trust shivammathur/extensions && ")))\n'
              + partial + shot("partial")
              + press("php-extensions-loaded") + wait("php-extension-core") + source
              + partial + end + wait(install))
        assert not (extensions / "yaml.so").exists()
        assert len(changes.read_text().splitlines()) == 6
        (managers / "extensions-no-library").unlink()
        steps('app.onDialog(()=>"Confirm")\n' + press(install)
              + finished() + end + wait("php-packages-copy-yaml")
              + shot("installed"))
        remove = "php-packages-delete-yaml"
        steps('app.onDialog(()=>"Cancel")\n' + press(remove) + wait(remove))
        assert (extensions / "yaml.so").read_text() == "yaml@8.4 2.0"
        steps('app.onDialog(()=>"Confirm")\n' + press(remove) + gone(remove) + wait(install)
              + shot("removed"))
        redis = "php-packages-install-phpredis"
        steps('app.onDialog(()=>"Confirm")\n' + press(redis) + finished() + end
              + wait("php-packages-installed-phpredis") + gone(redis)
              + shot("phpredis") + press("php-packages-copy-phpredis"))
        copied("extension=redis.so")
        steps(wait("notice-success") + shot("copy-toast") + press("notice-close")
              + gone("notice-success") + wait("php-extensions-close"))
        ini, = (home / "php").glob("php-*/php.ini")
        original = ini.read_bytes()
        toggle = "php-packages-toggle-phpredis"
        steps(wait(toggle) + press(toggle) + wait("notice-success") + shot("enabled")
              + press("notice-close") + gone("notice-success"))
        assert f'extension="{extensions.resolve()}/redis.so"' in ini.read_text().splitlines()
        steps(press(toggle) + wait("notice-success") + shot("disabled"))
        assert ini.read_bytes() == original
        assert (extensions / "redis.so").read_text() == "phpredis@8.4 2.0"
        steps('app.onDialog(()=>"Confirm")\n' + press("php-packages-delete-phpredis")
              + wait(redis) + press("php-extensions-close"))
        assert not (extensions / "redis.so").exists()
        assert not (extensions / "yaml.so").exists()
        assert library.read_text() == "preserve"
        assert (managers / "opt/yaml@8.4/lib/php/modules/yaml.so").read_text() == "yaml@8.4 2.0"
        assert changes.read_text().splitlines()[2:] == [
            "brew upgrade --formula --verbose shivammathur/extensions/xdebug@8.4",
            "brew cleanup --verbose shivammathur/extensions/xdebug@8.4",
            *["brew trust shivammathur/extensions",
              "brew install --formula --verbose shivammathur/extensions/yaml@8.4"] * 2,
            "brew trust shivammathur/extensions",
            "brew install --formula --verbose shivammathur/extensions/phpredis@8.4",
        ]
        print("Extension upgrade, cleanup, partial success, reattachment and explicit retry passed.", flush=True)
