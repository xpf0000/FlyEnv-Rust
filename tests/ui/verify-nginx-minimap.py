"""Capture the same long, inert Nginx configuration in FlyEnv Vue or AppKit."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
ROOT = Path(__file__).resolve().parents[2]
RESOURCES = ROOT / "tests/parity/original-renderer"
FIXTURE = "events {}\nhttp {\n" + "".join(
    f"    # fixture-{line:03} " + "a" * 130 + "\n" for line in range(1, 721)
) + "}\n"
WINDOWS = ((1200, 800, "en", "light"), (900, 800, "zh-CN", "dark"))

CAPTURE_ORIGINAL = r"""
    if (view === "nginx-code") {
      for (const [width,height,locale,theme] of [[1200,800,"en","light"],[900,800,"zh-CN","dark"]]) {
        w.setContentSize(width, height)
        await w.loadFile(path.join(root, "capture-build", "index.html"), { query: { mode: "config", theme } })
        await until("window.readModel()?.[0]?.includes('fixture-720')")
        await until("document.querySelector('.minimap canvas')?.width > 0")
        const expected = fs.readFileSync(path.join(root, "sample.conf"), "utf8")
        if (await js("readModel()[0]") !== expected) throw Error("Wrong source bytes")
        const state = await js(`(() => {
          const rect = selector => {
            const box = document.querySelector(selector).getBoundingClientRect()
            return [box.x, box.y, box.width, box.height]
          }
          return {editor: rect(".monaco-editor"), rail: rect(".minimap"),
            slider: rect(".minimap-slider"), options: checkNginxOverview(),
            lang: document.documentElement.lang,
            first: getNginxVisibleRange().startLineNumber,
            lineCount: readModel()[0].split("\\n").length}
        })()`)
        if (state.options.wordWrap !== "off" || state.options.scrollBeyondLastLine !== false ||
            state.first !== 1 || state.lang !== locale.split("-")[0])
          throw Error("Wrong original editor options")
        await wait(400)
        const capture = async name => fs.writeFileSync(path.join(root, "original-nginx-" + name + "-" + locale + ".png"),
          (await w.webContents.capturePage()).toPNG())
        await capture("code")
        await js("moveNginxToBottom()")
        await until("getNginxVisibleRange().endLineNumber === 724 && getNginxVisibleRange().startLineNumber > 685")
        state.bottom = await js("getNginxVisibleRange().startLineNumber")
        await capture("bottom")
        console.log(JSON.stringify({ locale, state }))
      }
      watcher.close()
      w.destroy()
      app.exit(0)
      return
    }
"""


def original(checkout, output):
    with tempfile.TemporaryDirectory(prefix="flyenv-original-nginx-code-") as scratch:
        fixture = Path(scratch)
        archive = subprocess.check_output(
            ["git", "-C", checkout, "archive", PIN, "src", "package.json",
             "postcss.config.mjs", "tailwind.config.ts"]
        )
        subprocess.run(["tar", "-xf", "-", "-C", fixture], input=archive, check=True)
        subprocess.run(["cp", "-cR", checkout / "node_modules", fixture / "node_modules"], check=True)
        for name in ("vite.proof.mjs", "renderer.mjs", "host.cjs", "preload.cjs",
                     "fixture-adapters.mjs", "index.html"):
            shutil.copyfile(RESOURCES / name, fixture / name)
        for name, content in (("sample.conf", FIXTURE), ("default.conf", FIXTURE),
                              ("error.log", ""), ("static-rows.json", "[]")):
            (fixture / name).write_text(content)
        renderer = fixture / "renderer.mjs"
        renderer.write_text(renderer.read_text() + """
