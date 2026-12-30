"""Compare the nine Helper notification states with the original renderer."""
import argparse
import json
from pathlib import Path
import tempfile
from native_window import live_window

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--renderer-log", type=Path, required=True)
parser.add_argument("--width", type=int, choices=(800, 1200, 1519))
args = parser.parse_args()
out = args.screenshots_dir.resolve()
out.mkdir(parents=True, exist_ok=True)
states = {
    "pending": "info", "healthy": "success", "missing": "error", "installed": "success",
    "repaired": "success", "interrupted": "error", "sync": "error", "warning": "warning", "long": "error",
}
reference = {}
for line in args.renderer_log.read_text().splitlines():
    if line.startswith("message "):
        _, width, state, data = line.split(" ", 3)
        reference[int(width), state] = json.loads(data)
assert len(reference) == 3 * len(states)

for width, height in [(1200, 800), (800, 640), (1519, 934)]:
    if args.width and args.width != width:
        continue
    script = f"""
await app.setViewport({width}, {height})
await app.press("id:messages")
await app.waitFor("id:helper-fix")
"""
    chunks = []
    for index, (state, tone) in enumerate(states.items()):
        if index and index % 3 == 0:
            chunks.append(script)
            script = ""
        ids = ["message-" + tone, "message-content", "message-icon"]
        if state not in ("healthy", "missing"):
            ids.append("message-close")
        boxes = reference[width, state]
        expected = [box[:4] for box in boxes.values() if box]
        assert len(expected) == len(ids)
        label = boxes[".el-message__content"][-1]
        capture = out / f"native-helper-message-{width}-{state}.png"
        script += f"""
await app.press("id:helper-fix")
await app.waitFor("id:message-{tone}")
await app.hover("id:auto-start-service")
await app.wait(620)
console.log("message {width} {state}", JSON.stringify({json.dumps(ids)}.map(key => app.layout("id:" + key))))
expect(app.shows("id:message-close")).toBe({json.dumps("message-close" in ids)})
expect(app.texts().includes({json.dumps(label)})).toBe(true)
for (const [id, reference] of Object.entries({json.dumps(dict(zip(ids, expected)))})) {{
  const actual = app.layout("id:" + id)
  for (const [i, field] of ["x", "y", "width", "height"].entries()) {{
    if (Math.abs(reference[i] - actual[field]) > 1.125)
      throw Error("{state} " + id + " " + field + " Vue=" + reference[i] + " NSH=" + actual[field])
  }}
}}
await app.screenshot({json.dumps(str(capture))})
"""
    script += f"""
const before = app.layout("id:message-text")
await app.scroll("id:message-content", 1000)
await app.wait(650)
console.log("scrolled {width}",JSON.stringify([before,app.layout("id:message-text"),app.layout("id:message-content")]))
const text = app.layout("id:message-text"), content = app.layout("id:message-content")
expect(before.height > content.height && text.y < before.y).toBe(true)
expect(text.y + text.height <= content.y + content.height + 1).toBe(true)
await app.screenshot({json.dumps(str(out / f"native-helper-message-{width}-end.png"))})
await app.press("id:message-close")
await app.waitUntil(()=>!app.shows("id:message-error"))
"""
    with tempfile.TemporaryDirectory(prefix="flyenv-message-") as directory:
        with live_window("tests/ui/HelperCapture.tsx", Path(directory), startup_timeout=900) as steps:
            for chunk in [*chunks, script]:
                steps(chunk)
