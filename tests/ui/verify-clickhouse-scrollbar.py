"""Check the native configuration scrollbar on macOS at 2x with ImageMagick."""
import json
from pathlib import Path
import runpy
import subprocess
import tempfile

from native_window import live_window
from node_window import application_environment

ch = runpy.run_path(str(Path(__file__).with_name("verify-clickhouse.py")))
press, wait, capture = (ch[key] for key in ("press", "wait", "capture"))


def check_bar(path):
    # The editor ends 98 pt above the window bottom. Sample a 100 pt strip
    # inside the thumb, away from the gutter, overview, and toolbar buttons.
    rows = subprocess.check_output([
        "magick", str(path), "-gravity", "SouthWest", "-crop", "200x40+800+180",
        "+repage", "-resize", "1x40!", "-depth", "8", "gray:-",
    ])
    dark = [i for i, level in enumerate(rows) if level < 180]
    assert len(dark) >= 8 and 17 <= dark[-1] <= 24, (path.name, dark)
    print(path.name, "thumb bottom from window bottom (pt)", (219 - dark[-1]) / 2)


with tempfile.TemporaryDirectory() as directory:
    base = Path(directory)
    home = base / "profile"
    cache = home / "clickhouse/cache"
    cache.mkdir(parents=True)
    (cache.parent / "initialized").touch()
    (cache / "versions-mac-arm64.json").write_text(json.dumps(ch["RELEASES"]))
    ch["visibility"](home)
    (home / "settings.json").write_text(json.dumps(dict(locale="zh-CN", theme="light", accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    with live_window("App.tsx", home, env=env, background=True) as step:
        step('await app.setViewport(1200,950)\n' + press("nav-clickhouse") + wait("clickhouse-tabs")
             + press("tab-config") + wait("clickhouse-config-editor")
             + 'const id="id:clickhouse-config-editor"\nawait app.wait(600)\nawait app.hover(id)\n'
             + capture(base, "short")
             + 'await app.setViewport(900,560)\nawait app.wait(300)\nawait app.scroll(id,360)\nawait app.hover(id)\n'
             + capture(base, "scrolled")
             + 'await app.setViewport(1200,950)\n' + press("tab-users.xml") + 'await app.wait(450)\n'
             + press("tab-config.xml") + 'await app.wait(450)\nawait app.hover(id)\n' + capture(base, "back"))
    for name in ("short", "scrolled", "back"):
        check_bar(base / (name + ".png"))
