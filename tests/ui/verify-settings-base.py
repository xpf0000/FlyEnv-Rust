"""Capture Settings → General and exercise committed preferences in a private macOS profile."""
import argparse
import json
from pathlib import Path
import tempfile
import time

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path)
parser.add_argument("--capture-only", action="store_true")
parser.add_argument("--workflow-only", action="store_true")
options = parser.parse_args()
ids = ["setup-tabs", "setup-base-scroll", "settings-language", "settings-theme",
       "settings-use-proxy", "settings-fast-proxy", "settings-fast-proxy-edit", "settings-proxy",
       "settings-brew", "settings-macports", "settings-force-start", "settings-show-ai", "settings-show-tool",
       "settings-auto-check", "auto-launch", "auto-start-service", "settings-auto-hide", "settings-tray-style",
       "helper-fix", "float-tool", "float-ai"]
ids += [key + "-panel" for key in (
    "settings-language", "settings-theme", "settings-proxy", "settings-brew", "settings-macports",
    "settings-force-start", "settings-show-ai", "settings-show-tool", "settings-auto-check",
    "auto-launch", "auto-start-service", "settings-auto-hide", "settings-tray-style", "helper-fix")]
ids += ["settings-language-refresh", "settings-language-folder", "settings-brew-switch",
        "settings-macports-switch", "settings-tray-classic", "settings-tray-modern",
        "settings-use-proxy-caption", "settings-proxy-copy"]
ids += [prefix + "-" + suffix for prefix in ("settings-fast-proxy", "settings-proxy")
        for suffix in ("caption", "actions", "edit", "cancel", "confirm")]


def press(item):
    return f'await app.waitFor("id:{item}")\nawait app.press("id:{item}")\n'


def replace(item, value):
    return (f'await app.paste("id:{item}", {{text:" "}})\n' + 'await app.keyboard.press("mod+a")\n'
            + f'await app.paste("id:{item}", {{text:{json.dumps(value)}}})\n')


def choose_language(title, *keys):
    return (press("settings-language") + 'await app.wait(300)\n'
            + ''.join(f'await app.keyboard.press("{key}")\nawait app.wait(300)\n' for key in keys)
            + f'await app.waitFor("text:{title}")\nawait app.press("text:{title}")\n')


def capture(width, state):
    log = f'console.log("general {width} {state}", JSON.stringify(Object.fromEntries({json.dumps(ids)}.map(key => [key, app.layout("id:" + key)]))))\n'
    # Plain reference states use a fresh synthetic profile. Do not log user
    # text, terminal contents or configuration previews from the workflow.
    if state in ("top", "middle", "bottom", "both", "quick"):
        log += f'console.log("labels {width} {state}", JSON.stringify(app.texts()))\n'
    if options.screenshots_dir:
        options.screenshots_dir.mkdir(parents=True, exist_ok=True)
        path = (options.screenshots_dir / f"native-general-{width}-{state}.png").resolve()
        log += f'await app.screenshot({json.dumps(str(path))})\n'
    return 'await app.hover("id:window-drag-region")\n' + log


def scroll_by(distance, field, y):
    # A background AppKit window can report the first frame of an animated
    # gesture until the next pointer event. Check the actual content position.
    return (f'await app.scroll("id:setup-base-scroll", {distance})\n'
            'for (let frame=0; frame<3; frame++) {\n'
            '  await app.wait(800)\n  await app.hover("id:setup-tabs")\n  await app.hover("id:window-drag-region")\n'
            f'  if (Math.abs(app.layout("id:{field}").y - {y}) < 1) break\n}}\n'
            f'expect(Math.abs(app.layout("id:{field}").y - {y}) < 1).toBe(true)\n')


def scroll_to_edge(height, bottom):
    if bottom:
        return scroll_by(1504 - height, "helper-fix", height - 82)
    return scroll_by(height - 1504, "settings-language", 178.5)


