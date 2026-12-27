"""Exercise the real Site toolbar and table without changing system settings."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window
from site_window import nav, prepare, press, show_site_navigation, wait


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
             + f'  const anchor=y()>=55&&y()<748?"id:{key}":"id:site-edit-scroll"\n'
             + '  console.log("drawer scroll",anchor,y(),target)\n'
             + '  await app.scroll(anchor,Math.round(y()-target))\n  await app.wait(1700)\n}\n')
        step('await app.wait(1150)\n' + shot(name)
             + f'console.log("drawer final {key}",app.layout("id:{key}").y,{y})\n'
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


def menus(step, store, initial, locale, shot):
    def ordered(ids, axis="y"):
        return ('const items=' + json.dumps(["id:" + key for key in ids]) + '\n'
                'for(const key of items)expect(app.count(key)).toBe(1)\n'
                f'const positions=items.map(id=>app.layout(id).{axis})\n'
                'expect(positions.every((v,i)=>!i||positions[i-1]<v)).toBe(true)\n')

    row = ["reveal", "edit", "park", "links", "log", "sort", "cron", "remove"]
    more = ["export", "import-backup", "copy-mappings", "show-mappings", "vhost-templates", "create-project"]
    templates = [e + suffix for e in ("apache", "nginx", "caddy") for suffix in ("", "SSL")]
    projects = ("php", "node", "python", "golang")
    step(press("site-menu-101") + wait("site-remove-101") + shot("row-commands")
         + ordered(["site-" + key + "-101" for key in row])
         + 'for(const e of ["nginx","caddy","apache","frankenphp"])expect(app.count("id:site-config-"+e+"-101")).toBe(0)\n'
         + 'await app.keyboard.press("Escape")\nawait app.wait(400)\n')
    step(press("site-more") + wait("site-create-project") + shot("all-commands")
         + ordered(["site-" + key for key in more])
         + 'expect(app.count("id:site-apply")).toBe(0)\n')
    step(press("site-vhost-templates") + wait("site-template-caddySSL") + shot("templates")
         + ordered(["site-template-" + key for key in templates]))
    for i, key in enumerate(templates):
        reopen = press("site-more") + press("site-vhost-templates") if i else ""
        step(reopen + press("site-template-" + key) + wait("site-vhost-editor")
             + 'await app.waitUntil(()=>app.enabled("id:config-default"))\n'
             + 'expect(app.value("id:site-vhost-editor").length>0).toBe(true)\n'
             + 'expect(app.enabled("id:config-save")).toBe(true)\n' + press("site-vhost-close")
             + 'await app.waitUntil(()=>!app.count("id:site-vhost-editor"))\n')
        assert store.read_bytes() == initial
        assert (store.parent / "VhostTemplate" / (key + ".vhost")).read_bytes()
    choose = press("site-more") + press("site-create-project") + wait("site-new-project")
    step(choose + wait("php-create-search") + shot("project-php")
         + ordered(["site-create-tab-" + key for key in projects], "x"))
    for language in projects[1:]:
        step(press("site-create-tab-" + language) + wait(language + "-create-search")
             + shot("project-" + language))
    step(press("site-create-close") + choose + wait("golang-create-search")
         + press("site-create-close") + wait("site-menu-101"))
    step(press("site-project") + press("site-project-tomcat") + wait("tc-add")
         + 'await app.waitUntil(()=>app.enabled("id:site-more"))\n'
         + press("site-more") + wait("site-create-project") + shot("tomcat-commands")
         + ordered(["site-" + key for key in more])
         + 'expect(app.count("id:site-apply")).toBe(0)\n')
    assert store.read_bytes() == initial
    for module in projects:
        file = store.parents[1] / module / "projects.json"
        assert not file.exists() or not json.loads(file.read_text())
    print(f"PASS {locale} Site row commands, six vhost templates, four language tabs, cancelled and reopened")


def copy_mappings(step, store, initial, locale, shot):
    mappings = store.parents[1] / "app.hosts.txt"
    before = mappings.stat()
    assert mappings.read_bytes() == "\n".join(
        f"{ip}     {domain}" for domain in ("second.test", "alias.test", "renamed.test")
        for ip in ("127.0.0.1", "::1")).encode()
    step(press("site-more") + press("site-copy-mappings") + wait("notice-success")
         + shot("mappings-copied") + 'expect(app.count("id:notice-success")).toBe(1)\n'
         + 'expect(app.count("id:notice-error")).toBe(0)\n' + press("notice-close"))
    assert subprocess.check_output(["/usr/bin/pbpaste"]) == (
        b"127.0.0.1     second.test\n127.0.0.1     renamed.test alias.test")
    assert mappings.stat().st_ino == before.st_ino
    assert mappings.stat().st_mtime_ns == before.st_mtime_ns and store.read_bytes() == initial
    print(f"PASS {locale} copy-only grouped IPv4 text, distinct dual-stack file, no registry or preview rewrite")


def link_copy(step, store, initial, locale, shot):
    # Original Link.vue groups names by HTTP then HTTPS, Nginx then Apache.
    urls = [f"{protocol}://{name}:{port}/" for protocol, ports in
            (("http", (64319, 64322)), ("https", (64321, 64323)))
            for name in ("renamed.test", "alias.test") for port in ports]
    title, copied = (("站点链接", "链接已复制到剪贴板") if locale == "zh-CN" else
                     ("Site Links", "Link URL copied to clipboard!"))
    step(press("site-menu-101") + press("site-links-101") + wait("site-link-copy-7")
         + f'await app.waitFor("text:{title}")\n'
         + 'const urls=Array.from({length:8},(_,i)=>app.value("id:site-link-url-"+i))\n'
         + f'expect(JSON.stringify(urls)).toBe(JSON.stringify({json.dumps(urls)}))\n'
         + shot("links") + 'console.log("links",app.layout("id:site-link-copy-0"),app.layout("id:site-link-list"))\n'
         + 'expect(app.count("id:site-link-url-8")).toBe(0)\n'
         + 'expect(app.count("id:site-http-101")+app.count("id:site-apache-http-101")).toBe(0)\n'
         + 'expect(app.count("id:site-https-101")+app.count("id:site-apache-https-101")).toBe(0)\n'
         + 'for(let n=0;n<8;n++)expect(app.enabled("id:site-link-open-"+n)).toBe(true)\n'
         + 'expect(app.layout("id:site-link-copy-1").y-app.layout("id:site-link-copy-0").y).toBe(47)\n')
    for index in (0, 7):
        if index:
            step('await app.setViewport(800,600)\n'
                 + 'await app.waitUntil(()=>app.layout("id:site-link-list").height===300)\n'
                 + 'await app.scroll("id:site-link-list",200)\n'
                 + 'await app.waitUntil(()=>!app.layout("id:site-link-copy-7").clipped)\n'
                 + 'console.log("scrolled",app.layout("id:site-link-copy-7"),app.layout("id:site-link-list"))\n')
        step(press("site-link-copy-" + str(index)) + wait("notice-success")
             + f'await app.waitFor("text:{copied}")\n'
             + 'await app.wait(280)\nexpect(app.count("id:notice-success")).toBe(1)\n'
             + 'expect(app.layout("id:notice-success").y).toBe(16)\n'
             + 'expect(app.layout("id:notice-success").clipped).toBe(false)\n'
             + (shot("link-copied") if index == 7 else "") + press("notice-close")
             + 'await app.waitUntil(()=>!app.count("id:notice-success"))\n'
             + 'expect(app.count("id:site-links-dialog")).toBe(1)\n')
        assert subprocess.check_output(["/usr/bin/pbpaste"]) == urls[index].encode()
    step(press("site-links-close") + wait("site-menu-101"))
    assert store.read_bytes() == initial
    print(f"PASS {locale} eight links, system clipboard, single dismissible modal notice, unchanged sites")


def states(step, store, initial, locale, shot):
    empty = "暂无数据" if locale == "zh-CN" else "No Data"
    expect_empty = wait("site-table-empty") + f'await app.waitFor("text:{empty}")\n'
    step(expect_empty + shot("empty") + 'console.log("empty",app.layout("id:site-table-empty"))\n'
         + 'expect(app.layout("id:site-table-empty").height).toBe(60)\n'
         + 'expect(app.count("id:site-enable-ipv6")).toBe(0)\n')
    assert store.read_bytes() == b"[]"
    store.write_bytes(initial)
    step(press("site-refresh") + wait("site-menu-101") + 'await app.paste("id:site-search",{text:"no-match"})\n'
         + expect_empty + shot("no-match") + press("site-search-clear") + wait("site-menu-102"))
    # A simulated saved preference in the disposable, unenrolled profile.
    # No enrollment or configure request is permitted in this visual case.
    prefs = store.parents[1] / "site-network.json"
    pref = json.dumps(dict(enabled=False, writeHosts=True, ipv6=True))
    prefs.write_text(pref)
    layout = """
