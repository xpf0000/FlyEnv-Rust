"""Verify Regex Cheatsheet from the FlyEnv macOS Tools window in isolated data."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window, root
from node_window import application_environment

TOOL = "regex-cheatsheet"
SCROLL = "id:tools-regex-cheatsheet"
OPEN = f"id:tools-open-{TOOL}"
FAVORITE = f"id:tools-featured-{TOOL}"
ASIDE = f"id:tools-aside-{TOOL}"
ENTER = 'await app.waitFor("id:nav-tools")\nawait app.press("id:nav-tools")\n'
TOP = 'await app.waitFor("text:Normal characters")\n'
BOTTOM = f'await app.scroll("{SCROLL}", 5500)\nawait app.waitFor("role:link[MDN]")\n'


def press(selector):
    return f"await app.waitFor({json.dumps(selector)})\nawait app.press({json.dumps(selector)})\n"


def shot(output, name):
    return f"await app.screenshot({json.dumps(str(output / (name + '.png')))})\n"


def verify(width, output, pause_for_browser, previous_tools_shell, copy_only, link_fixture_only):
    narrow = width == 800
    height = 600 if narrow else 800
    title = "正则备忘录" if narrow else "Regex Cheatsheet"
    add = "添加收藏" if narrow else "Add to Favorites"
    remove = "取消收藏" if narrow else "Remove from Favorites"
    flavor = "zh-dark" if narrow else "en-light"
    tag = f"regex-{width}-{flavor}"
    with tempfile.TemporaryDirectory(prefix="flyenv-regex-cheatsheet-") as directory:
        base = Path(directory)
        home = base / "data"
        home.mkdir()
        inventory = json.loads((root / "docs/v1/INVENTORY.json").read_text())
        visible = {item["id"].split(".", 1)[1]: False for item in inventory["entries"]
                   if item["id"].startswith("module.")}
        visible["tools"] = True
        (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
        (home / "settings.json").write_text(json.dumps({
            "locale": "zh-CN" if narrow else "en", "theme": "dark" if narrow else "light",
            "accent": "#409eff",
        }))
        env = application_environment(base, base / "fnm", base / "nvm")
        if link_fixture_only:
            subprocess.run(["nsh", "test", "tests/ui/RegexCheatsheet.test.tsx", "--target", "macos",
                            "--filter", "routes only"], cwd=root, env=dict(env, FLYENV_POC_HOME=str(home)), check=True)
            return
        with live_window("App.tsx", home, env=env, startup_timeout=900,
                         reject_log=("connected, build 2", "hot reloaded"), background=not copy_only) as step:
            if copy_only:
                step(ENTER + press(OPEN) + TOP + '''
const phrase = "text:any character excluding a newline or carriage return"
await app.waitFor(phrase)
await app.drag(phrase, { x: 110 })
''' + shot(output, "regex-1200-en-light-selection") + 'await app.keyboard.press("mod+c")\n')
                return
            step(f"await app.setViewport({width}, {height})\n" + ENTER
                 + f"await app.type('id:tools-search', {json.dumps(title)})\n"
                 + f"expect(app.count('{OPEN}')).toBe(1)\n"
                 + shot(output, tag + "-home")
                 + press(OPEN) + TOP + f"""
const frame = id => app.layout("id:" + id)!
const size = app.window("main").state()!.contentBounds.size
expect(size).toEqual({{width:{width}, height:{height}}})
expect(frame("sidebar").width).toBe({45 if narrow else 280})
expect(app.texts().includes({json.dumps(title)})).toBe(true)
const header = frame("tools-detail-header")
const scroll = frame("tools-regex-cheatsheet")
const doc = frame("regex-cheatsheet-document")
if (!{str(previous_tools_shell).lower()}) {{
  expect(header !== null).toBe(true)
  expect(app.shows("id:tools-directory")).toBe({str(not narrow).lower()})
  expect(header.height).toBe(55)
  expect(scroll.x - header.x).toBe(12)
  expect(scroll.y - header.y - header.height).toBe(12)
  expect(header.width - scroll.width).toBe(24)
}}
expect(doc.width).toBe(Math.min(scroll.width, 655))
const first = app.layout("text:alphabet")!
const next = app.layout("text:lowercase alphabet")!
expect(first.clipped).toBe(false)
expect(next.clipped).toBe(false)
expect(first.x).toBe(next.x)
expect(next.y - first.y).toBe(41)
expect(first.x > doc.x + 120).toBe(true)
console.log(JSON.stringify({{tag:{json.dumps(tag)}, scale: app.window("main").state()!.scaleFactor,
                            header, scroll, doc, first, next}}))
