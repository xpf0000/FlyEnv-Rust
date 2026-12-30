"""Check Windows settings on both sides of the sidebar breakpoint in an isolated UI."""
import argparse
import json
from pathlib import Path
import struct
import subprocess
import tempfile

from native_window import live_window


def status_ink(image, viewport_width, box):
    # A paragraph can have the same bounds yet end a line one ideograph
    # earlier. Compare text extents inside each 1.6em line on a plain panel.
    with image.open("rb") as stream:
        scale = struct.unpack(">I", stream.read(20)[16:])[0] / viewport_width
    x, y, width, height = (round(v * scale) for v in box[:4])
    rgb = subprocess.check_output([
        "magick", str(image), "-crop", f"{width}x{height}+{x}+{y}", "+repage",
        "-profile", "/System/Library/ColorSync/Profiles/sRGB Profile.icc",
        "-alpha", "off", "-depth", "8", "rgb:-",
    ])
    assert len(rgb) == width * height * 3
    lines = round(box[3] / 19.2)
    background = rgb[:3]
    result = []
    for line in range(lines):
        top = round(height * line / lines)
        bottom = round(height * (line+1) / lines)
        offsets = (i for i in range(top*width, bottom*width)
                   if max(abs(rgb[i*3+c] - background[c]) for c in range(3)) > 20)
        cols = [i % width for i in offsets]
        assert cols, (image, line, "No text")
        result.append([min(cols) / scale, (max(cols)+1) / scale])
    return result


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", required=True, type=Path)
parser.add_argument("--renderer-log", required=True, type=Path)
args = parser.parse_args()
out = args.screenshots_dir.resolve()
out.mkdir(parents=True, exist_ok=True)
fixture = Path(__file__).parents[1] / "parity" / "original-renderer" / "helper-context.json"
cases = json.loads(fixture.read_text())
reference = {}
for line in args.renderer_log.read_text().splitlines():
    if line.startswith("context "):
        _, width, context, state, data = line.split(" ", 4)
        reference[int(width), context, state] = json.loads(data)
assert len(reference) == len(cases) * 3

for width, context in cases:
    statuses = {}
    mode = "windows" if context == "normal" else context
    script = f"""
await app.setViewport({width}, {640 if width == 800 else 800})
await app.waitFor("id:{mode}")
await app.press("id:{mode}")
await app.waitFor("id:helper-windows-settings")
"""
    for state in ("settings", "helper", "uac"):
        ref = reference[width, context, state]
        selectors = {
            "setup-tabs": "[role=tablist]",
            "setup-base-scroll": ".main-block > .el-scrollbar",
            "auto-launch": ".el-switch__core",
            "auto-start-service": ".col:last-child .el-switch__core",
            "helper-windows-settings": ".row-2:has(.reset-pass button, .windows-elevation-settings)",
            "helper-method-uac": ".el-radio-button__inner",
            "helper-method-helper": ".el-radio-button:last-child .el-radio-button__inner",
        }
        if state != "settings":
            script += f'await app.press("id:helper-method-{state}")\n'
        script += 'await app.hover("id:auto-start-service")\nawait app.wait(450)\n'
        action = "helper-disable" if state == "uac" else "helper-fix"
        for key, present in {
            "helper-fix": state == "helper" and context != "elevated",
            "helper-disable": state == "uac",
            "helper-method-status": bool(ref["status"]),
        }.items():
            script += f'expect(app.shows("id:{key}")).toBe({json.dumps(present)})\n'
        if ref["action"]:
            selectors[action] = ".method-toolbar button"
        if ref["status"]:
            selectors["helper-method-status"] = ".method-status"
        for label in (ref["status"], ref["action"]):
            if label:
                script += f'expect(app.shows({json.dumps("text:" + label)})).toBe(true)\n'
        expected = {key:ref["boxes"][selector][:4] for key, selector in selectors.items()}
        name = f"{width}-{context}-{state}"
        if ref["status"]:
            statuses[name] = ref["boxes"][".method-status"]
        script += f"""
{{
  const expected = {json.dumps(expected)}
  const boxes = Object.fromEntries(Object.keys(expected).map(id => [id,app.layout("id:"+id)]))
  console.log("context {name}",JSON.stringify(boxes))
  await app.screenshot({json.dumps(str(out / ("native-helper-context-" + name + ".png")))})
  for (const [id, target] of Object.entries(expected)) {{
    const box = boxes[id]
    expect(box.hidden).toBe(false)
    expect(box.clipped).toBe(false)
    for (const [i, field] of ["x","y","width","height"].entries()) {{
      if (Math.abs(box[field] - target[i]) > 2)
        throw Error("{name} "+id+" "+field+" native="+box[field]+" Vue="+target[i])
    }}
  }}
}}
"""
    with tempfile.TemporaryDirectory(prefix="flyenv-helper-context-") as home:
        with live_window("tests/ui/HelperCapture.tsx", Path(home), startup_timeout=900) as steps:
            steps(script)
    for name, box in statuses.items():
        original = args.renderer_log.parent / f"original-helper-context-{name}.png"
        expected = status_ink(original, width, box)
        actual = status_ink(out / f"native-helper-context-{name}.png", width, box)
        print("status", name, "Vue", expected, "NSH", actual)
        for target, measured in zip(expected, actual):
            assert max(abs(a-b) for a, b in zip(target, measured)) <= 2, (name, target, measured)
