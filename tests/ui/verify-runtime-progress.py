"""Measure the shared Static table and Node's own version table with controlled transfer states."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window


def capture(shots):
    with tempfile.TemporaryDirectory(prefix="flyenv-progress-") as home:
        with live_window("tests/ui/StaticVersionsProbe.tsx", Path(home), startup_timeout=900) as step:
            step('await app.setViewport(830,650)\nawait app.waitFor("id:package-8.0.1.2.3")')
            for action, text, name in [
                    ("package-8.0.1.2.3", "Verifying 100%", "complete"),
                    ("unknown", "Downloading 0 B", "initial"),
                    ("received", "Downloading 1.0 KiB", "received"),
                    ("known", "Downloading 25%", "partial")]:
                step(f'await app.press("id:{action}")\nawait app.waitFor("text:{text}")\n'
                     f'await app.wait(350)\nawait app.screenshot({json.dumps(str(shots / (name + ".png")))})')
            step('await app.press("label:Cancel Fixture-8.0.1.2.3")\nawait app.waitFor("text:Cancelled")')


def capture_node(shots):
    with tempfile.TemporaryDirectory(prefix="flyenv-node-progress-") as home:
        with live_window("tests/ui/NodeProgressProbe.tsx", Path(home), startup_timeout=900) as step:
            step('await app.setViewport(830,650)\nawait app.waitFor("id:node-versions-change-24.14.0")')
            for action, text, name in [
                    ("unknown", None, "initial"), ("received", "0%", "received"),
                    ("known", "25%", "partial"), ("finish", "100%", "complete")]:
                expect = (f'await app.waitFor("text:{text}")' if text else
                          'expect(app.count("id:node-versions-progress-24.14.0")).toBe(0)')
                step(f'await app.press("id:{action}")\nawait app.wait(350)\n{expect}\n'
                     'expect(app.count("id:node-versions-change-24.14.0")).toBe(0)\n'
                     'expect(app.count("id:node-versions-change-25.0.0")).toBe(1)\n'
                     f'await app.screenshot({json.dumps(str(shots / (name + ".png")))})')


def measure(shots):
    """Use the longest new solid run in the completed row as a track ruler."""
    def pixels(label):
        blob = subprocess.check_output(["magick", str(shots / (label + ".png")),
                                        "-alpha", "off", "-depth", "8", "ppm:-"])
        header, dims, maximum, rgb = blob.split(b"\n", 3)
        width, height = map(int, dims.split())
        assert header == b"P6" and maximum == b"255" and len(rgb) == width * height * 3
        return width, height, rgb

    width, height, final = pixels("complete")
    assert width * 650 == height * 830
    _, _, start = pixels("initial")
    # Compare the same row in the same light-theme fixture. Labels can move,
    # so use a long contiguous primary-colour run, excluding the cancel link.
    length, offset = 0, 0
    for y in range(height // 4, height // 2):
        run = 0
        for i in range(y * width * 3, (y + 1) * width * 3, 3):
            r, g, b = final[i:i+3]
            if b > r + 100 and b > g + 60 and start[i] > r + 100:
                run += 1
                if run > length:
                    length, offset = run, i - (run - 1) * 3
            else:
                run = 0
    scale = width / 830
    assert length > 100 * scale, (length, offset)
    track = length / scale
    for label, percent in [("initial", 0), ("received", 0), ("partial", 25), ("complete", 100)]:
        w, h, data = pixels(label)
        assert (w, h) == (width, height)
        filled = [(data[i+2] > data[i] + 100 and data[i+2] > data[i+1] + 60)
                  for i in range(offset, offset + length * 3, 3)]
        fill = sum(filled) / scale
        if fill:
            # A rounded cap can start a pixel later than the full track.
            left = filled.index(True)
            assert left <= scale and all(filled[left:left + sum(filled)]), label
        if not percent:
            assert not fill, label
        else:
            assert abs(fill - track * percent / 100) <= 1 + track / 100, (label, fill, track)
        print(label, percent, "percent", fill, "/", track, "pt", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--node", action="store_true", help="Measure Node's dedicated version row")
    args = parser.parse_args()
    directory = args.screenshots_dir.resolve()
    directory.mkdir(parents=True, exist_ok=True)
    (capture_node if args.node else capture)(directory)
    measure(directory)
