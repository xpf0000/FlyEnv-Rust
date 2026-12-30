"""Check the Tomcat SSL controls against Host/Tomcat/Edit.vue without saving or importing a CA."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window
from site_window import nav, prepare, press, wait

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--renderer-log", type=Path, required=True)
args = parser.parse_args()
folder = args.screenshots_dir.resolve()
folder.mkdir(parents=True, exist_ok=True)
reference = {}
for line in args.renderer_log.read_text().splitlines():
    if line.startswith("tomcat-helper "):
        _, code, state, data = line.split(" ", 3)
        reference[code, state] = json.loads(data)["boxes"]
assert len(reference) == 6


def check(base, locale, theme, width):
    home = base / "app"
    env = prepare(home, base)
    (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff")))
    lang = locale[:2]
    registry = home / "hosts/host.json"
    registry.write_text("[]")

    def shot(state):
        ids = ["save", "rewrite", "http", "ssl"]
        if state != "off":
            ids += ["auto"]
            if state == "manual":
                ids += ["cert", "key"]
            ids += ["https"]
        boxes = reference[lang, state]
        assert len(ids) == len(boxes)
        image = folder / f"native-tomcat-{lang}-{state}.png"
        return f"""
{{
  await app.wait(500)
  const end = () => app.layout("id:tc-{ids[-1]}").y
  const target = {boxes[-1][1]}
  console.log("Before scroll", end())
  for (let attempt=0; attempt<3 && Math.abs(end()-target)>1; attempt++) {{
    await app.scroll("id:tc-edit-scroll",Math.round(end()-target))
    await app.wait(1600)
  }}
  await app.hover("id:tc-close")
  await app.wait(400)
  const ids = {json.dumps(ids)}
  const expected = {json.dumps(boxes)}
  const actual = ids.map(id=>{{
    const {{x,y,width,height}} = app.layout("id:tc-"+id)
    return [x,y,width,height]
  }})
  const delta = actual.map((row,i)=>row.map((v,j)=>v-expected[i][j]))
  console.log("Tomcat {lang} {state}",JSON.stringify(actual), "delta", JSON.stringify(delta))
  await app.screenshot({json.dumps(str(image))})
  expect(app.count("id:tc-cert")).toBe({int(state == 'manual')})
  expect(app.count("id:tc-https")).toBe({int(state != 'off')})
  expect(delta.every(row=>row.every(v=>Math.abs(v)<=2))).toBe(true)
}}
"""

    with live_window("App.tsx", home, env=env, startup_timeout=600,
                     reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
        step(nav + f'await app.setViewport({width},800)\nawait app.wait(600)\n'
             + 'await app.hover("id:site-project")\n' + press("site-project-tomcat") + press("tc-add")
             + wait("tc-save"))
        step(shot("off"))
        step(press("tc-ssl") + wait("tc-cert") + shot("manual"))
        step(press("tc-auto") + shot("auto"))
        assert json.loads(registry.read_text()) == []
        assert not (home / "hosts/certificates").exists()


for locale, theme, width in [("en", "light", 1200), ("zh-CN", "dark", 800)]:
    with tempfile.TemporaryDirectory(prefix="flyenv-tomcat-ssl-", dir="/tmp") as directory:
        check(Path(directory).resolve(), locale, theme, width)