""" + shot(output, tag + "-initial"))
            print(f"{tag} REGEX-NAV / REGEX-ROWS passed", flush=True)

            step(press("id:tools-favorite") + f"await app.waitFor({json.dumps('label:' + remove)})\n"
                 + press("id:tools-home") + press(FAVORITE) + TOP
                 + f"""
if ({str(narrow and not previous_tools_shell).lower()}) await app.press("id:tools-fold")
if ({str(not narrow or not previous_tools_shell).lower()}) {{
  await app.waitFor("{ASIDE}")
  expect(app.accessibility("{ASIDE}")?.selected).toBe(true)
}}
if ({str(not previous_tools_shell).lower()}) expect(app.layout("id:tools-directory")?.width).toBe(240)
if ({str(narrow and not previous_tools_shell).lower()}) await app.press("id:tools-fold")
"""
                 + BOTTOM + f"""
const scroll = app.layout("{SCROLL}")!
const header = app.layout("id:tools-detail-header")
if (!{str(previous_tools_shell).lower()}) expect(header?.clipped).toBe(false)
expect(app.layout("text:Normal characters")?.clipped ?? true).toBe(true)
for (const name of ["MDN", "RegExplained"]) {{
  const selector = "role:link[" + name + "]"
  expect(app.count(selector)).toBe(1)
  const link = app.layout(selector)!
  expect(link.y >= scroll.y && link.y + link.height <= scroll.y + scroll.height).toBe(true)
}}
""" + shot(output, tag + "-references"))
            print(f"{tag} REGEX-FAVORITE / REGEX-SCROLL / REGEX-LINK-ROLE passed", flush=True)

            if pause_for_browser:
                input("Use the isolated AppKit window to verify the references with the default browser. Press Return when done.")

            step(press("id:tools-home") + press(FAVORITE) + TOP + f"""
expect(app.layout("text:Normal characters")?.y).toBe(app.layout("{SCROLL}")?.y)
expect(app.layout("text:Normal characters")?.clipped).toBe(false)
""")
            if not narrow:
                step(f"""await app.setViewport(1519, 800)
const scroll = app.layout("{SCROLL}")!
expect(scroll.width > 655).toBe(true)
expect(app.layout("id:regex-cheatsheet-document")?.width).toBe(655)
""" + shot(output, "regex-1519-en-light-initial"))
        prefs = home / "tools" / "app.tools.json"
        assert json.loads(prefs.read_text())["like"] == [TOOL]
        with live_window("App.tsx", home, env=env, startup_timeout=900,
                         reject_log=("connected, build 2", "hot reloaded")) as step:
            step(f"await app.setViewport({width}, {height})\n" + ENTER
                 + press(FAVORITE) + TOP
                 + f"await app.waitFor({json.dumps('label:' + remove)})\n"
                 + press("id:tools-favorite")
                 + f"await app.waitFor({json.dumps('label:' + add)})\n"
                 + press("id:tools-home")
                 + f'expect(app.shows("{FAVORITE}")).toBe(false)\n')
        assert json.loads(prefs.read_text())["like"] == []
        print(f"{tag} REGEX-REOPEN / REGEX-PERSIST passed", flush=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--width", type=int, choices=(800, 1200), required=True)
    cli.add_argument("--screenshots-dir", type=Path, required=True)
    cli.add_argument("--pause-for-browser", action="store_true")
    cli.add_argument("--previous-tools-shell", action="store_true",
                     help="Exercise the target with the earlier committed Tools shell")
    isolated = cli.add_mutually_exclusive_group()
    isolated.add_argument("--copy-only", action="store_true",
                     help="Run the selection probe under verify-tools-regex-clipboard.swift at 1200 points")
    isolated.add_argument("--link-fixture-only", action="store_true",
                          help="Run the external URL fixture with an isolated Tools profile")
    args = cli.parse_args()
    if (args.copy_only or args.link_fixture_only) and args.width != 1200:
        cli.error("The targeted selection and link probes require --width 1200")
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    verify(args.width, output, args.pause_for_browser, args.previous_tools_shell, args.copy_only, args.link_fixture_only)
