"""Exercise the real Site toolbar and table without changing system settings."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window
from site_window import nav, prepare, press, wait


def drawers(step, width, locale, shot):
    def fill(key, value):
        return (wait(key) + f'await app.clear("id:{key}")\nawait app.paste("id:{key}",{{text:{json.dumps(value)}}})\n'
                + f'expect(app.value("id:{key}")).toBe({json.dumps(value)})\n')
    confirm, cancel = ("确定", "取消") if locale == "zh-CN" else ("Confirm", "Cancel")
    def align(key, y, name):
        # Native wheel events are asynchronous. Stop at the reference
        # control instead of dragging beyond the end into elastic scrolling.
        step(f'const y=()=>app.layout("id:{key}").y\nconst target={y}\n'
             + 'for(let i=0;i<3 && Math.abs(y()-target)>0.5;i++) {\n'
             + '  await app.scroll("id:site-edit-scroll",Math.round(y()-target))\n  await app.wait(1700)\n}\n')
        step('await app.wait(1150)\n' + shot(name)
             + f'expect(Math.abs(app.layout("id:{key}").y-{y})<=0.5).toBe(true)\n')
    step(f'await app.setViewport({width},800)\nawait app.wait(650)\n' + shot("before")
         + press("site-add") + wait("site-edit-scroll") + 'await app.wait(650)\n'
         + 'expect(app.layout("id:site-edit-scroll").width).toBe(500)\n' + shot("add"))
    edit = press("site-menu-101") + press("site-edit-101") + wait("site-name")
    discard = (f'app.onDialog(()=>"{confirm}")\n' + press("site-cancel")
               + 'await app.waitUntil(()=>!app.count("id:site-name"))\nawait app.waitFor("text:first.test")\n')
    step(press("site-cancel") + 'await app.waitUntil(()=>!app.count("id:site-name"))\n' + edit
         + 'expect(app.value("id:site-name")).toBe("first.test")\n'
         + fill("site-name", "renamed.test") + fill("site-alias", "alias.test")
         + 'await app.keyboard.press("Tab")\n' + shot("edit") + press("site-extra-web") + press("site-extra-web"))
    step('expect(app.value("id:site-apache-http-port")).toBe("64322")\n'
         + 'expect(app.value("id:site-apache-https-port")).toBe("64323")\n')
    align("site-apache-http-port", 55, "ports")
    align("site-proxy-add", 635, "rewrite")
    step('await app.hover("id:site-proxy-add")\nawait app.wait(550)\n'
         + press("site-proxy-add") + wait("site-proxy-url-0")
         + 'expect(app.value("id:site-proxy-path-0")).toBe("/")\n'
         + 'expect(app.value("id:site-proxy-url-0")).toBe("http://127.0.0.1:3000")\n'
         + 'await app.hover("id:site-cancel")\nawait app.wait(350)\n')
    align("site-proxy-path-0", 696, "proxy")
    step(fill("site-proxy-path-0", "/api") + fill("site-proxy-url-0", "http://127.0.0.1:3001")
         + press("site-proxy-remove-0") + 'await app.wait(350)\n' + discard)
    step(edit + fill("site-name", "http://") + press("site-save") + shot("invalid")
         + f'app.onDialog(()=>"{cancel}")\n' + press("site-cancel") + 'await app.wait(450)\n'
         + 'expect(app.value("id:site-name")).toBe("http://")\n'
         + discard)


def recover(step, store, original, locale, shot):
    detail = "expected a sequence"
    localized = "无法读取站点列表" if locale == "zh-CN" else "Could not read sites"
    report = f"""
await app.waitUntil(()=>app.texts().some(t=>t.includes("{detail}")))
await app.wait(450)
const warnings = app.texts().filter(t=>t.includes("{detail}"))
expect(warnings.length).toBe(1)
expect(warnings[0].includes("{localized}")).toBe(true)
expect(app.count("id:notice-error")).toBe(0)
expect(app.count("id:message-error")).toBe(0)
expect(app.layout("id:site-list-error").y>82).toBe(true)
"""
    refresh = press("site-refresh")
    recovered = ('await app.waitFor("text:second.test")\n'
                 'await app.waitUntil(()=>!app.count("id:site-list-error"))\n'
                 'expect(app.texts().some(t=>t.includes("expected a sequence"))).toBe(false)\n')
    step(report + shot("read-error"))
    assert store.read_text() == "{"
    step(refresh + report + shot("read-retry"))
    assert store.read_text() == "{"
    store.write_bytes(original)
    step(refresh + recovered)
    store.write_text("{")
    step(refresh + report + 'expect(app.count("text:second.test")).toBe(1)\n' + shot("refresh-error"))
    assert store.read_text() == "{"
    store.write_bytes(original)
    step(refresh + recovered + shot("read-restored"))
    assert store.read_bytes() == original
    print(f"PASS {locale} single localized read error, safe retry, retained rows and clean recovery")


def messages(step, store, initial, locale, shot):
    changed = "站点列表已变更" if locale == "zh-CN" else "Sites changed"
    discard = "确定" if locale == "zh-CN" else "Confirm"
    key = "site-name"
    step(press("site-menu-102") + press("site-edit-102") + wait(key)
         + 'await app.clear("id:site-name")\nawait app.paste("id:site-name",{text:"draft.test"})\n')
    # A real concurrent write to the private file forces a revision mismatch.
    current = json.loads(initial)
    current[0].update(mark="concurrent edit")
    store.write_text(json.dumps(current))
    newer = store.read_bytes()
    error = press("site-save") + wait("message-error") + """
