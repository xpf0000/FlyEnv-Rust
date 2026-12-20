"""Test the mounted Tools page with AppKit keystrokes in an isolated data root."""
import argparse
import os
import subprocess
import time
import json
from pathlib import Path
import tempfile

from native_window import live_window, root
from node_window import application_environment


def verify(width, output, system_copy, hardware):
    narrow = width == 800
    with tempfile.TemporaryDirectory(prefix="flyenv-keycode-") as directory:
        base = Path(directory).resolve()
        home = base / "data"
        home.mkdir()
        entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
        visible = {item["id"].split(".", 1)[1]: False for item in entries if item["id"].startswith("module.")}
        visible["tools"] = True
        (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
        (home / "settings.json").write_text(json.dumps({
            "locale": "zh-CN" if narrow else "en", "theme": "dark" if narrow else "light", "accent": "#409eff",
        }))
        env = application_environment(base, base / "fnm", base / "nvm")
        with live_window("App.tsx", home, env=env, startup_timeout=900, background=not (system_copy or hardware),
                         reject_log=("rebuilt App.tsx", "reloading", "connected, build 2")) as steps:
            def shot(state):
                if output:
                    steps(f'await app.screenshot({json.dumps(str(output / f"{width}-{state}.png"))})')

            steps(f'await app.setViewport({width},800)\n'
                  'await app.waitFor("id:nav-tools")\nawait app.press("id:nav-tools")\n'
                  'await app.waitFor("id:tools-search")\nawait app.type("id:tools-search","Keycode")\n'
                  'await app.waitFor("id:tools-open-keycode-info")\n'
                  'expect(app.count("id:tools-open-mime-types")).toBe(0)\n'
                  'await app.press("id:tools-open-keycode-info")\nawait app.waitFor("id:keycode-card")\n'
                  'expect(app.count("id:keycode-key")).toBe(0)\n'
                  'console.log("empty",app.layout("id:keycode-card"))')
            steps(f'''const card = app.layout("id:keycode-card")
            expect(card.x).toBe({100 if narrow else 575})
            expect(card.y).toBe(152)
            expect(card.width).toBe({645 if narrow else 570})
            expect(card.height).toBe(159)
            expect(app.texts()).toContain("{'Keycode信息' if narrow else 'Keycode Info'}")''')
            shot("empty")
            steps('await app.keyboard.press("shift+a")\nconsole.log(app.texts().slice(-18))\n'
                  'await app.waitFor("id:keycode-key")\n'
                  'console.log("shift",app.layout("id:keycode-card"),app.layout("id:keycode-key-copy"))\n'
                  'for (const value of ["A","65","KeyA","0","Shift"]) expect(app.texts()).toContain(value)')
            steps('''expect(app.layout("id:keycode-card").height).toBe(203)
            expect(app.layout("id:keycode-key-copy").y).toBe(381)
            expect(app.layout("id:keycode-modifiers-copy").y).toBe(525)''')
            shot("shift")
            if hardware:
                rows = [line.split(None, 2) for line in subprocess.check_output(
                    ["ps", "-axo", "pid=,ppid=,command="], text=True).splitlines()]
                runners = {p for p, parent, cmd in rows if parent == str(os.getpid()) and "nsh run App.tsx" in cmd}
                pid, = [p for p, parent, cmd in rows if parent in runners and "flyenv-native-macos-host" in cmd]
                for code, expected in [(60, ["ShiftRight", "16", "2", "Shift"]), (82, ["Numpad0", "96", "3"]),
                                       (71, ["Clear", "NumLock", "12"]), (76, ["NumpadEnter", "13", "3"])]:
                    subprocess.run(["swift", "tests/ui/keycode-event.swift", pid, str(code)], check=True)
                    steps('console.log(app.texts().slice(-12))\n'
                          f'for (const value of {json.dumps(expected)}) expect(app.texts()).toContain(value)')
                return
            if system_copy:
                def copy(field, expected):
                    steps(f'await app.press("id:keycode-{field}-copy")\n'
                          'console.log(app.texts().slice(-5))')
                    for _ in range(30):
                        if subprocess.check_output(["/usr/bin/pbpaste"]) == expected.encode():
                            print("pasteboard", field, repr(expected), flush=True)
                            return
                        time.sleep(.05)
                    raise AssertionError(field)
                for field, expected in zip(("key", "keycode", "code", "location", "modifiers"),
                                           ("A", "65", "KeyA", "0", "Shift")):
                    copy(field, expected)
                steps('''await app.waitFor("text:Success")
                await app.keyboard.press("arrowleft")
                await app.waitFor("text:37")
                expect(app.texts()).toContain("None")''')
                copy("modifiers", "")
                return
            steps('''
            await app.press("id:keycode-card")
            await app.keyboard.press("b")
            await app.waitFor("text:KeyB")
            await app.press("id:tools-favorite")
            expect(app.texts()).toContain("KeyB")
            await app.keyboard.press("c")
            await app.waitFor("text:KeyC")
            const code = app.layout("id:keycode-code")
            await app.drag("id:keycode-code", {x: -code.width / 2})
            ''')
            shot("selection")
            steps('''
            await app.keyboard.press("d")
            await app.waitFor("text:KeyD")
            await app.press("id:tools-fold")
            expect(app.texts()).toContain("KeyD")
            await app.keyboard.press("f")
            await app.waitFor("text:KeyF")
            await app.press("id:tools-home")
            await app.waitFor("id:tools-featured-keycode-info")
            await app.keyboard.press("e")
            await app.press("id:tools-featured-keycode-info")
            await app.waitFor("id:keycode-card")
            expect(app.count("id:keycode-key")).toBe(0)
            await app.keyboard.press("enter")
            await app.waitFor("text:13")
            await app.press("id:tools-home")
            if (!app.shows("id:tools-aside-keycode-info")) await app.press("id:tools-fold")
            await app.press("id:tools-aside-keycode-info")
            await app.waitFor("id:keycode-card")
            expect(app.count("id:keycode-heading")).toBe(0)
            await app.keyboard.press("space")
            await app.waitFor("text:Space")
            await app.keyboard.press("tab")
            await app.waitFor("text:Tab")
            ''')
            assert json.loads((home / "tools/app.tools.json").read_text())["like"] == ["keycode-info"]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--width", type=int, choices=(800, 1200), default=1200)
    parser.add_argument("--hardware", action="store_true")
    parser.add_argument("--system-copy", action="store_true")
    parser.add_argument("--screenshots-dir", type=Path)
    args = parser.parse_args()
    if args.screenshots_dir:
        args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    verify(args.width, args.screenshots_dir and args.screenshots_dir.resolve(), args.system_copy, args.hardware)
