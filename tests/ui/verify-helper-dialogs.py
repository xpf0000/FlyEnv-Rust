"""Compare actual native controls with the isolated Vue renderer. No real installation."""
import argparse
import json
from pathlib import Path
import tempfile
from native_window import live_window

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--renderer-log", type=Path, help="helper-renderer.log from verify-original-renderer.py")
parser.add_argument("--width", type=int, choices=(1200,800,1519))
parser.add_argument("--os", choices=("macos","linux","windows","choice","confirm"))
args = parser.parse_args()
out = args.screenshots_dir.resolve()
out.mkdir(exist_ok=True, parents=True)

reference = {}
terminals = {}
if args.renderer_log:
    for line in args.renderer_log.read_text().splitlines():
        if line.startswith(("macos ", "linux ", "windows ")):
            os, width, state, raw = line.split(" ", 3)
            reference[os, int(width), state] = json.loads(raw)
        if line.startswith("terminal "):
            _, os, width, raw = line.split(" ", 3)
            terminal = json.loads(raw)
            terminals[os, int(width)] = f'{terminal["cols"]}x{terminal["rows"]}'
    assert len(reference) == 66, "Expected all original helper captures"
    assert len(terminals) == 6, "Capture the real Vue XTerm with --views helper"


def comparison(system, width, state):
    if not reference:
        return ""
    os = {"confirm": "macos", "choice": "windows"}.get(system, system)
    vue = reference[os, width, state]
    pairs = {}

    def compare(native, selector, tolerance=1.0):
        pairs[native] = [vue[selector][:4], tolerance]

    if state in ("settings", "enabled", "login-enabled"):
        if state == "settings":
            compare("setup-tabs", "[role=tablist]", 2)
            compare("setup-base-scroll", ".main-block > .el-scrollbar")
        compare("auto-start-row", ".row-2:has(.el-switch)")
        compare("auto-start-service", ".col:last-child .el-switch__core")
        if system == "windows":
            compare("auto-launch", ".el-switch__core")
    if state.endswith("-tip"):
        compare("helper-tooltip", ".el-popper[aria-hidden=false]", 2)
    elif state in ("enabled", "login-enabled"):
        pass
    elif state == "settings":
        if system == "windows":
            compare("helper-windows-settings", ".row-2:has(.reset-pass button, .windows-elevation-settings)")
            compare("helper-method-uac", ".el-radio-button__inner")
            compare("helper-method-helper", ".el-radio-button:last-child .el-radio-button__inner", 2)
        else:
            compare("helper-settings", ".row-2:has(.reset-pass button, .windows-elevation-settings)")
            compare("helper-fix", ".reset-pass button")
    elif state in ("loading", "finished"):
        compare("helper-pty", ".main-wapper")
        compare("helper-confirm", ".dialog-footer button")
    elif state == "confirm":
        compare("helper-question-message", ".el-message-box__message")
        compare("helper-question-cancel", ".el-message-box__btns button", 2)
    elif state == "choice":
        compare("helper-choice-body", ".el-dialog__body")
        compare("helper-choice-reason", ".choice-reason")
        compare("helper-choice-description", ".el-dialog__body p")
        compare("helper-choice-card-uac", ".choice-method")
        compare("helper-choice-card-helper", ".choice-method + .choice-method")
        compare("helper-choice-hint", ".choice-content > .choice-hint")
        compare("helper-choice-cancel", ".choice-footer button")
    else:
        compare("helper-method-uac", ".el-radio-button__inner")
        compare("helper-method-helper", ".el-radio-button:last-child .el-radio-button__inner", 2)
        compare("helper-disable" if state == "uac" else "helper-fix", ".method-toolbar button", 2)
    return f'''
for (const [id, [expected, tolerance]] of Object.entries({json.dumps(pairs)})) {{
  const box = app.layout("id:" + id)
  for (const [i, field] of ["x","y","width","height"].entries()) {{
    const difference = Math.abs(box[field] - expected[i])
    if (difference > tolerance) throw Error(id+" "+field+" native="+box[field]+" Vue="+expected[i])
  }}
}}
'''


