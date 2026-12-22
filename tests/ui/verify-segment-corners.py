"""Sample the selected source segment's four corners in a 2x macOS window."""
import json
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window


def corners(path):
    # Sample just the first control, excluding the size selector underneath.
    rgb = subprocess.check_output(["magick", str(path), "-crop", "600x60+0+24",
                                   "+repage", "-depth", "8", "rgb:-"])
    spans = []
    for y in range(60):
        row = rgb[y * 1800:(y + 1) * 1800]
        fill = [x for x in range(600) if row[x * 3 + 2] - row[x * 3] > 120]
        if fill:
            spans.append((min(fill), max(fill)))
    assert len(spans) == 44, (path.name, len(spans))
    left, right = spans[22]
    return [(a - left, right - b) for a, b in (spans[0], spans[-1], spans[1], spans[-2])]


with tempfile.TemporaryDirectory() as directory:
    base = Path(directory)
    shots = {}
    steps = []
    for count in (1, 2, 3):
        steps.append(f'await app.press("id:tab-{count}")')
        for i, title in enumerate(["Static", "Homebrew", "MacPorts"][:count]):
            path = base / f"{count}-{title}.png"
            shots[path] = (i == 0, i == count - 1)
            steps.extend([f'await app.press("id:tab-{title}")', 'await app.wait(200)',
                          f'await app.screenshot({json.dumps(str(path))})'])
    with live_window("tests/ui/SegmentCornersProbe.tsx", base) as step:
        step("\n".join(steps))
    for path, expected in shots.items():
        result = corners(path)
        print(path.name, result)
        # NSH rasterizes the outermost row differently when the same tab
        # draws a divider. Check the next row too, where both arcs agree.
        for pair, low, high in zip(result, (5, 5, 3, 3), (8, 8, 5, 5)):
            for inset, rounded in zip(pair, expected):
                assert (low <= inset <= high if rounded else inset == 0), (path.name, pair, expected)
