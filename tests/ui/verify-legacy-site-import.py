"""Verify original-backed Site backup import through the macOS AppKit picker."""
import argparse
import json
import os
from pathlib import Path
import runpy
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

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


def cancel_picker(step, helper, target, control, action):
    with subprocess.Popen([helper, host_pid(), PREFERENCES["HOST"], action, target]) as panel:
        step(press(control))
        assert panel.wait(timeout=25) == 0, (action, panel.returncode)
    step('await app.wait(500)\nexpect(app.count("id:notice-error")).toBe(0)\n')


def enter_import(step, helper, source, *, check_cancels=False):
    step(press("site-more") + press("site-import-backup") + wait("site-import-dialog"))
    if check_cancels:
        before = source.read_bytes()
        for _ in range(2):
            cancel_picker(step, helper, source, "site-import-choose", "cancel-open-panel")
            step('await app.waitUntil(()=>app.enabled("id:site-import-choose"))\n'
                 'expect(app.count("id:site-import-source")).toBe(0)\n')
            assert source.read_bytes() == before
            assert not (source.parent / "app/hosts/host.json").exists()
    picker(step, helper, source)
    if check_cancels:
        step(wait("site-import-source"))
        cancel_picker(step, helper, source, "site-import-choose", "verify-site-open-folder")
        assert source.read_bytes() == before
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
        for _ in range(2):
            step(wait("site-menu-51") + press("site-more"))
            cancel_picker(step, helper, dest, "site-export", "cancel-save-panel")
            assert not list(dest.iterdir())
            assert json.loads(source.read_text()) == registration
            assert (managed / "51.conf").read_text() == "index home.html;\n"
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
        snapshot = (saved.read_bytes(), attached.read_bytes())
        step('await app.waitUntil(()=>!app.count("id:notice-close"),{timeout:15000})\n'
             + 'await app.wait(650)\n' + press("site-more") + wait("site-export"))
        cancel_picker(step, helper, dest, "site-export", "verify-site-save-folder")
        assert snapshot == (saved.read_bytes(), attached.read_bytes())
        print("AppKit Save produced hosts-custom.json plus restore.test.nginx.conf from ID 51.")


def tomcat_import(base, env, helper, output, distribution):
    home = base / "tomcat-import"
    home.mkdir()
    show_site_navigation(home, tomcat=True)
    binary = (distribution / "bin/catalina.sh").resolve(strict=True)
    env = dict(env, PATH=str(binary.parent) + os.pathsep + env["PATH"], JAVA_HOME=os.environ["JAVA_HOME"])
    source = base / "generated-host-plain.json"
    before = source.read_bytes()
    store = home / "hosts/host.json"
    folder = base / "web apps"
    (folder / "ROOT").mkdir(parents=True)
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    def field(key, value):
        return wait(key) + f'await app.clear("id:{key}")\nawait app.paste("id:{key}",{{text:{json.dumps(str(value))}}})\n'
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=False,
                     reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
        step(viewport(1200, 800) + press("nav-tomcat") + press("tab-service")
             + wait("select-" + quote(str(binary), safe="")) + wait("tomcat-base-directory"))
        open_sites(step)
        step('await app.hover("id:site-project")\n' + press("site-project-tomcat") + wait("tc-add")
             + 'await app.waitUntil(()=>app.enabled("id:site-more"))\n')
        def verify_export(enabled, frame):
            step(press("site-more") + wait("site-export")
                 + f'expect(app.enabled("id:site-export")).toBe({json.dumps(enabled)})\n'
                 + screenshot(output, frame) + 'await app.keyboard.press("Escape")\n'
                 + 'await app.waitUntil(()=>!app.shows("id:site-export"))\n')
        verify_export(False, "tomcat-export-empty")
        step(press("tc-add") + field("tc-domain", "first.test") + field("tc-root", folder)
             + field("tc-http", port) + press("tc-save")
             + 'await app.waitUntil(()=>!app.count("id:tc-save") && app.enabled("id:site-more"))\n')
        rows = json.loads(store.read_text())
        assert len(rows) == 1 and rows[0]["name"] == "first.test"
        verify_export(True, "tomcat-export-first")
        ident = str(rows[0]["id"])
        step('app.onDialog(()=>"Confirm")\n' + press("tc-menu-" + ident) + press("tc-delete-" + ident)
             + wait("site-table-empty") + 'await app.waitUntil(()=>app.enabled("id:site-more"))\n')
        assert json.loads(store.read_text()) == []
        verify_export(False, "tomcat-export-removed")
        print("PASS Tomcat export immediately reflects the first add and the last removal")
        enter_import(step, helper, source)
        step(press("site-import-confirm") + wait("site-import-result") + press("site-import-cancel")
             + 'await app.waitUntil(()=>!app.count("id:site-import-dialog")&&app.enabled("id:tc-add"))\n')
        imported = json.loads(store.read_text())
        assert [str(r["id"]) for r in imported] == ["1731234567890", "park-fixture-0001"]
        verify_export(True, "tomcat-export-imported")
        step(press("tc-add") + field("tc-domain", "after-import.test") + field("tc-root", folder)
             + field("tc-http", port) + press("tc-save")
             + 'await app.waitUntil(()=>!app.count("id:tc-save") && app.enabled("id:site-project"))\n'
             + screenshot(output, "tomcat-after-import"))
        rows = json.loads(store.read_text())
        assert len(rows) == 3 and all(r in rows for r in imported)
        assert any(r["name"] == "after-import.test" and r["port"]["tomcat"] == port for r in rows)
        assert source.read_bytes() == before
        print("PASS Tomcat tab imported two Web rows, saved a third immediately without reloading, original retained")


