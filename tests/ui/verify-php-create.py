"""Check PHP templates, installed choices and the Site entry in a private macOS App."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import shutil
import socket
import subprocess
import tempfile

from native_window import live_window

ui = runpy.run_path(str(Path(__file__).with_name("verify-ruby-perl.py")))
wait, press, field, label = (ui[k] for k in ("wait", "press", "field", "label"))
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--fpm", type=Path, required=True)
parser.add_argument("--phar", type=Path, required=True, help="Official Composer 2.8.7, or 2.9.5 for --online")
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--online", action="store_true",
                    help="Create a real Laravel project and open its Site editor")
parser.add_argument("--path-php", type=Path, help="A distinct PHP CLI to put on the isolated PATH")
parser.add_argument("--system-php", action="store_true", help="Use the isolated PHP on PATH")
parser.add_argument("--system-composer", action="store_true", help="Use an isolated Composer copy on PATH")
args = parser.parse_args()
if not args.online and (args.system_php or args.system_composer):
    parser.error("System runtime options require --online")
if args.online and not args.path_php:
    parser.error("--online requires --path-php from a different installation")
out = args.screenshots_dir.resolve()
out.mkdir(parents=True, exist_ok=True)


def shot(name):
    return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(out / (name + ".png")))})\n'


def choose(key, text):
    box = "php-create-" + key + "-input"
    return (press(box) + label(text) + f'await app.press({json.dumps("text:" + text)})\n'
            + f'await app.waitUntil(()=>app.value("id:{box}")==={json.dumps(text)})\n')


prefix = "flyenv-php-project-picker-" if args.online else "flyenv-php-create-app-"
with tempfile.TemporaryDirectory(dir="/tmp", prefix=prefix) as tmp:
    base = Path(tmp).resolve()
    home, env = ui["sandbox"](base, dict(module="php", brew=[]))
    visible = home / "module-visibility.json"
    prefs = json.loads(visible.read_text())
    prefs["showItem"].update(hosts=True)
    visible.write_text(json.dumps(prefs))
    env.update(PHPRC="/dev/null", PHP_INI_SCAN_DIR="")
    if args.online:
        for key in tuple(env):
            if key == "DATABASE_URL" or key.startswith(
                ("COMPOSER_", "APP_", "DB_", "CACHE_", "SESSION_", "QUEUE_", "REDIS_")
            ):
                del env[key]
        env.update(CFFIXED_USER_HOME=env["HOME"], COMPOSER_HOME=str(base / "composer-home"),
                   COMPOSER_CACHE_DIR=str(base / "cache"), COMPOSER_NO_INTERACTION="1",
                   APP_ENV="local", DB_CONNECTION="sqlite")
    else:
        env["COMPOSER_DISABLE_NETWORK"] = "1"
    src = args.fpm.resolve(strict=True)
    v = subprocess.check_output([src, "-n", "-v"], env=env, text=True).split()[1]
    legacy = base / "legacy/app"
    php = legacy / ("php-" + v)
    for entry in ("bin/php", "sbin/php-fpm"):
        target = php / entry
        target.parent.mkdir(parents=True)
        subprocess.run(["/bin/cp", "-c", src.parent.parent / entry, target], check=True)
    version, digest = (
        ("2.9.5", "c86ce603fe836bf0861a38c93ac566c8f1e69ac44b2445d9b7a6a17ea2e9972a") if args.online
        else ("2.8.7", "2528507840901565fe6cecd19c7e9f8983b8d91b5eb4bab1599b14254401e675")
    )
    assert hashlib.sha256(args.phar.read_bytes()).hexdigest() == digest
    phar = legacy / f"composer-{version}/composer"
    phar.parent.mkdir()
    shutil.copyfile(args.phar, phar)
    phar.chmod(0o700)
    env["PATH"] = f"{php / 'sbin'}:{phar.parent}:{env['PATH']}"
    search = "php-create-search"
    if args.online:
        path_php = base / "system-php/php"
        path_php.parent.mkdir()
        subprocess.run(["/bin/cp", "-c", args.path_php.resolve(strict=True), path_php], check=True)
        path_php_version = subprocess.check_output([path_php, "-n", "-v"], env=env, text=True).split()[1]
        assert path_php_version != v, "Use different PHP versions to verify interpreter selection"
        system_composer = base / "system-composer/composer"
        system_composer.parent.mkdir()
        shutil.copyfile(phar, system_composer)
        system_composer.chmod(0o700)
        env["PATH"] = f"{path_php.parent}:{system_composer.parent}:{env['PATH']}"
        trace = base / "composer-invocations.jsonl"
        prepend = base / "record-composer.php"
        prepend.write_text('''<?php
if (in_array($argv[1] ?? '', ['self-update', 'create-project'], true)) {
    file_put_contents(getenv('FLYENV_TEST_COMPOSER_TRACE'),
        json_encode([PHP_BINARY, $argv[0], $argv[1], hash_file('sha256', $argv[0])]) . PHP_EOL,
        FILE_APPEND | LOCK_EX);
}
''')
        scan = base / "php-ini"
        scan.mkdir()
        (scan / "trace.ini").write_text(f'auto_prepend_file="{prepend}"\n')
        env.update(PHP_INI_SCAN_DIR=str(scan), FLYENV_TEST_COMPOSER_TRACE=str(trace))
        here = Path(__file__).resolve().parent
        panel = runpy.run_path(str(here / "verify-tools-json.py"))
        helper = base / "drive-panel"
        subprocess.run(["/usr/bin/swiftc", here / "packaged-application.swift", "-o", helper],
                       check=True, timeout=120)
        project = base / "FlyEnv-Positive-PHP Project"
        project.mkdir()
        with live_window("App.tsx", home, env=env, background=False, startup_timeout=900) as steps:
            steps(press("nav-php") + wait("php-tabs") + press("tab-create")
                  + press("php-create-card-Laravel") + wait("php-create-choose"))
            php_choice = "" if args.system_php else choose("php", f"{v}-{php / 'bin/php'}")
            composer_choice = "" if args.system_composer else choose("composer", f"{version}-{phar}")
            steps(php_choice + composer_choice + choose("version", "laravel 12") + press("php-create-choose"))
            subprocess.run([helper, panel["host_pid"](), panel["HOST"], "choose-private-folder", project],
                           check=True, timeout=45)
            steps(f'await app.waitUntil(()=>app.texts().includes({json.dumps(str(project))}))\n'
                  + shot("online-form") + press("php-create-confirm"))
            started = ('await app.waitUntil(()=>app.count("id:php-create-dismiss-error") > 0'
                       ' || app.texts().includes("Create Host"),{timeout:80000})\n')
            steps(started + shot("online-result")
                  + 'expect(app.count("id:php-create-dismiss-error")).toBe(0)\n' + label("Create Host"))
            invocations = [json.loads(row) for row in trace.read_text().splitlines()]
            assert [entry[2] for entry in invocations] == ["self-update", "create-project"], invocations
            assert invocations[0][3] == digest, invocations
            expected_php = path_php if args.system_php else php / "bin/php"
            for binary, composer_file, _, _ in invocations:
                assert Path(binary).resolve() == expected_php, invocations
                if args.system_composer:
                    assert Path(composer_file).resolve() == system_composer, invocations
                else:
                    assert Path(composer_file).name == "composer.phar" and Path(composer_file) != phar, invocations
            assert invocations[0][1] == invocations[1][1], invocations
            assert (project / "public/index.php").is_file()
            assert (project / "vendor/autoload.php").is_file()
            assert (project / "composer.lock").is_file()
            assert not (project / "flyenv-create-project").exists()
            manifest = json.loads((project / "composer.json").read_text())
            assert manifest["name"] == "laravel/laravel"
            artisan = subprocess.run([expected_php, "-n", "artisan", "--version"],
                                     cwd=project, env=env, check=True, capture_output=True, text=True)
            assert artisan.stdout.startswith("Laravel Framework 12."), artisan.stdout
            assert hashlib.sha256(phar.read_bytes()).hexdigest() == digest
            steps(press("php-create-confirm") + wait("site-root")
                  + f'expect(app.value("id:site-root")).toBe({json.dumps(str(project / "public"))})\n'
                  + wait("site-rewrite")
                  + 'expect(app.value("id:site-rewrite").includes("$is_args$query_string")).toBe(true)\n'
                  + shot("online-site"))
            for store in (home / "php/projects.json", home / "hosts/host.json"):
                assert not store.exists() or not json.loads(store.read_text())
            (out / "composer-invocations.jsonl").write_text(trace.read_text())
            php_source = "PATH" if args.system_php else "selected"
            composer_source = "PATH" if args.system_composer else "selected"
            php_version = path_php_version if args.system_php else v
            print(f"AppKit {php_source} PHP {php_version}, {composer_source} Composer {version} (before self-update), "
                  f"{artisan.stdout.strip()}, Site draft passed")
        raise SystemExit(0)
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(press("nav-php") + wait("php-tabs") + press("tab-create") + wait(search) + shot("app-gallery")
              + field(search, "laravel 12") + wait("php-create-suggestion-Laravel")
              + 'await app.keyboard.press("enter")\n' + press("php-create-card-Laravel")
              + wait("php-create-choose") + shot("app-form"))
        steps(choose("php", f"{v}-{php / 'bin/php'}") + choose("composer", "2.8.7-" + str(phar))
              + choose("version", "laravel 12") + shot("app-selected")
              + 'expect(app.enabled("id:php-create-confirm")).toBe(false)\n' + press("php-create-close"))
        steps('await app.scroll("id:sidebar",-6000)\nawait app.wait(350)\n'
              + press("nav-hosts") + wait("site-table-empty") + press("site-more")
              + wait("site-create-project") + 'await app.hover("id:site-create-project")\nawait app.wait(720)\n'
              + shot("app-more") + press("site-create-project") + wait("site-new-project") + wait(search)
              + 'expect(app.value("id:php-create-search")).toBe("Laravel")\n'
              + shot("app-picker") + press("php-create-card-Laravel")
              + 'await app.waitUntil(()=>app.value("id:php-create-version-input")==="laravel 12")\n'
              + press("php-create-cancel") + press("site-create-close"))
        steps(press("nav-php") + press("tab-create") + press("php-create-card-Laravel")
              + 'expect(app.value("id:php-create-version-input")).toBe("")\n' + press("php-create-cancel"))
    assert not (home / "php/projects.json").exists() or not json.loads((home / "php/projects.json").read_text())
    assert not (home / "hosts/host.json").exists() or not json.loads((home / "hosts/host.json").read_text())
    print(f"AppKit PHP {v}, Composer 2.8.7, Laravel 12, shared Site search and draft passed")

    # Resume the normal Create Host button from an isolated success fixture.
    # Do not grant real filesystem selection or run an online self-update.
    project = base / "Fixture Project"
    (project / "public").mkdir(parents=True)
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    stored = home / "hosts/host.json"
    with live_window("tests/ui/PhpCreateHostProbe.tsx", home, env=env, startup_timeout=900) as steps:
        def open_editor(from_site=False):
            source = wait("site-new-project") if from_site else ""
            # Host/Edit shows the major.minor label. Verify the exact
            # executable against the committed registration below.
            minor = ".".join(v.split(".")[:2])
            runtime = json.dumps(minor)
            steps(press("done") + source + label("Create Host") + press("php-create-confirm") + wait("site-root")
                  + 'expect(app.count("id:site-new-project")).toBe(0)\n'
                  + f'expect(app.value("id:site-root")).toBe({json.dumps(str(project / "public"))})\n'
                  + wait("site-rewrite") + wait("site-runtime")
                  + 'await app.waitUntil(()=>!app.texts().includes("Select PHP Version"),{timeout:15000})\n'
                  + f'if (!app.count("id:site-runtime >> text:" + {runtime})) {{ await app.press("id:site-runtime"); '
                  + f'await app.press("text:{minor} >> nth=0") }}\n'
                  + f'await app.waitUntil(()=>app.count("id:site-runtime >> text:" + {runtime})===1,{{timeout:5000}})\n'
                  + 'expect(app.layout("id:site-runtime").width).toBeGreaterThan(400)\n'
                  + 'expect(app.value("id:site-rewrite").includes("$is_args$query_string")).toBe(true)\n')

        steps(wait("dir") + field("dir", project))
        open_editor()
        steps(shot("app-handoff") + field("site-name", "project.test") + field("site-http-port", port)
              + press("site-save") + 'await app.waitUntil(()=>!app.count("id:site-save"))\n')
        rows = json.loads(stored.read_text())
        assert len(rows) == 1 and rows[0]["phpBin"] == str(php / "sbin/php-fpm"), rows
        assert rows[0]["root"] == str(project / "public")
        assert "$is_args$query_string" in rows[0]["nginx"]["rewrite"]
        steps(press("sites") + label("project.test") + press("site-more") + press("site-create-project")
              + wait("site-new-project") + press("site-create-close"))
        open_editor(from_site=True)
        steps(field("site-name", "static.test") + field("site-http-port", port)
              + 'expect(app.value("id:site-name")).toBe("static.test")\n'
              + 'await app.scroll("id:site-edit-scroll",650)\nawait app.wait(480)\n'
              + press("site-clear-rewrite")
              + 'await app.waitUntil(()=>!app.value("id:site-rewrite").includes("$is_args$query_string"),{timeout:5000})\n'
              + 'expect(app.texts().includes("Clear")).toBe(false)\n')
        steps('await app.scroll("id:site-edit-scroll",-5000)\nawait app.wait(480)\n'
              + 'expect(app.value("id:site-name")).toBe("static.test")\n' + press("site-runtime")
              + 'await app.press("text:Static site")\napp.onDialog(()=>"Cancel")\n' + press("site-save")
              + 'await app.wait(300)\nexpect(app.count("id:site-save")).toBe(1)\n')
        assert json.loads(stored.read_text()) == rows
        steps('app.onDialog(()=>"Confirm")\n' + press("site-save") + label("static.test"))
        rows = json.loads(stored.read_text())
        second = next(row for row in rows if row["name"] == "static.test")
        assert len(rows) == 2 and second["nginx"]["rewrite"] == "" and not second["phpBin"]
        print("Verified cold Site handoff, PHP runtime selection, rewrite, static decline and accept")