def check_preview(width):
    screenshot = ""
    if options.screenshots_dir:
        path = options.screenshots_dir / f"native-general-{width}-preview.png"
        screenshot = f'await app.screenshot({json.dumps(str(path.resolve()))})\n'
    return ('if (app.enabled("id:settings-macports-switch")) {\n'
            + scroll_by(432, "settings-brew", 179)
            + press("settings-macports-switch")
            + 'await app.waitFor("id:settings-macports-apply")\n'
            + scroll_by(163, "settings-brew", 16)
            + f'''
  const ids = ["note", "sources-label", "sources", "config-label", "config", "apply", "console"]
  const boxes = ids.map(key => app.layout("id:settings-macports-" + key))
  console.log("preview {width} preview", JSON.stringify(boxes))
  {screenshot}
  expect(app.shows("id:macports-terminal")).toBe(false)
  expect(app.enabled("id:settings-macports-apply")).toBe(true)
  for (const name of ["sources", "config"]) {{
    expect(app.value("id:settings-macports-" + name).length > 0).toBe(true)
  }}
}}
''')


def resize_preview(width):
    return f'''if (app.shows("id:settings-macports-apply")) {{
  const sources = "id:settings-macports-sources"
  const config = "id:settings-macports-config"
  const size = () => [app.layout(sources).height, app.layout(config).height]
  const before = [app.value(sources), app.value(config)]
  await app.drag(sources + "-resize", {{ y:32 }})
  await app.wait(300)
  const first = size()
  await app.drag(config + "-resize", {{ y:-120 }})
  await app.wait(300)
  const second = size()
  console.log("resize {width} preview", JSON.stringify([first, second]))
  expect(first[0] > 136 && first[1] === 136).toBe(true)
  expect(second[0] === first[0] && second[1] === 31).toBe(true)
  for (const input of [sources, config]) {{
    expect(app.enabled(input)).toBe(false)
    // The AppKit test driver resolves type() even when the field ignores input.
    const value = app.value(input)
    await app.type(input, "x")
    expect(app.value(input)).toBe(value)
  }}
  expect(before[0] === app.value(sources) && before[1] === app.value(config)).toBe(true)
  expect(app.shows("id:macports-terminal")).toBe(false)
}}
'''


def check_help(width, height, item, phrase):
    screenshot = ""
    if options.screenshots_dir:
        path = options.screenshots_dir / f"native-general-{width}-{item}.png"
        screenshot = f'await app.screenshot({json.dumps(str(path.resolve()))})\n'
    return f'''{{
  await app.hover("id:{item}")
  await app.waitFor("id:helper-tooltip")
  await app.wait(380)
  const text = app.accessibility("id:{item}").label
  expect(text.includes({json.dumps(phrase)})).toBe(true)
  expect(app.texts()).toContain(text)
  const tip = app.layout("id:helper-tooltip")
  console.log("help {width} {item}", JSON.stringify({{ ...tip, text }}))
  expect(tip.x >= 0 && tip.x + tip.width <= {width} && tip.y >= 0 && tip.y + tip.height <= {height}).toBe(true)
  {screenshot}
  await app.hover("id:window-drag-region")
  await app.waitUntil(() => !app.shows("id:helper-tooltip"))
}}
'''


