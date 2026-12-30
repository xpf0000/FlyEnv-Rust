"""Verify site DNS status from the native Site page without requesting system authorization."""
import argparse
import json
import tempfile
from pathlib import Path

from native_window import live_window
from site_window import nav, prepare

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
    env = prepare(home, base)
    private = home / "hosts/host.json"
    mappings = home / "app.hosts.txt"
    def preview(*names):
        assert mappings.read_bytes() == "\n".join(
            f"{ip}     {name}" for name in names for ip in ("127.0.0.1", "::1")).encode()
    with live_window("App.tsx", home, env=env, startup_timeout=600) as steps:
        steps(nav + 'await app.waitFor("id:site-table-empty")\n'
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
        preview("api.demo.invalid", "demo.test")
        assert row["name"] == "demo.test" and row["port"]["nginx"] == 18083 and row["mark"] == "Probe comment"
        steps('await app.wait(800)\n' + shot("-list"))
        steps('await app.hover("label:http://demo.test:18083")\nawait app.wait(2200)\n'
              + 'await app.waitFor("id:url-qr-image",{timeout:12000})\n'
              + shot("-qr")
              + 'await app.hover("id:site-add")\nawait app.wait(700)\n'
              )
        alias_index = 2 if row["port"].get("apache") else 1
        steps(click("site-menu-" + str(row["id"]))
              + f'expect(app.count("id:site-reveal-{row["id"]}")).toBe(1)\n'
              + click("site-links-" + str(row["id"]))
              + f'await app.waitFor("id:site-link-url-{alias_index}")\n'
              + f'expect(app.value("id:site-link-url-{alias_index}")).toBe("http://api.demo.invalid:18083/")\n'
              + click("site-links-close")
              + click("site-dns")
              + 'await app.waitFor("text:FlyEnv DNS")\n'
              + 'await app.waitFor("id:site-dns-reveal-api.demo.invalid")\n'
              + 'expect(app.count("text:api.demo.invalid")).toBe(1)\n'
              + 'expect(app.count("text:test")).toBe(1)\n'
              + 'expect(app.count("id:site-dns-reveal-test")).toBe(1)\n'
              + 'expect(app.texts().some(s=>s.includes("sub.localhost"))).toBe(false)\n'
              + 'await app.waitFor("text:Helper unavailable")\n'
              + 'expect(app.count("id:site-dns-ipv6")).toBe(0)\n'
              + shot()
              + click("site-dns-refresh") + 'await app.waitFor("id:site-dns-enable")\n'
              + click("site-dns-close") + click("site-dns") + 'await app.waitFor("id:site-dns-enable")\n'
              + click("site-dns-close"))
        assert private.read_bytes() == before
        identity = str(row["id"])
        menu = click("site-menu-" + identity)
        confirm = 'app.onDialog(()=>"Confirm")\n'
        steps(menu + click("site-edit-" + identity)
              + 'await app.clear("id:site-alias")\nawait app.paste("id:site-alias",{text:"new.demo.invalid"})\n'
              + confirm + click("site-save") + 'await app.waitUntil(()=>!app.count("id:site-save"))\n')
        preview("demo.test", "new.demo.invalid")
        steps(confirm + menu + click("site-remove-" + identity) + 'await app.waitFor("id:site-table-empty")\n')
        preview()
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
        preview()
    print("PASS native split DNS, private mappings after add/edit/remove and exit, disabled settings and shared site limit")
