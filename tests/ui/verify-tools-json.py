"""Exercise the normal JSON Converter and native file dialogs in isolated macOS windows."""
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
INPUT = "id:json-converter-input"
OUTPUT = "id:json-converter-output"
PREFIX = "id:json-converter-"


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
    step(press(control))
    subprocess.run([helper, host_pid(), HOST, action, path], check=True, timeout=150)


def verify(base, output, width, export_only):
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update({"tools": True, "node": False})
    visibility.write_text(json.dumps(flags))
    (home / "settings.json").write_text('{"locale":"en","theme":"light","accent":"#409eff"}\n')
    source = base / "FlyEnv-Input.json"
    source.write_text('{"imported":true}')
    empty = base / "FlyEnv-Empty.json"
    empty.touch()
    destination = base / "FlyEnv-Json-Export"
    destination.mkdir()
    exported = destination / "json-converter.json"
    witness = destination / ("FlyEnv-Finder-Witness-" + base.name)
    witness.touch()
    helper = base / "drive-panel"
    subprocess.run(["/usr/bin/swiftc", HERE / "packaged-application.swift", "-o", helper],
                   check=True, timeout=120)
    private_user = base / "user"
    private_user.mkdir()
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(private_user), CFFIXED_USER_HOME=str(private_user),
               ZDOTDIR=str(private_user), LANG="en_US.UTF-8")
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=False) as step:
        enter = ('await app.scroll("id:sidebar", 3000)\n'
                 'await app.waitFor("id:nav-tools")\nawait app.press("id:nav-tools")\n'
                 'await app.waitFor("id:tools-open-JsonParse")\nawait app.press("id:tools-open-JsonParse")\n'
                 'await app.waitFor("id:json-converter-page")\n')
        step(f'await app.setViewport({width}, 800)\n' + enter
             + 'await app.waitFor("id:json-converter-input")\nawait app.waitFor("id:json-converter-output")\n'
             + 'const size = app.window("main").state()?.contentBounds.size\n'
             + f'expect(size?.width).toBe({width})\n'
             + 'const controls = ["input", "output", "target", "open", "sort-asc", "sort-desc", "sort-none", "save", "splitter"]\n'
             + 'for (const id of controls) {\n'
             + '  const frame = app.layout("id:json-converter-" + id)\n'
             + '  expect(frame?.clipped).toBe(false)\n'
             + '  expect((frame?.width ?? 0) > 0).toBe(true)\n}\n'
             + 'const left = app.layout("id:json-converter-input")!\n'
             + 'const right = app.layout("id:json-converter-output")!\n'
             + 'expect(right.x >= left.x + left.width).toBe(true)\n'
             + replace(INPUT, '{\n  "z": 1,\n  "a": { "y": 2, "b": 3 }\n}')
             + text('    "z": 1,') + 'await app.waitFor("id:json-converter-left >> text:JSON")\n'
             + shot(output, f"json-converter-{width}-en-light-json"))
        if export_only:
            step(replace(OUTPUT, "Manually edited output") + text("Manually edited output"))
        else:
            step(press("target") + 'await app.waitFor("id:json-converter-target-search")\n'
                 + 'await app.waitFor("role:option[JSON Minify]")\n'
                 + shot(output, f"json-converter-{width}-target-open-en-light")
                 + 'await app.keyboard.press("Escape")\n'
                 + press("sort-asc") + text('        "b": 3,')
                 + press("target") + 'await app.press("role:option[JSON Minify]")\n'
                 + 'await app.waitUntil(() => app.value(' + json.dumps(OUTPUT) + ') === ' + json.dumps('{"z":1,"a":{"y":2,"b":3}}') + ', {timeout: 16000})\n'
                 + 'expect(app.value(' + json.dumps(INPUT) + ')).toBe(' + json.dumps('{\n  "z": 1,\n  "a": { "y": 2, "b": 3 }\n}') + ')\n'
                 + 'await app.wait(300)\n'
                 + 'await app.screenshot(' + json.dumps(str(output / f"json-converter-{width}-minified-en-light.png")) + ')\n'
                 + press("target") + 'await app.press("role:option[JSON]")\n'
                 + text('    "z": 1,'))
            step(replace(INPUT, '{"z":1,"a":{"y":2,"b":3}}')
                 + text('    "z": 1,') + press("add-tab")
                 + replace(INPUT, '{"second":true}') + text('    "second": true')
                 + press("tab-tab-1") + text('    "z": 1,')
                 + press("tab-tab-2") + text('    "second": true'))
            choose(step, helper, "open", "cancel-open-panel", base)
            step(text('    "second": true'))
            choose(step, helper, "open", "import-private-json-converter", source)
            step(text('    "imported": true') + 'await app.waitFor("id:json-converter-left >> text:JSON")\n')
            choose(step, helper, "open", "import-private-json-converter", empty)
            step(text("Unidentified") + text("Parse failed") + press("remove-tab-tab-2")
                 + text('    "z": 1,') + replace(OUTPUT, "Manually edited output")
                 + text("Manually edited output"))
            choose(step, helper, "save", "cancel-save-panel", base)
            assert list(destination.iterdir()) == [witness]
            step(text("Manually edited output"))
        # Attach before confirming the panel so the short-lived toast is observable.
        step(press("save"))
        with subprocess.Popen([helper, host_pid(), HOST, "export-private-json-converter", destination]) as panel:
            step(text("Saved").replace("16000", "80000"))
            assert panel.wait(timeout=30) == 0
        assert exported.read_text() == "Manually edited output"
        subprocess.run([helper, host_pid(), HOST, "verify-json-converter-reveal", exported],
                       check=True, timeout=150)
        step('await app.setViewport(2400, 800)\nawait app.wait(200)\n'
             + 'const beforeSplit = app.layout("id:json-converter-input")!\n'
             + 'await app.drag("id:json-converter-splitter", {x: 710 - beforeSplit.width})\n'
             + 'await app.waitUntil(() => Math.abs(app.layout("id:json-converter-input")!.width - 720) <= 1)\n'
             + 'await app.wait(300)\n')
        assert source.read_text() == '{"imported":true}' and empty.read_bytes() == b""
        print(f"{width}px: editable export and Finder reveal verified.", flush=True)

    preference_files = list(home.rglob("app.tools.json"))
    assert len(preference_files) == 1, f"Expected one isolated tools preference file, found {preference_files}"
    preferences = json.loads(preference_files[0].read_text())
    assert preferences["jsonSplitWidth"] == 720

    with live_window("App.tsx", home, env=env, startup_timeout=900, background=False) as step:
        step('await app.setViewport(2400, 800)\n'
             'await app.scroll("id:sidebar", 3000)\n'
             'await app.waitFor("id:nav-tools")\nawait app.press("id:nav-tools")\n'
             'await app.waitFor("id:tools-open-JsonParse")\nawait app.press("id:tools-open-JsonParse")\n'
             'await app.waitFor("id:json-converter-page")\n'
             'await app.waitUntil(() => Math.abs(app.layout("id:json-converter-input")!.width - 720) <= 1)\n')
    print(f"{width}px: explicitly saved 720pt splitter persisted and was restored after reopening.", flush=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--screenshots-dir", type=Path, required=True)
    cli.add_argument("--export-only", action="store_true")
    cli.add_argument("--width", choices=[800, 1200], type=int)
    args = cli.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    for width in [args.width] if args.width else [800, 1200]:
        with tempfile.TemporaryDirectory(prefix="flyenv-json-converter-", dir="/tmp") as scratch:
            verify(Path(scratch).resolve(), output, width, args.export_only)
