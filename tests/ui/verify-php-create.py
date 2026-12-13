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
parser.add_argument("--phar", type=Path, required=True, help="Signed Composer 2.8.7")
parser.add_argument("--screenshots-dir", type=Path, required=True)
args = parser.parse_args()
out = args.screenshots_dir.resolve()
out.mkdir(parents=True, exist_ok=True)


def shot(name):
    return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(out / (name + ".png")))})\n'


def choose(key, text):
    box = "php-create-" + key + "-input"
    return (press(box) + label(text) + f'await app.press({json.dumps("text:" + text)})\n'
            + f'await app.waitUntil(()=>app.value("id:{box}")==={json.dumps(text)})\n')


with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-php-create-app-") as tmp:
    base = Path(tmp).resolve()
    home, env = ui["sandbox"](base, dict(module="php", brew=[]))
    visible = home / "module-visibility.json"
    prefs = json.loads(visible.read_text())
    prefs["showItem"].update(hosts=True)
    visible.write_text(json.dumps(prefs))
    env.update(PHPRC="/dev/null", PHP_INI_SCAN_DIR="", COMPOSER_DISABLE_NETWORK="1")
    src = args.fpm.resolve(strict=True)
    v = subprocess.check_output([src, "-n", "-v"], env=env, text=True).split()[1]
    legacy = base / "legacy/app"
    php = legacy / ("php-" + v)
    for entry in ("bin/php", "sbin/php-fpm"):
        target = php / entry
        target.parent.mkdir(parents=True)
        subprocess.run(["/bin/cp", "-c", src.parent.parent / entry, target], check=True)
    assert hashlib.sha256(args.phar.read_bytes()).hexdigest() == "2528507840901565fe6cecd19c7e9f8983b8d91b5eb4bab1599b14254401e675"
    phar = legacy / "composer-2.8.7/composer"
    phar.parent.mkdir()
    shutil.copyfile(args.phar, phar)
    phar.chmod(0o700)
    env["PATH"] = f"{php / 'sbin'}:{phar.parent}:{env['PATH']}"
    search = "php-create-search"
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(press("nav-php") + wait("php-tabs") + press("tab-create") + wait(search) + shot("app-gallery")
              + field(search, "laravel 12") + wait("php-create-suggestion-Laravel")
              + 'await app.keyboard.press("enter")\n' + press("php-create-card-Laravel")
              + wait("php-create-choose") + shot("app-form"))
        steps(choose("php", f"{v}-{php / 'bin/php'}") + choose("composer", "2.8.7-" + str(phar))
              + choose("version", "laravel 12") + shot("app-selected")
              + 'expect(app.enabled("id:php-create-confirm")).toBe(false)\n' + press("php-create-close"))
        steps(press("nav-hosts") + label("No sites") + press("site-more")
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
            steps(press("done") + source + label("Create Host") + press("php-create-confirm") + wait("site-root")
                  + 'expect(app.count("id:site-new-project")).toBe(0)\n'
                  + f'expect(app.value("id:site-root")).toBe({json.dumps(str(project / "public"))})\n'
                  + wait("site-rewrite") + label(f"{v} · {php / 'sbin/php-fpm'}")
                  + 'expect(app.layout("id:site-runtime").width).toBeGreaterThan(400)\n'
                  + 'expect(app.texts().some(x=>x.includes("$is_args$query_string"))).toBe(true)\n')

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
        steps(press("site-clear-rewrite") + 'expect(app.count("id:site-rewrite")).toBe(0)\n'
              + field("site-name", "static.test") + field("site-http-port", port) + press("site-runtime")
              + 'await app.press("text:Static site")\napp.onDialog(()=>"Cancel")\n' + press("site-save")
              + 'await app.wait(300)\nexpect(app.count("id:site-save")).toBe(1)\n')
        assert json.loads(stored.read_text()) == rows
        steps('app.onDialog(()=>"Confirm")\n' + press("site-save") + label("static.test"))
        rows = json.loads(stored.read_text())
        second = next(row for row in rows if row["name"] == "static.test")
        assert len(rows) == 2 and second["nginx"]["rewrite"] == "" and not second["phpBin"]
        print("Verified cold Site handoff, PHP default, rewrite, static decline and accept")
