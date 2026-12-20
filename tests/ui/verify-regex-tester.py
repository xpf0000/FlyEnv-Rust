"""Exercise Regex Tester through the isolated production Tools window."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window, root
from node_window import application_environment

out = root / "docs/v1/evidence/macos/regex-tester"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("cases", nargs="*")
cases = parser.parse_args().cases or ["wide","narrow","session","controls","diagram","long","classes"]


def edit(field, value):
    return f'await app.clear("id:{field}")\nawait app.paste("id:{field}",{{text:{json.dumps(value)}}})\n'


def check(field, value):
    return f'await app.waitUntil(()=>app.value("id:{field}")==={json.dumps(value)})\n'


def run(width, selected):
    narrow = width == 800
    with tempfile.TemporaryDirectory(prefix="flyenv-regex-") as directory:
        base = Path(directory).resolve()
        home = base / "data"
        home.mkdir()
        entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
        visible = {item["id"][7:]: False for item in entries if item["id"].startswith("module.")}
        visible["tools"] = True
        (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
        (home / "settings.json").write_text(json.dumps({
            "locale": "zh-CN" if narrow else "en", "theme": "dark" if narrow else "light", "accent": "#409eff",
        }))
        env = application_environment(base, base / "fnm", base / "nvm")
        with live_window("App.tsx", home, env=env, startup_timeout=900,
                         reject_log=("rebuilt App.tsx", "reloading", "connected, build 2", "regex-local-fixture")) as step:
            def shot(name):
                step(f'await app.wait(200)\nawait app.screenshot("{out}/app-{width}-{name}.png")')

            step(f'await app.setViewport({width},800)\nawait app.waitFor("id:nav-tools")\nawait app.press("id:nav-tools")\n'
                 'await app.waitFor("id:tools-search")\n' +
                 ('await app.type("id:tools-search","regex-tester")\nawait app.press("id:tools-open-regex-tester")\n' if narrow else
                  'await app.press("id:tools-aside-regex-tester")\n') +
                 'await app.waitFor("id:regex-pattern")\nawait app.waitFor("text:No match")')
            if selected in ("wide","narrow"):
                step(f'expect(app.texts()).toContain("{"正则测试" if narrow else "Regex Tester"}")\n'
                     'console.log("layout",...["pattern","g","v","text"].map(k=>app.layout("id:regex-"+k)))\n'
                     'expect(app.layout("id:regex-pattern").height).toBe(73)\n'
                     'expect(app.layout("id:regex-text").height).toBe(115)')
                shot("default")
                step(edit("regex-pattern","(ab)(12)") + edit("regex-text","ab12 ab12") +
                     'await app.waitFor("id:regex-row-5")\nawait app.scroll("id:regex-scroll",3000)\n'
                     'await app.wait(300)\nawait app.waitFor("text:ab12")\nconsole.log(app.texts().slice(-22))')
                shot("bottom")
                if not narrow:
                    step('await app.scroll("id:regex-scroll",-3000)\nawait app.wait(300)\n' +
                         edit("regex-pattern","[") + 'await app.waitFor("id:regex-error")\nawait app.waitFor("text:No match")')
                    shot("invalid")
                    step(edit("regex-pattern","ab") + 'await app.waitFor("id:regex-row-5")\nexpect(app.shows("id:regex-error")).toBe(false)')
            if selected == "controls":
                step('await app.compose("id:regex-pattern","fei")\n' + check("regex-pattern","fei") +
                     'await app.compose("id:regex-pattern","")\nawait app.type("id:regex-pattern","ab")\n' +
                     edit("regex-text","AB AB") + 'await app.press("id:regex-i")\nawait app.waitFor("id:regex-row-3")\n'
                     'await app.press("id:regex-g")\nawait app.waitFor("id:regex-row-0")\n'
                     'expect(app.shows("id:regex-row-3")).toBe(false)\n'
                     'await app.drag("id:regex-text-resize",{y:36})\nexpect(app.layout("id:regex-text").height>130).toBe(true)\n'
                     'await app.hover("id:regex-v")\nawait app.wait(1000)')
                shot("controls")
            if selected == "classes":
                pattern = r"[0\-9][\da][0-9]"
                step('await app.type("id:regex-pattern","old")\nawait app.keyboard.press("mod+a")\n'
                     f'await app.paste("id:regex-pattern",{{text:{json.dumps(pattern)}}})\n' +
                     check("regex-pattern",pattern) + edit("regex-text","-a5 4a5") +
                     'await app.waitFor("id:regex-row-0")\nexpect(app.shows("id:regex-row-4")).toBe(false)\n'
                     'await app.scroll("id:regex-scroll",3000)\nawait app.wait(400)')
                shot("classes")
            if selected == "long":
                step(edit("regex-pattern","(abcde){2}" * 8 + "z+?") +
                     'await app.scroll("id:regex-scroll",3000)\nawait app.wait(400)\n'
                     'await app.scroll("id:regex-diagram",2500)\nawait app.wait(400)')
                shot("long")
            if selected == "diagram":
                step(edit("regex-pattern","(ab|cd)+[0-9]?") + edit("regex-text","abcd2") +
                     'await app.waitFor("id:regex-row-0")\nawait app.scroll("id:regex-scroll",3000)\nawait app.wait(400)')
                shot("branch")
            if selected == "session":
                step('expect(app.layout("id:tools-aside-regex-tester").y>app.layout("id:tools-aside-regex-cheatsheet").y).toBe(true)\n'
                     'await app.press("id:tools-favorite")\nawait app.waitFor("id:tools-aside-favorite-regex-tester")\n' +
                     edit("regex-pattern","regex-local-fixture") + edit("regex-text","regex-local-fixture") +
                     'await app.press("id:tools-home")\nawait app.press("id:tools-aside-favorite-regex-tester")\n' +
                     check("regex-pattern","regex-local-fixture") + 'await app.waitFor("id:regex-row-0")')
        if selected == "session":
            with live_window("App.tsx", home, env=env, reject_log=("reloading","connected, build 2")) as step:
                step('await app.setViewport(1280,800)\nawait app.waitFor("id:nav-tools")\nawait app.press("id:nav-tools")\n'
                     'await app.waitFor("id:tools-aside-favorite-regex-tester")\nawait app.press("id:tools-aside-favorite-regex-tester")\n' +
                     check("regex-pattern","") + check("regex-text",""))
            for path in home.rglob("*"):
                if path.is_file() and not path.is_symlink():
                    assert b"regex-local-fixture" not in path.read_bytes()
        print(selected, "passed", flush=True)


for case in cases:
    run(800 if case == "narrow" else 1280, case)
