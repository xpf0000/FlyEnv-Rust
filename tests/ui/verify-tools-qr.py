"""Exercise the normal QR Code Generator and native file dialogs in isolated macOS windows."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

HERE = Path(__file__).resolve().parent
HOST = "nsh-app-flyenv-native-macos-host"
INPUT = "id:qr-text"

PREFIX = "id:qr-"


def press(control):
    selector = json.dumps(PREFIX + control)
    return f'await app.waitFor({selector})\nawait app.press({selector})\n'


def replace(editor, value):
    selector = json.dumps(editor)
    return (f'await app.paste({selector}, {{text: " "}})\nawait app.keyboard.press("mod+a")\n'
            + (f'await app.paste({selector}, {{text: {json.dumps(value)}}})\n'
               if value else 'await app.keyboard.press("backspace")\n'))


def text(value):
    return f'await app.waitUntil(() => app.texts().includes({json.dumps(value)}), {{timeout: 16000}})\n'


def shot(output, name):
    return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(output / (name + ".png")))})\n'


def host_pid():
    command = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in command.splitlines() if len(line.split(None, 2)) == 3]
    runners = {pid for pid, parent, args in rows if parent == str(os.getpid())
               and Path(args.split()[0]).name == "nsh" and args.split()[1:3] == ["run", "App.tsx"]}
    [pid] = [pid for pid, parent, args in rows if parent in runners
             and f"/{HOST} --dev-server " in args and "--app-id com.flyenv.native.poc" in args]
    return pid


def choose(step, helper, control, action, path):
    with subprocess.Popen([helper, host_pid(), HOST, action, path]) as panel:
        step(press(control))
        assert panel.wait(timeout=25) == 0, f"Native QR panel helper returned {panel.returncode}"


def verify(base, output, width, stages, wifi=False):
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update({"tools": True, "node": False})
    visibility.write_text(json.dumps(flags))
    (home / "settings.json").write_text(json.dumps({
        "locale": "en" if width == 1200 else "zh-CN",
        "theme": "light" if width == 1200 else "dark", "accent": "#409eff"}))
    destination = base / "QR-Export"
    destination.mkdir()
    exported = destination / "qr-code.png"
    witness = destination / ("FlyEnv-Finder-Witness-" + base.name)
    witness.touch()
    helper = base / "drive-panel"
    decoder = base / "decode"
    for source, binary in [("packaged-application.swift", helper), ("http-serve-qr.swift", decoder)]:
        subprocess.run(["/usr/bin/swiftc", HERE / source, "-o", binary], check=True, timeout=120)

    def decode(image, expected):
        actual = subprocess.check_output([decoder, image], text=True).strip()
        assert actual == expected, (image, actual, expected)

    private_user = base / "user"
    private_user.mkdir()
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(private_user), CFFIXED_USER_HOME=str(private_user),
               ZDOTDIR=str(private_user), LANG="en_US.UTF-8")
    ready = 'await app.waitFor("id:qr-preview")\nawait app.waitUntil(() => app.enabled("id:qr-save"))\n'
    sample = "飞行测试-123"
    tool = "wifi-qr-code-generator" if wifi else "qr-code-generator"
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=False, reject_log=("rebuilt App.tsx", "sample123")) as step:
        step(f'await app.setViewport({width}, 800)\n'
             'await app.scroll("id:sidebar", 3000)\nawait app.waitFor("id:nav-tools")\n'
             'await app.press("id:nav-tools")\nawait app.waitFor("id:tools-search")\n'
             f'await app.type("id:tools-search","{tool}")\n'
             f'await app.waitFor("id:tools-open-{tool}")\n'
             f'await app.press("id:tools-open-{tool}")\n' + ('await app.waitFor("id:wifi-ssid")\n' if wifi else ready))
        if wifi:
            from wifi_qr import exercise
            exercise(step, output, width, stages, home, shot, ready, decode,
                     lambda action, path: choose(step, helper, "save", action, path), destination,
                     lambda path: subprocess.run([helper, host_pid(), HOST, "verify-qr-reveal", path], check=True, timeout=30))
            return
        if "default" in stages:
            step(shot(output, f"default-{width}") +
                 'expect(app.value("id:qr-text")).toBe("https://flyenv.com")\n'
                 'for (const id of ["card","text","foreground","background","level","preview","save"]) {\n'
                 'const frame = app.layout("id:qr-"+id)!\nconsole.log(id,JSON.stringify(frame))\n'
                 'expect(frame.clipped).toBe(false)\n}\n'
                 'expect(app.layout("id:qr-preview")!.width).toBe(192)\n'
                 'expect(app.layout("id:qr-card")!.height).toBe(478)\n')
            decode(output / f"default-{width}.png", "https://flyenv.com")
            print("QR1.default", width, "PASS", flush=True)

        if "controls" in stages:
            step(press("level") + 'await app.waitFor("role:option[quartile]")\n'
                 + shot(output, "levels") + 'await app.keyboard.press("escape")\n' + text("medium"))
            for level in ("low", "quartile", "high"):
                step(press("level") + f'await app.press("role:option[{level}]")\n' + text(level) + ready)
            step(press("foreground") + 'await app.waitFor("id:picker-area")\n'
                 'await app.drag("id:picker-area",{x:85,y:25})\n'
                 'await app.drag("id:picker-alpha",{x:80,y:0})\n'
                 + shot(output, "active") + 'await app.keyboard.press("escape")\n' + ready
                 + shot(output, "escaped") + press("foreground")
                 + 'await app.press("id:picker-clear")\n' + ready
                 + press("background") + 'await app.drag("id:picker-area",{x:-110,y:-85})\n'
                 'await app.press("id:picker-ok")\n' + ready + shot(output, "background")
                 + press("background") + 'await app.press("id:picker-clear")\n' + ready)
            step('await app.setViewport(800, 540)\nawait app.wait(300)\n'
                 'await app.scroll("id:qr-scroll",600)\nawait app.wait(400)\n'
                 'expect(app.layout("id:qr-save")!.clipped).toBe(false)\n' + shot(output,"scroll"))
            step(f'await app.setViewport({width},800)\nawait app.scroll("id:qr-scroll",-600)\n')
            print("QR2.controls PASS", flush=True)
        if "input" in stages:
            step('await app.clear("id:qr-text")\nawait app.wait(200)\n'
                 'expect(app.enabled("id:qr-save")).toBe(false)\n'
                 'await app.compose("id:qr-text","fei")\nexpect(app.value("id:qr-text")).toBe("fei")\nawait app.wait(250)\nexpect(app.enabled("id:qr-save")).toBe(false)\n'
                 'await app.compose("id:qr-text","")\nexpect(app.value("id:qr-text")).toBe("")\nawait app.type("id:qr-text","  ")\n'
                 'await app.wait(200)\nexpect(app.enabled("id:qr-save")).toBe(false)\n'
                 'await app.paste("id:qr-text",{text:"a".repeat(3000)})\n'
                 'await app.waitFor("id:qr-error")\nexpect(app.enabled("id:qr-save")).toBe(false)\n'
                 + shot(output, "error") + replace(INPUT,"  " + sample + "  ") + ready + shot(output, "unicode"))
            decode(output / "unicode.png", sample)
            print("QR3.input PASS", flush=True)
        if "navigation" in stages:
            step(press("level") + 'await app.press("role:option[high]")\n'
                 'await app.press("id:tools-favorite")\nawait app.wait(450)\n'
                 'await app.press("id:tools-home")\nawait app.waitFor("id:tools-featured-qr-code-generator")\n'
                 'await app.press("id:tools-featured-qr-code-generator")\n' + ready + text("medium")
                 + 'expect(app.value("id:qr-text")).toBe("https://flyenv.com")\n')
            assert json.loads(next(home.rglob("app.tools.json")).read_text())["like"] == ["qr-code-generator"]
            print("QR1.navigation PASS", flush=True)
        if {"save", "overwrite", "failure", "cancel"} & set(stages):
            step(replace(INPUT, "  " + sample + "  ") + ready + 'await app.wait(300)\n')
        if "cancel" in stages:
            choose(step, helper, "save", "cancel-save-panel", base)
            assert list(destination.iterdir()) == [witness]
            print("QR4.cancel PASS", flush=True)
        if "save" in stages:
            choose(step, helper, "save", "export-qr", destination)
            step('await app.wait(650)\n')
            data = exported.read_bytes()
            assert data[:8] == b"\x89PNG\r\n\x1a\n" and data[16:24] == (1024).to_bytes(4, "big") * 2
            decode(exported, sample)
            (output / "qr-code.png").write_bytes(data)
            subprocess.run([helper, host_pid(), HOST, "verify-qr-reveal", exported], check=True, timeout=30)
            print("QR4.save PASS", flush=True)
        if "overwrite" in stages:
            exported.write_bytes(b"original")
            choose(step, helper, "save", "export-qr-Cancel", destination)
            assert exported.read_bytes() == b"original"
            subprocess.run([helper, host_pid(), HOST, "cancel-save-panel", base], check=True, timeout=30)
            choose(step, helper, "save", "export-qr-Replace", destination)
            step('await app.wait(650)\n')
            decode(exported, sample)
            print("QR4.overwrite PASS", flush=True)
        if "failure" in stages:
            choose(step, helper, "save", "export-qr", home)
            step('await app.wait(350)\n' + shot(output, "failure") +
                 'expect(app.texts().some(t => t.includes("Save managed documents") && !t.includes("ownership"))).toBe(true)\n' +
                 'expect(app.enabled("id:qr-save")).toBe(true)\n')
            assert not (home / "qr-code.png").exists()
        if "failure" in stages and "error-only" not in stages:
            choose(step, helper, "save", "export-qr-new", destination)
            step('await app.wait(700)\n')
            decode(destination / "FlyEnv-Created-Config/qr-code.png", sample)
            assert witness.read_bytes() == b""
            print("QR4.failure+new PASS", flush=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--screenshots-dir", type=Path, required=True)
    cli.add_argument("--width", choices=[800, 1200], type=int, default=1200)
    cli.add_argument("--stages", nargs="+", default=["default"])
    cli.add_argument("--wifi", action="store_true")
    args = cli.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-qr-", dir="/tmp") as scratch:
        verify(Path(scratch).resolve(), output, args.width, args.stages, args.wifi)
