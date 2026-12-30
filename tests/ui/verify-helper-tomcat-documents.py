"""Check the loaded-text save baseline through real Tomcat tabs in a temporary profile."""
import argparse
import json
import os
from pathlib import Path
import shutil
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation


def press(name):
    return (f'await app.waitUntil(()=>app.enabled("id:{name}"),{{timeout:18000}})\n'
            f'await app.press("id:{name}")\n')


def snapshot(path):
    stat = path.stat()
    return stat.st_ino, stat.st_mtime_ns, path.read_bytes()


def check(step, folder, kind, shots):
    peer = "web" if kind == "server" else "server"
    xml = folder / f"{kind}.xml"
    original = snapshot(xml)
    other = folder / f"{peer}.xml"
    untouched = snapshot(other)
    default = xml.with_suffix(".xml.default")
    assert not default.exists()
    sample = ('<Server port="-1">\n  <!-- loaded server -->\n'
              '  <Service name="Catalina"><Connector port="18080" address="127.0.0.1"/></Service>\n</Server>\n' if kind == "server"
              else '<web-app>\n  <!-- loaded web -->\n</web-app>\n')
    default.write_text(sample)
    default_id = snapshot(default)
    editor = f"id:tomcat-{kind}-xml"

    def open_tab():
        step(press("tab-" + kind) + f'await app.waitFor("{editor}")\n'
             'await app.waitUntil(()=>app.enabled("id:config-save"))')

    open_tab()
    step(press("config-default") + 'await app.wait(500)\n' + press("config-save")
         + 'await app.keyboard.press("mod+s")\nawait app.wait(1100)\n'
         'expect(app.count("id:notice-success")).toBe(0)\n'
         'expect(app.texts().some(text=>text.includes("Operation failed"))).toBe(false)\n'
         + f'await app.screenshot({json.dumps(str(shots / (kind + "-loaded.png")))})')
    assert snapshot(xml) == original and snapshot(default) == default_id
    step(f'await app.paste("{editor}",{{text:"<!-- edited once -->"}})\n'
         'await app.keyboard.press("mod+s")\nawait app.waitFor("id:notice-success")\n'
         + press("notice-close"))
    saved = xml.read_text()
    assert saved.count("<!-- edited once -->") == 1 and saved.replace("<!-- edited once -->", "") == sample, saved[:240]
    written = snapshot(xml)
    step(press("tab-service") + 'await app.wait(400)')
    open_tab()
    step(press("config-save") + 'await app.wait(1000)\nexpect(app.count("id:notice-success")).toBe(0)')
    assert snapshot(xml) == written and snapshot(other) == untouched and snapshot(default) == default_id
    step(press("tab-service"))
    print("PASS", kind, "default, no-op shortcut and button, edit, reopen, sibling unchanged", flush=True)


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--distribution", type=Path, required=True, help="local Tomcat 10 root")
    cli.add_argument("--screenshots-dir", type=Path, required=True)
    args = cli.parse_args()
    out = args.screenshots_dir.resolve()
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-xml-", dir="/tmp") as temp:
        base = Path(temp).resolve()
        install = shutil.copytree(args.distribution.resolve(strict=True), base / "Tomcat 10 测试")
        home = base / "profile"
        home.mkdir()
        show_node_navigation(home)
        path = home / "module-visibility.json"
        settings = json.loads(path.read_text())
        settings["showItem"].update(tomcat=True, node=False)
        path.write_text(json.dumps(settings))
        env = application_environment(base, base / "fnm", base / "nvm")
        env["JAVA_HOME"] = os.environ["JAVA_HOME"]
        env["PATH"] = str(install / "bin") + os.pathsep + env["PATH"]
        key = quote(str(install / "bin/catalina.sh"), safe="")
        with live_window("App.tsx", home, env=env, startup_timeout=600,
                         reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
            step(press("nav-tomcat") + 'await app.waitFor("id:tomcat-base-directory",{timeout:35000})\n'
                 f'await app.waitUntil(()=>app.accessibility("id:select-{key}")?.selected===true)')
            folder = home / "tomcat/profiles/tomcat10/conf"
            step(press("tab-web") + 'await app.waitFor("id:tomcat-web-xml")\n' + press("tab-service"))
            for name in ("server", "web"):
                check(step, folder, name, out)


if __name__ == "__main__":
    main()
