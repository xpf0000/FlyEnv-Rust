"""Exercise the normal macOS Static and Service tables at supported narrow widths."""

import argparse
import json
from pathlib import Path
import runpy
import subprocess
from tempfile import TemporaryDirectory
import time
from urllib.parse import quote

from mailpit_window import enter
from native_window import live_window, root
from node_window import application_environment

zinc = runpy.run_path(str(root / "tests/ui/verify-zincsearch.py"))
functions = runpy.run_path(str(root / "tests/ui/verify-temporal.py"))
press, wait, capture = (functions[name] for name in ("press", "wait", "capture"))
VERSION = "0.4.10"
COPY_URL = f"https://github.com/zincsearch/zincsearch/releases/download/v{VERSION}/zincsearch_{VERSION}_darwin_arm64.tar.gz"


def geometry(width, folded):
    return f"""
await app.setViewport({width}, 600)
if ({width} >= 960 && app.layout("id:sidebar")?.width < 100) {{
  await app.press("id:sidebar-fold")
}}
await app.waitUntil(() => app.layout("id:sidebar")?.width === {45 if folded else 280})
await app.press("id:tab-versions")
await app.waitFor("id:package-{VERSION}")
const names = ["library", "version", "installed", "action"]
const columns = names.map(name => app.layout("id:static-" + name + "-column"))
if (columns.some(column => !column)) throw new Error(JSON.stringify(columns))
const expected = [200, 120, 120]
for (let i = 0; i < expected.length; i++) {{
  expect(Math.abs(columns[i + 1]!.width - expected[i])).toBeLessThan(1)
}}
const progressWidth = columns[1]!.x - columns[0]!.x - columns[0]!.width
expect(Math.abs(columns[0]!.width - progressWidth)).toBeLessThan(1)
const action = app.layout("id:package-{VERSION}")!
expect(action.x).toBeGreaterThan(columns[3]!.x)
expect(action.x + action.width).toBeLessThan(columns[3]!.x + columns[3]!.width)
const source = app.layout("id:tab-static")!
const globe = app.layout("id:catalog-homepage")!
expect([globe.width, globe.height]).toEqual([32, 32])
expect(Math.abs(source.y + source.height / 2 - globe.y - globe.height / 2)).toBeLessThan(2)
"""


def check_mac_pasteboard():
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        if subprocess.check_output(["/usr/bin/pbpaste"], text=True) == COPY_URL:
            return
        time.sleep(0.05)
    raise AssertionError("The 800-point Static row did not copy its official asset URL")


def frozen(details):
    return f"""
await app.press("id:tab-service")
await app.waitFor("{details}")
const trailing = () => app.layout("id:service-actions-heading")!
const alias = () => app.layout("id:service-alias-heading")!
const actionsStart = trailing().x
const aliasStart = alias().x
const width = trailing().width
expect(width).toBe(100)
await app.scroll("id:service-table-scroll", 300)
await app.waitUntil(() => alias().x < aliasStart - 25)
expect(Math.abs(trailing().x - actionsStart)).toBeLessThan(2)
await app.press("{details}")
await app.waitFor("id:service-close-detail")
await app.press("id:service-close-detail")
await app.scroll("id:service-table-scroll", -300)
await app.waitUntil(() => Math.abs(alias().x - aliasStart) < 2)
expect(Math.abs(trailing().x - actionsStart)).toBeLessThan(2)
"""


def verify(base, output):
    home = base / "app"
    zinc["initialize"](home)
    install = base / "fixture"
    install.mkdir()
    executable = install / "zincsearch"
    executable.write_text("#!/bin/sh\n[ \"$1\" = version ] || exit 64\nprintf '%s\\n' 'zinc version 0.4.10'\n")
    executable.chmod(0o700)
    (home / "zincsearch/preferences.json").write_text(json.dumps({
        "selected": str(executable), "dirs": [str(install)], "notes": {},
    }))
    details = "id:details-" + quote(str(executable), safe="")
    env = application_environment(base, base / "fnm", base / "nvm")
    for lang, locale, theme, widths in (
        ("en", "en", "light", (800, 960)),
        ("zh", "zh-CN", "dark", (960,)),
    ):
        zinc["appearance"](home, locale, theme)
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
            steps(enter.replace("mailpit", "zincsearch"))
            for width in widths:
                steps(geometry(width, folded=width < 960) + capture(output, f"{lang}-{width}-static"))
                if lang == "en" and width == 800:
                    steps(press(f"copy-package-{VERSION}"))
                    check_mac_pasteboard()
                    steps('if (app.count("id:notice-close")) await app.press("id:notice-close")\n')
                steps(frozen(details) + capture(output, f"{lang}-{width}-service"))
                print(f"{lang} {width}×600: fixed Static columns and Service rightmost action restored after scrolling", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-shared-tables-") as temp:
        verify(Path(temp).resolve(), output)


if __name__ == "__main__":
    main()
