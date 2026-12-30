"""Compare the visible prompt and wrapped output in the two macOS capture runs."""
import argparse
from collections import Counter
import json
from pathlib import Path
import struct
import subprocess


def measure(image, viewport, box, grid, contents):
    # NSH screenshots carry the monitor profile. XTerm uses sRGB. Compare
    # the actual pixels, including the foreground inside the glyphs.
    with image.open("rb") as stream:
        scale = struct.unpack(">I", stream.read(20)[16:])[0] / viewport
    cw, ch = grid["cell"]
    x, y = (round(scale * n) for n in box[:2])
    width = round(scale * cw * grid["cols"])
    height = round(scale * ch * (len(contents) + 1))
    pixels = subprocess.check_output([
        "magick", str(image), "-crop", f"{width}x{height}+{x}+{y}", "+repage",
        "-profile", "/System/Library/ColorSync/Profiles/sRGB Profile.icc",
        "-alpha", "off", "-depth", "8", "rgb:-",
    ])
    assert len(pixels) == width * height * 3, image
    bg, fg = [bytes.fromhex(grid["theme"][name][1:]) for name in ("background", "foreground")]
    # Sample the empty line away from the blinking cursor.
    offset = 3 * (width * (height - 3) + width // 2)
    assert all(abs(a - b) <= 2 for a, b in zip(pixels[offset:offset+3], bg)), image
    bounds = []
    for line, text in enumerate(contents):
        # Exclude a blinking cursor after the prompt. The fixture uses
        # single-width ASCII only. Do not compare font antialiasing.
        ink = []
        colors = Counter()
        for row in range(round(scale * ch * line), round(scale * ch * (line + 1))):
            for col in range(round(scale * cw * len(text.rstrip()))):
                at = (row * width + col) * 3
                color = pixels[at:at+3]
                if abs(sum(color) - sum(bg)) > 150:
                    ink.append((col, row))
                    colors[color] += 1
        assert ink, (image, line, "missing terminal text")
        # A few antialiased edge pixels can match the expected ink even
        # when the text is the wrong color. Check its dominant color.
        solid = colors.most_common(1)[0][0]
        assert max(abs(a - b) for a, b in zip(solid, fg)) <= 3, (image, line, solid.hex(), fg.hex())
        xs, ys = zip(*ink)
        bounds.append([n / scale for n in (min(xs), min(ys), max(xs)+1, max(ys)+1)])
    return bounds


def compare(original, native):
    fixture = Path(__file__).with_name("original-renderer") / "helper-terminal.json"
    transcript = json.loads(fixture.read_text())
    screens, grids = {}, {}
    for line in (original / "helper-renderer.log").read_text().splitlines():
        if line.startswith("terminal "):
            _, os, width, raw = line.split(" ", 3)
            grids[os, width] = json.loads(raw)
        if line.startswith(("macos ", "linux ")):
            os, width, state, raw = line.split(" ", 3)
            if state in ("loading", "finished"):
                screens[os, width, state] = json.loads(raw)[".main-wapper"]
    assert len(grids) == 6 and len(screens) == 12
    differences = []
    for (os, width, state), box in screens.items():
        grid = grids[os, width]
        cols = grid["cols"]
        source = transcript[os]
        text = source["prompt"] + (source["result"] if state == "finished" else "")
        assert text.isascii()
        lines = [line[i:i+cols] for line in text.splitlines() for i in range(0, len(line), cols)]
        prefix = "linux-" if os == "linux" else ""
        vue = original / f"original-helper-{prefix}{width}-{state}.png"
        nsh = native / f"native-helper-{os}-{width}-{state}.png"
        left, right = [measure(p, int(width), box, grid, lines) for p in (vue, nsh)]
        for a, b in zip(left, right, strict=True):
            delta = max(abs(u - v) for u, v in zip(a, b))
            assert delta <= 3, (nsh, a, b)
            differences.append(delta)
    print(f"{len(screens)} pairs, {len(differences)} rows, max edge difference {max(differences)}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", required=True, type=Path)
    parser.add_argument("--native", required=True, type=Path)
    args = parser.parse_args()
    compare(args.original, args.native)
