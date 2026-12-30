"""Drive Site > row > Vhost, including Finder, clean saves and reopening."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

from file_toolbar import file_toolbar
from native_window import live_window
from nginx_window import host_pid
from site_window import nav, prepare, press, show_site_navigation, wait

ENGINES = ("nginx", "caddy", "apache", "frankenphp")
EDITOR = "site-vhost-editor"


def check(base, output, bins, locale, theme, width, finder):
    saved_notice = (wait("notice-success")
                    + 'expect(app.texts().some(s=>s.includes("Stopped web servers")||s.includes("站点已保存。"))).toBe(false)\n'
                    + press("notice-close"))
    home = base / "app"
    env = prepare(home, base)
    show_site_navigation(home, **{name: True for name in ENGINES})
    env["PATH"] = os.pathsep.join([*(str(p.resolve(strict=True).parent) for p in bins), env["PATH"]])
    project = base / "web"
    project.mkdir()
    (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff")))
    registry = home / "hosts/host.json"
    rows = [dict(id="101", type="php", name="demo.test", alias="www.demo.test", root=str(project),
                 nginx=dict(rewrite=""), useSSL=False, autoSSL=False, ssl=dict(cert="", key=""),
                 port=dict(nginx=59101, apache=59102, caddy=59103, frankenphp=59104))]
    registry.write_text(json.dumps(rows))
    initial = registry.read_bytes()
    title = "Vhost配置文件" if locale == "zh-CN" else "Vhost Config File"
    saved = {}
    files = {engine: home / "hosts/vhost" / engine / "101.conf" for engine in ENGINES}
    if finder:
        helper = base / "verify-selection"
        subprocess.run(["swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", helper],
                       check=True, timeout=120)
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=not finder,
                     reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
        step(nav + f'await app.setViewport({width},800)\nawait app.wait(800)\n' + wait("site-menu-101"))
        for index, engine in enumerate(ENGINES):
            open_file = (press("site-menu-101") + press("site-config-" + engine + "-101")
                         + wait(EDITOR) + 'await app.wait(500)\n')
            step(open_file)
            if index == 0:
                saved = {k: path.read_text() for k, path in files.items()}
                assert all(len(text) > 120 for text in saved.values())
                assert (home / "hosts/vhost/rewrite/101.conf").is_file()
                (output / (locale + "-rows.json")).write_text(json.dumps(
                    dict(saved=rows, engines=ENGINES, vhosts=saved, locale=locale)))
            expected = saved[engine]
            file = files[engine]
            shot = output / f"native-vhost-{locale[:2]}-{engine}.png"
            step(f'''await app.waitFor("text:{title}")
const editor = "id:site-vhost-editor"
expect(app.value(editor)).toBe({json.dumps(expected)})
const ids = ["site-vhost-drawer","site-vhost-nav","site-vhost-editor","site-vhost-tools","config-reveal","config-save"]
const rects = ids.map(id=>app.layout("id:"+id))
console.log("{locale} {engine}",JSON.stringify(rects.map(r=>[r.x,r.y,r.width,r.height])))
const [drawer,nav,code,tools,folder,save] = rects
expect(drawer.x).toBe({width / 4})
expect(drawer.width).toBe({width * .75})
expect(nav.height).toBe(55)
expect(code.y).toBe(55)
expect(code.height).toBe(685)
expect(tools.height).toBe(60)
expect(folder.x).toBe(drawer.x+20)
expect(save.x).toBe(folder.x+51)
expect(app.enabled("id:config-save")).toBe(true)
for(const id of ["config-import","config-export","config-default","config-refresh"]) expect(app.count("id:"+id)).toBe(0)
{file_toolbar(right="drawer.x+drawer.width-20")}
await app.screenshot({json.dumps(str(shot))})
''')
            if finder:
                (file.parent / ("FlyEnv-Finder-Witness-" + file.parent.parent.name)).touch()
                step(press("config-reveal"))
                subprocess.run([helper, host_pid(), "nsh-app-flyenv-native-macos-host", "verify-site-reveal", file],
                               check=True, timeout=25)
            if index == 0:
                if finder:
                    subprocess.run([helper, host_pid(), "nsh-app-flyenv-native-macos-host", "press-vhost-backdrop", file],
                                   check=True, timeout=25)
                step('await app.wait(400)\n'
                     + 'expect(app.count("id:site-vhost-drawer")).toBe(1)\n'
                     + press("config-save") + saved_notice
                     + wait(EDITOR) + 'await app.wait(300)\n')
                assert file.read_text() == expected
            updated = expected + f"\n# edited {engine} " + "x" * 140 + "\n# last line\n"
            if index == 0:
                updated += "".join(f"# 行 {n:03d}\n" for n in range(320))
            action = press("config-save") if index % 2 else 'await app.keyboard.press("mod+s")\n'
            step('await app.paste("id:site-vhost-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                 + f'await app.paste("id:site-vhost-editor",{{text:{json.dumps(updated)}}})\n'
                 + f'expect(app.value("id:site-vhost-editor")).toBe({json.dumps(updated)})\n'
                 + action + saved_notice + wait(EDITOR)
                 + 'await app.waitUntil(()=>app.enabled("id:config-save"))\n' + press("site-vhost-close")
                 + 'await app.waitUntil(()=>!app.count("id:site-vhost-drawer"))\n')
            assert file.read_text() == updated
            step(open_file + f'expect(app.value("id:{EDITOR}")).toBe({json.dumps(updated)})\n')
            if index == 0:
                step('''const rail="id:config-overview"
const first=()=>Number(app.accessibility(rail)?.value?.match(/[0-9]+/)?.[0] ?? 0)
await app.waitUntil(()=>first()===1)
await app.press(rail,{position:{x:10,y:200}})
await app.waitUntil(()=>first()>50)
await app.press("id:config-search")
await app.waitFor("id:config-find")
await app.type("id:config-find","319")
await app.press("id:config-find-next")
await app.waitUntil(()=>app.texts().some(s=>s.includes("行 319")))
await app.press("id:config-find-close")
await app.waitUntil(()=>!app.count("id:config-find"))
''')
            step('await app.keyboard.press("Escape")\nawait app.wait(500)\n'
                 + 'expect(app.count("id:site-vhost-drawer")).toBe(0)\n')
            assert registry.read_bytes() == initial
            print(f"PASS {engine} full document, {width} {locale}, save, re-open and Escape", flush=True)
        before = [path.stat().st_mtime_ns for path in files.values()]
        step('await app.keyboard.press("mod+s")\nawait app.wait(480)\nexpect(app.count("id:notice-success")).toBe(0)\n')
        assert [path.stat().st_mtime_ns for path in files.values()] == before


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--installed", type=Path, nargs=4, required=True)
    parser.add_argument("--finder", action="store_true")
    args = parser.parse_args()
    folder = args.screenshots_dir.resolve()
    folder.mkdir(parents=True, exist_ok=True)
    for locale, theme, width in [("en", "light", 1200), ("zh-CN", "dark", 800)]:
        with tempfile.TemporaryDirectory(prefix="flyenv-host-row-", dir="/tmp") as tmp:
            check(Path(tmp).resolve(), folder, args.installed, locale, theme, width, args.finder and width == 1200)
