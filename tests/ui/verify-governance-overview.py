"""Compare configuration and log rails in native windows, including a failed file read."""
import argparse
import json
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory

from governance_window import PROFILES, fixture, press, wait
from native_window import live_window

streams = runpy.run_path(str(Path(__file__).with_name("verify-governance.py")))["streams"]


def capture(folder, name):
    return f'await app.wait(250)\nawait app.screenshot({json.dumps(str(folder / (name + ".png")))})\n'


def widths(module, fontsize, cases, shots, stream=0):
    with TemporaryDirectory(prefix="flyenv-profile-") as tmp:
        home, run, env, bins = fixture(Path(tmp).resolve(), module, (1200, "zh", "light"))
        prefs = home / "settings.json"
        settings = json.loads(prefs.read_text())
        settings["editorConfig"].update(fontSize=fontsize, theme="vs-light")
        prefs.write_text(json.dumps(settings))
        tab, log, name, _ = streams(module, bins[0].parent.name)[stream]
        root = run / "server" / module
        (root / name).write_text("".join(
            json.dumps({"level": "info", "line": n, "msg": "reading service status " * 9}) + "\n"
            for n in range(288)))
        code = press("nav-" + module) + wait("tab-static") + press("tab-service") + wait("service-controls-heading")
        for index, (width, height) in enumerate(cases):
            code += f'await app.setViewport({width},{height})\n' + press("tab-config")
            code += wait("config-overview") + 'await app.waitUntil(()=>app.enabled("id:config-reveal"))\n'
            code += f'''{{
const conf = app.layout("id:config-overview")
const editor = app.layout("id:{module}-config-editor")
const save = app.layout("id:config-save")
const expected = 8 + Math.max(40, Math.min(120, Math.floor((editor.width + conf.width - 96) / ({fontsize} * .56 + 1))))
expect(Math.abs(conf.width - expected)).toBeLessThan(2)
'''
            suffix = f"{module}-{width}-{fontsize}" + ("-" + tab if stream else "")
            if (width, height) in cases[:index]:
                suffix += "-return"
            if shots:
                code += capture(shots, suffix + "-config")
            if stream and module in ("rnacos", "temporal"):
                code += press("tab-logs")
            code += press("tab-" + tab) + wait("log-overview") + wait(log)
            code += f'''await app.waitUntil(()=>app.enabled("id:log-find"))
await app.wait(250)
const rail = app.layout("id:log-overview")
const text = app.layout("id:{log}")
console.log("rail {suffix}", conf.width, rail.width, rail.x, save.y)
expect(rail.width).toBe(conf.width)
expect(rail.x).toBe(conf.x)
expect(Math.abs(rail.x - text.x - text.width)).toBeLessThan(2)
expect(app.layout("id:log-clear").y).toBe(save.y)
'''
            if shots:
                code += capture(shots, suffix + "-log")
            code += '}\n'
        with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
            step(code)


def failure(width, shots):
    with TemporaryDirectory(prefix="flyenv-profile-") as tmp:
        home, run, env, _ = fixture(Path(tmp).resolve(), "consul", (width, "zh", "light"))
        root = run / "server/consul"
        conf = root / "consul-2.json"
        saved = conf.read_bytes()
        conf.chmod(0o666)
        with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
            height = 800 if width == 1200 else 600
            code = f'await app.setViewport({width},{height})\n' + press("nav-consul") + wait("tab-static") + press("tab-config")
            code += f'''await app.waitFor("text:不可用")
await app.waitFor("text:重试")
expect(app.enabled("id:config-save")).toBe(false)
expect(app.enabled("id:config-search")).toBe(false)
expect(app.enabled("id:config-reload")).toBe(true)
expect(app.count("id:config-overview")).toBe(0)
const tool = app.layout("id:config-save")
console.log("refused {width}", tool.y)
expect(tool.y).toBeGreaterThan({height - 120})
expect(tool.y).toBe(app.layout("id:config-reload").y)
'''
            if shots:
                code += capture(shots, f"consul-{width}-refused")
            step(code)
            assert conf.read_bytes() == saved and conf.stat().st_mode & 0o777 == 0o666
            assert not (home / "consul/desktop-consul-2.json.source").exists()
            conf.chmod(0o644)
            step(press("config-retry") + wait("config-overview")
                 + 'await app.waitUntil(()=>app.enabled("id:config-search"))\n'
                 + 'expect(app.count("text:不可用")).toBe(0)\n'
                 + f'expect(app.layout("id:config-save").y).toBeGreaterThan({height - 120})\n'
                 + f'console.log("recovered {width}", app.layout("id:config-save").y)\n'
                 + (capture(shots, f"consul-{width}-recovered") if shots else ""))
            assert conf.read_bytes() == saved


def missing(width, shots):
    with TemporaryDirectory(prefix="flyenv-profile-") as tmp:
        home, _, env, _ = fixture(Path(tmp).resolve(), "consul", (width, "zh", "light"), empty=True)
        height = 800 if width == 1200 else 600
        with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
            step(f'await app.setViewport({width},{height})\n' + press("nav-consul") + wait("tab-static")
                 + press("tab-config") + wait("consul-config-editor") + wait("config-save")
                 + f'''expect(app.layout("id:config-save").y).toBeGreaterThan({height - 120})
for (const id of ["config-save", "config-search", "config-reveal", "config-reload"])
  expect(app.enabled("id:"+id)).toBe(false)
console.log("missing {width}", app.layout("id:config-save").y)
''' + (capture(shots, f"consul-{width}-empty") if shots else ""))
        with live_window("tests/ui/ConfigLoadingProbe.tsx", home, env=env, private_profile=True,
                         startup_timeout=1800) as step:
            step(f'await app.setViewport({width},{height})\n' + wait("config-retry")
                 + f'''const tool = app.layout("id:config-save")
expect(tool.y).toBeGreaterThan({height - 120})
for (const id of ["config-save", "config-search", "config-reveal", "config-reload"])
  expect(app.enabled("id:"+id)).toBe(false)
''' + (capture(shots, f"loading-{width}") if shots else "")
                 + press("finish-loading") + wait("loading-editor") + wait("config-overview")
                 + f'''await app.waitUntil(()=>app.enabled("id:config-search"))
expect(tool.y).toBe(app.layout("id:config-save").y)
console.log("loading {width}", tool.y, app.layout("id:config-save").y)
''' + (capture(shots, f"loaded-{width}") if shots else ""))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path)
    parser.add_argument("--module", choices=PROFILES, action="append")
    parser.add_argument("--failures", action="store_true")
    parser.add_argument("--sizes", action="store_true", help="Also cover the minimum and maximum rail widths")
    opt = parser.parse_args()
    folder = opt.screenshots_dir.resolve() if opt.screenshots_dir else None
    if folder:
        folder.mkdir(parents=True, exist_ok=True)
    if opt.failures:
        for viewport in (1200, 800):
            failure(viewport, folder)
            missing(viewport, folder)
    for name in opt.module or ([] if opt.failures else PROFILES):
        widths(name, 16, [(1200, 800), (800, 600), (1480, 800), (1200, 800)], folder)
        for index in range(1, len(streams(name, PROFILES[name][0][0]))):
            widths(name, 16, [(1200, 800)], folder, stream=index)
    if opt.sizes:
        widths("etcd", 24, [(980, 740)], folder)
        widths("etcd", 12, [(1480, 800)], folder)
