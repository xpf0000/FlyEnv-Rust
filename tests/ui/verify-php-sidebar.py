"""Measure both stopped PHP marks in the expanded and folded 2x AppKit sidebar."""
import argparse
from collections import Counter
import json
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile

from native_window import live_window

ui = runpy.run_path(str(Path(__file__).with_name("verify-ruby-perl.py")))
press, wait = ui["press"], ui["wait"]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
args = parser.parse_args()
out = args.screenshots_dir.resolve()
out.mkdir(parents=True, exist_ok=True)


def measure(path, x, y, width):
    # Same 55-channel threshold as migration_effects.py. The row background
    # dominates the slot. Labels, switches and rounded corners are outside.
    raw = subprocess.check_output(["magick", path, "-crop", f"{width}x60+{x}+{y}",
                                   "+repage", "-depth", "8", "rgb:-"])
    assert len(raw) == width * 60 * 3
    pixels = list(zip(raw[::3], raw[1::3], raw[2::3]))
    bg = Counter(pixels).most_common(1)[0][0]
    points = [(i % width, i // width) for i, color in enumerate(pixels)
              if max(abs(a - b) for a, b in zip(color, bg)) > 55]
    assert points, path
    xs, ys = zip(*points)
    box = (min(xs), min(ys), max(xs) - min(xs) + 1, max(ys) - min(ys) + 1)
    print(path.name, (x, y, width, 60), box, flush=True)
    expected = (8, 16, 44, 28)
    assert all(abs(a - b) <= 1 for a, b in zip(box, expected)), (path, box, expected)
    return box


with tempfile.TemporaryDirectory(prefix="flyenv-php-sidebar-") as tmp:
    base = Path(tmp)
    home, env = ui["sandbox"](base, dict(module="php", brew=[]))
    visibility = home / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"]["php-fpm"] = True
    visibility.write_text(json.dumps(flags))
    for theme in ("light", "dark"):
        (home / "settings.json").write_text(json.dumps(dict(locale="en", theme=theme, accent="#409eff")))
        with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
            for folded in (False, True):
                name = "php-sidebar" + ("-folded" if folded else "") + "-" + theme
                shot = out / (name + ".png")
                width = 45 if folded else 280
                viewport = 900 if folded else 1200
                steps(f'await app.setViewport({viewport},800)\nawait app.wait(450)\n'
                      + f'if (app.layout("id:sidebar").width !== {width}) {{ await app.press("id:sidebar-fold"); await app.wait(400) }}\n'
                      + f'expect(app.layout("id:sidebar").width).toBe({width})\n'
                      + press("nav-php") + wait("php-tabs") + press("tab-service"))
                steps('await app.scroll("id:sidebar",175)\nawait app.wait(500)\n'
                      + press("nav-php-fpm")
                      + 'expect(app.accessibility("id:nav-php-fpm").selected).toBe(true)\n'
                      + press("nav-php") + wait("php-tabs") + press("tab-service")
                      + 'await app.wait(600)\n'
                      + 'expect(app.accessibility("id:nav-php").selected).toBe(true)\n'
                      + 'expect(app.layout("id:nav-php").x).toBe(' + str(0 if folded else 27) + ')\n'
                      + 'expect(app.layout("id:nav-php-fpm").y-app.layout("id:nav-php").y).toBe(45)\n'
                      + 'for (const id of ["nav-php", "nav-php-fpm"]) {\n'
                      + 'const row=app.layout("id:"+id);console.log("PHP_ROW",id,row.x,row.y); '
                      + 'expect(row.clipped).toBe(false);expect(row.height).toBe(45) }\n'
                      + f'await app.screenshot({json.dumps(str(base / "php-row-"))}'
                      + '+Math.round(app.layout("id:nav-php").y*2)+".png")')
                # The visible module list determines the row origin. Exclude
                # the overlay scrollbar from the folded measurement.
                captured, = base.glob("php-row-*.png")
                y = int(captured.stem.rsplit("-", 1)[1])
                shutil.move(captured, shot)
                for offset in (0, 90):
                    measure(shot, 15 if folded else 54, y + 15 + offset, 56 if folded else 76)
