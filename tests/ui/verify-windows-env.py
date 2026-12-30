"""Compare Windows SystemEnv with Vue, using a private profile and synthetic PATH."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--renderer-log", type=Path, help="windows-env-renderer.log from verify-original-renderer.py")
parser.add_argument("--width", type=int, choices=(800, 1200, 1519))
args = parser.parse_args()
out = args.screenshots_dir.resolve()
out.mkdir(parents=True, exist_ok=True)
reference = {}
if args.renderer_log:
    for line in args.renderer_log.read_text().splitlines():
        if line.startswith("windows "):
            _, width, state, raw = line.split(" ", 3)
            reference[int(width), state] = json.loads(raw)
    assert len(reference) == 15, "Missing original SystemEnv captures"

for width, height in [(1200, 800), (800, 640), (1519, 934)]:
    if args.width and args.width != width:
        continue

    def capture(state):
        file = out / f"native-windows-env-{width}-{state}.png"
        controls = {
            "tools-detail-header": ".tools-system-env .nav",
            "env-add": ".el-form-item__label .el-button",
            "env-actions": ".el-form-item__label .el-button-group",
            "env-table": ".tools-system-env .el-table",
            "env-row-0": ".tools-system-env tr.el-table__row",
            "env-down-0": ".tools-system-env tr.el-table__row td:nth-child(3) button",
        }
        if state in ("add", "edit"):
            controls.update({"env-edit-field": ".el-dialog .el-input",
                             "env-edit-cancel": ".el-dialog .el-dialog__footer button"})
        if state == "remove":
            controls["env-popconfirm"] = ".el-popconfirm"
        if state == "dirty":
            controls["env-unsaved"] = ".el-badge__content.is-dot"
        expected = {key: reference[width, state][selector][:4]
                    for key, selector in controls.items()} if reference else {}
        return f'''
await app.wait(400)
console.log({json.dumps([width,state])},JSON.stringify({json.dumps(list(controls))}.map(key=>app.layout("id:"+key))))
await app.screenshot({json.dumps(str(file))})
for (const [id, bounds] of Object.entries({json.dumps(expected)})) {{
  const box = app.layout("id:" + id)
  for (const [i, field] of ["x","y","width","height"].entries()) {{
    const difference = Math.abs(box[field] - bounds[i])
    if (difference > 2) throw Error(id+" "+field+" native="+box[field]+" Vue="+bounds[i])
  }}
}}
'''
    setup = f'''
await app.setViewport({width},{height})
await app.waitFor("id:windows")
await app.press("id:windows")
await app.waitFor("id:tools-search")
await app.paste("id:tools-search",{{text:"SystemEnv"}})
await app.waitFor("id:tools-open-SystemEnv")
await app.press("id:tools-open-SystemEnv")
await app.waitFor("id:env-row-2")
expect(app.accessibility("id:env-save").disabled).toBe(true)
expect(app.accessibility("id:env-delete-0").disabled).toBe(true)
expect(app.accessibility("id:env-up-0").disabled).toBe(true)
expect(app.accessibility("id:env-down-2").disabled).toBe(true)
''' + capture("ready") + '''
await app.press("id:env-add")
await app.waitFor("id:env-folder")
''' + capture("add") + '''
await app.press("id:env-edit-cancel")
await app.wait(300)
await app.press("id:env-edit-1")
await app.waitFor("id:env-edit-cancel")
''' + capture("edit") + '''
await app.press("id:env-edit-cancel")
await app.wait(300)
await app.press("id:env-up-1")
await app.waitFor("id:env-unsaved")
expect(app.accessibility("id:env-delete-1").disabled).toBe(true)
''' + capture("dirty") + '''
await app.press("id:env-cancel")
await app.wait(300)
expect(app.shows("id:env-unsaved")).toBe(false)
await app.press("id:env-delete-1")
await app.waitFor("id:env-remove")
''' + capture("remove")
    actions = r'''
await app.press("id:env-remove")
await app.waitFor("id:env-unsaved")
expect(app.shows("id:env-row-2")).toBe(false)
await app.press("id:env-cancel")
await app.waitFor("id:env-row-2")
await app.hover("id:env-value-1")
await app.wait(400)
expect(app.shows("id:env-overflow-tip")).toBe(false)
await app.press("id:env-value-1")
await app.waitFor("text:open C:\\FlyEnv\\bin")
await app.press("id:env-value-0")
await app.waitFor("text:copy %SystemRoot%\\system32")
await app.hover("id:env-raw-2")
await app.waitFor("id:env-invalid-tip")
await app.press("id:env-raw-2")
await app.waitFor("text:copy echo %MISSING%")
await app.press("id:env-properties")
await app.waitFor("text:sysdm")
await app.press("id:env-add")
await app.waitFor("id:env-edit-ok")
await app.press("id:env-edit-ok")
await app.waitFor("text:invalid")
await app.press("id:env-folder")
await app.wait(200)
await app.press("id:env-edit-ok")
await app.waitFor("id:env-row-3")
await app.press("id:env-save")
await app.waitFor("text:saved")
await app.waitUntil(()=>!app.shows("id:env-unsaved"))
expect(app.accessibility("id:env-save").disabled).toBe(true)
await app.press("id:env-down-0")
await app.wait(200)
await app.press("id:env-down-1")
await app.wait(200)
await app.press("id:env-down-2")
await app.wait(300)
await app.hover("id:env-value-3")
await app.wait(800)
await app.screenshot(fileForLongPath)
await app.waitFor("id:env-overflow-tip")
await app.press("id:env-cancel")
expect(app.accessibility("id:env-save").disabled).toBe(true)
'''
    actions = "const fileForLongPath = " + json.dumps(str(out / f"native-windows-env-{width}-overflow.png")) + "\n" + actions
    with tempfile.TemporaryDirectory(prefix="flyenv-env-proof-") as tmp:
        with live_window("tests/ui/WindowsEnvProbe.tsx", Path(tmp), startup_timeout=900) as steps:
            steps(setup)
            steps(actions)
    print("PASS", width, "SystemEnv protection, editing, ordering, removal, copy, save and refresh")