const ids = ["site-enable-hosts","site-enable-ipv6","site-dns",app.count("id:tc-refresh")?"tc-refresh":"site-refresh"]
for(const key of ids) console.log(key,app.layout("id:"+key))
for(const key of ids.slice(0,2)) expect(app.accessibility("id:"+key)?.checked).toBe("true")
const controls=ids.map(key=>app.layout("id:"+key))
for(const control of controls) {
  expect(control.clipped || control.hidden).toBe(false)
  expect(control.y+control.height/2).toBe(46)
}
for(let i=1;i<controls.length;i++) expect(controls[i-1].x+controls[i-1].width<=controls[i].x).toBe(true)
expect(app.texts().includes("DNS")).toBe(true)
"""
    step(press("site-refresh") + wait("site-enable-ipv6") + shot("enabled") + layout)
    for width in (961, 960):
        step(f'await app.setViewport({width},800)\nawait app.wait(700)\n' + shot("enabled-"+str(width)) + layout)
    step('await app.setViewport(800,800)\nawait app.wait(700)\n' + shot("enabled-narrow") + layout)
    step('await app.hover("id:site-project")\n' + press("site-project-tomcat") + wait("tc-add")
         + expect_empty + shot("tomcat-empty") + layout)
    assert prefs.read_text() == pref and store.read_bytes() == initial
    print(f"PASS {locale} empty tables, filtered state and checked hosts and IPv6 switches at 1200 and 800")


def installed_menus(step, store, initial, shot):
    step(wait("site-table-empty") + press("site-more") + wait("site-export") + shot("empty-menu")
         + 'expect(app.enabled("id:site-export")).toBe(false)\n'
         + 'expect(app.enabled("id:site-import-backup")).toBe(true)\n'
         + 'await app.keyboard.press("Escape")\nawait app.wait(450)\n')
    assert store.read_bytes() == b"[]"
    store.write_bytes(initial)
    step(press("site-refresh") + wait("site-menu-101") + press("site-more") + wait("site-export")
         + 'expect(app.enabled("id:site-export")).toBe(true)\n'
         + 'await app.keyboard.press("Escape")\nawait app.wait(450)\n')
    row = ["reveal", "edit", "park", "links", "config-nginx", "config-caddy", "config-apache",
           "config-frankenphp", "log", "sort", "cron", "remove"]
    step(press("site-menu-101") + wait("site-config-frankenphp-101") + shot("installed-menu")
         + "const keys = " + json.dumps(["id:site-" + key + "-101" for key in row]) + "\n"
         + 'for (const key of keys) expect(app.count(key)).toBe(1)\n'
         + 'for (let i=1;i<keys.length;i++) expect(app.layout(keys[i]).y>app.layout(keys[i-1]).y).toBe(true)\n')
    assert store.read_bytes() == initial
    print("PASS empty and populated export availability, four installed config entries in order, unchanged registry")


def run(base, output, locale, theme, *, aside=False, drawer_width=None, recovery=False, installed=None,
        check_messages=False, copy_links=False, check_states=False, check_mappings=False, check_menus=False):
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
    if installed:
        show_site_navigation(home, nginx=True, caddy=True, apache=True, frankenphp=True)
        dirs = [str(path.resolve(strict=True).parent) for path in installed]
        env["PATH"] = os.pathsep.join(dirs + [env["PATH"]])
    if check_states or installed:
        store.write_text("[]")
    fixture = dict(main=not drawer_width, engines=[], before=before, saved=rows, aside=aside)
    if check_states:
        fixture["states"] = True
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
        if installed:
            return installed_menus(step, store, initial, shot)
        if check_states:
            return states(step, store, initial, locale, shot)
        if copy_links:
            return link_copy(step, store, initial, locale, shot)
        if check_mappings:
            return copy_mappings(step, store, initial, locale, shot)
        if check_menus:
            return menus(step, store, initial, locale, shot)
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
             + press("site-links-102") + wait("site-link-open-0") + press("site-links-close"))
        step(press("site-more") + wait("site-import-backup") + shot("more")
             + press("site-vhost-templates") + wait("site-template-nginxSSL") + shot("templates")
             + press("site-template-nginx") + wait("site-vhost-editor") + wait("config-default")
             + 'await app.waitUntil(()=>app.enabled("id:config-default"))\n' + shot("template"))
        template = home / "hosts/VhostTemplate/nginx.vhost"
        original = template.read_bytes()
        assert b"listen #Port_Nginx#;" in original and b"root \"#Server_Root#\";" in original
        custom = original.decode().replace("index index.php", "index welcome.html")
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
    mode.add_argument("--states", action="store_true", help="Check empty rows, filtering, hosts and IPv6 layout")
    mode.add_argument("--copy-links", action="store_true", help="Copy two test URLs to the macOS clipboard and verify them")
    mode.add_argument("--copy-mappings", action="store_true", help="Copy and verify the test sites on the macOS clipboard")
    mode.add_argument("--menus", action="store_true", help="Open all templates and inspect project choices without creating one")
    mode.add_argument("--installed", type=Path, nargs=4, metavar=("NGINX", "CADDY", "HTTPD", "FRANKENPHP"),
                      help="Check row command order when all four Web servers are visible and installed")
    mode.add_argument("--messages", action="store_true", help="Check stale saves and bad templates")
    mode.add_argument("--recovery", action="store_true", help="Exercise malformed data and retry")
    mode.add_argument("--aside", action="store_true", help="Capture just the selected sidebar and initial list")
    mode.add_argument("--drawer-width", type=int, choices=[800, 1200, 1440], help="Check Site editors at this width")
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-site-main-") as temp:
        run(Path(temp).resolve(), args.screenshots_dir.resolve(),
            *(("zh-CN", "dark") if args.zh_dark else ("en", "light")), aside=args.aside,
            drawer_width=args.drawer_width, recovery=args.recovery, check_messages=args.messages, copy_links=args.copy_links,
            check_states=args.states, check_mappings=args.copy_mappings, check_menus=args.menus, installed=args.installed)