for width, height in [(1200,800),(800,640),(1519,934)]:
    if args.width and args.width != width:
        continue
    for system in ("confirm","macos","choice","windows","linux"):
        if args.os and system != args.os:
            continue
        def capture(state, ids):
            path = out / f"native-helper-{system}-{width}-{state}.png"
            return f'''
await app.wait(400)
console.log({json.dumps([width,system,state])},JSON.stringify({json.dumps(ids)}.map(key=>app.layout("id:"+key))))
{comparison(system, width, state)}
await app.screenshot({json.dumps(str(path))})
'''
        def hover(state, target):
            return (f'await app.hover("id:{target}")\nawait app.wait(450)\n'
                    + capture(state, ["helper-tooltip"])
                    + 'await app.hover("id:auto-start-service")\nawait app.wait(450)\n')

        first_steps = ""
        script = f'''
await app.setViewport({width},{height})
await app.waitFor("id:{system}")
await app.press("id:{system}")
'''
        if system == "windows":
            script += """
await app.waitFor("id:auto-launch")
expect(String(app.accessibility("id:auto-launch").checked)).toBe("false")
await app.press("id:auto-launch")
await app.waitUntil(()=>String(app.accessibility("id:auto-launch").checked)==="true")
"""
            script += capture("login-enabled", ["auto-launch", "auto-start-service"])
            script += """
await app.press("id:auto-launch")
await app.waitUntil(()=>String(app.accessibility("id:auto-launch").checked)==="false")
"""
            script += hover("login-tip", "auto-launch-help")
        if system in ("macos","linux","windows"):
            script += '''
await app.waitFor("id:auto-start-service")
expect(String(app.accessibility("id:auto-start-service").checked)).toBe("false")
await app.press("id:auto-start-service")
await app.waitUntil(()=>String(app.accessibility("id:auto-start-service").checked)==="true")
'''
            script += capture("enabled", ["auto-start-row","auto-start-service"])
            script += '''
await app.press("id:auto-start-service")
await app.waitUntil(()=>String(app.accessibility("id:auto-start-service").checked)==="false")
'''
        if system in ("macos","linux"):
            script += capture("settings",["helper-settings","helper-fix"])
            script += (hover("auto-tip", "auto-start-help") if system == "macos"
                       else hover("scope-tip", "helper-title-help"))
            script += '''
await app.press("id:helper-fix")
await app.waitFor("id:helper-confirm")
expect(app.accessibility("id:helper-confirm").disabled).toBe(true)
expect(app.shows("id:helper-close")).toBe(false)
'''
            script += capture("loading",["helper-install","helper-pty","helper-confirm"])
            if terminals:
                script += f'''
const grid = app.accessibility("id:fixture-screen").label
console.log("Terminal grid",grid)
expect(grid).toBe({json.dumps(terminals[system, width])})
'''
            script += 'await app.waitFor("id:helper-close",{timeout:10000})\n'
            script += 'await app.waitUntil(()=>!app.shows("id:message-success"),{timeout:5500})\n'
            script += capture("finished",["helper-install","helper-close","helper-confirm"])
            script += 'await app.press("id:helper-confirm")\n'
        elif system=="confirm":
            script += 'await app.waitFor("id:helper-question-approve")\n'
            script += capture("confirm",["helper-question-title","helper-question-message","helper-question-cancel","helper-question-approve"])
            script += 'await app.press("id:helper-question-cancel")\n'
        elif system=="windows":
            script += capture("settings",["helper-windows-settings","helper-method-uac","helper-method-helper"])
            script += hover("title-tip", "helper-title-help")
            # With in-process screenshots, ten captures can exceed the 30s
            # step limit. Keep the same mounted window for both groups.
            first_steps, script = script, ""
            script += hover("uac-tip", "helper-method-uac")
            script += hover("helper-tip", "helper-method-helper")
            script += 'await app.press("id:helper-method-helper")\nawait app.waitFor("id:helper-fix")\n'
            script += 'await app.hover("id:auto-start-service")\nawait app.wait(450)\nexpect(app.shows("id:helper-tooltip")).toBe(false)\n'
            script += capture("helper",["helper-method-uac","helper-method-helper","helper-fix"])
            script += 'await app.press("id:helper-method-uac")\nawait app.waitFor("id:helper-disable")\n'
            script += 'await app.hover("id:auto-start-service")\nawait app.wait(450)\nexpect(app.shows("id:helper-tooltip")).toBe(false)\n'
            script += capture("uac",["helper-method-uac","helper-method-helper","helper-disable"])
            script += hover("disable-tip", "helper-disable")
        else:
            script += 'await app.waitFor("id:helper-choice-uac")\n'
            script += capture("choice",["helper-choice","helper-choice-body","helper-choice-cancel","helper-choice-uac",
                                       "helper-choice-reason","helper-choice-description","helper-choice-card-uac",
                                       "helper-choice-card-helper","helper-choice-hint"])
            script += 'await app.press("id:helper-choice-cancel")\n'
        with tempfile.TemporaryDirectory(prefix="flyenv-dialogs-") as tmp:
            with live_window("tests/ui/HelperCapture.tsx",Path(tmp),startup_timeout=900) as steps:
                if first_steps:
                    steps(first_steps)
                steps(script)
