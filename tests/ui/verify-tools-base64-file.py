"""Isolated production AppKit window. Run panels through base64-file-clipboard.swift."""
import base64
import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from native_window import live_window, root
from node_window import application_environment

HOST = "nsh-app-flyenv-native-macos-host"
TOOL = "base64-file-converter"
DATA = "data:application/octet-stream;base64,AP/+gA=="
PNG = "data:image/png;base64," + base64.b64encode((root / "assets/tray-active.png").read_bytes()).decode()


def verify(width, output, mode):
    narrow = width == 800
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-base64-") as directory:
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
        if os.getenv("FLYENV_PANEL_HOME"):
            user = Path(os.environ["FLYENV_PANEL_HOME"]).resolve()
            assert user.parent == Path("/private/tmp") and user.name.startswith("flyenv-b64-user-")
            env.update(HOME=str(user), CFFIXED_USER_HOME=str(user), ZDOTDIR=str(user), LANG="en_US.UTF-8")
        with live_window("App.tsx", home, env=env, startup_timeout=900, background=mode != "panels",
                         reject_log=("rebuilt App.tsx", "reloading", "connected, build 2")) as step:
            def shot(state):
                step(f'await app.wait(300)\nawait app.screenshot({json.dumps(str(output / f"{width}-{state}.png"))})')

            step(f'''await app.setViewport({width},800)
            await app.waitFor("id:nav-tools")
            await app.press("id:nav-tools")
            await app.waitFor("id:tools-search")
            await app.type("id:tools-search","base64-file")
            await app.waitFor("id:tools-open-{TOOL}")
            await app.press("id:tools-open-{TOOL}")
            await app.waitFor("id:b64-input")
            expect(app.texts()).toContain("{'Base64 文件转换器' if narrow else 'Base64 File Converter'}")
            for (const id of ["decode","encode","input","open","output","copy"]) console.log(id,app.layout("id:b64-"+id))''')
            if mode == "portrait":
                portrait(step)
                return
            if mode == "preview":
                preview(step, shot)
                return
            if mode == "layout":
                step(f"""const a = app.layout("id:b64-decode"), b = app.layout("id:b64-encode")
                expect(a.height).toBe(265)
                expect(b.height).toBe(428)
                expect(a.width).toBe(b.width)
                expect(app.layout("id:b64-input").height).toBe(115)
                expect(app.layout("id:b64-open").height).toBe(149)
                if ({width} >= 1280) {{
                    expect(b.x).toBe(a.x + a.width + 12)
                    expect(b.y).toBe(a.y)
                }} else {{
                    expect(b.y).toBe(a.y + a.height + 12)
                    expect(b.x).toBe(a.x)
                }}""")
                shot("empty")
                step('''await app.type("id:b64-input","AB==")
                await app.waitFor("text:Invalid base 64 string")
                await app.press("id:b64-preview")
                await app.waitFor("text:Invalid base 64 string image")
                console.log("invalid",app.layout("id:b64-decode"))''')
                shot("invalid")
                if narrow:
                    step('''await app.paste("id:b64-input",{text:"x"})
                    await app.keyboard.press("mod+a")
                    await app.paste("id:b64-input",{text:"data:image/png;base64,YQ=="})
                    expect(app.enabled("id:b64-save")).toBe(true)
                    expect(app.count("text:Invalid base 64 string image")).toBe(0)
                    await app.press("id:b64-preview")
                    await app.waitFor("text:Invalid base 64 string image")
                    expect(app.enabled("id:b64-save")).toBe(true)''')
                return
            if mode == "panels":
                panels(step, base)
                return
            workflow(step, base, shot)


def portrait(step):
    fixture = root / "docs/v1/evidence/macos/tray-modern-panel.png"
    data = "data:image/png;base64," + base64.b64encode(fixture.read_bytes()).decode()
    step(f'''await app.paste("id:b64-input",{{text:"{data}"}})
    await app.press("id:b64-preview")
    await app.waitUntil(()=>app.layout("id:b64-image")?.height > 500)
    const img = app.layout("id:b64-image")
    console.log("portrait", img)
    expect(Math.abs(img.height - img.width * 870 / 540) <= 1).toBe(true)
    await app.scroll("id:b64-scroll",1500)
    await app.wait(400)
    expect(app.layout("id:b64-save").clipped).toBe(false)
    expect(app.layout("id:tools-detail-header").clipped).toBe(false)
    await app.scroll("id:b64-scroll",-1500)
    await app.wait(400)
    await app.paste("id:b64-input",{{text:" "}})
    await app.waitUntil(()=>app.layout("id:b64-decode").height===265)
    expect(app.count("id:b64-image")).toBe(0)''')


