"""Exercise Composer from PHP with real PHARs, two PHP installations and a private Homebrew catalog."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window

ui = runpy.run_path(str(Path(__file__).with_name("verify-ruby-perl.py")))
wait, press, field = (ui[k] for k in ("wait", "press", "field"))
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--php", type=Path, nargs=2, required=True, help="8.3.32 and 8.4.23 installation roots")
parser.add_argument("--phar", type=Path, nargs=2, required=True, help="Signed 2.8.7 and 2.7.9 files")
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--release", help="Also fetch, install and remove a current catalog release")
parser.add_argument("--empty-start", action="store_true", help="Requires no Composer in system roots")
args = parser.parse_args()
out = args.screenshots_dir.resolve()
out.mkdir(parents=True, exist_ok=True)


def shot(name):
    return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(out / (name+".png")))})\n'


def gone(name):
    return f'await app.waitUntil(()=>!app.count("id:{name}"),{{timeout:15000}})\n'


def opened(name):
    return f'await app.waitFor("label:{name}",{{timeout:60000}})\n'


def verify(alias, version, php):
    env = {"HOME": str(base / "user"), "COMPOSER_HOME": str(base / "composer-home"),
           "COMPOSER_DISABLE_NETWORK": "1", "PATH": str(clis[0].parent) + ":/bin:/usr/bin",
           "PHPRC": "/dev/null", "PHP_INI_SCAN_DIR": ""}
    result = subprocess.run([alias, "-V", "--no-ansi"], text=True, capture_output=True, env=env, cwd=base, check=True)
    text = result.stdout + result.stderr
    assert "Composer version " + version in text and "PHP version " + php in text, text
    print(f"Verified {alias.name} Composer {version} PHP {php}", flush=True)


with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-composer-ui-") as tmp:
    base = Path(tmp).resolve()
    home, env = ui["sandbox"](base, dict(module="php", brew=[dict(name="composer", version="2.8.7")]))
    env.update(PHPRC="/dev/null", PHP_INI_SCAN_DIR="", COMPOSER_DISABLE_NETWORK="1")
    legacy = base / "legacy/app"
    clis = []
    for source, v in zip(args.php, ("8.3.32", "8.4.23")):
        for entry in ("bin/php", "sbin/php-fpm"):
            dest = legacy / ("php-" + v) / entry
            dest.parent.mkdir(parents=True, exist_ok=True)
            subprocess.run(["/bin/cp", "-c", source / entry, dest], check=True)
            if entry == "bin/php":
                clis.append(dest)
    hashes = ["2528507840901565fe6cecd19c7e9f8983b8d91b5eb4bab1599b14254401e675",
              "b6de5e65c199d80ba11897fbe1364e063e858d483f6a81a176c4d60f2b1d6347"]
    bins = []
    for source, digest, version in zip(args.phar, hashes, ("2.8.7", "2.7.9")):
        assert hashlib.sha256(source.read_bytes()).hexdigest() == digest
        binary = legacy / ("composer-" + version) / "composer"
        binary.parent.mkdir()
        shutil.copyfile(source, binary)
        binary.chmod(0o700)
        bins.append(binary)
    env["PATH"] = str(bins[1].parent) + ":" + env["PATH"]
    key, second = (quote(str(binary), safe="") for binary in bins)
    entry = press("nav-php") + wait("php-tabs") + press("tab-composer") + wait("composer-source")
    rows = wait("service-version-" + key) + wait("service-version-" + second)
    menu = f'await app.hover("id:details-{key}")\n' + wait("command-alias-" + key)
    alias = press("command-alias-" + key) + wait("alias-add")
    cmd = home / "command-env"
    ledger = cmd / "alias.json"
    default = cmd / "alias/composer-default"
    bound = cmd / "alias/composer84"
    if args.empty_start:
        for binary in bins:
            binary.rename(binary.with_suffix(".phar"))
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        if args.empty_start:
            steps(entry + 'await app.waitFor("text:No installed Composer version found.")\n' + press("tab-brew")
                  + wait("change-brew-composer"))
            for binary in bins:
                binary.with_suffix(".phar").rename(binary)
            steps(press("tab-local") + rows)
            print("Verified empty Local reload after external installation", flush=True)
        else:
            steps(entry + rows)
        steps( 'expect(app.count("id:tab-port")).toBe(0)\n'
              + 'expect(app.count("text:SDKMAN")).toBe(0)\n'
              + f'await app.waitUntil(()=>app.enabled("id:environment-{key}"))\n'
              + press("environment-" + key)
              + f'await app.waitUntil(()=>app.accessibility("id:environment-{key}")?.label==="Environment variables set by FlyEnv")\n'
              + 'await app.wait(4200)\n' + shot("composer-local") + menu + shot("composer-menu"))
        assert (cmd / "env/composer").resolve(strict=True) == bins[0].parent and not (cmd / "env/php").is_symlink()
        steps(menu + alias + shot("composer-alias-empty") + press("alias-add") + field("alias-name","composer-default")
              + shot("composer-alias-system") + press("alias-save") + gone("alias-editor") + press("alias-add")
              + field("alias-name","composer84") + press("alias-interpreter-filter")
              + 'await app.waitFor("text:Use default PHP version")\n' + shot("composer-alias-options")
              + 'await app.type("id:alias-interpreter-filter","8.4.23")\nawait app.keyboard.press("enter")\n'
              + shot("composer-alias-add") + press("alias-save") + gone("alias-editor")
              + 'await app.waitFor("text:php-8.4.23")\nawait app.wait(4200)\n' + shot("composer-alias-list"))
        verify(default, "2.8.7", "8.3.32")
        verify(bound, "2.8.7", "8.4.23")
        chosen, system = json.loads(ledger.read_text())
        assert chosen["interpreter"]["bin"] == str(clis[1]) and not system.get("interpreter")
        steps(press("alias-close") + press("tab-brew") + wait("change-brew-composer") + shot("composer-brew")
              + press("tab-service") + press("tab-composer") + wait("change-brew-composer") + press("tab-local") + rows)
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(entry + rows + menu + alias + wait("alias-interpreter-reveal-" + chosen["id"])
              + press("alias-edit-" + chosen["id"]) + shot("composer-alias-edit")
              + press("alias-interpreter-filter") + 'await app.press("text:Use default PHP version")\n'
              + press("alias-save") + gone("alias-editor") + wait("alias-interpreter-default-" + chosen["id"])
              + press("alias-close"))
        verify(bound, "2.8.7", "8.3.32")
        bins[1].chmod(0o644)
        steps(press("service-refresh") + rows + f'await app.waitUntil(()=>app.enabled("id:service-refresh"))\n'
              + f'await app.hover("id:details-{second}")\n' + wait("command-alias-" + second)
              + press("command-alias-" + second) + press("alias-add") + field("alias-name", "composer-readable")
              + press("alias-interpreter-filter") + 'await app.type("id:alias-interpreter-filter","8.4.23")\n'
              + 'await app.keyboard.press("enter")\n' + press("alias-save") + gone("alias-editor")
              + press("alias-close"))
        verify(cmd / "alias/composer-readable", "2.7.9", "8.4.23")
        if args.release:
            version = args.release
            install = opened("Install Composer-" + version)
            remove = opened("Uninstall Composer-" + version)
            change = press("package-" + version)
            steps(press("tab-static") + install + shot("composer-static") + change + remove + shot("composer-installed"))
            program = home / "composer/packages" / ("composer-" + version) / "composer"
            verify(program, version, "8.3.32")
            steps(press("tab-local") + wait("service-version-poc-" + version) + rows + press("tab-static")
                  + remove + change + wait("version-delete") + press("version-delete-cancel") + gone("version-delete"))
            assert program.is_file()
            steps(change + press("version-delete-force") + field("version-delete-input", "Force Delete")
                  + press("version-delete-confirm") + install + press("tab-local") + rows)
            assert not program.exists()
        assert all(binary.is_file() for binary in bins)
        print("Reopen, reset to default PHP and external installation preservation passed.")
