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
from node_window import application_environment, show_node_navigation


def click(key):
    return (f'await app.waitUntil(()=>app.count("id:{key}")>0 && app.enabled("id:{key}"),{{timeout:14000}})\n'
            f'await app.press("id:{key}")\n')


def fill(key, value):
    return (f'await app.paste("id:tc-{key}",{{text:" "}})\nawait app.keyboard.press("mod+a")\n'
            f'await app.paste("id:tc-{key}",{{text:{json.dumps(str(value))}}})\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--distribution", type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--qr-panel", action="store_true", help="Only exercise native site QR export")
    parser.add_argument("--quick", action="store_true")
    args = parser.parse_args()
    out = args.screenshots_dir.resolve()
    out.mkdir(exist_ok=True, parents=True)

    def shot(name):
        return f'await app.screenshot({json.dumps(str(out / ("tomcat-site-" + name + ".png")))})\n'

    dismiss = ('await app.waitFor("id:hosts-mergedFile")\n'
               'expect(app.enabled("id:hosts-mergedFile")).toBe(false)\n' + click("hosts-close"))
    with tempfile.TemporaryDirectory(prefix="flyenv-tomcat-site-", dir="/tmp") as temp:
        base = Path(temp).resolve()
        home = base / "app"
        home.mkdir()
        show_node_navigation(home)
        visibility = home / "module-visibility.json"
        settings = json.loads(visibility.read_text())
        settings["showItem"].update(tomcat=True, hosts=True, node=False)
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
        with live_window("App.tsx", home, env=env, startup_timeout=900, background=not (args.qr_panel or args.quick),
                         reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
            step(click("nav-tomcat") + click("tab-service") + f'await app.waitFor("id:select-{key}")\n'
                 + 'await app.waitFor("id:tomcat-base-directory")\n'
                 + 'await app.scroll("id:sidebar",-6000)\nawait app.wait(350)\n' + click("nav-hosts"))
            if args.quick:
                step('await app.waitFor("text:No sites")')
                registry.write_text(json.dumps([{"type": "php", "id": 3, "name": "other.test"}]))
            step(click("site-project") + 'await app.press("text:Tomcat Projects")\n'
                 + click("tc-add") + fill("domain", "drawer.test") + fill("root", folder)
                 + fill("http", port) + (fill("mark", "ProbeNote") if args.quick else "") + shot("drawer") + click("tc-save") + dismiss + shot("saved"))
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
                     + fill("quick-name-" + ident, "other.test")
                     + 'await app.keyboard.press("Enter")\n'
                     + f'await app.waitFor("label:{url}")\nawait app.wait(550)\n'
                     + 'expect(app.count("id:hosts-mergedFile")).toBe(0)')
                assert registry.read_bytes() == original and registry.stat().st_mtime_ns == stamp
                print("PASS cross-type duplicate name reverted without writing or hosts preview")
                return
            step(f'await app.hover("label:{url}")\nawait app.waitFor("id:url-qr-image")\n'
                 + shot("qr") + 'await app.hover("id:tc-add")\nawait app.wait(700)\n')
            if args.qr_panel:
                from tomcat_qr_panel import verify
                verify(step, base, url, registry)
                return
            step(click("site-project") + 'await app.press("text:PHP Projects")\n'
                 + click("site-add") + 'await app.waitFor("id:site-name")\n' + click("site-cancel")
                 + f'expect(app.count("text:{url}")).toBe(0)\n'
                 + click("site-project") + 'await app.press("text:Tomcat Projects")\n')
            assert json.loads(registry.read_text()) == [row]
            step(click("tc-menu-" + ident) + click("tc-sort-" + ident) + click("tc-sticky") + click("tc-popup-close")
                 + click("tc-menu-" + ident) + click("tc-links-" + ident) + shot("links") + click("tc-popup-close"))
            assert json.loads(registry.read_text())[0]["isTop"]
            step(click("tc-menu-" + ident) + click("tc-edit-" + ident) + fill("mark", "edited") + click("tc-save") + dismiss
                 + 'await app.waitFor("text:edited")\n' + 'await app.scroll("id:sidebar",520)\nawait app.wait(350)\n' + click("nav-tomcat") + click("tab-service")
                 + click("service-start-" + key) + f'await app.waitFor("id:service-stop-{key}",{{timeout:45000}})')
            assert subprocess.check_output(["curl", "--noproxy", "*", "-fsS", "--max-time", "12",
                                            "-H", "Host: drawer.test", "http://127.0.0.1:" + port + "/index.jsp"]) == b"Site 5"
            step(click("service-stop-" + key) + f'await app.waitFor("id:service-start-{key}",{{timeout:14000}})\n'
                 + 'await app.scroll("id:sidebar",-6000)\nawait app.wait(350)\n' + click("nav-hosts") + 'if(!app.count("id:tc-add")) {\n' + click("site-project")
                 + 'await app.press("text:Tomcat Projects") }\n'
                 + click("tc-menu-" + ident) + click("tc-log-" + ident) + 'await app.waitFor("id:tc-access-log")\n'
                 + shot("access") + click("tc-log-close") + 'app.onDialog(()=>"Cancel")\n'  + click("tc-menu-" + ident) + click("tc-delete-" + ident))
            assert json.loads(registry.read_text())[0]["mark"] == "edited"
            step('app.onDialog(()=>"Confirm")\n' + click("tc-menu-" + ident) + click("tc-delete-" + ident)
                 + dismiss + 'await app.waitFor("text:No sites")\n' + shot("removed"))
            assert json.loads(registry.read_text()) == []
            print("Tomcat add, edit, JSP, cancel and delete verified")


if __name__ == "__main__":
    main()
