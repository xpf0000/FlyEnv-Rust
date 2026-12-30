"""Real site drawer, registry, Tomcat connector, JSP and deletion on macOS."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment
from site_window import show_site_navigation


def click(key):
    return (f'await app.waitUntil(()=>app.count("id:{key}")>0 && app.enabled("id:{key}"),{{timeout:14000}})\n'
            f'await app.press("id:{key}")\n')


def enter_tomcat():
    # HoverCard closes after pointer exit. Keep the pointer over the trigger
    # until the actual Tomcat choice is visible, including the first render.
    return ('await app.waitFor("id:site-table-empty")\nawait app.wait(600)\n'
            'await app.hover("id:site-project")\nawait app.waitFor("id:site-project-tomcat")\n'
            'await app.press("id:site-project-tomcat")\n')


def fill(key, value):
    return (f'await app.paste("id:tc-{key}",{{text:" "}})\nawait app.keyboard.press("mod+a")\n'
            f'await app.paste("id:tc-{key}",{{text:{json.dumps(str(value))}}})\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--distribution", type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--qr-panel", action="store_true", help="Only exercise native site QR export")
    parser.add_argument("--overlay", action="store_true")
    parser.add_argument("--web-change", action="store_true")
    parser.add_argument("--tree", action="store_true")
    parser.add_argument("--drawer", action="store_true")
    parser.add_argument("--quick", action="store_true")
    args = parser.parse_args()
    out = args.screenshots_dir.resolve()
    out.mkdir(exist_ok=True, parents=True)

    def shot(name):
        return f'await app.screenshot({json.dumps(str(out / ("tomcat-site-" + name + ".png")))})\n'

    saved = ('await app.waitUntil(()=>!app.count("id:tc-save") && app.enabled("id:site-project"))\n'
             'expect(app.count("id:site-dns-close")).toBe(0)\n')
    with tempfile.TemporaryDirectory(prefix="flyenv-tomcat-site-", dir="/tmp") as temp:
        base = Path(temp).resolve()
        home = base / "app"
        home.mkdir()
        show_site_navigation(home)
        visibility = home / "module-visibility.json"
        settings = json.loads(visibility.read_text())
        settings["showItem"].update({"tomcat": True, "hosts": True, "node": False, "startup-group": True})
        visibility.write_text(json.dumps(settings))
        env = application_environment(base, base / "fnm", base / "nvm")
        binary = args.distribution.resolve() / "bin/catalina.sh"
        key = quote(str(binary), safe="")
        if args.qr_panel:
            user = base / "user"
            user.mkdir()
            env.update(HOME=str(user), CFFIXED_USER_HOME=str(user), ZDOTDIR=str(user))
        env["PATH"] = str(binary.parent) + os.pathsep + env["PATH"]
        env["JAVA_HOME"] = os.environ["JAVA_HOME"]
        folder = base / "web apps"
        (folder / "ROOT").mkdir(parents=True)
        (folder / "ROOT/index.jsp").write_text('Site <%= 2+3 %>')
        registry = home / "hosts/host.json"
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            port = str(s.getsockname()[1])
        with live_window("App.tsx", home, env=env, startup_timeout=900, background=not (args.qr_panel or args.quick or args.overlay),
                         reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
            step(click("nav-tomcat") + click("tab-service") + f'await app.waitFor("id:select-{key}")\n'
                 + 'await app.waitFor("id:tomcat-base-directory")\n'
                 + 'await app.scroll("id:sidebar",-6000)\nawait app.wait(350)\n' + click("nav-hosts"))
            if args.tree:
                step('await app.waitFor("id:site-table-empty")')
                rows = [dict(type="tomcat", name=name, id=i, mark="Comment-" + name, projectPort=19000+i,
                             root=str(folder), port=dict(tomcat=int(port), tomcat_ssl=443))
                        for i, name in enumerate(["base.test", "child.base.test", "peer.test"], 1)]
                registry.write_text(json.dumps(rows))
                step(click("site-project") + 'await app.press("text:Tomcat Projects")\n'
                     'await app.waitFor("id:tc-menu-2")\n' + shot("tree"))
                step('await app.hover("id:tc-menu-2")\nawait app.waitFor("id:tc-links-2")\n'
                     + 'await app.wait(450)\n' + shot("project-menu") + click("tc-links-2")
                     + 'await app.wait(500)\n' + shot("project-links")
                     + 'await app.waitFor("id:tc-link-url-0")\nawait app.waitFor("text:Site Links")\n'
                     + 'expect(app.value("id:tc-link-url-0")).toBe("http://127.0.0.1:19002/")\n'
                     + 'expect(app.count("id:tc-link-url-1")).toBe(0)\n'
                     + 'expect(app.layout("id:tc-link-copy-0").clipped).toBe(false)\n'
                     + click("tc-popup-close")
                     + 'await app.waitUntil(()=>!app.count("id:tc-links-dialog"))\n')
                step(click("tc-tree-1") + 'await app.waitUntil(()=>!app.count("id:tc-menu-2"))\n'
                     'expect(app.count("id:tc-menu-3")).toBe(1)\n' + shot("fold")
                     + click("tc-tree-1") + 'await app.waitFor("id:tc-menu-2")\n'
                     'expect(app.layout("id:tc-mark-1").x).toBe(app.layout("id:tc-mark-2").x)\n'
                     'const copies=()=>app.texts().filter(t=>t==="Comment-base.test").length\n'
                     'expect(copies()).toBe(1)\n'
                     'await app.hover("id:tc-mark-1")\nawait app.wait(1200)\n' + shot("remark")
                     + 'expect(copies()).toBe(2)\n'
                     + click("tc-menu-3") + click("tc-sort-3") + click("tc-sticky")
                     + 'await app.wait(450)\n' + shot("sort")
                     + 'expect(app.texts().includes("Sticky")).toBe(true)\n'
                     + 'expect(app.layout("id:tc-menu-3").y<app.layout("id:tc-menu-1").y).toBe(true)\n'
                     + 'await app.keyboard.press("Escape")\n' + 'await app.wait(800)\n'
                     'expect(app.layout("id:tc-menu-3").y<app.layout("id:tc-menu-1").y).toBe(true)\n'
                     + shot("sticky"))
                result = json.loads(registry.read_text())
                assert result[0]["id"] == 3 and result[0]["isTop"]
                print("PASS subdomain fold, restore and sticky order")
                return
            if args.overlay:
                from nginx_window import host_pid
                driver = base / "backdrop"
                code = Path(__file__).with_name("nginx-double-click.swift").read_text()
                (base / "click.swift").write_text(code.replace("for count in 1...2", "for count in 1...1"))
                subprocess.run(["swiftc", base / "click.swift", "-o", driver], check=True)
                before = registry.read_bytes() if registry.exists() else None
                step(enter_tomcat()
                     + 'await app.waitFor("id:tc-add")\nawait app.wait(450)\n'
                     + 'const row=app.layout("id:nav-startup-group")\n'
                     + f'await app.screenshot({json.dumps(str(base / "row-"))}+Math.round(row.x+row.width/2)+"-"+Math.round(row.y+row.height/2)+".png")\n'
                     + click("tc-add") + 'await app.waitFor("id:tc-close")\n' + shot("opening")
                     + fill("domain", "unsaved.test") + 'app.onDialog(()=>"Cancel")')
                location, = base.glob("row-*.png")
                subprocess.run([driver, host_pid(), *location.stem.split("-")[1:]], check=True)
                step('await app.wait(500)\nexpect(app.count("id:group-add")).toBe(0)\n'
                     'expect(app.count("id:tc-close")).toBe(1)\n'
                     'app.onDialog(()=>"Confirm")\n' + click("tc-close") + shot("closing")
                     + 'await app.waitUntil(()=>!app.count("id:tc-close"))\n'
                     'expect(app.count("id:group-add")).toBe(0)\n'
                     + click("tc-add") + 'await app.waitFor("id:tc-save")\n' + click("tc-close"))
                assert (registry.read_bytes() if registry.exists() else None) == before
                print("PASS physical backdrop over startup group, no navigation, discard and reopen")
                return
            if args.drawer:
                before = registry.read_bytes() if registry.exists() else None
                with socket.socket() as tls:
                    tls.bind(("127.0.0.1", 0))
                    secure = str(tls.getsockname()[1])
                assert secure != port
                step(enter_tomcat()
                     + click("tc-add") + fill("domain", "https://Drawer.test:8443/page") + fill("root", folder)
                     + fill("http", port)
                     + 'expect(app.texts().includes("Auto SSL Certificates")).toBe(false)\n'
                     + click("tc-ssl") + fill("https", secure)
                     + click("tc-save")
                     + 'await app.wait(450)\nexpect(app.value("id:tc-domain")).toBe("drawer.test")\n'
                     + 'expect(app.texts().some(s=>s.includes("Missing Tomcat certificate or key"))).toBe(false)\n'
                     + shot("missing-key"))
                assert (registry.read_bytes() if registry.exists() else None) == before
                step(fill("cert", base / "absent.crt") + fill("key", base / "absent.key") + click("tc-save")
                     + 'await app.waitUntil(()=>app.texts().some(s=>s.includes("Missing Tomcat certificate or key")))\n'
                     + 'for(const label of ["Tomcat rewrite","SSL","Auto SSL Certificates"]) expect(app.texts().includes(label)).toBe(true)\n'
                     + 'expect(app.count("id:site-dns-close")).toBe(0)\n'
                     + click("tc-auto") + 'await app.waitUntil(()=>!app.count("id:tc-cert"))\n'
                     + 'await app.setViewport(800,600)\nawait app.wait(500)\n'
                     + click("tc-rewrite") + 'await app.waitFor("id:tc-rules")\n'
                     + click("tc-context") + 'await app.wait(400)\n' + shot("expanded")
                     + 'app.onDialog(()=>"Cancel")\n' + click("tc-close")
                     + 'await app.wait(400)\nexpect(app.count("id:tc-save")).toBe(1)\n'
                     + 'app.onDialog(()=>"Confirm")\n' + click("tc-close")
                     + 'await app.waitUntil(()=>!app.count("id:tc-save"))\n'
                     + click("tc-add") + 'expect(app.count("id:tc-rules")).toBe(0)\n'
                     + 'expect(app.count("id:tc-cert")).toBe(0)\n' + shot("reopened")
                     + click("tc-close"))
                assert (registry.read_bytes() if registry.exists() else None) == before
                print("PASS missing manual pair, automatic, narrow drawer, discard, reopen, registry unchanged")
                return
            if args.quick:
                step('await app.waitFor("id:site-table-empty")')
                registry.write_text(json.dumps([{"type": "php", "id": 3, "name": "other.test"}]))
            step(enter_tomcat()
                 + click("tc-add") + fill("domain", "drawer.test") + fill("root", folder)
                 + fill("http", port) + (fill("mark", "ProbeNote") if args.quick else "") + shot("drawer") + click("tc-save") + saved + shot("saved"))
            row, = [r for r in json.loads(registry.read_text()) if r["type"] == "tomcat"]
            assert row["type"] == "tomcat" and row["name"] == "drawer.test"
            ident = str(row["id"])
            url = "http://drawer.test:" + port
            if args.quick:
                from nginx_window import host_pid
                driver = base / "click"
                subprocess.run(["swiftc", Path(__file__).with_name("nginx-double-click.swift"),
                                "-o", driver], check=True)
                original = registry.read_bytes()
                stamp = registry.stat().st_mtime_ns
                step(f'''await app.setViewport(1200,800)
await app.waitFor("text:ProbeNote")
await app.wait(400)
const cell=app.layout("text:ProbeNote")
await app.screenshot({json.dumps(str(base / "cell-"))}+Math.round(cell.x+cell.width/2)+"-"+Math.round(cell.y+cell.height/2)+".png")''')
                shot_path, = base.glob("cell-*.png")
                subprocess.run([driver, host_pid(), *shot_path.stem.split("-")[1:]], check=True)
                step(f'await app.waitFor("id:tc-quick-name-{ident}")\n'
                     + click("tc-quick-name-" + ident) + click("tc-quick-mark-" + ident)
                     + 'await app.wait(350)\n'
                     + fill("quick-name-" + ident, "other.test") + shot("duplicate")
                     + 'await app.keyboard.press("Enter")\n'
                     + f'await app.waitFor("label:{url}")\nawait app.wait(550)\n'
                     + 'expect(app.count("id:site-dns-close")).toBe(0)')
                assert registry.read_bytes() == original and registry.stat().st_mtime_ns == stamp
                print("PASS cross-type duplicate name reverted without writing or opening DNS setup")
                return
            step(f'await app.hover("label:{url}")\nawait app.wait(2200)\nawait app.waitFor("id:url-qr-image",{{timeout:12000}})\n'
                 + shot("qr") + 'await app.hover("id:site-dns")\nawait app.wait(700)\n')
            if args.qr_panel:
                from tomcat_qr_panel import verify
                verify(step, base, url, registry)
                return
            step(click("site-project") + 'await app.waitFor("text:PHP Projects")\nawait app.press("text:PHP Projects")\n'
                 + click("site-add") + 'await app.waitFor("id:site-name")\n' + click("site-cancel")
                 + f'expect(app.count("text:{url}")).toBe(0)\n'
                 + click("site-project") + 'await app.press("text:Tomcat Projects")\n')
            assert json.loads(registry.read_text()) == [row]
            step(click("tc-menu-" + ident) + click("tc-sort-" + ident) + click("tc-sticky") + 'await app.keyboard.press("Escape")\n'
                 + click("tc-menu-" + ident) + click("tc-links-" + ident) + shot("links") + click("tc-popup-close"))
            assert json.loads(registry.read_text())[0]["isTop"]
            step(click("tc-menu-" + ident) + click("tc-edit-" + ident) + fill("mark", "edited") + click("tc-save") + saved
                 + 'await app.waitFor("text:edited")\n' + 'await app.scroll("id:sidebar",520)\nawait app.wait(350)\n' + click("nav-tomcat") + click("tab-service")
                 + click("service-start-" + key) + f'await app.waitFor("id:service-stop-{key}",{{timeout:45000}})')
            assert subprocess.check_output(["curl", "--noproxy", "*", "-fsS", "--max-time", "12",
                                            "-H", "Host: drawer.test", "http://127.0.0.1:" + port + "/index.jsp"]) == b"Site 5"
            if args.web_change:
                def running_pid():
                    pids = subprocess.check_output(["lsof", "-nP", "-t", f"-iTCP:{port}", "-sTCP:LISTEN"],
                                                   text=True).splitlines()
                    assert len(pids) == 1, pids
                    assert subprocess.check_output(["curl", "--noproxy", "*", "-fsS", "--max-time", "12",
                                                    "-H", "Host: drawer.test", "http://127.0.0.1:" + port + "/index.jsp"]) == b"Site 5"
                    return pids[0]

                def field(name, value):
                    return (f'await app.clear("id:site-{name}")\n'
                            f'await app.paste("id:site-{name}",{{text:{json.dumps(str(value))}}})\n')

                first = running_pid()
                step('await app.scroll("id:sidebar",-6000)\nawait app.wait(350)\n' + click("nav-hosts")
                     + 'if(!app.count("id:site-add")) {\n' + click("site-project")
                     + 'await app.press("text:PHP Projects") }\n' + click("site-add")
                     + field("name", "web.test") + field("root", folder))
                with socket.socket() as peer:
                    peer.bind(("127.0.0.1", 0))
                    http = peer.getsockname()[1]
                step(field("http-port", http) + click("site-runtime") + 'await app.press("text:Static site")\n'
                     + 'app.onDialog(()=>"Confirm")\n' + click("site-save")
                     + 'await app.waitUntil(()=>!app.count("id:site-save"),{timeout:20000})\n')
                second = running_pid()
                assert first != second
                web, = [r for r in json.loads(registry.read_text()) if r["name"] == "web.test"]
                step(click("site-menu-" + str(web["id"])) + click("site-edit-" + str(web["id"]))
                     + field("mark", "remark only") + click("site-save")
                     + 'await app.waitUntil(()=>!app.count("id:site-save"),{timeout:20000})\n'
                     + 'expect(app.count("id:site-apply")).toBe(0)\n'
                     + 'expect(app.texts().some(s=>s.includes("Saved. Start")||s.includes("Saved. Stopped"))).toBe(false)\n')
                edited = running_pid()
                assert edited != second
                assert any(r["id"] == web["id"] and r.get("mark") == "remark only"
                           for r in json.loads(registry.read_text()))
                step('app.onDialog(()=>"Cancel")\n' + click("site-menu-" + str(web["id"]))
                     + click("site-remove-" + str(web["id"])) + 'await app.wait(350)\n')
                assert running_pid() == edited
                step('app.onDialog(()=>"Confirm")\n' + click("site-menu-" + str(web["id"]))
                     + click("site-remove-" + str(web["id"]))
                     + 'await app.waitUntil(()=>app.enabled("id:site-add") && !app.texts().some(s=>s.includes("web.test")),{timeout:20000})\n')
                removed = running_pid()
                assert removed != edited
                print("PASS Web add, remark, cancel and delete, Tomcat PID and JSP verified", first, second, edited, removed)
                step('await app.scroll("id:sidebar",520)\nawait app.wait(350)\n' + click("nav-tomcat") + click("tab-service"))
            step(click("service-stop-" + key) + f'await app.waitFor("id:service-start-{key}",{{timeout:14000}})\n'
                 + 'await app.scroll("id:sidebar",-6000)\nawait app.wait(350)\n' + click("nav-hosts") + 'if(!app.count("id:tc-add")) {\n' + click("site-project")
                 + 'await app.press("text:Tomcat Projects") }\n'
                 + click("tc-menu-" + ident) + click("tc-log-" + ident) + 'await app.waitFor("id:tc-access-log")\n'
                 + shot("access") + click("tc-log-close") + 'app.onDialog(()=>"Cancel")\n'  + click("tc-menu-" + ident) + click("tc-delete-" + ident))
            assert json.loads(registry.read_text())[0]["mark"] == "edited"
            step('app.onDialog(()=>"Confirm")\n' + click("tc-menu-" + ident) + click("tc-delete-" + ident)
                 + saved + 'await app.waitFor("id:site-table-empty")\n' + shot("removed"))
            assert json.loads(registry.read_text()) == []
            print("Tomcat add, edit, JSP, cancel and delete verified")


if __name__ == "__main__":
    main()
