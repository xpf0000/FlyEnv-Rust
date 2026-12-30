"""Read-only healthy path. Requires an already running, authenticated v51 Helper."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile
from native_window import live_window, root
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
out = parser.parse_args().screenshots_dir.resolve()
out.mkdir(exist_ok=True, parents=True)
subprocess.run(["cargo", "test", "--locked", "--offline", "-p", "flyenv-application", "--test", "helper",
                "live_helper_check_only", "--", "--ignored"], cwd=root, check=True)
helper = Path("/Library/Application Support/FlyEnv/Helper")
watched = [helper / name for name in ("policy.json", "client.key", "flyenv-helper")] + [Path("/etc/hosts")]
def identities():
    return [(p.stat().st_ino,p.stat().st_mtime_ns) for p in watched]


def scroll_to_helper(height):
    # The completed General page is taller than the window. NSH can
    # virtualize the entire last row until it scrolls into the viewport.
    return f"""
await app.scroll("id:setup-base-scroll", {1504 - height})
for (let frame=0; frame<3; frame++) {{
  await app.wait(800)
  await app.hover("id:setup-tabs")
  await app.hover("id:window-drag-region")
  if (app.layout("id:helper-fix")?.y === {height - 82}) break
}}
await app.waitFor("id:helper-fix")
expect(app.layout("id:helper-fix").y).toBe({height - 82})
"""


def check_sidebar(steps):
    # Keep the real window mounted. Contracting below 960 folds the sidebar,
    # widening it again does not reopen it without a click.
    script = 'await app.waitUntil(()=>!app.shows("id:message-success"),{timeout:5500})\n'
    for width, side, toggle in [
        (961, 280, False), (960, 280, False), (959, 45, False),
        (1200, 45, False), (1200, 280, True),
    ]:
        name = f"sidebar-{width}-{side}.png"
        script += f"""
{{
  await app.setViewport({width},800)
  if ({json.dumps(toggle)}) await app.press("id:sidebar-fold")
  await app.waitUntil(()=>app.layout("id:sidebar")?.width === {side})
  await app.hover("id:setup-base-scroll")
  {scroll_to_helper(800)}
  const row = app.layout("id:helper-settings")
  const tabs = app.layout("id:setup-tabs")
  const fix = app.layout("id:helper-fix")
  console.log("sidebar {width} {side}",JSON.stringify([tabs,row,fix]))
  await app.screenshot({json.dumps(str(out/name))})
  expect(tabs.x).toBe({side+14+(20 if width <= 960 else 0)})
  expect(row.x).toBe({side+14})
  expect(row.width).toBe({width-side-36})
  expect(row.clipped).toBe(false)
  expect(fix.x).toBe({side+34})
  expect(app.shows("id:helper-install")).toBe(false)
}}
"""
    steps(script)


before = identities()
for width, height, dark in [(1200,800,False),(800,640,True),(1519,934,False)]:
    with tempfile.TemporaryDirectory(prefix="flyenv-helper-ui-") as temporary:
        base = Path(temporary).resolve()
        home = base / "data"
        home.mkdir()
        show_node_navigation(home)
        (home / "settings.json").write_text(json.dumps(dict(locale="zh-CN" if dark else "en",
            theme="dark" if dark else "light",accent="#409eff" if dark else "#1573e6")))
        env = application_environment(base,base/"fnm",base/"nvm")
        with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
            steps(f'''
await app.setViewport({width},{height})
await app.waitFor("id:nav-settings")
await app.press("id:nav-settings")
await app.waitFor("id:setup-base-scroll")
await app.waitFor("id:settings-language")
await app.hover("id:setup-base-scroll")
await app.wait(450)
const tabs = app.layout("id:setup-tabs")
expect(tabs.x).toBe({79 if width < 960 else 294})
expect(tabs.y).toBe(20)
expect(tabs.height).toBe(38)
expect(Math.abs(tabs.width - {359.8671875 if dark else 413.25}) <= 2).toBe(true)
expect(app.shows("id:helper-title-help")).toBe(false)
expect(app.shows("id:helper-install")).toBe(false)
await app.screenshot({json.dumps(str(out/f"settings-top-{width}.png"))})
{scroll_to_helper(height)}
await app.waitFor("id:auto-start-service")
expect(String(app.accessibility("id:auto-start-service").checked)).toBe("false")
const body = app.layout("id:setup-base-scroll")
const row = app.layout("id:helper-settings")
const group = app.layout("id:auto-start-row")
const fix = app.layout("id:helper-fix")
console.log(JSON.stringify([row,fix,body,group]))
await app.screenshot({json.dumps(str(out/f"settings-{width}.png"))})
// The real setup page must match the same outer layout as the isolated row.
const left = {59 if width < 960 else 294}
for (const item of [body, row, group]) {{
  expect(item.x).toBe(left)
  expect(item.width).toBe({width} - left - 22)
}}
expect(Math.abs(body.y - 78) <= 1).toBe(true)
expect(body.y + body.height).toBe({height} - 20)
expect(row.y + row.height).toBe({height} - 20)
expect(row.clipped).toBe(false)
expect(fix.x).toBe(left + 20)
await app.press("id:helper-fix")
await app.waitFor("text:{"FlyEnv帮助程序修复成功" if dark else "FlyEnv Helper Fixed Successfully"}")
expect(app.shows("id:helper-install")).toBe(false)
await app.wait(350)
await app.screenshot({json.dumps(str(out/f"healthy-{width}.png"))})
await app.press("id:tab-editor")
await app.waitFor("id:settings-ui")
expect(app.shows("id:helper-settings")).toBe(false)
await app.press("id:tab-base")
await app.waitFor("id:setup-base-scroll")
{scroll_to_helper(height)}
expect(app.layout("id:helper-settings").y).toBe(row.y)
expect(app.shows("id:helper-title-help")).toBe(false)
expect(String(app.accessibility("id:auto-start-service").checked)).toBe("false")
expect(app.shows("id:helper-install")).toBe(false)
''')
            if width == 1200:
                check_sidebar(steps)
        assert before == identities()
        assert not (home/"site-network.json").exists()