def run(original, output, distribution):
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
            # Entering the actual list initializes an empty registry. Establish
            # a missing destination in this fixture before testing cancellation.
            step(wait("site-table-empty"))
            if stored.exists():
                assert stored.read_bytes() == b"[]"
                stored.unlink()
            step(screenshot(output, "legacy-site-import-entry"))
            enter_import(step, helper, source, check_cancels=True)
            step(screenshot(output, "legacy-site-import-preview") + press("site-import-cancel")
                 + 'await app.waitUntil(() => !app.shows("id:site-import-dialog"))\n'
                 + wait("site-add"))
            assert not stored.exists(), "Cancelling the original-backed preview wrote host.json"
            assert source.read_bytes() == before, "Preview/cancel modified the original fixture"
            print("AppKit Open panel selected the original-backed fixture; preview cancellation left host.json absent.",
                  flush=True)

            enter_import(step, helper, source)
            # No enrollment in this disposable root. DNS failure must not be
            # presented as a failed import or as a Web server apply error.
            prefs = app_home / "site-network.json"
            pending = json.dumps(dict(enabled=True, writeHosts=False, ipv6=True))
            prefs.write_text(pending)
            step(press("site-import-confirm") + wait("site-import-result")
                 + wait("site-row-1731234567890") + wait("site-row-park-fixture-0001")
                 + wait("notice-error") + screenshot(output, "legacy-site-import-confirmed")
                 + 'expect(app.texts().join(" ").includes("Site changes saved. Check Split DNS")).toBe(true)\n'
                 + 'expect(app.count("id:notice-error")).toBe(1)\n'
                 + 'expect(app.layout("id:notice-error").clipped).toBe(false)\n'
                 + 'expect(app.count("id:site-apply")).toBe(0)\n' + press("notice-close")
                 + 'await app.waitUntil(()=>!app.count("id:notice-error"))\n' + wait("site-import-result"))
            assert prefs.read_text() == pending
            rows = json.loads(stored.read_text())
            assert [str(row["id"]) for row in rows] == ["1731234567890", "park-fixture-0001"]
            assert rows[0]["mark"] == "站点备份" and rows[0]["type"] == "php"
            assert rows[0]["cronJobs"] == [{"id": "separate-owner", "enabled": True}]
            assert source.read_bytes() == before, "Import modified the selected backup"
            assert (app_home / "app.hosts.txt").is_file()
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
        if distribution:
            tomcat_import(base, env, helper, output, distribution)
        print(f"Confirmed persisted imported records after relaunch at 800x640. Screenshots: {output}", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--distribution", type=Path, help="Also import from Tomcat and save a third site")
    args = parser.parse_args()
    run(args.original.resolve(strict=True), args.screenshots_dir.resolve(), args.distribution)