def preview(step, shot):
    fixture = root / "docs/v1/evidence/macos/base64-file-converter/original/original-tools-base64-file-1440-empty.png"
    data = "data:image/png;base64," + base64.b64encode(fixture.read_bytes()).decode()
    step(f'''await app.paste("id:b64-input",{{text:"{data}"}})
    await app.press("id:b64-preview")
    await app.waitFor("id:b64-image")
    await app.wait(600)
    console.log("preview", app.layout("id:b64-image"), app.layout("id:b64-save"))''')
    shot("preview")
    for change in ["", 'await app.press("id:tools-fold")', 'await app.setViewport(800,800)']:
        step(change + '''
        await app.wait(450)
        const input = app.layout("id:b64-input"), img = app.layout("id:b64-image")
        const save = app.layout("id:b64-save")
        console.log("resized", input, img, save)
        expect(img.width).toBe(input.width)
        expect(Math.abs(img.height - img.width * 1600 / 2880) <= 1).toBe(true)
        expect(Math.abs(save.y - img.y - img.height - 16) <= 1).toBe(true)
        expect(save.clipped).toBe(false)''')
    step(f'''await app.paste("id:b64-input",{{text:" "}})
    await app.keyboard.press("mod+a")
    await app.paste("id:b64-input",{{text:"{PNG}"}})
    expect(app.count("id:b64-image")).toBe(0)
    await app.press("id:b64-preview")
    await app.waitUntil(()=>app.layout("id:b64-image")?.height===32)
    expect(app.layout("id:b64-image").width).toBe(32)
    await app.scroll("id:b64-scroll",1500)
    await app.wait(350)
    expect(app.layout("id:b64-copy").clipped).toBe(false)''')


def workflow(step, base, shot):
    source = base / "文件 #.bin"
    source.write_bytes(bytes([0, 255, 254, 128]))
    empty = base / "empty.txt"
    empty.touch()
    step(f'''await app.paste("id:b64-input",{{text:"{PNG}"}})
    await app.press("id:b64-preview")
    await app.waitFor("id:b64-image")
    await app.wait(600)
    console.log("loaded",app.layout("id:b64-image"))
    expect(app.layout("id:b64-image").height).toBe(32)
    await app.dropFiles("id:b64-drop",{json.dumps([source.as_uri(), empty.as_uri()])})
    await app.waitUntil(()=>app.value("id:b64-output")==="{DATA}")
    await app.scroll("id:b64-scroll",800)
    await app.wait(350)
    expect(app.layout("id:b64-copy").clipped).toBe(false)''')
    shot("drop")
    step(f'''try {{ await app.paste("id:b64-output",{{text:"x"}}) }} catch(e) {{ console.log(e.code) }}
    expect(app.value("id:b64-output")).toBe("{DATA}")
    await app.dropFiles("id:b64-drop",["{(base/'missing').as_uri()}"])
    await app.wait(500)
    console.log(app.texts().slice(-6))
    expect(app.value("id:b64-output")).toBe("{DATA}")
    await app.dropFiles("id:b64-drop",["{empty.as_uri()}"])
    await app.waitUntil(()=>app.value("id:b64-output")==="data:text/plain;base64,")
    await app.scroll("id:b64-scroll",-800)
    await app.wait(350)
    await app.paste("id:b64-input",{{text:"x"}})
    await app.keyboard.press("mod+a")
    await app.paste("id:b64-input",{{text:"中文"}})
    expect(app.count("id:b64-image")).toBe(0)
    expect(app.enabled("id:b64-save")).toBe(false)
    await app.press("id:tools-favorite")
    await app.press("id:tools-home")
    await app.waitFor("id:tools-featured-{TOOL}")
    await app.press("id:tools-featured-{TOOL}")
    await app.waitFor("id:b64-input")
    expect(app.value("id:b64-input")).toBe("")
    expect(app.value("id:b64-output")).toBe("")''')
    assert source.read_bytes() == bytes([0, 255, 254, 128]) and not empty.read_bytes()


