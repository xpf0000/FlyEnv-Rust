"""Compare the actual Hosts drawer against archived Hosts.vue. No system files are edited."""
import argparse
import json
from pathlib import Path
import tempfile
from native_window import live_window

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--renderer-log", type=Path, required=True)
args = parser.parse_args()
out = args.screenshots_dir.resolve()
out.mkdir(exist_ok=True, parents=True)
reference = {}
for line in args.renderer_log.read_text().splitlines():
    if line.startswith("manual "):
        _, width, state, data = line.split(" ", 3)
        reference[int(width), state] = json.loads(data)
assert len(reference) == 12

ids = ["hosts-nav", "hosts-main", "hosts-tools", "hosts-reveal", "hosts-save"]
with tempfile.TemporaryDirectory(prefix="flyenv-manual-hosts-") as directory:
    with live_window("tests/ui/ManualHostsCapture.tsx", Path(directory), startup_timeout=900) as steps:
        for width, height in [(1200, 800), (800, 640), (1519, 934)]:
            script = f'await app.setViewport({width},{height})\n'
            for state in ("ready", "read", "write", "reload"):
                expected = reference[width, state]
                receipt = json.dumps([expected["events"], expected["messages"]], ensure_ascii=False, separators=(",", ":"))
                path = out / f"native-manual-hosts-{width}-{state}.png"
                assert len(expected["frames"]) == len(ids)
                script += f'await app.waitFor("id:{state}")\nawait app.press("id:{state}")\n'
                if state != "read":
                    script += 'await app.waitFor("id:hosts-content")\n'
                    if state == "ready":
                        script += 'await app.press("id:hosts-reveal")\n'
                    else:
                        script += f'app.onDialog(() => "{"确定" if width == 800 else "Confirm"}")\n'
                        script += 'await app.press("id:hosts-save")\n'
                else:
                    script += 'await app.waitUntil(() => app.accessibility("id:hosts-save")?.disabled === true)\n'
                    script += 'await app.keyboard.press("mod+s")\n'
                for message in expected["messages"]:
                    script += f'await app.waitUntil(() => app.texts().includes({json.dumps(message)}))\n'
                script += f"""
await app.hover("id:hosts-main")
await app.wait(510)
expect(app.shows("id:hosts-content")).toBe({json.dumps(expected["loaded"])})
console.log("manual {width} {state}",JSON.stringify({json.dumps(ids)}.map(key => app.layout("id:" + key))))
await app.screenshot({json.dumps(str(path))})
for (const [id, frame] of Object.entries({json.dumps(dict(zip(ids,expected["frames"])))})) {{
  const box = app.layout("id:" + id)
  for (const [i, field] of ["x","y","width","height"].entries()) {{
    if (Math.abs(frame[i] - box[field]) > 1.125)
      throw Error("{width} {state} " + id + " " + field + " Vue=" + frame[i] + " NSH=" + box[field])
  }}
}}
await app.waitUntil(() => !app.shows("id:message-close"))
await app.wait(310)
await app.press("id:hosts-close")
await app.waitUntil(() => !app.shows("id:hosts-close"))
await app.waitUntil(() => app.texts().includes({json.dumps(receipt)}))
await app.wait(420)
"""
            steps(script)
