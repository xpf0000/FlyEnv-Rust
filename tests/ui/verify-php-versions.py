"""Exercise PHP and PHP-FPM source sharing in a disposable arm64 app profile."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile

from native_window import live_window, root

ui = runpy.run_path(str(Path(__file__).with_name("verify-ruby-perl.py")))
wait, press, field = (ui[k] for k in ("wait", "press", "field"))
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--archives", type=Path, help="Official arm64 8.4.23 fpm.tar.gz and cli.tar.gz")
parser.add_argument("--catalog", type=Path, help="Unmodified PHP arm API response")
parser.add_argument("--brew-write-fixture", action="store_true", help="Exercise formula writes in the private manager")
args = parser.parse_args()
out = args.screenshots_dir.resolve()
out.mkdir(parents=True, exist_ok=True)


def shot(name):
    return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(out / (name + ".png")))})\n'


def gone(name):
    return f'await app.waitUntil(()=>!app.count("id:{name}"),{{timeout:20000}})\n'


def label(text):
    return f'await app.waitFor("label:{text}",{{timeout:90000}})\n'


with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-php-versions-") as tmp:
    base = Path(tmp).resolve()
    home, env = ui["sandbox"](base, dict(module="php", brew=[]))
    env.update(PHPRC="/dev/null", PHP_INI_SCAN_DIR="")
    visibility = home / "module-visibility.json"
    prefs = json.loads(visibility.read_text())
    prefs["showItem"]["php-fpm"] = True
    visibility.write_text(json.dumps(prefs))
    managers = base / "managers"
    for exe in ["port", "brew"]:
        shutil.copyfile(root / "tests/fixtures/server-catalog/php.py", managers / exe)
    (managers / "php-test").touch()
    (managers / "tap").touch()
    for rack, tap in [("php/8.4.1", "homebrew/core"), ("php/8.4.2", "homebrew/core"),
                      ("php@8.4/8.4.22", "shivammathur/php")]:
        keg = managers / "Cellar" / rack
        keg.mkdir(parents=True)
        (keg / "INSTALL_RECEIPT.json").write_text(json.dumps(dict(source=dict(tap=tap))))
    owner = home / "php"
    cache = owner / "cache"
    change = "change-brew-php%408.4"
    conflict = "brew-conflict-php%408.4"
    enter = press("nav-php") + wait("php-tabs") + press("tab-versions") + wait("static-catalog")
    if args.brew_write_fixture:
        shutil.rmtree(managers / "Cellar/php@8.4/8.4.22")
        (managers / "formula-writes").touch()
        mutations = managers / "mutations"
        keg = managers / "Cellar/php@8.4/8.4.23"
        expected = []

        def offer(action, answer):
            command = f"{action} --formula --verbose homebrew/core/php@8.4"
            return (f'app.onDialog(d=>JSON.stringify(d).includes({json.dumps(command)})?"{answer}":"Cancel")\n'
                    + press(change))

        def returned(action):
            return (f'await app.waitUntil(()=>app.accessibility("id:{change}")?.label==="{action}"'
                    + ',{timeout:60000})\n')

        def exited(code):
            return (wait("terminal-surface")
                    + f'await app.waitUntil(()=>app.texts().includes("Exited ({code})"),{{timeout:60000}})\n'
                    + press("terminal-hide") + gone("terminal-surface"))

        with live_window("App.tsx", home, env=env, startup_timeout=520) as steps:
            steps(enter)
            owner.mkdir(exist_ok=True)
            (owner / "brew-initiated.json").write_text("true")
            steps(press("tab-brew") + wait(change) + returned("Install"))
            (managers / "fail").touch()
            steps(offer("install", "Confirm") + exited(7) + returned("Install") + shot("formula-failed"))
            expected.append("brew install --formula --verbose homebrew/core/php@8.4")
            assert mutations.read_text().splitlines() == expected
            assert not keg.exists()

            (managers / "fail").unlink()
            steps(offer("install", "Confirm") + exited(0) + returned("Uninstall") + shot("formula-installed"))
            expected.append("brew install --formula --verbose homebrew/core/php@8.4")
            assert mutations.read_text().splitlines() == expected
            assert (keg / "sbin/php-fpm").is_file()

            steps(offer("uninstall", "Cancel") + 'await app.wait(350)\n' + returned("Uninstall"))
            assert mutations.read_text().splitlines() == expected
            assert keg.is_dir()

            steps(offer("uninstall", "Confirm") + exited(0) + returned("Install") + shot("formula-removed"))
            expected.append("brew uninstall --formula --verbose homebrew/core/php@8.4")
            assert mutations.read_text().splitlines() == expected
            assert not keg.exists()
            shutil.copyfile(mutations, out / "formula-mutations.log")
        print("PHP Core formula failure, retry, canceled removal and confirmed removal passed in a private PTY.", flush=True)
        raise SystemExit(0)

    with live_window("App.tsx", home, env=env, startup_timeout=520) as steps:
        try:
            steps(press("nav-php") + wait("php-tabs") + press("tab-service") + wait("service-refresh"))
            if args.catalog:
                cache.mkdir(exist_ok=True)
                shutil.copyfile(args.catalog, cache / "php-arm.json")
            steps(press("tab-versions") + wait("static-catalog") + shot("static"))
            steps(press("tab-port") + wait("change-port-php56") + shot("port")
                  + 'await app.hover("id:copy-catalog-port-php56-5.6.40")\nawait app.wait(750)\n' + shot("port-tooltip"))
            steps(press("nav-php-fpm") + wait("service-refresh") + 'expect(app.count("id:tab-composer")).toBe(0)\n'
                  + press("tab-versions") + wait("change-port-php56") + shot("fpm-port"))
            steps(press("tab-brew") + wait(conflict) + wait("upgrade-brew-php")
                  + f'expect(app.enabled("id:{change}")).toBe(false)\n' + shot("fpm-brew"))
            steps(press("nav-php") + wait(conflict) + wait("upgrade-brew-php") + shot("brew")
                  + f'await app.hover("id:{conflict}")\nawait app.wait(800)\n' + shot("brew-conflict"))
            steps(press("upgrade-brew-php") + wait("brew-upgrade-series") + shot("series")
                  + press("brew-upgrade-cancel") + gone("brew-upgrade-dialog"))
            assert not (managers / "mutations").exists()
            calls = (managers / "calls").read_text()
            assert calls.count("port search") == calls.count("brew search") == 1, calls
            steps(press("tab-static") + press("nav-php-fpm") + wait("static-catalog") + shot("fpm-static"))
            print("Independent PHP and FPM tabs, shared sources, conflicts and series warning passed.", flush=True)
            if args.archives:
                version = "8.4.23"
                for part, suffix in [("fpm", ""), ("cli", "-cli")]:
                    name = "static-php-" + version + suffix + ".tar.gz"
                    archive = cache / name
                    shutil.copyfile(args.archives / (part + ".tar.gz"), archive)
                    (cache / (name + ".sha256")).write_text(hashlib.sha256(archive.read_bytes()).hexdigest())
                button = press("package-" + version)
                install = label("Install PHP-" + version)
                remove = label("Uninstall PHP-" + version)
                steps(install + button + shot("downloading") + press("nav-php") + remove + shot("installed"))
                package = owner / "packages" / ("static-php-" + version)
                for executable in ["bin/php", "sbin/php-fpm"]:
                    assert "PHP " + version in subprocess.check_output([package / executable, "-n", "-v"], env=env, text=True)
                steps(press("tab-service") + wait("select-poc-" + version) + shot("installed-service")
                      + press("tab-versions") + remove + button + wait("version-delete-force") + shot("removal")
                      + press("version-delete-cancel") + gone("version-delete"))
                assert package.is_dir()
                steps(button + press("version-delete-force") + field("version-delete-input", "Force Delete")
                      + press("version-delete-confirm") + install + shot("removed"))
                assert not package.exists()
                assert (cache / ("static-php-" + version + ".tar.gz")).is_file()
                print("Real paired static programs installed across tabs and removed with both confirmations.", flush=True)
        finally:
            if (managers / "calls").exists():
                shutil.copyfile(managers / "calls", out / "calls.log")

    # Cold start without the optional tap. Keep the private Core rack visible,
    # decline the automatic prompt, then reopen and explicitly retry via PTY.
    (managers / "tap").unlink()
    marker = owner / "brew-initiated.json"
    marker.unlink(missing_ok=True)
    offer = 'app.onDialog(()=>"Cancel")\n' + press("tab-brew") + wait("catalog-add-tap")
    with live_window("App.tsx", home, env=env, startup_timeout=520) as steps:
        steps(enter + offer + wait(conflict)
              + 'await app.waitUntil(()=>app.dialogs().some(d=>JSON.stringify(d).includes("brew tap shivammathur/php")))\n'
              + f'expect(app.enabled("id:{change}")).toBe(false)\n' + shot("missing-tap"))
        assert not (managers / "mutations").exists()
        assert json.loads(marker.read_text()) is True
    with live_window("App.tsx", home, env=env, startup_timeout=520) as steps:
        steps(enter + offer + wait(conflict) + 'await app.wait(500)\nexpect(app.dialogs().length).toBe(0)\n')
        steps('app.onDialog(()=>"Confirm")\n' + press("catalog-add-tap") + wait("terminal-hide")
              + press("terminal-hide") + gone("catalog-add-tap") + wait("brew-conflict-shivammathur%2Fphp%2Fphp"))
        assert (managers / "mutations").read_text().splitlines() == ["brew tap shivammathur/php"]
        assert (managers / "tap").exists()
    print("Declined missing tap, persisted choice and explicit retry passed in a private PTY.", flush=True)