window.checkNginxOverview = () => {
 const {wordWrap,scrollBeyondLastLine} = editor.getEditors()[0].getRawOptions()
 return {wordWrap, scrollBeyondLastLine}
}
window.getNginxVisibleRange = () => editor.getEditors()[0].getVisibleRanges()[0]
window.moveNginxToBottom = () => {
 const instance = editor.getEditors()[0]
 instance.setScrollTop(instance.getScrollHeight())
}
""")
        host = fixture / "host.cjs"
        source = host.read_text()
        anchor = "    const view = process.env.FLYENV_CAPTURE_VIEWS\n"
        assert source.count(anchor) == 1
        host.write_text(source.replace(anchor, anchor + CAPTURE_ORIGINAL))
        home = fixture / "sandbox-home"
        (home / "tmp").mkdir(parents=True)
        electron = fixture / "node_modules/electron/dist/Electron.app/Contents/MacOS/Electron"
        env = dict(PATH="/usr/bin:/bin", HOME=str(home), CFFIXED_USER_HOME=str(home),
                   TMPDIR=str(home / "tmp") + "/", FLYENV_CAPTURE_VIEWS="nginx-code")
        subprocess.run([electron, "vite.proof.mjs"], cwd=fixture, check=True,
                       env={**env, "ELECTRON_RUN_AS_NODE": "1"}, timeout=120)
        result = subprocess.run([electron, f"--user-data-dir={home/'userData'}",
                                 "--disable-background-networking", "--no-first-run", "host.cjs"],
                                cwd=fixture, env=env, capture_output=True, text=True, timeout=100)
        print(result.stdout + result.stderr, end="")
        result.check_returncode()
        records = [line for line in result.stdout.splitlines() if line.startswith('{"locale"')]
        assert len(records) == 2
        (output / "original-nginx-code.jsonl").write_text("\n".join(records) + "\n")
        for image in fixture.glob("original-nginx-*.png"):
            shutil.copyfile(image, output / image.name)


def native(output):
    sys.path.insert(0, str(ROOT / "tests/ui"))
    from native_window import live_window

    for width, height, locale, theme in WINDOWS:
        with tempfile.TemporaryDirectory(prefix="flyenv-nginx-minimap-") as scratch:
            home = Path(scratch)
            config = home / "nginx/common/conf/nginx.conf"
            config.parent.mkdir(parents=True)
            (home / "nginx/initialized").touch()
            config.write_text(FIXTURE)
            (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
            (home / "settings.json").write_text(json.dumps({
                "theme": theme, "locale": locale, "accent": "#409eff",
                "editorConfig": {"theme": "auto", "fontSize": 16, "lineHeight": 2},
            }))
            initial = json.dumps(str(output / f"native-nginx-code-{locale}.png"))
            after = json.dumps(str(output / f"native-nginx-scroll-{locale}.png"))
            with live_window("App.tsx", home, startup_timeout=1200) as step:
                step(f'''
await app.setViewport({width}, {height})
await app.waitFor("id:sidebar")
if ({width} >= 960 && app.layout("id:sidebar")?.width === 45)
  await app.press("id:sidebar-fold")
await app.waitUntil(() => Math.abs((app.layout("id:sidebar")?.width ?? 0) - {280 if width >= 960 else 45}) < 1)
await app.waitFor("id:nginx-tabs")
await app.press("id:tab-config")
await app.waitFor("id:tab-code")
await app.press("id:tab-code")
await app.waitFor("id:nginx-config-editor")
const id = "id:config-overview"
await app.waitFor(id)
const first = () => Number(app.accessibility(id)?.value?.match(/\\d+/)?.[0] ?? 0)
await app.waitUntil(() => first() === 1 && app.texts().some(t => t.includes("fixture-001")))
const editor = app.layout("id:nginx-config-editor")!
const rail = app.layout(id)!
if (Math.abs(editor.x + editor.width - rail.x) > 2 || Math.abs(editor.height - rail.height) > 2)
  throw new Error("Overview and editor are not contiguous: " + JSON.stringify({{editor,rail}}))
await app.screenshot({initial})
await app.press(id, {{position:{{x:12,y:180}}}})
await app.waitUntil(() => first() > 50 && !app.texts().some(t => t.includes("fixture-001")))
const clicked = first()
await app.hover(id)
await app.waitFor("id:config-overview-thumb")
await app.drag("id:config-overview-thumb", {{y:60}})
await app.waitUntil(() => first() > clicked + 20)
const dragged = first()
await app.press(id, {{position:{{x:12,y:260}}}})
await app.keyboard.press("end")
await app.waitUntil(() => first() > 685 && app.texts().some(t => t.includes("fixture-720")))
console.log("NGINX_MINIMAP " + JSON.stringify({{locale:{json.dumps(locale)},editor,rail,clicked,dragged, end:first()}}))
await app.screenshot({after})

const end = first()
await app.press("id:tab-common")
await app.waitFor("id:common-keepalive_timeout")
expect(app.shows(id)).toBe(false)
await app.press("id:tab-code")
await app.waitFor(id)
await app.waitUntil(() => Math.abs(first() - end) <= 1)
''')
            assert config.read_text() == FIXTURE, "Navigation modified Nginx configuration"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    if args.original_checkout:
        original(args.original_checkout.resolve(), args.screenshots_dir.resolve())
    else:
        native(args.screenshots_dir.resolve())
