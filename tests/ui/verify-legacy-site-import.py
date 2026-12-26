"""Verify original-backed Site backup import through the macOS AppKit picker."""
import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
import tempfile
import time

from native_window import live_window
from nginx_window import host_pid
from site_window import nav, show_site_navigation
from node_window import application_environment

HERE = Path(__file__).resolve().parent
ACTION = "import-private-legacy-sites"
PREFERENCES = runpy.run_path(str(HERE / "verify-legacy-preferences.py"))
choose, press, screenshot, viewport, wait = (
    PREFERENCES[name] for name in ("choose", "press", "screenshot", "viewport", "wait")
)


def picker(step, helper, source):
    choose(step, helper, source, control="site-import-choose", action=ACTION)


def enter_import(step, helper, source):
    step(press("site-more") + press("site-import-backup") + wait("site-import-dialog"))
    picker(step, helper, source)
    step(wait("site-import-source") + press("site-import-prepare")
         + wait("site-import-preview") + wait("site-import-confirm"))


def open_sites(step):
    step(nav)


def export_sites(base, env, helper, output):
    home = base / "export-app"
    managed = home / "hosts/vhost/managed/nginx"
    managed.mkdir(parents=True)
    (home / "hosts/initialized").touch()
    show_site_navigation(home)
    registration = [dict(id=51, type="php", name="restore.test", root=str(base), alias="", useSSL=False,
                         ssl={}, nginx=dict(rewrite=""), port=dict(nginx=18151))]
    source = home / "hosts/host.json"
    source.write_text(json.dumps(registration))
    (managed / "51.conf").write_text("index home.html;\n")
    dest = base / "Host-Export"
    dest.mkdir()
    saved, attached = dest / "hosts-custom.json", dest / "restore.test.nginx.conf"
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=False) as step:
        open_sites(step)
        step(wait("site-menu-51") + press("site-more") + wait("site-export"))
        with subprocess.Popen([helper, host_pid(), PREFERENCES["HOST"], "export-private-sites", dest]) as panel:
            step(press("site-export"))
            assert panel.wait(timeout=25) == 0, "Site backup native Save dialog did not complete"
        for _ in range(100):
            if saved.is_file() and attached.is_file():
                break
            time.sleep(.1)
        assert attached.read_text() == "index home.html;\n"
        assert json.loads(saved.read_text()) == [
            dict(registration[0], flyenvBackupVersion=1, flyenvVhost=dict(nginx=attached.read_text()))
        ]
        assert json.loads(source.read_text()) == registration
        step(screenshot(output, "site-export-saved"))
        print("AppKit Save produced hosts-custom.json plus restore.test.nginx.conf from ID 51.")


def run(original, output):
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=original, text=True).strip()
    expected = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
    if revision != expected:
        raise RuntimeError(f"Expected pinned original FlyEnv at {expected}, found {revision}")
    subprocess.run(["git", "diff", "--quiet", expected, "--", "src"], cwd=original, check=True)
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-legacy-sites-import-", dir="/tmp") as raw:
        base = Path(raw).resolve()
        app_home = base / "app"
        app_home.mkdir()
        show_site_navigation(app_home)
        fixture_env = dict(os.environ, NODE_PATH=str(original / "node_modules"))
        subprocess.run(["node", HERE.parent / "parity/legacy-sites/OriginalHostFile.mjs",
                        original, base], check=True, timeout=90, env=fixture_env)
        source = base / "generated-host-plain.json"
        before = source.read_bytes()
        helper = base / "site-import-panel"
        subprocess.run(["/usr/bin/swiftc", HERE / "packaged-application.swift", "-o", helper],
                       check=True, timeout=120)
        env = application_environment(base, base / "fnm", base / "nvm")
        user = base / "user"
        user.mkdir()
        env.update(HOME=str(user), CFFIXED_USER_HOME=str(user), ZDOTDIR=str(user), LANG="en_US.UTF-8")
        stored = app_home / "hosts" / "host.json"

        with live_window("App.tsx", app_home, env=env, startup_timeout=900, background=False) as step:
            step(viewport(1200, 800))
            open_sites(step)
            step(screenshot(output, "legacy-site-import-entry"))
            enter_import(step, helper, source)
            step(screenshot(output, "legacy-site-import-preview") + press("site-import-cancel")
                 + 'await app.waitUntil(() => !app.shows("id:site-import-dialog"))\n'
                 + wait("site-add"))
            assert not stored.exists(), "Cancelling the original-backed preview wrote host.json"
            assert source.read_bytes() == before, "Preview/cancel modified the original fixture"
            print("AppKit Open panel selected the original-backed fixture; preview cancellation left host.json absent.",
                  flush=True)

            enter_import(step, helper, source)
            step(press("site-import-confirm") + wait("site-import-result")
                 + wait("site-row-1731234567890") + wait("site-row-park-fixture-0001")
                 + screenshot(output, "legacy-site-import-confirmed"))
            rows = json.loads(stored.read_text())
            assert [str(row["id"]) for row in rows] == ["1731234567890", "park-fixture-0001"]
            assert rows[0]["mark"] == "站点备份" and rows[0]["type"] == "php"
            assert rows[0]["cronJobs"] == [{"id": "separate-owner", "enabled": True}]
            assert source.read_bytes() == before, "Import modified the selected backup"
            step(press("site-import-cancel") + 'await app.waitUntil(() => !app.shows("id:site-import-dialog"))\n'
                 + wait("site-row-1731234567890"))
            step('app.onDialog(() => "Confirm")\n' + press("sidebar-exit"), expect_exit=True)

        with live_window("App.tsx", app_home, env=env, startup_timeout=900, background=False) as step:
            open_sites(step)
            step(viewport(800, 640))
            step(wait("site-row-1731234567890") + wait("site-row-park-fixture-0001")
                 + screenshot(output, "legacy-site-import-reopened-800"))
            assert json.loads(stored.read_text()) == rows
            assert source.read_bytes() == before
        export_sites(base, env, helper, output)
        print(f"Confirmed persisted imported records after relaunch at 800x640. Screenshots: {output}", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    run(args.original.resolve(strict=True), args.screenshots_dir.resolve())
