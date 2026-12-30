"""Measure the Hosts sheet with the real global dialog and simulated privileged I/O."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window
from site_window import press, wait

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
out = parser.parse_args().screenshots_dir.resolve()
out.mkdir(exist_ok=True, parents=True)


def capture(state, width):
    path = out / f"editor-{width}-{state}.png"
    return f'await app.wait(450)\nawait app.screenshot({json.dumps(str(path))})\n'


with tempfile.TemporaryDirectory(prefix="flyenv-hosts-dialog-") as tmp:
    with live_window("tests/ui/HostsHelperProbe.tsx", Path(tmp), startup_timeout=900) as step:
        for width in (1200, 800, 1519):
            step(f'await app.setViewport({width},800)\n' + wait("helper-question") + """
await app.wait(450)
expect(app.count("id:helper-question")).toBe(1)
expect(app.count("id:message-error")).toBe(0)
""" + press("helper-question-cancel") + wait("hosts-install") + """
await app.wait(400)
const body = app.layout("id:hosts-main")
const action = app.layout("id:hosts-install")
const button = app.layout("id:hosts-refresh")
expect(Math.abs(action.x + action.width / 2 - body.x - body.width / 2) < 2).toBe(true)
expect(button.width).toBe(32)
expect(button.height).toBe(32)
expect(app.accessibility("id:hosts-save").disabled).toBe(true)
expect(app.shows("id:hosts-content")).toBe(false)
await app.hover("id:hosts-main")
""" + ('await app.keyboard.press("mod+l")\n' if width == 800 else "")
                 + capture("missing", width) + press("hosts-refresh"))
        step(wait("helper-question") + 'await app.wait(400)\n' + press("helper-question-approve")
             + wait("message-info") + capture("installing", 1519) + """
expect(app.layout("id:message-info").y >= 55).toBe(true)
expect(app.count("id:hosts-install")).toBe(0)
expect(app.accessibility("id:hosts-refresh").disabled).toBe(true)
await app.keyboard.press("mod+j")
await app.waitFor("text:请刷新以载入 hosts 文件。")
await app.waitUntil(()=>!app.shows("id:message-close"),{timeout:10000})
expect(app.count("id:hosts-install")).toBe(0)
expect(app.count("id:hosts-content")).toBe(0)
""" + capture("ready", 1519) + press("hosts-refresh") + wait("hosts-content")
             + 'await app.waitFor("text:steps/read/read/read/read/install/sync/read")\n'
             + capture("loaded", 1519))
        print("PASS English and Chinese, light and dark, immediate failure, cancel, install, refresh")
