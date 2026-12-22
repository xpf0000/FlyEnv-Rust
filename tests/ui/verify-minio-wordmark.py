"""Check the painted MinIO mark in the real expanded, stopped, light sidebar."""
from itertools import groupby
import json
from pathlib import Path
import subprocess
import tempfile

from mailpit_window import enter, frozen
from native_window import live_window
from node_window import application_environment, show_node_navigation


def check_wordmark(path):
    # 2x AppKit. Scan the icon column below the title bar. The virtual row
    # moves with the visible module list. The label starts at x=130 pixels.
    width = 78
    data = subprocess.check_output(["magick", str(path), "-crop", f"{width}x%[fx:h-160]+50+160",
                                    "+repage", "-depth", "8", "rgb:-"])
    # Only the selected row paints a saturated blue mark. Include antialiased
    # strokes, but exclude the row highlight and unselected foreground.
    points = [(i % width, i // width) for i in range(len(data) // 3)
              if data[i * 3 + 2] - data[i * 3] > 80]
    if not points:
        raise AssertionError("no selected MinIO mark in the sidebar")
    xs, ys = zip(*points)
    columns = set(xs)
    letters = [len(list(run)) for painted, run in groupby(x in columns for x in range(width)) if painted]
    w, h = max(xs) - min(xs) + 1, max(ys) - min(ys) + 1
    print(path.name, w, h, letters)
    # Original aside.vue: 30pt, no padding. SVG viewBox 162.612 x 24.465.
    if not (58 <= w <= 62 and 8 <= h <= 10 and len(letters) == 5
            and all(abs(a - b) <= 2 for a, b in zip(letters, [17, 4, 15, 2, 14]))):
        raise AssertionError(f"expected complete MINIO wordmark, got {w}x{h} with spans {letters}")


def main():
    with tempfile.TemporaryDirectory(prefix="minio-wordmark-") as tmp:
        base = Path(tmp).resolve()
        home = base / "app"
        home.mkdir()
        show_node_navigation(home)
        visibility = home / "module-visibility.json"
        flags = json.loads(visibility.read_text())
        flags["showItem"].update(minio=True, node=False)
        visibility.write_text(json.dumps(flags))
        (home / "settings.json").write_text(json.dumps(dict(locale="zh-CN", theme="light", accent="#409eff")))
        env = application_environment(base, base / "fnm", base / "nvm")
        env.update(HOME=str(base), ZDOTDIR=str(base))
        shot = base / "selected.png"
        with live_window("App.tsx", home, env=env, reject_log=frozen) as step:
            step('await app.setViewport(1450,948)\n' + enter.replace("mailpit", "minio")
                 + 'expect(app.accessibility("id:nav-minio").selected).toBe(true)\n'
                 + 'expect(app.layout("id:sidebar").width).toBe(280)\n'
                 + 'await app.wait(350)\n'
                 + f'await app.screenshot({json.dumps(str(shot))})')
        check_wordmark(shot)


if __name__ == "__main__":
    main()
