"""Verify the real fixed-path, read-only hosts preview through the normal Site page."""
import argparse
import hashlib
import json
import tempfile
from pathlib import Path

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshot", type=Path, help="Capture only the test site's entries")
capture = parser.parse_args().screenshot
if capture:
    capture.parent.mkdir(parents=True, exist_ok=True)
system = Path("/private/etc/hosts")


def identity():
    stat = system.stat()
    return (stat.st_dev, stat.st_ino, stat.st_mtime_ns, hashlib.sha256(system.read_bytes()).digest())


def click(widget):
    return f'await app.waitFor("id:{widget}")\nawait app.press("id:{widget}")\n'


with tempfile.TemporaryDirectory(prefix="flyenv-system-hosts-") as temp:
    base = Path(temp).resolve()
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    flags = home / "module-visibility.json"
    settings = json.loads(flags.read_text())
    settings["showItem"].update({"hosts": True, "node": False})
    flags.write_text(json.dumps(settings))
    sites = home / "hosts"
    private = sites / "host.json"
    rows = [{"id":"preview", "name":"flyenv-preview.invalid", "type":"tomcat",
             "alias":"alias.flyenv-preview.invalid\nsub.localhost"}]
    env = application_environment(base, base / "fnm", base / "nvm")
    before = identity()
    with live_window("App.tsx", home, env=env, startup_timeout=600) as steps:
        steps('await app.waitFor("id:sidebar")\nawait app.scroll("id:sidebar",-6000)\nawait app.wait(350)\n'
              + click("nav-hosts") + 'await app.waitFor("text:No sites")\n')
        private.write_text(json.dumps(rows))
        steps(click("site-open-hosts")
              + 'await app.waitFor("id:hosts-content")\n'
              + 'await app.waitUntil(() => app.texts().includes("/private/etc/hosts"))\n'
              + 'await app.waitFor("text:Hosts helper authorization is unavailable. You can still preview the file.")\n'
              + 'expect(app.shows("id:hosts-save") || app.shows("id:hosts-sync") || app.shows("id:hosts-clear")).toBe(false)\n'
              + click("hosts-plannedEntries")
              + 'await app.waitUntil(() => app.texts().some(line => line.includes("alias.flyenv-preview.invalid")))\n'
              + 'expect(app.texts().some(line => line.includes("sub.localhost"))).toBe(false)\n'
              + (f'await app.screenshot({json.dumps(str(capture.resolve()))})\n' if capture else "")
              + click("hosts-mergedFile")
              + 'await app.waitFor("text:The FlyEnv block would change.")\n')
        private.write_text("broken")
        steps(click("hosts-refresh")
              + 'await app.waitUntil(() => app.count("id:hosts-content") === 0 && app.shows("id:hosts-currentFile"))\n'
              + click("hosts-currentFile") + 'await app.waitFor("id:hosts-content")\n')
        private.write_text(json.dumps(rows[:0]))
        steps(click("hosts-refresh") + click("hosts-plannedEntries")
              + 'await app.waitFor("text:No site entries to apply")\n'
              + click("hosts-close") + click("site-open-hosts") + 'await app.waitFor("id:hosts-content")\n'
              + click("hosts-close") + click("sidebar-exit"), expect_exit=True)
    assert before == identity(), "System file identity, modification time or digest changed"
    print("Verified authoritative read, historical site preview, retry after invalid registration, empty entries and reopen. System hosts stayed byte-identical.")
