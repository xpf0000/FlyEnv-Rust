"""Exercise Host/Edit's actual editor, picker and external files in a disposable root."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window, root
from site_window import nav, prepare, press, wait

PRESETS = json.loads((root / "contracts/site-rewrites.json").read_text())


def body(value):
    return f'await app.waitUntil(()=>app.value("id:site-rewrite")==={json.dumps(value)},{{timeout:5500}})\n'


def search(value):
    return (press("site-template-filter") + 'await app.keyboard.press("mod+a")\n'
            + 'await app.type("id:site-template-filter",' + json.dumps(value) + ')\nawait app.wait(450)\n')


def run(base, output):
    home = base / "app"
    env = prepare(home, base)
    web = base / "www"
    web.mkdir()
    store = home / "hosts/host.json"
    rows = [dict(id=index, type="php", name="shop.test", root=str(web), alias="",
                 phpBin=None, useSSL=False, nginx=dict(rewrite=""),
                 port=dict(nginx=port, nginx_ssl=0, apache=0, apache_ssl=0,
                           caddy=0, caddy_ssl=0, frankenphp=0, frankenphp_ssl=0))
            for index, port in [(101, 18081), (102, 18082)]]
    store.write_text(json.dumps(rows))
    initial = store.read_bytes()
    folder = home / "NginxRewriteTemplate"
    (folder / "nested").mkdir(parents=True)
    (folder / "nested/duplicate.txt").write_text(PRESETS["cakephp"])
    (folder / "duplicate.conf").write_text(PRESETS["yii2"])
    (folder / "alias.conf").symlink_to(store)
    external = home / "vhost/rewrite"
    external.mkdir(parents=True)
    (external / "shop.test.conf").write_text("ambiguous")
    (external / "102.conf").write_text("sibling")
    source = external / "101.conf"

    def shot(name):
        return f'await app.wait(400)\nawait app.screenshot({json.dumps(str(output / (name + ".png")))})\n'

    edit = (press("site-menu-101") + press("site-edit-101") + wait("site-rewrite")
            + 'await app.wait(550)\nconst y = () => app.layout("id:site-template").y\n'
            + 'for(let i=0;i<3 && Math.abs(y()-372)>3;i++) {\n'
            + 'await app.scroll("id:site-edit-scroll", Math.round(y()-372));await app.wait(1700)}\n'
            + 'await app.hover("id:site-save")\nawait app.wait(900)\n')
    cancel = ('app.onDialog(()=>"Confirm")\n' + press("site-cancel")
              + 'await app.waitUntil(()=>!app.count("id:site-save"))\n')
    with live_window("App.tsx", home, env=env, startup_timeout=900,
                     reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
        step(nav + wait("site-menu-101"))
        def open_editor():
            step(edit)

        open_editor()
        step(shot("editor") + body("") + wait("site-template-placeholder"))
        step(press("site-template-filter") + shot("groups")
             + 'await app.waitFor("text:Custom")\nawait app.waitFor("text:Default")\n'
             + 'expect(app.shows("text:alias")).toBe(false)\nawait app.keyboard.press("Escape")\n')
        step(search("nette") + shot("search") + 'await app.keyboard.press("Enter")\n' + body(PRESETS["nette"]) + shot("nette"))
        # Opening an exchange file whose saved rule is still empty must not
        # erase a local selection, even on the next complete refresh cycle.
        source.write_text("")
        step('await app.wait(2100)\n' + body(PRESETS["nette"])
             + 'expect(app.count("id:site-template-placeholder")).toBe(0)\n')
        source.unlink()
        step(search("duplicate") + 'await app.keyboard.press("Enter")\n' + body(PRESETS["yii2"]))
        print("PASS grouped initial names, native filtering, two template origins, ID isolation", flush=True)
        custom = folder / "dynamic.conf"
        custom.write_text(PRESETS["laravel-livewire"])
        step('await app.wait(1650)\n' + search("dynamic") + shot("added") +
             'await app.waitFor("text:dynamic.conf")\nawait app.keyboard.press("Enter")\n'
             + body(PRESETS["laravel-livewire"]))
        custom.write_text(PRESETS["laravel-filamentphp"])
        step('await app.wait(1500)\n' + search("yii2") + 'await app.keyboard.press("Enter")\n'
             + body(PRESETS["yii2"]) + search("dynamic") + 'await app.keyboard.press("Enter")\n'
             + body(PRESETS["laravel-filamentphp"]))
        custom.unlink()
        step('await app.wait(1500)\n' + search("dynamic") + shot("removed")
             + 'expect(app.shows("text:dynamic.conf")).toBe(false)\nawait app.keyboard.press("Escape")\n')
        invalid = "include elsewhere.conf;"
        step('await app.paste("id:site-rewrite",{text:" "})\nawait app.keyboard.press("mod+a")\n'
             + f'await app.paste("id:site-rewrite",{{text:{json.dumps(invalid)}}})\n' + body(invalid)
             + 'app.onDialog(()=>"Confirm")\n' + press("site-save")
             + 'await app.waitUntil(()=>app.texts().some(t=>t.includes("built-in rewrite")))\n'
             + shot("untrusted") + body(invalid) + press("message-close")
             + 'await app.waitUntil(()=>!app.count("id:message-error"))\n')
        step(body(invalid) + cancel)
        assert store.read_bytes() == initial
        print("PASS watched add, replacement and removal, typing, unlisted rule rejected, cancel leaves data", flush=True)
        source.write_text(PRESETS["laravel"])
        open_editor()
        step(body(PRESETS["laravel"]))
        source.write_text(PRESETS["laravel-livewire"])
        step(body(PRESETS["laravel-livewire"]) + shot("outside") + cancel)
        assert store.read_bytes() == initial
        open_editor()
        step(body(PRESETS["laravel-livewire"]) + search("laravel-filament") + 'await app.keyboard.press("Enter")\n'
             + body(PRESETS["laravel-filamentphp"]) + 'app.onDialog(()=>"Confirm")\n' + press("site-save")
             + 'await app.waitUntil(()=>!app.count("id:site-save"))\n')
        first, other = json.loads(store.read_text())
        assert str(first["id"]) == "101" and first["nginx"]["rewrite"] == PRESETS["laravel-filamentphp"]
        assert other == rows[1]
        assert source.read_text() == PRESETS["laravel-livewire"]
        open_editor()
        step('await app.wait(1650)\n' + body(PRESETS["laravel-filamentphp"]) + shot("reopen"))
        source.write_text(PRESETS["nette"])
        step(body(PRESETS["nette"]) + shot("late-update")
             + press("site-clear-rewrite") + body("") + cancel)
        assert source.read_text() == PRESETS["nette"]
        assert json.loads(store.read_text())[0] == first
        open_editor()
        step(body(PRESETS["nette"]) + press("site-clear-rewrite") + body("")
             + 'app.onDialog(()=>"Confirm")\n' + press("site-save")
             + 'await app.waitUntil(()=>!app.count("id:site-save"))\n')
        cleared, sibling = json.loads(store.read_text())
        assert cleared["nginx"]["rewrite"] == "" and sibling == rows[1]
        open_editor()
        step('await app.wait(1650)\n' + body("") + shot("cleared") + cancel)
        assert source.read_text() == PRESETS["nette"]
        print("PASS Clear persists across reopen, only a newer source can supersede it", flush=True)
        assert (external / "102.conf").read_text() == "sibling"
        assert (external / "shop.test.conf").read_text() == "ambiguous"
        print("PASS draft preserved, external ID file, cancellation, stored selection overrides old source, later edit, unmodified neighbor", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-rewrite-") as temp:
        run(Path(temp).resolve(), args.screenshots_dir.resolve())
