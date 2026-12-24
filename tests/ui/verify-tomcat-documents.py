"""Check real service layouts and Catalina rotation/clear in isolated macOS profiles."""
import argparse
import json
import os
from pathlib import Path
import tempfile
import subprocess
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation


def window_driver(base):
    assert base.parent == Path("/private/tmp") and base.name.startswith("flyenv-tomcat-documents-")
    from nginx_window import host_pid
    pid = host_pid()
    host = "nsh-app-flyenv-native-macos-host"
    src = Path(__file__).with_name("packaged-application.swift").read_text()
    driver = base / "driver.swift"
    # AXRows and AXContents duplicate the same large directory tree.
    src = src.replace('let contents = ["AXChildren", "AXSheets", "AXContents", "AXRows", "AXColumns", "AXVisibleChildren"]',
                      'let contents = ["AXChildren", "AXSheets"]')
    driver.write_text(src.replace("flyenv-nginx-panel-", "flyenv-tomcat-documents-")
                      .replace("Nginx-Input.conf", "Legacy.xml").replace("Nginx-Export", "Tomcat-Export"))
    helper = base / "driver"
    subprocess.run(["swiftc", driver, "-o", helper], check=True, timeout=120)
    return [helper, pid, host]


def config_panels(step, base, conf, shot, kind="server", resume=False):
    driver = window_driver(base)
    peer = "web" if kind == "server" else "server"
    target = conf / (kind + ".xml")
    if not target.exists():
        step(f'await app.press("id:tab-{peer}")\nawait app.waitFor("id:tomcat-{peer}-xml")')
    default = conf / (kind + ".xml.default")
    assert not default.exists()
    default.write_bytes(target.read_bytes())
    step(f'await app.press("id:tab-{kind}")\nawait app.waitFor("id:tomcat-{kind}-xml")\n'
         'await app.waitUntil(()=>app.enabled("id:config-default"))')
    sibling = conf / (peer + ".xml")
    saved, other = target.read_bytes(), sibling.read_bytes()
    stamp = target.stat().st_mtime_ns
    source = base / "Legacy.xml"
    end = b"</Server>" if kind == "server" else b"</web-app>"
    draft = saved.replace(end, b"<!-- TomcatImported -->\n" + end)
    assert draft != saved
    source.write_bytes(draft)
    dest = base / "Tomcat-Export"
    dest.mkdir()

    def panel(action, command, path):
        step(f'await app.press("id:config-{action}")')
        subprocess.run(driver + [command, path], timeout=90, check=True)
        step('await app.waitUntil(()=>app.enabled("id:config-import"))\nawait app.wait(350)')
        assert target.read_bytes() == saved and target.stat().st_mtime_ns == stamp
        assert sibling.read_bytes() == other and source.read_bytes() == draft

    for action, dialog in ([] if resume else [("import", "open"), ("export", "save")]):
        for _ in range(2):
            panel(action, "cancel-" + dialog + "-panel", base)
            assert not list(dest.iterdir())
        print(action, "cancelled twice", flush=True)
    panel("import", "import-private-config", source)
    panel("export", "export-private-config", dest)
    assert (dest / "apache-custom.conf").read_bytes() == draft, list(dest.iterdir())
    step('await app.press("id:config-default")\nawait app.wait(500)' + "\n" + shot("default" if kind == "server" else "web-default"))
    (dest / "apache-custom.conf").rename(dest / "draft.xml")
    panel("export", "export-private-config", dest)
    assert (dest / "apache-custom.conf").read_bytes() == default.read_bytes()
    print("PASS native import, draft export, default export and source isolation")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--distributions", type=Path, nargs=2, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--locale", choices=["en", "zh-CN"], default="en")
    parser.add_argument("--panels", action="store_true")
    parser.add_argument("--resume-import", action="store_true", help="Skip previously verified web.xml panel cancellations")
    parser.add_argument("--web-panels", action="store_true")
    parser.add_argument("--frames", action="store_true")
    args = parser.parse_args()
    out = args.screenshots_dir.resolve()
    out.mkdir(exist_ok=True, parents=True)
    dirs = [p.resolve(strict=True) for p in args.distributions]
    with tempfile.TemporaryDirectory(prefix="flyenv-tomcat-documents-", dir="/tmp") as temp:
        base = Path(temp).resolve()
        home = base / "app"
        home.mkdir()
        show_node_navigation(home)
        visibility = home / "module-visibility.json"
        settings = json.loads(visibility.read_text())
        settings["showItem"].update(tomcat=True, node=False)
        visibility.write_text(json.dumps(settings))
        english = args.locale == "en"
        (home / "settings.json").write_text(json.dumps({"locale": args.locale,
            "theme": "light" if english else "dark", "accent": "#409eff"}))
        env = application_environment(base, base / "fnm", base / "nvm")
        env["JAVA_HOME"] = os.environ["JAVA_HOME"]
        env["PATH"] = os.pathsep.join([*(str(root / "bin") for root in dirs), env["PATH"]])
        keys = [quote(str(root / "bin/catalina.sh"), safe="") for root in dirs]

        def shot(name):
            path = out / f"tomcat-{args.locale}-{name}.png"
            return f'await app.wait(400)\nawait app.screenshot({json.dumps(str(path))})\n'

        logs = home / "tomcat/profiles/tomcat10/logs"
        console = logs / "catalina.out"
        access = logs / "localhost_access_log.2026-12-24.txt"
        if args.panels or args.web_panels:
            user = base / "user"
            user.mkdir()
            env.update(HOME=str(user), CFFIXED_USER_HOME=str(user), ZDOTDIR=str(user))
        with live_window("App.tsx", home, env=env, startup_timeout=900, background=not (english or args.panels or args.web_panels),
                         reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
            step('await app.waitFor("id:nav-tomcat")\nawait app.press("id:nav-tomcat")\n'
                 'await app.waitFor("id:tomcat-base-directory",{timeout:35000})\n'
                 + f'await app.waitUntil(()=>app.accessibility("id:select-{keys[1]}")?.selected===true)\n'
                 + ''.join(f'await app.waitFor("id:select-{key}")\n' for key in keys)
                 )
            if args.web_panels:
                config_panels(step, base, logs.parent / "conf", shot, "web", args.resume_import)
                return
            if args.frames:
                step('if(app.layout("id:sidebar")?.width===45) await app.press("id:sidebar-fold")\n'
                     'await app.waitUntil(()=>app.layout("id:sidebar")?.width===280)\n'
                     + shot("expanded-1200") + 'await app.setViewport(1440,800)\nawait app.wait(1000)\n'
                     + shot("expanded-1440") + 'await app.setViewport(800,800)\nawait app.wait(1000)\n'
                     + shot("folded-800"))
                return
            step('await app.setViewport(800,800)\nawait app.waitFor("id:service-table-scroll")\nawait app.wait(1200)\n'
                 + shot("service-800")
                 + 'const x=id=>app.layout("id:service-"+id+"-heading").x\n'
                 + 'const a=x("actions"), c=x("controls"), offset=x("alias")\n'
                 + 'await app.scroll("id:service-table-scroll",300)\n'
                 + 'await app.waitUntil(()=>x("alias") < offset-20)\n'
                 + 'expect(Math.abs(x("actions")-a)).toBeLessThan(2)\n'
                 + 'expect(Math.abs(x("controls")-c)).toBeLessThan(2)\n' + shot("scroll")
                 + 'await app.scroll("id:service-table-scroll",-300)\nawait app.setViewport(1440,800)\n'
                 + 'await app.wait(1200)\n' + shot("service-1440"))
            if args.panels:
                config_panels(step, base, logs.parent / "conf", shot)
                return
            assert not console.exists()
            step('await app.press("id:tab-logs")\nawait app.waitFor("id:log-clear")\n'
                 'await app.waitUntil(()=>["log-clear","log-refresh","log-reveal"].every(id=>!app.enabled("id:"+id)))\n' + shot("missing"))
            logs.mkdir(exist_ok=True)
            access.write_text("access stays")
            console.write_text("first Catalina record\n")
            step('await app.waitUntil(()=>app.texts().some(v=>v.includes("first Catalina record")),{timeout:15000})\n'
                 'expect(app.enabled("id:log-clear")).toBe(true)\n')
            previous = console.with_suffix(".old")
            console.rename(previous)
            console.write_text("second Catalina record\n")
            step('await app.waitUntil(()=>app.texts().some(v=>v.includes("second Catalina record")),{timeout:15000})\n'
                 'expect(app.texts().some(v=>v.includes("first Catalina record"))).toBe(false)\n'
                 + shot("rotated"))
            if english:
                from tomcat_qr_panel import verify_selection
                (logs / "FlyEnv-Finder-Witness-tomcat10").touch()
                step('await app.press("id:log-refresh")\nawait app.wait(400)\n'
                     'await app.press("id:log-reveal")')
                verify_selection(console)
                step('app.onDialog(()=>"Cancel")\nawait app.press("id:log-clear")\nawait app.wait(300)')
                assert console.read_text() == "second Catalina record\n"
                step('app.onDialog(()=>"Confirm")\nawait app.press("id:log-clear")\n'
                     'await app.waitUntil(()=>!app.texts().some(v=>v.includes("second Catalina record")))')
                assert console.read_bytes() == b""
            else:
                # VersionDocuments routes a file failure through fail() and the
                # shared notice row. Independent task messages must stay absent.
                error = ('await app.waitFor("id:notice-error",{timeout:12000})\n'
                         'expect(app.count("id:notice-error")).toBe(1)\n'
                         'expect(app.count("id:message-error")).toBe(0)\n'
                         'expect(Math.abs(app.layout("id:notice-error").y-16)<1).toBe(true)\n'
                         'expect(Math.abs(app.layout("id:notice-error").x+app.layout("id:notice-error").width/2-720)<1.5).toBe(true)\n')
                try:
                    console.chmod(0)
                    step(error + shot("denied") +
                         'expect(app.enabled("id:log-clear")).toBe(false)\n'
                         'await app.press("id:notice-close")\nawait app.wait(2050)\n'
                         'expect(app.count("id:notice-error")).toBe(0)')
                    console.chmod(0o400)
                    step('await app.waitUntil(()=>app.enabled("id:log-clear"))\n'
                         'app.onDialog(()=>"确定")\nawait app.press("id:log-clear")\n'
                         + error + 'await app.press("id:notice-close")')
                    assert console.read_text() == "second Catalina record\n"
                finally:
                    console.chmod(0o600)
                with console.open("a") as handle:
                    handle.write("追加一行\n")
                step('await app.waitUntil(()=>app.texts().some(v=>v.includes("追加一行")))\n')
                console.write_bytes(b"")
                step('await app.waitUntil(()=>!app.texts().some(v=>v.includes("追加一行")))\n'
                     'expect(app.enabled("id:log-clear")).toBe(true)\n' + shot("empty"))
                print("PASS read denial, message dismissal, recovery, write denial, append, truncation")
            assert access.read_text() == "access stays"
            assert previous.read_text() == "first Catalina record\n"
            print("PASS", args.locale, "layout, missing, rotation", "cancel/clear" if english else "")


if __name__ == "__main__":
    main()
