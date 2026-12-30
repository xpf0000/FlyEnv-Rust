"""Verify the isolated version importer through the macOS AppKit Open panels."""
import argparse
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window

HERE = Path(__file__).resolve().parent
PREFERENCES = runpy.run_path(str(HERE / "verify-legacy-preferences.py"))
choose, press, screenshot, until_text, viewport, wait = (
    PREFERENCES[name] for name in ("choose", "press", "screenshot", "until_text", "viewport", "wait")
)
IMPORT = "legacy-versions"
NOTE = "Imported Nginx note"


def write_json(path, data):
    path.write_text(json.dumps(data, indent=2) + "\n")


def configure(base, nginx):
    bins = []
    for name in ("Prior Nginx A", "Prior Nginx B"):
        target = base / name / "bin/nginx"
        target.parent.mkdir(parents=True)
        shutil.copy2(nginx, target)
        bins.append(target)
    directories = [str(path.parent.parent) for path in bins]
    first, selected = map(str, bins)
    probe = subprocess.run([selected, "-v"], check=True, capture_output=True, text=True, timeout=10)
    version_match = re.search(r"nginx version: nginx/([\d.]+)", probe.stderr)
    assert version_match, f"Could not read the copied Nginx version: {probe.stderr}"
    version = version_match[1]
    print(f"Using two private copies of {nginx} ({version})", flush=True)

    backup = base / "original-profile"
    backup.mkdir()
    preferences = backup / "user.json"
    notes = backup / "flyenv-installed-version-notes.json"
    write_json(preferences, {
        "setup": {"nginx": {"dirs": directories}},
        "server": {"nginx": {"current": {
            "bin": selected, "path": directories[1], "version": version, "run": True, "pid": 99999999,
        }}},
    })
    note_key = json.dumps(["nginx", version, selected, directories[1]])
    write_json(notes, {"format": "flyenv-installed-version-notes", "version": 1, "notes": {note_key: NOTE}})
    expected = {"dirs": directories, "selected": selected, "notes": {selected: NOTE}}
    return preferences, notes, first, expected, version


def preview(step, helper, preferences, notes, expected, version):
    for field, source in (("preferences", preferences), ("notes", notes)):
        choose(step, helper, source, control=IMPORT + "-choose-" + field, action="import-private-legacy-versions")
    step(press(IMPORT + "-prepare") + wait(IMPORT + "-preview") + wait(IMPORT + "-apply")
         + until_text("Saved installation · " + version) + until_text(expected["selected"])
         + until_text("Version notes · 1") + ''.join(until_text(path) for path in expected["dirs"]))


def close_import():
    return (press(IMPORT + "-cancel") + f'await app.waitUntil(() => !app.shows("id:{IMPORT}-dialog"))\n'
            + wait(IMPORT))


def assert_no_private_service(base, *binaries):
    processes = subprocess.check_output(["/bin/ps", "-axo", "command="], text=True)
    assert not any(binary in processes for binary in binaries), "A private Nginx executable is still running"
    assert not list(base.glob("app/**/nginx.pid")), "The importer created a private Nginx PID file"


def service_rows(first, selected):
    first_row, selected_row = (quote(binary, safe="") for binary in (first, selected))
    rows = (first_row, selected_row)
    return (press("nav-nginx") + wait("nginx-tabs") + ''.join(wait("service-version-" + row) for row in rows)
            + until_text(NOTE) + until_text("Stopped")
            + f'await app.waitUntil(() => app.accessibility("id:select-{selected_row}")?.selected === true)\n'
            + f'expect(app.accessibility("id:select-{first_row}")?.selected).toBe(false)\n'
            + ''.join(wait("service-start-" + row) for row in rows))


