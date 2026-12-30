"""Exercise PHP and PHP-FPM source sharing in a disposable arm64 app profile."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile
import time

from native_window import live_window, root

ui = runpy.run_path(str(Path(__file__).with_name("verify-ruby-perl.py")))
wait, press, field = (ui[k] for k in ("wait", "press", "field"))
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--archives", type=Path, help="Official arm64 8.4.23 fpm.tar.gz and cli.tar.gz")
parser.add_argument("--catalog", type=Path, help="Unmodified PHP arm API response")
parser.add_argument("--brew-write-fixture", action="store_true", help="Exercise formula writes in the private manager")
parser.add_argument("--brew-repair-fixture", action="store_true", help="Exercise single-formula repair in the private manager")
parser.add_argument("--package-state-fixture", action="store_true", help="Exercise independent package terminals in the private managers")
parser.add_argument("--theme", choices=["light", "dark"], default="light")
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
    if args.brew_repair_fixture:
        (home / "settings.json").write_text(json.dumps(dict(locale="en", theme=args.theme, accent="#409eff")))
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
    no_header = ('expect(app.count("id:brew-task-status")).toBe(0)\n'
                 'expect(app.texts().some(t=>t.includes("Exited ("))).toBe(false)\n')
    if args.package_state_fixture:
        port = "change-port-php84"
        terminal = "brew-task-terminal"
        end = "brew-task-end"
        mutations = managers / "mutations"
        calls = managers / "calls"
        hold_port = managers / "hold-port"
        hold_brew = managers / "hold-brew"
        (managers / "restricted-php").touch()
        repair = "repair-trust-shivammathur%2Fphp%2Fphp"
        hold_port.touch()
        wait_cancel = f'await app.waitUntil(()=>app.enabled("id:{end}") && app.accessibility("id:{end}")?.label==="Cancel")\n'
        wait_ok = f'await app.waitUntil(()=>app.accessibility("id:{end}")?.label==="OK",{{timeout:60000}})\n'

        def waiting(source):
            deadline = time.monotonic() + 15
            while not (managers / (source + "-waiting")).exists():
                assert time.monotonic() < deadline, f"{source} did not start its interactive command"
                time.sleep(0.05)

        with live_window("App.tsx", home, env=env, startup_timeout=520) as steps:
            steps(press("nav-php-fpm") + press("tab-versions") + press("tab-port") + wait(port)
                  + press(port) + wait(terminal) + wait_cancel + no_header
                  + 'expect(app.enabled("id:catalog-refresh")).toBe(false)\n'
                  + shot("port-terminal"))
            waiting("port")
            assert mutations.read_text().splitlines()[0].startswith("port clean ")
            hold_brew.touch()
            steps(press("tab-brew") + wait(repair)
                  + f'expect(app.enabled("id:{repair}")).toBe(true)\n'
                  + 'expect(app.enabled("id:catalog-refresh")).toBe(true)\n'
                  + press(repair) + wait(terminal) + wait_cancel + no_header + shot("brew-terminal"))
            waiting("brew")
            assert mutations.read_text().splitlines() == [
                "port clean -v php84 php84-fpm php84-mysql php84-apache2handler php84-iconv",
                "brew trust --formula shivammathur/php/php",
            ]
            before = calls.read_text().splitlines()
            steps(press("tab-port") + wait(terminal) + wait_cancel + no_header
                  + shot("port-terminal-return") + press(end) + wait(port))
            hold_port.unlink()
            after = calls.read_text().splitlines()[len(before):]
            assert any(line.startswith("port search ") for line in after), after
            assert not any(line.startswith("brew ") for line in after), after
            steps(press("tab-brew") + wait(terminal) + wait_cancel + no_header
                  + shot("brew-terminal-return") + press(end) + wait(repair))
            hold_brew.unlink()
            assert (managers / "restricted-php").exists()
            assert len(mutations.read_text().splitlines()) == 2
            (managers / "fail").touch()
            steps(press("tab-port") + wait(port) + press(port) + wait(terminal)
                  + wait_ok + no_header + shot("port-terminal-failed") + press(end) + wait(port))
            commands = mutations.read_text().splitlines()
            assert commands[2:] == [commands[0]]
            (managers / "fail").unlink()
            steps(press(port) + wait(terminal)
                  + wait_ok + no_header + shot("port-terminal-completed") + press(end) + wait(port)
                  + 'expect(app.enabled("id:catalog-refresh")).toBe(true)\n')
        print("PHP-FPM MacPorts opens immediately, both source terminals reattach independently, and cancellation refreshes only its own source.", flush=True)
        raise SystemExit(0)

    if args.brew_repair_fixture:
        restricted = "repair-trust-shivammathur%2Fphp%2Fphp"
        sibling = restricted + "%408.4"
        warning = "catalog-warning-brew-shivammathur%2Fphp%2Fphp"
        warning_text = "Homebrew has not trusted this formula. Click Repair to trust it in the built-in terminal."
        restored = "brew-conflict-shivammathur%2Fphp%2Fphp"
        terminal = "brew-task-terminal"
        end = "brew-task-end"
        mutations = managers / "mutations"
        (managers / "restricted-php").touch()
        (managers / "restricted-php@8.4").touch()

        with live_window("App.tsx", home, env=env, startup_timeout=520) as steps:
            hold_catalog = managers / "hold-catalog"
            hold_catalog.touch()
            loading = 'await app.waitUntil(()=>app.accessibility("id:catalog-refresh")?.busy === true)\n'
            settled = 'await app.waitUntil(()=>app.accessibility("id:catalog-refresh")?.busy === false)\n'
            steps(enter + press("tab-brew") + loading
                  + 'expect(app.enabled("id:catalog-refresh")).toBe(false)\n'
                  + shot("brew-refresh-spinning-a")
                  + shot("brew-refresh-spinning-b"))
            hold_catalog.unlink()
            steps(wait(restricted) + settled + shot("brew-refresh-idle-a") + shot("brew-refresh-idle-b"))
            hold_catalog.touch()
            steps(press("catalog-refresh") + loading + press("tab-port")
                  + wait("change-port-php56") + settled + press("tab-brew") + loading)
            hold_catalog.unlink()
            steps(wait(restricted) + wait(sibling) + wait(warning) + settled
                  + 'expect(app.count("id:brew-trust-help")).toBe(0)\n'
                  + 'expect(app.texts().some(t=>t.includes("untrusted tap shivammathur/php") || t.includes("brew trust"))).toBe(false)\n'
                  + 'expect(app.texts().some(t=>t.includes("Fixture PHP catalog warning"))).toBe(true)\n'
                  + 'expect(app.texts().filter(t=>t==="shivammathur/php").length).toBe(2)\n'
                  + 'expect(app.texts().includes("Unknown")).toBe(false)\n'
                  + f'expect(app.accessibility("id:{warning}")?.label).toBe({json.dumps(warning_text)})\n'
                  + f'expect(app.enabled("id:{restricted}")).toBe(true)\n'
                  + shot("brew-repair")
                  + f'await app.hover("id:{warning}")\nawait app.waitFor({json.dumps("text:" + warning_text)})\n'
                  + shot("brew-repair-tooltip"))
            assert not mutations.exists()
            (managers / "fail").touch()
            repair = (press(restricted) + wait(terminal)
                      + 'expect(app.dialogs().length).toBe(0)\n'
                      + 'expect(app.count("id:terminal-surface")).toBe(0)\n')
            done = f'await app.waitUntil(()=>app.accessibility("id:{end}")?.label==="OK",{{timeout:60000}})\n'
            steps(repair + done + no_header + shot("brew-repair-failed") + press(end) + wait(restricted))
            assert (managers / "restricted-php").exists()
            (managers / "fail").unlink()
            (managers / "hold-trust").touch()
            steps(repair + press("tab-service") + wait("service-alias-heading")
                  + press("tab-versions") + wait(terminal)
                  + f'expect(app.accessibility("id:{end}")?.label).toBe("Cancel")\n'
                  + no_header
                  + shot("brew-repair-terminal"))
            (managers / "hold-trust").unlink()
            conflict_text = "Current source: Homebrew Core\nUninstall the current PHP version before switching sources."
            steps(done + press(end) + wait(restored) + wait(sibling)
                  + gone(restricted) + gone(warning) + shot("brew-repair-refreshed")
                  + 'expect(app.texts().includes("Unavailable")).toBe(false)\n'
                  + f'expect(app.accessibility("id:{restored}")?.label).toBe({json.dumps(conflict_text)})\n'
                  + f'expect(app.layout("id:{restored}").width).toBe(18)\n'
                  + 'expect(app.enabled("id:change-brew-shivammathur%2Fphp%2Fphp")).toBe(false)\n'
                  + f'await app.hover("id:{restored}")\nawait app.waitFor({json.dumps("text:" + conflict_text)})\n'
                  + shot("brew-conflict-tooltip"))
            assert not (managers / "restricted-php").exists()
            assert (managers / "restricted-php@8.4").exists()
            assert mutations.read_text().splitlines() == ["brew trust --formula shivammathur/php/php"] * 2
        print("PHP single-formula repair, failure retry and return to the shared version terminal passed.", flush=True)
        raise SystemExit(0)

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

        def exited():
            return (wait("brew-task-terminal")
                    + 'expect(app.count("id:terminal-surface")).toBe(0)\n'
                    + 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:60000})\n'
                    + no_header
                    + press("brew-task-end") + gone("brew-task-terminal"))

        with live_window("App.tsx", home, env=env, startup_timeout=520) as steps:
            steps(enter)
            owner.mkdir(exist_ok=True)
            (owner / "brew-initiated.json").write_text("true")
            steps(press("tab-brew") + wait(change) + returned("Install"))
            (managers / "fail").touch()
            steps(offer("install", "Confirm") + exited() + returned("Install") + shot("formula-failed"))
            expected.append("brew install --formula --verbose homebrew/core/php@8.4")
            assert mutations.read_text().splitlines() == expected
            assert not keg.exists()

            (managers / "fail").unlink()
            steps(offer("install", "Confirm") + exited() + returned("Uninstall") + shot("formula-installed"))
            expected.append("brew install --formula --verbose homebrew/core/php@8.4")
            assert mutations.read_text().splitlines() == expected
            assert (keg / "sbin/php-fpm").is_file()

            steps(offer("uninstall", "Cancel") + 'await app.wait(350)\n' + returned("Uninstall"))
            assert mutations.read_text().splitlines() == expected
            assert keg.is_dir()

            steps(offer("uninstall", "Confirm") + exited() + returned("Install") + shot("formula-removed"))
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
