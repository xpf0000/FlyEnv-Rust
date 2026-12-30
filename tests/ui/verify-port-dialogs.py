"""Compare PortKill with the original Vue renderer, without executing any process action."""
import argparse
import json
from pathlib import Path
import tempfile
from native_window import live_window

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--renderer-log", type=Path, help="port-kill-renderer.log from verify-original-renderer.py")
parser.add_argument("--width",type=int,choices=(800,1200,1519))
parser.add_argument("--os", choices=("macos", "linux", "windows"))
args = parser.parse_args()
out = args.screenshots_dir.resolve()
out.mkdir(parents=True, exist_ok=True)

reference = {}
if args.renderer_log:
    for line in args.renderer_log.read_text().splitlines():
        if line.startswith(("macos ", "linux ", "windows ")):
            name, width, state, raw = line.split(" ", 3)
            reference[name, int(width), state] = json.loads(raw)
    assert len(reference) == 66, "Expected all original port tool captures"


sizes = [(1200,800), (800,640), (1519,934)]
for system, width, height in [(os, w, h) for os in ("macos", "linux", "windows") for w,h in sizes]:
    if args.width and args.width != width:
        continue
    if args.os and system != args.os:
        continue

    def capture(state):
        file = out / f"native-port-kill-{system}-{width}-{state}.png"
        controls = {
            "tools-detail-header": ".port-kill .nav",
            "port-autocomplete": ".port-kill .el-autocomplete", "port-search": ".port-kill .el-input-group__append",
            "port-kill-selected": ".port-kill .btn-cell > button", "port-table": ".port-kill .el-card",
        }
        if state == "history":
            controls["port-history-0"] = ".el-autocomplete-suggestion li"
        if state in ("selected","collapsed"):
            controls["port-row-5011"] = ".port-kill tr.el-table__row"
        if state.startswith("confirm"):
            controls = {"port-cancel": ".el-message-box__btns button"}
        if state in ("sudo", "success"):
            controls = {"port-terminal": ".app-xterm-exec-dialog .el-dialog__body > div",
                        "port-sudo-" + ("cancel" if state == "sudo" else "confirm"): ".dialog-footer button"}
        expected = {key: reference[system, width, state][selector][:4]
                    for key, selector in controls.items()} if reference else {}
        return f'''
await app.wait(400)
console.log({json.dumps([system,width,state])},JSON.stringify({json.dumps(list(controls))}.map(key=>app.layout("id:"+key))))
for (const [id, bounds] of Object.entries({json.dumps(expected)})) {{
  const box = app.layout("id:" + id)
  for (const [i, field] of ["x","y","width","height"].entries()) {{
    const difference = Math.abs(box[field] - bounds[i])
    if (difference > 2) throw Error(id+" "+field+" native="+box[field]+" Vue="+bounds[i])
  }}
}}
await app.screenshot({json.dumps(str(file))})
'''
    script = f'''
await app.setViewport({width},{height})
await app.waitFor("id:{system}")
await app.press("id:{system}")
await app.waitFor("id:tools-search")
await app.paste("id:tools-search",{{text:"PortKill"}})
await app.waitFor("id:tools-open-PortKill")
await app.press("id:tools-open-PortKill")
await app.waitFor("id:port-input")
expect(app.shows("id:tools-directory")).toBe({str(width!=800).lower()})
expect(app.shows("id:port-sudo")).toBe({str(system != "windows").lower()})
expect(app.accessibility("id:port-search").disabled).toBe(true)
expect(app.accessibility("id:port-kill-all").disabled).toBe(true)
''' + capture("empty") + '''
await app.type("id:port-input","8133")
await app.waitFor("id:port-history-1")
''' + capture("history") + '''
await app.press("id:port-history-0")
await app.waitFor("id:port-select-5011")
await app.press("id:port-select-5011")
expect(String(app.accessibility("id:port-select-5012").checked)).toBe("true")
expect(String(app.accessibility("id:port-select-5020").checked)).toBe("false")
expect(app.layout("id:port-command-5012").x).toBe(app.layout("id:port-command-5011").x)
'''
    if system != "windows":
        script += 'await app.press("id:port-sudo")\n'
    script += capture("selected") + """
await app.press("id:port-expand-5011")
expect(app.shows("id:port-select-5012")).toBe(false)
""" + capture("collapsed") + """
await app.press("id:port-expand-5011")
await app.waitFor("id:port-select-5012")
expect(String(app.accessibility("id:port-select-5012").checked)).toBe("true")
"""
    select = script
    script = ""
    for mode, state in [("selected", "confirm"), ("all", "confirm-all")]:
        script += f'await app.press("id:port-kill-{mode}")\nawait app.waitFor("id:port-cancel")\n'
        script += capture(state)
        script += 'await app.press("id:port-cancel")\nawait app.wait(300)\n'
    approval = '''
await app.press("id:port-kill-selected")
await app.waitFor("id:port-approve")
await app.press("id:port-approve")
'''
    if system == "windows":
        script += approval + '''
await app.waitFor("text:5011,5012 ok 0")
expect(app.shows("id:port-sudo-dialog")).toBe(false)
'''
    else:
        script += approval + '''
await app.waitFor("id:port-sudo-cancel")
''' + capture("sudo") + '''
await app.press("id:port-sudo-cancel")
await app.waitUntil(()=>app.texts().some(text=>text.includes("5011,5012 error 1")))
await app.wait(350)
''' + approval + '''
await app.waitFor("id:port-sudo-confirm",{timeout:5000})
''' + capture("success") + '''
await app.press("id:port-sudo-confirm")
await app.waitFor("text:5011,5012 error 1 5011,5012 ok 2")
'''
    with tempfile.TemporaryDirectory(prefix="flyenv-port-proof-") as tmp:
        with live_window("tests/ui/PortKillProbe.tsx", Path(tmp), startup_timeout=900) as steps:
            steps(select)
            steps(script)
            # Editing an already searched port and clicking a destructive
            # action can arrive before the delayed blur callback.
            steps("""
await app.waitFor("id:port-select-5011")
await app.press("id:port-select-5011")
expect(app.accessibility("id:port-kill-selected").disabled).toBe(false)
await app.paste("id:port-input",{text:" "})
await app.keyboard.press("mod+a")
await app.type("id:port-input","9")
await app.waitUntil(()=>app.value("id:port-input")==="9")
expect(app.shows("id:port-history")).toBe(false)
await app.press("id:port-kill-selected")
await app.wait(350)
expect(app.shows("id:port-approve")).toBe(false)
if (app.shows("id:port-select-5011")) await app.press("id:port-search")
await app.waitUntil(()=>!app.shows("id:port-select-5011"))
expect(app.accessibility("id:port-kill-all").disabled).toBe(true)
expect(app.texts().some(text=>text.includes("empty "))).toBe(true)
""")
    print("PASS", system, "selection, confirmation, process stop, cleanup")
