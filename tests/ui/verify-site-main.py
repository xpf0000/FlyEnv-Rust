"""Exercise the real Site toolbar and table without changing system settings."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window
from site_window import nav, prepare, press, wait



def run(base, output, locale, theme, *, aside=False):
    home = base / "app"
    env = prepare(home, base)
    project = base / "shared"
    project.mkdir()
    (project / "api").mkdir()
    (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff")))
    store = home / "hosts/host.json"
    def site(identity, name, port, tls=False):
        return dict(id=identity, type="php", name=name, alias="alias.test" if tls else "", root=str(project),
                    nginx=dict(rewrite=""), useSSL=tls, phpBin=None, autoSSL=False,
                    ssl=dict(cert=str(base / "cert") if tls else "", key=str(base / "key") if tls else ""),
                    port=dict(nginx=port, nginx_ssl=64321 if tls else 443, apache=64322, apache_ssl=64323 if tls else 0,
                              caddy=0, caddy_ssl=0, frankenphp=0, tomcat=8080, tomcat_ssl=8443))
    rows = [site("102", "second.test", 64320), site("101", "renamed.test", 64319, True)]
    store.write_text(json.dumps(rows))
    initial = store.read_bytes()
    (output / "rows.json").write_text(json.dumps(dict(main=True, engines=[], before=[rows[0], dict(rows[1], name="first.test", alias="")], saved=rows)))
    def shot(name):
        path = output / (locale + "-" + name + ".png")
        return f'await app.wait(400)\nawait app.screenshot({json.dumps(str(path))})\n'
    cancel = "取消" if locale == "zh-CN" else "Cancel"
    frozen = ("rebuilt App.tsx", "Rust code changed")
    with live_window("App.tsx", home, env=env, startup_timeout=900, reject_log=frozen) as step:
        step(nav)
        if aside:
            step(wait("site-menu-101") + wait("site-enable-hosts")
                 + 'const cell = app.layout("id:nav-hosts")\n'
                 + 'expect(cell.x).toBe(27)\nexpect(cell.height).toBe(45)\n'
                 + 'expect(app.layout("id:sidebar").width).toBe(280)\n' + shot("aside"))
            assert initial == store.read_bytes()
            print(f"PASS {locale} {theme} selected site navigation and expanded list")
            return
        step(wait("site-menu-101") + wait("site-enable-hosts") + shot("list")
             + 'expect(app.count("id:site-enable-ipv6")).toBe(0)\n'
             + 'expect(app.count("id:site-http-101")).toBe(0)\n'
             + 'expect(app.layout("id:site-row-101").y - app.layout("id:site-row-102").y).toBe(55)\n')
        step(press("site-menu-102") + wait("site-edit-102") + shot("actions")
             + press("site-links-102") + wait("site-http-102") + press("site-links-close"))
        step(press("site-more") + wait("site-import-backup") + shot("more")
             + press("site-vhost-templates") + wait("site-template-nginxSSL") + shot("templates")
             + press("site-template-nginx") + wait("site-vhost-editor") + wait("config-default")
             + 'await app.waitUntil(()=>app.enabled("id:config-default"))\n' + shot("template"))
        template = home / "hosts/VhostTemplate/nginx.vhost"
        original = template.read_bytes()
        custom = "index welcome.html index.html;\n"
        step('await app.paste("id:site-vhost-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
             + f'await app.paste("id:site-vhost-editor",{{text:{json.dumps(custom)}}})\n'
             + 'await app.keyboard.press("mod+s")\nawait app.wait(800)\n')
        assert template.read_text() == custom
        step(press("config-default") + 'await app.waitUntil(()=>app.texts().some(s=>s.includes("index.php")))\n'
             + press("config-save") + 'await app.wait(650)\n' + press("site-vhost-close"))
        assert template.read_bytes() == original
        step('await app.paste("id:site-search",{text:"renamed"})\nawait app.waitUntil(()=>!app.count("id:site-menu-102"))\n'
             + wait("site-menu-101") + shot("filtered") + press("site-search-clear") + wait("site-menu-102"))
        step('await app.setViewport(800,800)\nawait app.wait(650)\n'+shot("narrow")
             + 'await app.setViewport(1200,800)\nawait app.wait(650)\n')
        step(press("site-menu-101") + press("site-sort-101") + wait("site-sticky") + shot("sort")
             + 'await app.keyboard.press("Escape")\nawait app.wait(400)\n')
        assert initial == store.read_bytes()
        step(press("site-menu-102") + press("site-sort-102") + press("site-sticky") + press("site-sticky")
             + 'await app.keyboard.press("Escape")\nawait app.wait(600)\n')
        assert initial == store.read_bytes()
        step(press("site-menu-101") + press("site-sort-101") + press("site-sticky") + shot("sticky")
             + 'expect(app.layout("id:site-menu-101").y < app.layout("id:site-menu-102").y).toBe(true)\n'
             + 'await app.keyboard.press("Escape")\nawait app.wait(600)\n')
        assert json.loads(store.read_text())[0] == dict(rows[1], isTop=True)
        initial = store.read_bytes()
        step(press("site-dns") + wait("site-helper-state") + shot("dns") + press("site-dns-close")
             + press("site-open-hosts") + wait("hosts-install")
             + f'app.onDialog(()=>"{cancel}")\n' + press("hosts-install") + 'await app.waitUntil(()=>app.enabled("id:hosts-close"))\n'
             + 'expect(app.count("id:hosts-save")).toBe(0)\n' + press("hosts-close"))
        step('await app.setViewport(800,800)\nawait app.wait(600)\n' +
             'await app.hover("id:site-project")\n' + wait("site-project-tomcat") + shot("project") +
             press("site-project-tomcat") + wait("tc-add") + shot("tomcat") +
             press("sidebar-exit"), expect_exit=True)
    selected = home / "hosts/site-project.json"
    assert json.loads(selected.read_text()) == "tomcat"
    with live_window("App.tsx", home, env=env, startup_timeout=900, reject_log=frozen) as step:
        step(wait("sidebar") + 'await app.wait(650)\nif (!app.shows("id:nav-hosts")) {await app.scroll("id:sidebar",-6000);await app.wait(750)}\n'
             + press("nav-hosts") + wait("tc-add")
             + press("site-project") + press("site-project-php") + wait("site-menu-102")
             + press("sidebar-exit"), expect_exit=True)
    assert json.loads(selected.read_text()) == "php"
    assert initial == store.read_bytes()
    assert not (home / "site-network.json").exists()
    print(f"PASS {locale} {theme} site list, press menu, links, filtering, toolbar, cancel, 800px, Tomcat")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--zh-dark", action="store_true")
    parser.add_argument("--aside", action="store_true", help="Capture just the selected sidebar and initial list")
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-site-main-") as temp:
        run(Path(temp).resolve(), args.screenshots_dir.resolve(),
            *(("zh-CN", "dark") if args.zh_dark else ("en", "light")), aside=args.aside)
