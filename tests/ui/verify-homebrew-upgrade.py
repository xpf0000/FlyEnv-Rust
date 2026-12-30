"""Exercise real AppKit controls and managed PTY through Composer's normal PHP tab."""
import argparse
import json
from pathlib import Path
import runpy
import shutil
import tempfile
import time

from native_window import live_window, root

ui = runpy.run_path(str(Path(__file__).with_name("verify-ruby-perl.py")))
press, wait = ui["press"], ui["wait"]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", required=True, type=Path)
out = parser.parse_args().screenshots_dir.resolve()
out.mkdir(parents=True, exist_ok=True)


def shot(name):
    return f'await app.wait(280)\nawait app.screenshot({json.dumps(str(out / (name + ".png")))})\n'


def gone(name):
    return f'await app.waitUntil(()=>!app.count("id:{name}"),{{timeout:30000}})\n'


def status(text):
    return f'await app.waitFor("text:{text}",{{timeout:30000}})\n'


def marker(path):
    until = time.monotonic() + 15
    while not path.exists():
        assert time.monotonic() < until, path.name
        time.sleep(0.05)


with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-upgrade-ui-") as tmp:
    base = Path(tmp).resolve()
    home, env = ui["sandbox"](base, dict(module="php", brew=[]))
    managers = base / "managers"
    shutil.copyfile(root / "tests/fixtures/server-catalog/upgrade.py", managers / "brew")
    env.pop("HOMEBREW_NO_INSTALL_CLEANUP", None)
    mode = managers / "upgrade-test"
    mode.write_text("input")
    for version in ["2.7.1", "2.7.9"]:
        keg = managers / "Cellar/composer" / version
        keg.mkdir(parents=True)
        (keg / "INSTALL_RECEIPT.json").write_text(json.dumps(dict(source=dict(tap="homebrew/core"))))
    mutations = managers / "mutations"
    update = "upgrade-brew-composer"
    cleanup = "cleanup-brew-composer"
    confirm = "brew-upgrade-confirm"
    end = "brew-task-end"
    done = ('await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:30000})\n'
            'expect(app.count("id:brew-task-status")).toBe(0)\n')
    cleanup_open = press(cleanup) + wait("brew-cleanup-confirm")
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        try:
            steps(press("nav-php") + wait("php-tabs") + press("tab-composer") + wait("composer-source")
                  + press("tab-brew") + wait(update) + wait(cleanup) + shot("catalog"))
            steps(press(update) + wait(confirm) + shot("preview") + press("brew-upgrade-keep")
                  + shot("automatic-cleanup") + press("brew-upgrade-cancel") + gone(confirm)
                  + cleanup_open + shot("cleanup") + press("brew-cleanup-cancel") + gone("brew-cleanup-confirm"))
            assert not mutations.exists()
            keg = managers / "Cellar/mysql/9.6.0"
            keg.mkdir(parents=True)
            (keg / "INSTALL_RECEIPT.json").write_text(json.dumps(dict(source=dict(tap="homebrew/core"))))
            linked = managers / "var/homebrew/linked/mysql"
            for path in [linked, managers / "opt/mysql"]:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.symlink_to(keg)
            steps(press(update) + wait("brew-link-conflict") + status("Unlink and update")
                  + shot("conflict") + press("brew-upgrade-cancel") + gone(confirm))
            assert linked.exists() and not mutations.exists()
            steps(press(update) + wait("brew-link-conflict") + press(confirm) + wait("brew-task-terminal"))
            marker(managers / "ready")
            assert not linked.exists() and keg.is_dir()
            steps(shot("terminal") + press("tab-local") + gone("brew-task-terminal")
                  + press("tab-brew") + wait("brew-task-terminal") + shot("reattached")
                  + 'await app.keyboard.press("y")\nawait app.keyboard.press("enter")\n' + 'await app.waitUntil(()=>!app.enabled("id:brew-task-end"))\n'
                  + 'expect(app.enabled("id:brew-task-end")).toBe(false)\n' + shot("refreshing"))
            marker(managers / "answer")
            assert (managers / "answer").read_text() == "y"
            steps(done
                  + shot("success") + press("nav-nginx") + wait("nginx-tabs") + press("tab-versions")
                  + press("tab-brew") + wait(end) + press(end) + wait("change-brew-nginx") + shot("nginx-first"))
            calls = (managers / "calls").read_text().splitlines()
            assert calls.count("info --json --formula composer") == 2, calls
            assert calls.count("info --json --formula nginx") == 1, calls
            steps(press("nav-php") + wait("php-tabs") + press("tab-composer") + press("tab-brew")
                  + wait(cleanup) + gone(update))
            assert mutations.read_text().splitlines() == ["upgrade --formula --verbose homebrew/core/composer 1"]
            mode.write_text("wait")
            steps(cleanup_open + press("brew-cleanup-confirm") + wait(end))
            marker(managers / "waiting")
            steps(press(end) + gone("brew-task-terminal") + wait(cleanup))
            mode.write_text("fail")
            steps(cleanup_open + press("brew-cleanup-confirm") + done + status("Homebrew operation failed") + shot("failed")
                  + press(end) + wait(cleanup))
            mode.write_text("success")
            steps(cleanup_open + press("brew-cleanup-confirm") + done
                  + press(end) + gone(cleanup) + wait("change-brew-composer") + shot("cleaned"))
            assert mutations.read_text().splitlines()[1:] == ["cleanup --verbose homebrew/core/composer 1"] * 3
            assert [item.name for item in (managers / "Cellar/composer").iterdir()] == ["2.8.7"]
            print("Verified preview, no-op cancellation, default reset, live PTY across tabs, failure, cleanup and refresh.")
        finally:
            for file in ("calls", "mutations", "answer"):
                if (managers / file).exists():
                    shutil.copyfile(managers / file, out / (file + ".log"))
