"""Verify site DNS status from the native Site page without requesting system authorization."""
import argparse
import json
import tempfile
from pathlib import Path

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshot", type=Path, help="Capture the resolver panel")
capture = parser.parse_args().screenshot
if capture:
    capture.parent.mkdir(parents=True, exist_ok=True)

def shot(suffix=""):
    if not capture:
        return ""
    destination = capture.with_name(capture.stem + suffix + capture.suffix)
    return f'await app.screenshot({json.dumps(str(destination.resolve()))})\n'


def click(widget):
    return f'await app.waitFor("id:{widget}")\nawait app.press("id:{widget}")\n'


with tempfile.TemporaryDirectory(prefix="flyenv-split-dns-") as temp:
    base = Path(temp).resolve()
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    flags = home / "module-visibility.json"
    settings = json.loads(flags.read_text())
    settings["showItem"].update({"hosts": True, "node": False})
    flags.write_text(json.dumps(settings))
    private = home / "hosts" / "host.json"
    env = application_environment(base, base / "fnm", base / "nvm")
    with live_window("App.tsx", home, env=env, startup_timeout=600) as steps:
        steps('await app.waitFor("id:sidebar")\nawait app.scroll("id:sidebar",-6000)\nawait app.wait(350)\n'
              + click("nav-hosts") + 'await app.waitFor("text:No sites")\n'
              + 'expect(app.count("id:site-open-hosts")).toBe(1)\n'
              + click("site-dns") + 'await app.waitFor("id:site-dns-enable")\n'
              + 'expect(app.count("id:site-dns-ipv6")).toBe(0)\n'
              + 'await app.waitFor("text:Helper unavailable")\n'
              + 'expect(app.count("id:site-write-hosts")).toBe(1)\n'
              + click("site-dns-close") + click("site-add"))
        steps('await app.clear("id:site-name")\nawait app.paste("id:site-name",{text:"http://demo.test:18083/index.html"})\n'
              + 'expect(app.value("id:site-http-port")).toBe("18083")\n'
              + 'await app.paste("id:site-mark",{text:"Probe comment"})\n'
              + 'await app.paste("id:site-alias",{text:"api.demo.invalid sub.localhost"})\n'
              + f'await app.paste("id:site-root",{{text:{json.dumps(str(base))}}})\n'
              + shot("-editor")
              + 'app.onDialog(()=>"Confirm")\n'
              + click("site-save") + 'await app.waitUntil(()=>app.count("id:site-save")===0)\n')
        before = private.read_bytes()
        row, = json.loads(before)
        assert row["name"] == "demo.test" and row["port"]["nginx"] == 18083 and row["mark"] == "Probe comment"
        steps(shot("-list") + 'await app.hover("label:http://demo.test:18083")\n'
              + 'await app.waitFor("id:url-qr-image")\n'
              + shot("-qr")
              + 'await app.hover("id:site-add")\nawait app.wait(700)\n'
              + f'expect(app.count("id:site-reveal-{row["id"]}")).toBe(1)\n'
              + click("site-links-" + str(row["id"]))
              + 'await app.waitFor("text:http://api.demo.invalid:18083/")\n'
              + click("site-links-close")
              + click("site-dns")
              + 'await app.waitUntil(()=>app.texts().some(s=>s.includes("api.demo.invalid")&&s.includes("test")))\n'
              + 'expect(app.texts().some(s=>s.includes("sub.localhost"))).toBe(false)\n'
              + 'await app.waitFor("text:Helper unavailable")\n'
              + 'expect(app.count("id:site-dns-ipv6")).toBe(0)\n'
              + shot()
              + click("site-dns-refresh") + 'await app.waitFor("id:site-dns-enable")\n'
              + click("site-dns-close") + click("site-dns") + 'await app.waitFor("id:site-dns-enable")\n'
              + click("site-dns-close"))
        assert private.read_bytes() == before
        rows = [row, {"type": "tomcat", "name": "one.test", "id": 11},
                {"type": "tomcat", "name": "two.test", "id": 12}]
        private.write_text(json.dumps(rows))
        locked = private.read_bytes()
        steps(click("site-refresh")
              + 'await app.waitFor("label:Without a license, you can create up to three sites.")\n'
              + click("site-add") + 'await app.waitFor("id:license-status")\n'
              + 'expect(app.count("id:site-save")).toBe(0)\n'
              + click("sidebar-exit"), expect_exit=True)
        assert private.read_bytes() == locked
    print("PASS native split DNS domains, localhost exclusion, disabled settings, refresh, reopen and shared site limit")