def check_menu(width, name, count, *, missing=False):
    screenshot = ""
    if options.screenshots_dir and not missing:
        path = options.screenshots_dir / f"native-general-{width}-{name}-menu.png"
        screenshot = f'await app.screenshot({json.dumps(str(path.resolve()))})\n'
    report = f'console.log("menu {width} {name}-menu", JSON.stringify({{rows,options,trigger,arrow,selected}}))'
    if missing:
        report = '''expect(selected.length).toBe(0)
  expect(!!arrow && !arrow.hidden && !arrow.clipped).toBe(true)
  expect(options.includes("General fixture")).toBe(false)
  expect(options.includes("Alias zh_TW")).toBe(true)
  console.log("No language selected across", options.length, "listed options")'''
    # The native list virtualizes offscreen choices. Collect the full menu
    # with the keyboard without changing the selection, then close with Esc.
    keys = ["home"] + ["pagedown"] * ((count - 1) // 8) + ["end"]
    return press("settings-" + name) + f'''{{
  await app.wait(550)
  const options = Array({count})
  const selection = Array({count})
  const collect = () => {{
    const items = Array.from({{length:{count}}}, (_,i) => app.layout("id:settings-{name}-option-" + i))
    const titles = app.texts().slice(-items.filter(Boolean).length)
    items.forEach((item, i) => {{
      if (!item) return
      const title = titles.shift()
      options[i] = title
      const option = app.accessibility("role:option[" + title + "]")
      if (typeof option?.selected === "boolean") {{
        if (selection[i] !== undefined) expect(option.selected).toBe(selection[i])
        selection[i] = option.selected
      }}
    }})
    return items
  }}
  const rows = collect()
  const trigger = app.layout("id:settings-{name}")
  const arrow = app.layout("id:settings-{name}-menu-arrow")
  {screenshot}
  if ({count} > 8) {{
    for (const key of {json.dumps(keys)}) {{
      await app.keyboard.press(key)
      await app.wait(320)
      collect()
    }}
  }}
  expect(selection.includes(undefined)).toBe(false)
  const selected = selection.flatMap((chosen, index) => chosen ? [index] : [])
  {report}
  await app.keyboard.press("escape")
  await app.wait(400)
  expect(app.shows("id:settings-{name}-menu-arrow")).toBe(false)
  expect(app.shows("id:settings-{name}-option-0")).toBe(false)
  expect(app.shows("id:settings-{name}-option-{count - 1}")).toBe(false)
}}
'''


def check_drawers(width, height):
    # Close each drawer by keyboard while the General page is scrolled.
    # The tool header has 20 pt of padding and the assistant header has 12.
    return f'''{{
  const control = "id:settings-force-start"
  const top = app.layout(control).y
  const checked = app.accessibility(control).checked
  for (const [kind, inset, other, bottom] of [["tool", 20, "ai", 20], ["ai", 12, "tool", 75]]) {{
    const button = "id:float-" + kind
    const close = button + "-close"
    await app.press(button)
    await app.waitFor(close)
    await app.wait(550)
    expect(app.shows(button)).toBe(false)
    expect(app.layout(close).x - inset).toBe({width // 10})
    expect(app.layout("id:float-" + other).y).toBe({height} - 40 - bottom)
    await app.keyboard.press("escape")
    await app.waitUntil(() => !app.shows(close) && app.shows(button))
    await app.wait(400)
    expect(app.layout(control).y).toBe(top)
    expect(app.accessibility(control).checked).toBe(checked)
    console.log("drawer {width}", kind, "returned to General at", top)
  }}
}}
'''


def check_brew_selection():
    # Only select options. Never invoke the system-changing Switch action.
    return '''
{
  const select = "id:settings-brew"
  const change = "id:settings-brew-switch"
  expect(app.enabled(change)).toBe(false)
  await app.press(select)
  await app.waitFor("id:settings-brew-option-5")
  const choices = app.texts().slice(-6)
  const current = choices.findIndex(label => app.accessibility("role:option[" + label + "]")?.selected)
  const alternate = current === 1 ? 2 : 1
  await app.press("id:settings-brew-option-" + alternate)
  await app.waitUntil(() => app.enabled(change) && app.texts().includes(choices[alternate]))
  if (current >= 0) {
    await app.press(select)
    await app.waitFor("id:settings-brew-option-" + current)
    await app.press("id:settings-brew-option-" + current)
    await app.waitUntil(() => !app.enabled(change))
    console.log("Brew switch disabled for current, enabled for alternate, disabled on return", current, alternate)
  }
}
'''


def saved(**values):
    finish = time.monotonic() + 6
    while True:
        data = json.loads(settings.read_text())
        if all(data.get(key) == value for key, value in values.items()):
            return data
        if time.monotonic() >= finish:
            raise AssertionError((data, values))
        time.sleep(.05)


def open_page(width, height):
    expand = ('if (app.layout("id:sidebar").width === 45 && app.enabled("id:sidebar-fold")) '
              'await app.press("id:sidebar-fold")\n') if width >= 960 else ''
    return (f'await app.setViewport({width},{height})\n' + press("nav-settings")
            + 'await app.waitFor("id:settings-language")\nawait app.waitFor("id:settings-proxy")\n'
            + 'await app.waitFor("id:settings-macports")\n' + expand
            + f'await app.waitUntil(() => app.layout("id:sidebar")?.width === {45 if width < 960 else 280})\n'
            + 'expect(app.shows("id:accent-blue")).toBe(false)\n'
            + 'expect(app.shows("id:settings-legacy-preferences")).toBe(false)\n')


with tempfile.TemporaryDirectory(prefix="flyenv-settings-base-") as temp:
    root = Path(temp).resolve()
    home = root / "data"
    home.mkdir()
    show_node_navigation(home)
    env = application_environment(root, root / "fnm", root / "nvm")
    user = root / "private-home"
    user.mkdir()
    # Brew refuses even --repo / --cellar without a home directory.
    env.update(HOME=str(user), ZDOTDIR=str(user))
    settings = home / "settings.json"
    for width, height, code, theme in [] if options.workflow_only else [(1200, 800, "en", "light"), (800, 600, "zh-CN", "dark"),
                                       (959, 720, "zh-CN", "light"), (960, 720, "en", "light"),
                                       (1519, 934, "en", "dark")]:
        profile = {"locale": code, "theme": theme, "accent": "#409eff"}
        settings.write_text(json.dumps(profile))
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
            steps(open_page(width, height) + ('await app.waitFor("text:en - English")\n' if code == "en"
                  else 'await app.waitFor("text:zh - 中文-简体")\n') + 'await app.wait(1600)\n' + capture(width, "top"))
            if width in (1200, 800):
                steps(check_help(width, height, "settings-language-refresh", "user-defined" if code == "en" else "自定义")
                      + check_help(width, height, "settings-language-folder", "folder" if code == "en" else "文件夹"))
                steps(''.join(check_help(width, height, "settings-" + key + "-label", title)
                              for key, title in zip(("use-proxy", "fast-proxy", "proxy"),
                              (["Use Proxy", "Quick Setup", "Current Proxy"] if code == "en"
                               else ["使用代理", "快速设置", "当前代理"]), strict=True)))
                steps(check_menu(width, "language", 34) + check_menu(width, "theme", 3))
                titles = (["Brew Source Switch", "MacPorts Mirror Switch", "Force Start Services",
                           "Display AI Assistant", "Display Floating Tool Button", "Auto Update"] if code == "en"
                          else ["Brew源切换", "MacPorts镜像切换", "强制启动服务", "显示AI助手", "显示工具浮动按钮", "自动更新"])
                steps(scroll_by(432, "settings-force-start", 347)
                      + ''.join(f'expect(app.texts()).toContain({json.dumps(title)})\n' for title in titles)
                      + capture(width, "middle")
                      + check_help(width, height, "force-start-help", "conflicting services" if code == "en" else "强制关闭"))
                for title, source, count in ((titles[0], "brew", 6), (titles[1], "macports", 14)):
                    # The combobox is the disabled control. Its wrapper always stays mounted.
                    selector = json.dumps("role:combobox[" + title + "]")
                    steps(f'await app.waitFor({selector})\nif (app.enabled({selector})) {{\n'
                          + check_menu(width, source, count)
                          + (check_brew_selection() if source == "brew" else "")
                          + f'}} else {{ expect(app.enabled("id:settings-{source}-switch")).toBe(false) }}\n')
                steps(check_drawers(width, height))
            steps(scroll_to_edge(height, True) + capture(width, "bottom"))
            assert json.loads(settings.read_text()) == profile, "Visiting General must not save preferences"
            if width in (1200, 800):
                steps(check_help(width, height, "auto-launch-help", "FlyEnv" if code == "en" else "开机")
                      + check_help(width, height, "auto-start-help", "start services" if code == "en" else "服务器"))
                steps(check_help(width, height, "auto-hide-help", "hide the main" if code == "en" else "隐藏主界面")
                      + check_help(width, height, "tray-style-help", "Linux"))
                steps(scroll_to_edge(height, False)
                      + press("settings-fast-proxy-edit") + press("settings-proxy-edit")
                      + capture(width, "both"))
                steps(replace("settings-fast-proxy", "  127.0.0.1:8090  ")
                      + press("settings-proxy-cancel") + press("settings-fast-proxy-confirm")
                      + 'await app.waitFor("id:settings-fast-proxy-edit")\n' + capture(width, "quick"))
                proxy = json.loads(settings.read_text())["proxy"]
                assert proxy["fastProxy"] == "127.0.0.1:8090" and not proxy["on"]
                assert proxy["proxy"] == 'export ' + ' '.join(
                    f'{key}="{"socks5" if key.lower() == "all_proxy" else "http"}://127.0.0.1:8090"'
                    for key in ("https_proxy", "http_proxy", "all_proxy", "HTTPS_PROXY", "HTTP_PROXY", "ALL_PROXY"))
                files = [Path("/opt/local/etc/macports") / name for name in ("sources.conf", "macports.conf")]
                if all(file.is_file() for file in files):
                    before = [file.read_bytes() for file in files]
                    steps(check_preview(width))
                    steps(resize_preview(width))
                    assert [file.read_bytes() for file in files] == before

    if options.capture_only:
        print("PASS General native layout and isolated proxy edit states")
        raise SystemExit(0)

    # Opening General for the first time is a read-only operation. Verify
    # defaults before writing any preference or introducing a custom pack.
    settings.unlink(missing_ok=True)
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(open_page(1200, 800) + 'await app.waitFor("id:float-tool")\nawait app.waitFor("id:float-ai")\n'
              + 'expect(String(app.accessibility("id:settings-use-proxy").checked)).toBe("false")\n'
              + scroll_by(432, "settings-force-start", 347)
              + 'expect(String(app.accessibility("id:settings-force-start").checked)).toBe("false")\n'
              + ''.join(f'expect(String(app.accessibility("id:{key}").checked)).toBe("true")\n'
                        for key in ("settings-show-tool", "settings-show-ai", "settings-auto-check"))
              + scroll_to_edge(800, True)
              + ''.join(f'expect(String(app.accessibility("id:{key}").checked)).toBe("false")\n'
                        for key in ("auto-start-service", "settings-auto-hide", "settings-tray-classic"))
              + 'expect(String(app.accessibility("id:settings-tray-modern").checked)).toBe("true")\n')
        assert not settings.exists()
    print("PASS first launch shows the original General defaults and creates no settings file", flush=True)

    # A damaged file must stay unchanged until the user repairs it. The
    # retry merges only the attempted field with the recovered disk state.
    malformed = b'{incomplete'
    settings.write_bytes(malformed)
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(press("notice-close") + open_page(1200, 800) + press("settings-theme")
              + 'await app.press("text:Light Theme")\n' + press("notice-close"))
        assert settings.read_bytes() == malformed
        recovered = {"locale": "zh-CN", "theme": "dark", "accent": "#aa6520", "trayStyle": "classic"}
        settings.write_text(json.dumps(recovered))
        steps(press("settings-theme") + 'await app.press("text:Light Theme")\nawait app.waitFor("text:语言")\n')
        assert saved(theme="light") == {**recovered, "theme": "light"}
    print("PASS damaged preferences retained, then retry preserved recovered language, accent and tray", flush=True)

    # Visit through the same shell with a custom pack next to the private profile.
    custom = home / "lang" / "zz"
    custom.mkdir(parents=True)
    for alias in ("zh_TW", "pt_BR", "zh-CN"):
        folder = home / "lang" / alias
        folder.mkdir()
        (folder / "index.json").write_text(json.dumps({"lang": alias, "label": "Alias " + alias}))
    (home / "lang/zh-CN/base.json").write_text(json.dumps({"lang": "Must not shadow built-in zh"}))
    (custom / "index.json").write_text(json.dumps({"lang": "zz", "label": "General fixture"}))
    (custom / "base.json").write_text(json.dumps({"lang": "My Language", "theme": "My Theme", "setupBase": "My Settings"}))
    profile = {"locale": "en", "theme": "light", "accent": "#07855c",
               "appFont": "", "editorConfig": {"theme": "hc-light", "lineHeight": 2, "fontSize": 15}}
    settings.write_text(json.dumps(profile))
    scroll_down = 'await app.scroll("id:setup-base-scroll", 790)\nawait app.wait(800)\n'
    scroll_up = 'await app.scroll("id:setup-base-scroll", -950)\nawait app.wait(800)\n'
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(open_page(1200, 800) + 'await app.waitFor("text:en - English")\n'
              + 'expect(app.shows("id:terminal-open")).toBe(false)\n'
              + 'expect(app.shows("id:legacy-versions")).toBe(false)\n'
              + 'expect(app.shows("id:float-tool")).toBe(true)\nexpect(app.shows("id:float-ai")).toBe(true)\n'
              + 'expect(String(app.accessibility("id:settings-use-proxy").checked)).toBe("false")\n'
              + 'expect(app.enabled("id:settings-brew-switch")).toBe(false)\n')
        assert json.loads(settings.read_text()) == profile
        steps(press("settings-fast-proxy-edit") + replace("settings-fast-proxy", "127.0.0.1:9111")
              + press("settings-proxy-edit") + replace("settings-proxy", "manual-draft")
              + 'await app.keyboard.press("enter")\nexpect(app.shows("id:settings-proxy-confirm")).toBe(true)\n'
              + press("settings-fast-proxy-confirm") + 'await app.waitFor("id:settings-fast-proxy-edit")\n'
              + 'expect(app.value("id:settings-proxy")).toBe("manual-draft")\n'
              + press("settings-proxy-cancel") + press("settings-proxy-copy")
              + 'await app.waitFor("text:Copied to clipboard!")\n')
        quick = json.loads(settings.read_text())["proxy"]
        assert not quick["on"] and "socks5://127.0.0.1:9111" in quick["proxy"]
        command = 'export https_proxy="http://localhost:8123/?key=x=y"'
        steps(press("settings-proxy-edit") + replace("settings-proxy", "   " + command + "  ")
              + press("settings-proxy-confirm") + 'await app.waitFor("id:settings-proxy-edit")\n'
              + press("settings-use-proxy"))
        saved(proxy={**quick, "on": True, "proxy": command})
        steps(press("settings-use-proxy") + press("settings-fast-proxy-edit")
              + replace("settings-fast-proxy", "temporary") + press("settings-fast-proxy-cancel")
              + 'expect(app.value("id:settings-fast-proxy")).toBe("127.0.0.1:9111")\n')
        expected_proxy = {**quick, "on": False, "proxy": command}
        saved(proxy=expected_proxy)

        # Opening the drawer must neither change the selected tab nor commit settings.
        steps(press("float-tool") + 'await app.waitFor("id:tools-workspace")\n' + capture(1200, "tools")
              + press("float-tool-close") + 'await app.wait(450)\n' + press("float-ai")
              + 'await app.waitFor("text:Hi, I\'m pipi. How can I help you?")\n' + capture(1200, "assistant")
              + 'await app.type("id:float-ai-input", "site")\n' + press("float-ai-site-help") + press("float-ai-404")
              + 'const hasAnswer = () => app.texts().some(line => line.startsWith("404 generally indicates"))\n'
              + 'await app.waitUntil(hasAnswer)\n' + press("float-ai-close") + 'await app.wait(450)\n'
              + press("float-ai") + 'await app.waitUntil(hasAnswer)\n'
              + press("float-ai-clear") + 'await app.waitUntil(() => !hasAnswer())\n'
              + press("float-ai-close") + 'await app.wait(450)\n'
              + 'expect(app.shows("id:settings-fast-proxy")).toBe(true)\n')
        saved(proxy=expected_proxy)
        steps(scroll_down + press("settings-show-ai") + 'await app.waitUntil(() => !app.shows("id:float-ai"))\n'
              + 'expect(app.layout("id:float-tool").y).toBe(740)\n'
              + press("settings-show-tool") + 'await app.waitUntil(() => !app.shows("id:float-tool"))\n'
              + press("settings-show-ai") + 'await app.waitFor("id:float-ai")\n'
              + 'expect(app.shows("id:float-tool")).toBe(false)\n'
              + press("settings-show-tool") + 'await app.waitFor("id:float-tool")\n'
              + press("settings-tray-classic") + press("settings-auto-check") + press("settings-auto-hide"))
        saved(autoHide=True, trayStyle="classic", showAIRobot=True, showTool=True, autoCheck=False)
        steps('expect(app.shows("id:settings-auto-hide")).toBe(true)\n' + press("settings-auto-hide")
              + press("settings-tray-modern") + 'await app.scroll("id:setup-base-scroll", -205)\nawait app.wait(650)\n'
              + press("settings-force-start") + scroll_up)
        saved(forceStart=True, autoHide=False, trayStyle="modern")
        # A preview is safe on a machine with MacPorts, even with the same mirror selected.
        if Path("/opt/local/etc/macports/sources.conf").is_file() and Path("/opt/local/etc/macports/macports.conf").is_file():
            paths = [Path("/opt/local/etc/macports") / path for path in ("sources.conf", "macports.conf")]
            before = [path.read_bytes() for path in paths]
            steps('if (app.enabled("id:settings-macports-switch")) {\n' + press("settings-macports-switch")
                  + 'await app.waitFor("id:settings-macports-apply")\nawait app.scroll("id:setup-base-scroll", 495)\n'
                  + 'await app.wait(600)\n' + capture(1200, "macports")
                  + press("tab-editor") + press("tab-base") + 'await app.waitFor("id:settings-macports-apply")\n}\n')
            assert [path.read_bytes() for path in paths] == before
        steps(press("settings-theme") + 'await app.press("text:Dark Theme")\n' + press("settings-theme")
              + 'await app.press("text:System Theme")\n' + choose_language("fr - Français", "pagedown")
              + 'await app.waitFor("text:fr - Français")\n'
              + 'await app.waitFor("text:Langue")\nawait app.waitFor("text:Paramètres")\n' + capture(1200, "french"))
        saved(locale="fr", theme="system", proxy=expected_proxy)
        for alias, canonical, text in (("zh_TW", "zhhant", "語言"), ("pt_BR", "pt-br", "Idioma"), ("zh-CN", "zh-CN", "语言")):
            steps(choose_language(f"Alias {alias}", "end")
                  + f'await app.waitFor("text:{text}")\n')
            saved(locale=canonical, theme="system", proxy=expected_proxy)
        steps('await app.waitFor("text:zh - 中文-简体")\n' + press("settings-language")
              + 'await app.waitFor("role:option[Alias zh-CN]")\n'
              + 'expect(app.accessibility("role:option[zh - 中文-简体]").selected).toBe(true)\n'
              + 'expect(app.accessibility("role:option[Alias zh-CN]").selected).toBe(false)\n'
              + 'await app.keyboard.press("escape")\nawait app.wait(350)\n')
        steps(choose_language("General fixture", "end") + 'await app.waitFor("text:My Language")\n'
              + 'await app.waitFor("text:My Theme")\n')
        saved(locale="zz")
        (custom / "base.json").write_text(json.dumps({"lang": "Refreshed label", "theme": "Updated theme"}))
        steps(press("settings-language-refresh") + 'await app.waitFor("text:Refreshed label")\n')
        (custom / "base.json").write_text("[]")
        steps(press("settings-language-refresh") + 'await app.waitFor("id:message-text")\n'
              + 'expect(app.texts()).toContain("Refreshed label")\n')
        (custom / "base.json").write_text(json.dumps({"lang": "Reopened label"}))
        saved(locale="zz", accent=profile["accent"], editorConfig=profile["editorConfig"])

    # The saved dictionary can still load without a menu label. Its missing
    # option must not hide the popup arrow or select an unrelated language.
    (custom / "index.json").write_text(json.dumps({"lang": "zz"}))
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(open_page(1200, 800) + 'await app.waitFor("text:Reopened label")\n'
              + 'expect(app.value("id:settings-proxy")).toBe(' + json.dumps(command) + ')\n'
              + 'await app.waitUntil(() => app.enabled("id:settings-language-refresh"))\n'
              + check_menu(1200, "language", 37, missing=True))
        saved(locale="zz")
        steps('await app.wait(350)\n'
              + choose_language("zh - 中文-简体", "end") + 'await app.waitFor("text:语言")\n'
              + press("settings-theme") + 'await app.press("text:亮色")\n')
        saved(locale="zh-CN", theme="light", forceStart=True, autoCheck=False, proxy=expected_proxy)
        backup = settings.with_suffix(".saved")
        settings.rename(backup)
        settings.mkdir()
        try:
            steps(choose_language("en - English", "home", "pagedown")
                  + 'await app.waitFor("id:message-text")\nexpect(app.texts()).toContain("语言")\n')
            assert not list(settings.iterdir())
        finally:
            settings.rmdir()
            backup.rename(settings)
        saved(locale="zh-CN", theme="light", accent=profile["accent"])
        steps(scroll_to_edge(800, True) + press("settings-auto-hide")
              + 'expect(app.window("main").state()?.visible).toBe(true)\n')
        committed = saved(autoHide=True)
    # Reuse the actual file written by the UI. Hiding is a startup action,
    # and the normal owner must remain mounted for the tray to restore.
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps('await app.waitUntil(() => app.window("main").state()?.visible === false)\n'
              'expect(app.windowIds()).toContain("main")\nexpect(app.dialogs().length).toBe(0)\n')
        assert json.loads(settings.read_text()) == committed
    # Compare the order of mixed-case codes, hyphens and underscores with
    # LanguageRepository's localeCompare in the original English UI.
    ordering = root / "ordering"
    ordering.mkdir()
    show_node_navigation(ordering)
    ordered_settings = ordering / "settings.json"
    ordered_profile = {"locale": "en", "theme": "light", "accent": "#409eff"}
    ordered_settings.write_text(json.dumps(ordered_profile))
    for code in ["zz", "qq-2", "qq_5", "qqa", "qB", "aX", "BB", "aa"]:
        folder = ordering / "lang" / code
        folder.mkdir(parents=True)
        (folder / "index.json").write_text(json.dumps({"lang": code, "label": "Fixture " + code}))
    with live_window("App.tsx", ordering, env=env, startup_timeout=1200) as steps:
        steps(open_page(1200, 800) + '''await app.waitUntil(() => app.enabled("id:settings-language-refresh"))
await app.press("id:settings-language")
await app.waitFor("id:settings-language-menu-arrow")
await app.keyboard.press("end")
await app.waitFor("text:Fixture zz")
await app.wait(450)
const labels = app.texts().filter(t => t.startsWith("Fixture ")).map(t => t.slice(8))
console.log("custom ordering", JSON.stringify(labels))
expect(labels.join(" ")).toBe("aa aX BB qB qq_5 qq-2 qqa zz")
await app.keyboard.press("escape")
''')
    assert json.loads(ordered_settings.read_text()) == ordered_profile
    print("PASS General real navigation, independent proxy edits, floating drawers, toggles, sources, languages, reopen and rejected save")