def verify(base, output, nginx):
    preferences, notes, first, expected, version = configure(base, nginx)
    selected = expected["selected"]
    sources = {path: path.read_bytes() for path in (preferences, notes, Path(first), Path(selected))}
    helper = base / "drive-panel"
    subprocess.run(["/usr/bin/swiftc", HERE / "packaged-application.swift", "-o", helper], check=True, timeout=120)

    home, private_user = base / "app", base / "user"
    home.mkdir()
    private_user.mkdir()
    user = str(private_user)
    env = dict(os.environ, HOME=user, CFFIXED_USER_HOME=user, ZDOTDIR=user,
               NSH_HOME=os.environ.get("NSH_HOME", str(Path.home() / ".nsh")),
               NSH_CACHE=os.environ.get("NSH_CACHE", str(Path.home() / "Library/Caches/nsh")),
               CARGO_HOME=os.environ.get("CARGO_HOME", str(Path.home() / ".cargo")),
               RUSTUP_HOME=os.environ.get("RUSTUP_HOME", str(Path.home() / ".rustup")),
               FLYENV_DATA_ROOT=str(base / "empty-legacy-root"), LANG="en_US.UTF-8", LC_ALL="en_US.UTF-8")
    appearance = home / "settings.json"
    visibility = home / "module-visibility.json"
    target = home / "nginx-preferences.json"
    write_json(appearance, {"locale": "en", "theme": "light", "accent": "#409eff"})
    write_json(visibility, {"onboardingVersion": 1, "showItem": {"nginx": True}})
    write_json(target, {"dirs": [], "selected": "", "notes": {}})

    with live_window("tests/ui/LegacyImportCapture.tsx", home, env=env, startup_timeout=900, background=False) as step:
        step(press("nav-nginx") + press("tab-service") + until_text("Stopped")
             + f'expect(app.count("id:service-version-{quote(selected, safe="")}")).toBe(0)\n')
        enter = press("nav-settings") + press("tab-base") + wait(IMPORT)
        step(enter + viewport(1200, 800) + screenshot(output, "settings-en-1200-light"))
        before = {path: path.read_bytes() for path in (target, appearance, visibility)}
        open_import = press(IMPORT) + wait(IMPORT + "-dialog")
        step(open_import + screenshot(output, "source-en-1200-light"))
        step(close_import() + viewport(800, 640) + screenshot(output, "settings-en-800-light")
             + open_import + screenshot(output, "source-en-800-light"))
        step(viewport(1200, 800))
        preview(step, helper, preferences, notes, expected, version)
        step(screenshot(output, "preview-en-1200-light") + close_import())
        assert all(path.read_bytes() == initial for path, initial in (before | sources).items())
        assert_no_private_service(base, first, selected)
        print("Cancelling the AppKit preview preserved both backups, both binaries and all destination preferences", flush=True)

        step(viewport(800, 640) + open_import)
        preview(step, helper, preferences, notes, expected, version)
        step(screenshot(output, "preview-en-800-light") + press(IMPORT + "-apply") + wait(IMPORT + "-result")
             + until_text("Nginx · Updated") + until_text("Scan folders · 2")
             + until_text(selected) + until_text("Version notes · 1")
             + screenshot(output, "result-en-800-light") + close_import())
        assert json.loads(target.read_text()) == expected
        assert all(path.read_bytes() == initial for path, initial in sources.items())
        step(viewport(1200, 800) + service_rows(first, selected) + screenshot(output, "nginx-applied-en-1200-light"))
        assert_no_private_service(base, first, selected)

    with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
        step(service_rows(first, selected) + screenshot(output, "nginx-reopened-en-1200-light"))
        assert json.loads(target.read_text()) == expected
        assert all(path.read_bytes() == initial for path, initial in sources.items())
        assert_no_private_service(base, first, selected)
    print("Two custom folders, the exact second Nginx binary and its note survived relaunch; service remained stopped", flush=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--nginx", type=Path, default=shutil.which("nginx"), help="Installed macOS Nginx executable")
    cli.add_argument("--screenshots-dir", type=Path, required=True)
    args = cli.parse_args()
    if not args.nginx:
        cli.error("An installed Nginx executable is required")
    screenshots = args.screenshots_dir.resolve()
    screenshots.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-legacy-versions-", dir="/tmp") as scratch:
        verify(Path(scratch).resolve(), screenshots, args.nginx.resolve(strict=True))
