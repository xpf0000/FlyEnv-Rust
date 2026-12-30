"""Check AppKit terminal selection while installing and after completion. No clipboard access."""
import argparse
from collections import Counter
import json
from pathlib import Path
import struct
import subprocess
import tempfile

from native_window import live_window


def check_selection(image, viewport, box, grid, distance):
    # The driver starts at the middle of the prompt. Exclude the cursor and
    # allow either adjacent cell at a midpoint. A full-line selection fails.
    with image.open("rb") as stream:
        scale = struct.unpack(">I", stream.read(20)[16:])[0] / viewport
    x, y = (round(v * scale) for v in box[:2])
    cell, line = grid["cell"]
    extent = cell * len(grid["content"])
    w, h = round(extent * scale), round(line * scale)
    raw = subprocess.check_output([
        "magick", str(image), "-crop", f"{w}x{h}+{x}+{y}", "+repage",
        "-profile", "/System/Library/ColorSync/Profiles/sRGB Profile.icc",
        "-alpha", "off", "-depth", "8", "rgb:-",
    ])
    assert len(raw) == w * h * 3
    theme = grid["theme"]
    fg, bg, target = (bytes.fromhex(theme[key][1:]) for key in ("foreground", "background", "selectionBackground"))
    colors = Counter(raw[i:i+3] for i in range(0, len(raw), 3))
    # Find the solid fill, not an antialiased edge near the expected tint.
    tint, count = next((c, n) for c, n in colors.most_common()
                       if all(max(abs(a-b) for a, b in zip(c, other)) > 4 for other in (fg, bg)))
    pixels = [i % w for i in range(w*h) if raw[3*i:3*i+3] == tint]
    start, end = min(pixels) / scale, (max(pixels) + 1) / scale
    middle = extent / 2
    lo, hi = sorted((middle, min(extent, max(0, middle + distance))))
    assert count > (hi-lo) * line * scale**2 / 4, (image, tint.hex(), count)
    assert max(abs(start-lo), abs(end-hi)) <= cell, (image, start, end, lo, hi)
    # Both native engines apply a 30% tint. On white even a zero red
    # component leaves 70% red, before display profile conversion.
    limit = (30, 9, 9) if bg == b"\xff\xff\xff" else (9, 9, 9)
    print(image.name, start, end, "XTerm", target.hex(), "AppKit", tint.hex())
    assert all(abs(a-b) <= delta for a, b, delta in zip(tint, target, limit)), image


def verify(renderer, out):
    grids, boxes = {}, {}
    for line in renderer.read_text().splitlines():
        if line.startswith("terminal "):
            _, system, width, raw = line.split(" ", 3)
            grids[system, int(width)] = json.loads(raw)
        elif line.startswith(("macos ", "linux ")):
            system, width, state, raw = line.split(" ", 3)
            if state == "loading":
                boxes[system, int(width)] = json.loads(raw)[".main-wapper"][:4]

    out.mkdir(exist_ok=True, parents=True)
    for width, height in ((1200, 800), (800, 640), (1519, 934)):
        for system in ("linux", "macos"):
            box = boxes[system, width]
            grid = grids[system, width]
            base = out / f"native-helper-selection-{system}-{width}"
            right, left = [Path(f"{base}-{name}.png") for name in ("loading", "finished")]
            with tempfile.TemporaryDirectory() as home, live_window(
                "tests/ui/HelperCapture.tsx", Path(home), startup_timeout=900
            ) as steps:
                steps(f"""
await app.setViewport({width},{height})
await app.press("id:allow-drag")
await app.press("id:{system}")
await app.waitFor("id:helper-fix")
await app.press("id:helper-fix")
await app.waitFor("id:helper-pty")
await app.wait(500)
const prompt = {json.dumps("text:" + grid["content"])}
const target = app.shows(prompt) ? prompt : prompt + " "
const before = app.layout(target)
const frame = () => {{
  const actual = app.layout("id:helper-pty")
  for (const [i, field] of ["x","y","width","height"].entries()) {{
    if (Math.abs(actual[field] - {json.dumps(box)}[i]) > 1) throw Error("terminal moved " + field)
    expect(app.layout(target)[field]).toBe(before[field])
  }}
}}
frame()
await app.drag(target,{{x:60}})
await app.wait(150)
frame()
expect(app.accessibility("id:helper-confirm").disabled).toBe(true)
await app.screenshot({json.dumps(str(right))})
await app.waitFor("id:helper-close",{{timeout:15000}})
await app.drag(target,{{x:-60}})
await app.wait(150)
frame()
expect(app.accessibility("id:helper-confirm").disabled).toBe(false)
await app.screenshot({json.dumps(str(left))})
await app.press("id:helper-confirm")
""")
            check_selection(right, width, box, grid, 60)
            check_selection(left, width, box, grid, -60)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--renderer-log", type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    verify(args.renderer_log, args.screenshots_dir.resolve())
