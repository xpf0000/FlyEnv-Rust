"""Measure pixels in the production static table with controlled progress events on macOS."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window


def measure(path, regions, expected):
    scale = int.from_bytes(path.read_bytes()[16:20], "big") / 1200
    assert scale in (1, 2)
    for name, rect in regions.items():
        x, y, w, h = [round(rect[key] * scale) for key in ("x", "y", "width", "height")]
        assert w > 20 and h > 0
        raw = subprocess.check_output(["magick", str(path), "-crop", f"{w}x{h}+{x}+{y}",
                                       "+repage", "-depth", "8", "rgb:-"])
        blue = [(i // 3) % w for i in range(0, len(raw), 3) if raw[i+2] - raw[i] > 90]
        fill = (max(blue) + 1) / scale if blue else 0
        print(name, path.name, "track", w / scale, "fill", fill)
        if expected == 0:
            assert not blue
        else:
            assert min(blue) <= scale and abs(fill - w / scale * expected / 100) <= 1 + w / scale / 100


def verify(out, governance=False):
    versions = {"elasticsearch": "8.19.27", "meilisearch": "1.24.0", "typesense": "30.2", "zincsearch": "0.4.10"}
    if governance:
        versions = {"consul": "2.1.1", "etcd": "3.7.5", "rnacos": "0.8.10", "temporal": "1.33.0", "temporal-cli": "1.11.0"}
    with tempfile.TemporaryDirectory(prefix="flyenv-progress-") as temp:
        with live_window("tests/ui/SearchStaticProbe.tsx", Path(temp), startup_timeout=1200) as step:
            body = 'await app.setViewport(1200,800)\n'
            for version in versions.values():
                body += f'await app.press("id:package-{version}")\n'
            for state, action, label in (("initial", "", "0%"), ("received", "unknown-bytes", "0%"),
                                         ("partial", "known-total", "25%"), ("complete", "published", "Uninstall")):
                if action:
                    body += f'await app.press("id:{action}")\n'
                body += (f'await app.waitUntil(()=>app.count("text:{label}")==={len(versions)})\nawait app.wait(420)\n'
                         f'await app.screenshot({json.dumps(str(out / (state + ".png")))})\n')
                if state == "partial":
                    body += 'const frames = {}\n'
                    for name, version in versions.items():
                        body += f'frames["{name}"]=app.layout("id:transfer-track-{version}")\n'
                    # A screenshot owned by this isolated runner records the measured
                    # frames in its name. The Python side reads the untouched PNG.
                    body += ('const data=Object.values(frames).map(v=>[v.x,v.y,v.width,v.height].join("_")).join("-")\n'
                             'await app.screenshot(' + json.dumps(str(Path(temp) / "bounds-")) + '+data+".png")\n')
            step(body)
        [sample] = Path(temp).glob("bounds-*.png")
        regions = {}
        for engine, line in zip(versions, sample.stem.removeprefix("bounds-").split("-"), strict=True):
            regions[engine] = dict(zip(["x", "y", "width", "height"], map(float, line.split("_")), strict=True))
        (out / "bounds.json").write_text(json.dumps(regions, indent=2) + "\n")
        sample.unlink()
        for state, percent in [("initial", 0), ("received", 0), ("partial", 25), ("complete", 0)]:
            measure(out / (state + ".png"), regions, percent)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--governance", action="store_true", help="Measure all five Service Governance rows")
    args = parser.parse_args()
    shots = args.screenshots_dir.resolve()
    shots.mkdir(exist_ok=True, parents=True)
    verify(shots, args.governance)
