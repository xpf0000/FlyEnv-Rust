"""Verify Node's installed table and saved choices in the normal macOS application."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path)
parser.add_argument("--node-a", type=Path, default=Path("/opt/homebrew/opt/node@22/bin/node"))
parser.add_argument("--node-b", type=Path, default=Path("/opt/local/bin/node"))
args = parser.parse_args()
screens = args.screenshots_dir
if screens:
    screens = screens.resolve()
    screens.mkdir(parents=True, exist_ok=True)
binaries = [args.node_a, args.node_b]
if not all(path.is_file() for path in binaries):
    raise SystemExit("Supply two installed Node executables with --node-a and --node-b")
versions = [subprocess.check_output([path, "-v"], text=True).strip() for path in binaries]

with tempfile.TemporaryDirectory(prefix="flyenv-node-installed-") as tmp:
    base = Path(tmp).resolve()
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    fnm, nvm = base / "fnm", base / "nvm"
    one = fnm / "node-versions/v999.1.0/installation/bin/node"
    two = nvm / "versions/node/v999.2.0/bin/node"
    for path, binary, version in zip((one, two), binaries, versions):
        path.parent.mkdir(parents=True)
        shutil.copy2(binary, path)
        # Homebrew's launcher loads libnode relative to bin; preserve its read-only library lookup.
        libraries = binary.resolve().parent.parent / "lib"
        if libraries.is_dir():
            (path.parent.parent / "lib").symlink_to(libraries, target_is_directory=True)
        assert subprocess.check_output([path, "-v"], text=True).strip() == version
    env = application_environment(base, fnm, nvm)
    first, second = (quote(str(path), safe="") for path in (one, two))
    rows = f'''const a="id:select-{first}", b="id:select-{second}"
await app.waitFor(a,{{timeout:20000}})
await app.waitFor(b,{{timeout:20000}})
'''
    enter = 'await app.setViewport(1519,934)\nawait app.waitFor("id:nav-node")\nawait app.press("id:nav-node")\nawait app.waitFor("id:node-tabs")\nawait app.press("id:tab-service")\n'
    profile = home / "node/preferences.json"
    profile.parent.mkdir(exist_ok=True)
    (profile.parent / "initialized").touch()
    profile.write_text(json.dumps(dict(dirs=[], selected=str(two), notes={str(one):"old note"})))
    with live_window("App.tsx", home, env=env) as steps:
        steps(enter + rows + f'''
expect(app.texts().some(v=>v.includes("{versions[0].lstrip('v')}"))).toBe(true)
expect(app.texts().some(v=>v.includes("{versions[1].lstrip('v')}"))).toBe(true)
expect(app.accessibility(a)?.selected).toBe(false)
expect(app.accessibility(b)?.selected).toBe(true)
expect(app.enabled(a)).toBe(false)
expect(app.enabled(b)).toBe(false)
await app.waitFor("text:old note")
expect(app.count("id:service-start-{first}")).toBe(0)
''')
        assert json.loads(profile.read_text())["notes"] == {str(one):"old note"}
        steps(rows + f'''await app.press("id:note-{first}")
await app.clear("id:edit-note-{first}")
await app.type("id:edit-note-{first}","first runtime")
await app.keyboard.press("enter")
await app.waitFor("text:first runtime")
await app.press("id:nav-nginx")
await app.waitFor("id:nginx-tabs")
''' + enter + f'''await app.waitFor("text:first runtime")
expect(app.accessibility(b)?.selected).toBe(true)
''' + (f'await app.screenshot({json.dumps(str(screens / "node-installed-wide.png"))})' if screens else ""))
    saved = json.loads(profile.read_text())
    key = json.dumps(["node",versions[0].lstrip("v"),str(one),str(one.parent.parent)],separators=(",",":"))
    assert saved["selected"] == str(two) and saved["notes"] == {key:"first runtime"}, saved
    # Set a previously chosen directory in this private, now closed profile. Exercise
    # removing it through the product. Real picker and Finder are separate UI checks.
    custom = base / "previous scan"
    bad = custom / "invalid/bin/node"
    bad.parent.mkdir(parents=True)
    bad.write_text('#!/bin/sh\necho "private invalid runtime"\nexit 1\n')
    bad.chmod(0o755)
    saved["dirs"] = [str(custom)]
    profile.write_text(json.dumps(saved))
    with live_window("App.tsx", home, env=env) as steps:
        suffix = quote(str(bad), safe="")
        invalid = "id:open-invalid-" + suffix
        steps(enter + rows + f'''await app.waitFor("{invalid}")
expect(app.accessibility(b)?.selected).toBe(true)
await app.waitFor("text:first runtime")
expect(app.count("id:select-{suffix}")).toBe(0)
expect(app.enabled("id:environment-{suffix}")).toBe(false)
await app.hover("id:details-{suffix}")
await app.waitFor("id:command-path-{suffix}")
expect(app.enabled("id:command-path-{suffix}")).toBe(false)
expect(app.enabled("id:command-alias-{suffix}")).toBe(false)
await app.keyboard.press("escape")
await app.press("id:note-{suffix}")
await app.type("id:edit-note-{suffix}","bad runtime")
await app.keyboard.press("enter")
await app.waitFor("text:bad runtime")
await app.press("id:service-directories")
await app.press("id:remove-scan-directory-0")
await app.waitUntil(()=>app.enabled("id:close-scan-directories"))
await app.press("id:close-scan-directories")
await app.waitUntil(()=>app.count("{invalid}")===0)
await app.setViewport(860,640)
await app.hover("id:details-{second}")
await app.waitFor("id:command-path-{second}")
await app.waitFor("id:command-alias-{second}")
expect(app.count("id:command-open-{second}")).toBe(0)
''' + (f'await app.screenshot({json.dumps(str(screens / "node-installed-narrow.png"))})\n' if screens else "")
              + 'await app.keyboard.press("escape")')
    issue = json.dumps(["node","",str(bad),str(bad.parent.parent)],separators=(",",":"))
    saved["notes"][issue] = "bad runtime"
    assert json.loads(profile.read_text()) == {**saved, "dirs": []}
    assert bad.exists() and one.exists() and two.exists()
    # A read failure revokes actionable rows. Restore the private file in place,
    # refresh, and verify that the earlier explicit selection is restored.
    confirmed = profile.read_text()
    profile.write_text("{")
    with live_window("App.tsx", home, env=env) as steps:
        steps(enter + f'''await app.waitUntil(()=>app.texts().some(v=>v.includes("Could not refresh installed versions.")))
expect(app.count("id:select-{second}")).toBe(0)
''')
        assert profile.read_text() == "{"
        profile.write_text(confirmed)
        steps('await app.press("id:service-refresh")\n' + rows + 'expect(app.accessibility(b)?.selected).toBe(true)')
    assert profile.read_text() == confirmed
    print(f"Node {versions}: two verified executables, saved selection/notes, failed read and retry, invalid row, directory removal, and narrow menu passed.")
