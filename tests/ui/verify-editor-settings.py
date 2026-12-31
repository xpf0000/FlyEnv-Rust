"""Exercise saved font and editor preferences through the normal macOS UI."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()


def shot(name):
    if not args.screenshots_dir:
        return ""
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    file = (args.screenshots_dir / f"settings-ui-{name}.png").resolve()
    return f'await app.screenshot({json.dumps(str(file))})\n'


def press(name):
    target = json.dumps("id:" + name)
    return f'await app.waitFor({target})\nawait app.press({target})\n'


def replace(field, value):
    focus = press(field) if field.endswith("-filter") else f'await app.paste("id:{field}", {{text:" "}})\n'
    return (focus + 'await app.keyboard.press("mod+a")\n'
            + f'await app.paste("id:{field}", {{text:{json.dumps(value)}}})\n')


def choose_font(field, value):
    return (replace("settings-" + field + "-filter", value[:5] if value == "Default" else value)
            + 'await app.waitFor("text:AaBbCc")\n'
            + f'await app.press("text:{value}")\n')


enter = press("nav-settings") + press("tab-editor") + 'await app.waitFor("id:settings-editor-preview")\n'
with tempfile.TemporaryDirectory(prefix="flyenv-settings-ui-") as temp:
    base = Path(temp).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    env = application_environment(base, base / "fnm", base / "nvm")
    file = home / "settings.json"
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(enter + 'expect(app.accessibility("id:tab-vs-dark").selected).toBe(true)\n'
              + shot("light"))
        assert not file.exists()
        steps(choose_font("appFont", "Arial"))
        assert json.loads(file.read_text())["appFont"] == "Arial"
        steps(press("tab-base") + press("settings-theme") + 'await app.press("text:Dark Theme")\n'
              + press("settings-language") + 'await app.wait(300)\nawait app.keyboard.press("end")\n'
              + 'await app.waitFor("text:zh - 中文-简体")\nawait app.press("text:zh - 中文-简体")\n'
              + 'await app.setViewport(860,640)\nawait app.waitUntil(()=>app.layout("id:sidebar")?.width===45)\n'
              + press("tab-editor") + press("settings-codeFont-filter") + 'await app.waitFor("text:AaBbCc")\n'
              + shot("options"))
        steps(choose_font("codeFont", "Monaco") + press("tab-hc-light")
              + replace("settings-fontSize", "18") + replace("settings-lineHeight", "1.5")
              + 'await app.keyboard.press("enter")\n' + shot("dark")
              + 'await app.scroll("id:settings-ui",600)\n' + shot("preview")
              + '''await app.waitFor("id:log-overview")
const preview = app.layout("id:settings-editor-preview")
const rail = app.layout("id:log-overview")
const expected = 8 + Math.max(40, Math.min(120, Math.floor((preview.width + rail.width - 96) / (18 * .56 + 1))))
expect(Math.abs(rail.width - expected)).toBeLessThan(2)
expect(Math.abs(rail.x - preview.x - preview.width)).toBeLessThan(2)
''')
        saved = json.loads(file.read_text())
        assert saved["locale"] == "zh-CN" and saved["theme"] == "dark", saved
        assert saved["editorConfig"] == {"fontSize":18,"lineHeight":1.5,"theme":"hc-light"}, saved
        assert saved["codeFont"] == "Monaco" and saved["appFont"] == "Arial", saved
        steps(replace("settings-editor-preview","sample-only"))
        steps(press("nav-nginx") + press("tab-config") + 'await app.waitFor("id:nginx-config-editor")\n'
              + shot("config"))
        logs = home / "nginx/common/logs"
        logs.mkdir(exist_ok=True, parents=True)
        log = logs / "error.log"
        log.write_text("# private settings test\n[warn] fixture 8123\n")
        steps(press("tab-errorLog") + 'await app.waitFor("text:[warn] fixture 8123")\n'
              + shot("log") + 'await app.paste("id:nginx-error-log", {text:"no edits"})\n'
              + 'expect(app.texts().some(t=>t.includes("no edits"))).toBe(false)\n')
        assert log.read_text() == "# private settings test\n[warn] fixture 8123\n"
        assert json.loads(file.read_text()) == saved
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(enter + 'expect(app.accessibility("id:tab-hc-light").selected).toBe(true)\n'
              + 'expect(app.texts().join("").includes("sample-only")).toBe(false)\n')
        steps(replace("settings-fontSize", ".") + 'await app.keyboard.press("enter")\n')
        assert json.loads(file.read_text()) == saved
        backup = file.rename(base / "saved.json")
        file.mkdir()
        steps(press("tab-hc-black") + 'await app.waitUntil(()=>app.texts().some(t=>t.startsWith("操作失败")))\n'
              + 'expect(app.accessibility("id:tab-hc-light").selected).toBe(true)\n' + press("notice-close"))
        file.rmdir()
        backup.rename(file)
        steps(press("tab-hc-black") + 'await app.waitUntil(()=>app.accessibility("id:tab-hc-black").selected)\n')
        saved["editorConfig"]["theme"] = "hc-black"
        assert json.loads(file.read_text()) == saved
        steps(choose_font("codeFont", "Default"))
        saved["codeFont"] = ""
        assert json.loads(file.read_text()) == saved
    print("Editor fonts, theme, size, line height, preview isolation, reopen, invalid draft, failed write, retry and explicit clear verified")
