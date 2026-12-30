"""Compare the automatic SSL help with the pinned Host editor, without writing system trust."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window
from site_window import nav, prepare, wait, press


def check(base, folder, locale, theme, width):
    home = base / "app"
    env = prepare(home, base)
    (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff")))
    project = base / "web"
    project.mkdir()
    (project / "index.html").write_text("site ssl probe")
    ports = dict(nginx=18080, nginx_ssl=18443, apache=18080, apache_ssl=18443,
                 caddy=18080, caddy_ssl=18443, frankenphp=18080, frankenphp_ssl=18443)
    rows = [dict(id=i, type="php", name=name, mark="", root=str(project), alias="", phpBin=None,
                 nginx=dict(rewrite=""), useSSL=True, autoSSL=True, ssl=dict(cert="", key=""), port=ports)
            for i, name in [(101, "first.test"), (102, "second.test")]]
    store = home / "hosts/host.json"
    store.write_text(json.dumps(rows))
    lang = locale[:2]

    def shot(state):
        file = folder / f"native-{state}-{lang}.png"
        return f'await app.wait(500)\nawait app.screenshot({json.dumps(str(file))})\n'

    with live_window("App.tsx", home, env=env, startup_timeout=600,
                     reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
        step(nav + f'await app.setViewport({width},800)\nawait app.wait(600)\n'
             + press("site-dns") + wait("site-dns-enable") + shot("dns") + press("site-dns-close")
             + press("site-menu-101") + press("site-edit-101") + wait("site-save"))
        step(wait("site-auto-tls") + """
await app.wait(650)
const y = () => app.layout("id:site-auto-tls").y
for (let i=0; i<3 && Math.abs(y()-379)>2; i++) {
  await app.scroll("id:site-edit-scroll",Math.round(y()-379))
  await app.wait(1700)
}
await app.hover("id:site-save")
await app.wait(600)
console.log("auto SSL switch", y())
expect(Math.abs(y()-379)<=2).toBe(true)
expect(app.count("id:site-check-trust")).toBe(0)
expect(app.count("id:site-copy-local-authority")).toBe(0)
expect(app.count("id:site-ssl-tips")).toBe(1)
""" + shot("ssl") + 'await app.hover("id:site-ssl-tips")\n' + wait("site-copy-trust-command")
             + shot("help") + """
const box = key => app.layout("id:site-" + key)
for (const key of ["auto-tls", "tls", "ssl-tips", "ssl-help", "copy-trust-command", "reveal-authority"]) {
  console.log(key, box(key))
}
expect(app.count("id:site-check-trust")).toBe(0)
expect(box("auto-tls").y - box("tls").y).toBe(44)
expect(box("copy-trust-command").height).toBe(24)
expect(box("copy-trust-command").y).toBe(box("reveal-authority").y)
""" + press("site-ssl-tips") + press("site-check-trust") + wait("site-trust-result") + shot("diagnostic")
             + 'await app.keyboard.press("Escape")\nawait app.wait(450)\n'
               'expect(app.count("id:site-ssl-help")).toBe(0)\nexpect(app.count("id:site-save")).toBe(1)\n')
        # Manual mode with a blank pair must keep the drawer open. There
        # must be no registration, trust prompt or follow-up server action.
        step(press("site-auto-tls") + wait("site-certificate") + wait("site-key")
             + 'await app.paste("id:site-certificate",{text:"   "})\n'
             + 'let dialogs=0\napp.onDialog(()=>{dialogs++;return "Cancel"})\n'
             + press("site-save") + 'await app.wait(600)\nexpect(dialogs).toBe(0)\n'
             + 'expect(app.count("id:site-certificate")).toBe(1)\n'
             + 'expect(app.count("id:site-save")).toBe(1)\n')
        assert not (home / "hosts/certificates/authority/FlyEnv-Root-CA.crt").exists()
        assert json.loads(store.read_text()) == rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    images = parser.parse_args().screenshots_dir.resolve()
    images.mkdir(parents=True, exist_ok=True)
    for language, mode, size in [("en", "light", 1200), ("zh-CN", "dark", 800)]:
        with tempfile.TemporaryDirectory(prefix="flyenv-ssl-ui-", dir="/tmp") as directory:
            check(Path(directory).resolve(), images, language, mode, size)