def host_pid():
    command = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in command.splitlines() if len(line.split(None, 2)) == 3]
    runners = {pid for pid, parent, args in rows if parent == str(os.getpid())
               and Path(args.split()[0]).name == "nsh" and args.split()[1:3] == ["run", "App.tsx"]}
    [pid] = [pid for pid, parent, args in rows if parent in runners
             and f"/{HOST} --dev-server " in args and "--app-id com.flyenv.native.poc" in args]
    return pid


def panels(step, base):
    helper = base / "panel"
    subprocess.run(["swiftc", "tests/ui/packaged-application.swift", "-o", helper], check=True)
    destination = base / "Binary-Export"
    destination.mkdir()
    witness = destination / ("FlyEnv-Finder-Witness-" + base.name)
    witness.touch()
    source = base / "FlyEnv-Input.bin"
    binary = bytes([0, 255, 254, 128])
    source.write_bytes(binary)
    exported = destination / "base64.bin"

    def panel(control, action, path):
        print(action, flush=True)
        with subprocess.Popen([helper, host_pid(), HOST, action, path]) as driver:
            step(f'await app.press("id:b64-{control}")')
            assert driver.wait(timeout=30) == 0, driver.returncode
        if action == "export-base64-Cancel":
            # macOS returns to Save after cancelling the replacement sheet.
            assert exported.read_bytes() == binary
            subprocess.run([helper, host_pid(), HOST, "cancel-save-panel", base], check=True, timeout=30)
        step('await app.waitUntil(()=>app.enabled("id:b64-open"))')

    def copy(expected):
        step('await app.press("id:b64-copy")\nawait app.waitFor("text:Success")')
        assert subprocess.check_output(["pbpaste"]) == expected.encode()
        print("Pasteboard matched", repr(expected), flush=True)

    if os.getenv("FLYENV_BASE64_COPY"):
        if not os.getenv("SKIP_EMPTY_COPY"):
            copy("")
        panel("open", "import-base64", source)
        step(f'await app.waitUntil(()=>app.value("id:b64-output")==="{DATA}")')
        panel("open", "cancel-open-panel", base)
        step(f'expect(app.value("id:b64-output")).toBe("{DATA}")')
        copy(DATA)
        return

    if os.getenv("B64_PROTECTED_ONLY"):
        step('await app.paste("id:b64-input",{text:"YQ=="})')
    else:
        if os.getenv("B64_OVERWRITE_ONLY"):
            exported.write_bytes(binary)
        else:
            step(f'await app.paste("id:b64-input",{{text:"{DATA}"}})')
            panel("save", "cancel-save-panel", base)
            assert list(destination.iterdir()) == [witness]
            panel("save", "export-base64", destination)
            assert exported.read_bytes() == binary
            subprocess.run([helper, host_pid(), HOST, "verify-base64-reveal", exported], check=True)
        step('await app.paste("id:b64-input",{text:"x"})\nawait app.keyboard.press("mod+a")\n'
             'await app.paste("id:b64-input",{text:"Y Q==\\n"})')
        panel("save", "export-base64-Cancel", destination)
        assert exported.read_bytes() == binary
        panel("save", "export-base64-Replace", destination)
        assert exported.read_bytes() == b"a"
        # Let Finder finish activating before the next Save sheet requests focus.
        time.sleep(1)
    managed = base / "data" / "base64.bin"
    managed.write_bytes(b"protected")
    panel("save", "export-base64-Replace", managed.parent)
    step('await app.waitUntil(()=>app.texts().some(t=>t.includes("Save managed documents")))')
    assert managed.read_bytes() == b"protected"
    assert source.read_bytes() == binary and not witness.read_bytes()
    print("Protected path rejected with original bytes preserved", flush=True)


if __name__ == "__main__":
    folder = Path(sys.argv[1]).resolve()
    folder.mkdir(parents=True, exist_ok=True)
    for w in sys.argv[3:]:
        verify(int(w), folder, sys.argv[2])