await app.wait(250)
const placement=app.layout("id:message-error")
console.log("site save",app.texts().slice(-1),placement)
expect(app.count("id:message-error")).toBe(1)
expect(app.count("id:notice-error")).toBe(0)
expect(placement.y).toBe(16)
expect(Math.abs(placement.x+placement.width/2-600)<=1).toBe(true)
expect(placement.clipped).toBe(false)
expect(app.value("id:site-name")).toBe("draft.test")
""" + f'expect(app.texts().filter(s=>s.includes("{changed}")).length).toBe(1)\n'
    cleared = ('await app.waitUntil(()=>!app.count("id:message-error"),{timeout:6500})\n'
               + 'expect(app.value("id:site-name")).toBe("draft.test")\n'
               + f'expect(app.texts().some(s=>s.includes("{changed}"))).toBe(false)\n')
    step(error + press("message-close") + cleared)
    assert store.read_bytes() == newer
    step(error + shot("save-error") + 'await app.hover("id:site-name")\n' + cleared + 'await app.wait(2350)\n'
         + 'expect(app.count("id:message-error")).toBe(0)\n' + shot("save-retained")
         + f'app.onDialog(()=>"{discard}")\n' + press("site-cancel") + press("site-refresh")
         + 'await app.waitFor("text:concurrent edit")\n')
    assert store.read_bytes() == newer
    template = store.parent / "VhostTemplate/nginx.vhost"
    template.parent.mkdir(parents=True, exist_ok=True)
    if template.exists():
        template.unlink()
    other = store.parent / "unrelated"
    other.write_text("not a template")
    template.symlink_to(other)
    open_template = press("site-more") + press("site-vhost-templates") + press("site-template-nginx")
    step(open_template + wait("site-vhost-error") + shot("template-error")
         + 'expect(app.count("id:site-vhost-error")).toBe(1)\n'
         + 'expect(app.count("id:notice-error")).toBe(0)\n'
         + 'expect(app.count("id:message-error")).toBe(0)\n')
    assert template.is_symlink() and other.read_text() == "not a template"
    template.unlink()
    retry = "重试" if locale == "zh-CN" else "Retry"
    template.write_text("index try-again.html;\n")
    step(f'await app.press("text:{retry}")\n' + wait("site-vhost-editor") + wait("config-default")
         + 'await app.waitUntil(()=>app.enabled("id:config-default"))\n'
         + 'expect(app.count("id:site-vhost-error")).toBe(0)\n'
         + 'expect(app.texts().some(s=>s.includes("try-again.html"))).toBe(true)\n'
         + press("config-default") + 'await app.waitUntil(()=>app.texts().some(s=>s.includes("index.php")))\n'
         + shot("template-retry") + f'app.onDialog(()=>"{discard}")\n' + press("site-vhost-close"))
    assert template.read_text() == "index try-again.html;\n"
    assert template.is_file() and not template.is_symlink() and store.read_bytes() == newer
    print(f"PASS {locale} stale save, localized single modal message, manual/automatic dismissal, template retry")


def run(base, output, locale, theme, *, aside=False, drawer_width=None, recovery=False, check_messages=False):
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
    if drawer_width:
        rows[1]["port"].update(frankenphp_ssl=64325, frankenphp=64324)
    before = [rows[0], dict(rows[1], name="first.test", alias="")]
    store.write_text(json.dumps(before if drawer_width else rows))
    initial = store.read_bytes()
    if recovery:
        store.write_text("{")
    fixture = dict(main=not drawer_width, engines=[], before=before, saved=rows, aside=aside)
    if drawer_width:
        fixture["drawer"] = dict(width=drawer_width, lang=locale.split("-")[0], theme=theme)
    (output / "rows.json").write_text(json.dumps(fixture))
    def shot(name):
        path = output / (locale + "-" + name + ".png")
        return f'await app.wait(400)\nawait app.screenshot({json.dumps(str(path))})\n'
    cancel = "取消" if locale == "zh-CN" else "Cancel"
    frozen = ("rebuilt App.tsx", "Rust code changed")
    with live_window("App.tsx", home, env=env, startup_timeout=900, reject_log=frozen) as step:
        step(nav)
        if check_messages:
            return messages(step, store, initial, locale, shot)
        if recovery:
            return recover(step, store, initial, locale, shot)
        if drawer_width:
            drawers(step, drawer_width, locale, shot)
            assert initial == store.read_bytes() and not (home / "site-network.json").exists()
            print(f"PASS {locale} {theme} {drawer_width} add and edit, TLS, proxy, invalid domain, keep draft and discard")
            return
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
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--messages", action="store_true", help="Check stale saves and bad templates")
    mode.add_argument("--recovery", action="store_true", help="Exercise malformed data and retry")
    mode.add_argument("--aside", action="store_true", help="Capture just the selected sidebar and initial list")
    mode.add_argument("--drawer-width", type=int, choices=[800, 1200, 1440], help="Check Site editors at this width")
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-site-main-") as temp:
        run(Path(temp).resolve(), args.screenshots_dir.resolve(),
            *(("zh-CN", "dark") if args.zh_dark else ("en", "light")), aside=args.aside,
            drawer_width=args.drawer_width, recovery=args.recovery, check_messages=args.messages)
