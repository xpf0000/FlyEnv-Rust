"""Exercise only private FTP account files. Never bind port 21 or call a real directory picker."""
import argparse
import json
from pathlib import Path
import runpy
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

tools = runpy.run_path(str(Path(__file__).with_name("verify-temporal.py")))
wait, press, capture = (tools[key] for key in ("wait", "press", "capture"))


def run(base, output):
    home = base / "app"
    owner = home / "ftp-srv"
    owner.mkdir(parents=True)
    (owner / "initialized").touch()
    show_node_navigation(home)
    prefs = home / "module-visibility.json"
    visibility = json.loads(prefs.read_text())
    for item in ("node nginx flutter mkcert tomcat httpserver bun deno dotnet erlang golang gradle java perl roadrunner "
                 "ruby rust swoole-cli zig clickhouse mongodb neo4j qdrant rabbitmq consul etcd rnacos temporal temporal-cli sdkman").split():
        visibility["showItem"][item] = False
    visibility["showItem"]["ftp-srv"] = True
    prefs.write_text(json.dumps(visibility))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base))
    store = owner / "ftp-srv.json"
    for name in ("site", "site-two/public"):
        (base / name).mkdir(parents=True)
    preview = {"user": "preview", "pass": "DemoOnly12345678", "dir": str(base / "site")}
    editor = {"user": "editor", "pass": "ExampleOnly12345", "dir": str(base / "site-two/public")}
    for language, locale, theme, width in (("en", "en", "light", 1200), ("zh", "zh-CN", "dark", 900)):
        def shot(name):
            return capture(output, language + "-" + name)

        (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff",
            editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))))
        nav = f"await app.setViewport({width},800)\n" + press("nav-ftp-srv") + wait("ftp-service")
        store.write_text(json.dumps([preview, editor]))
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(nav + wait("ftp-edit-preview") + wait("ftp-start") + 'await app.hover("id:ftp-service")\n' + shot("accounts"))
            step(press("ftp-add") + wait("ftp-user")
                 + 'await app.waitUntil(()=>app.value("id:ftp-pass").length===16)\n'
                 + shot("add") + 'await app.paste("id:ftp-user",{text:"preview"})\n'
                 + press("ftp-confirm") + wait("ftp-dialog") + shot("duplicate") + press("ftp-cancel"))
            assert json.loads(store.read_text()) == [preview, editor]
            step(press("ftp-edit-preview") + wait("ftp-pass") + shot("edit")
                 + press("ftp-generate")
                 + 'await app.waitUntil(()=>app.value("id:ftp-pass")!=="DemoOnly12345678")\n'
                 + press("ftp-confirm") + 'await app.waitUntil(()=>app.count("id:ftp-dialog")===0)\n')
            changed, other = json.loads(store.read_text())
            assert len(changed["pass"]) == 16 and changed["pass"] != preview["pass"]
            assert changed["dir"] == preview["dir"] and changed["user"] == "preview" and other == editor
            assert store.stat().st_mode & 0o077 == 0
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(nav + wait("ftp-edit-preview") + press("ftp-edit-preview") + wait("ftp-pass")
                 + 'expect(app.value("id:ftp-pass")).toBe(' + json.dumps(changed["pass"]) + ')\n' + press("ftp-cancel"))
            cancel = "Cancel" if language == "en" else "取消"
            accept = "Confirm" if language == "en" else "确定"
            step('app.onDialog(()=>'+json.dumps(cancel)+')\n' + press("ftp-delete-preview"))
            assert json.loads(store.read_text()) == [changed, editor]
            step('app.onDialog(()=>'+json.dumps(accept)+')\n' + press("ftp-delete-preview")
                 + 'await app.waitUntil(()=>app.count("id:ftp-delete-preview")===0)\n'
                 + press("ftp-delete-editor") + wait("ftp-empty") + 'await app.wait(4200)\n' + shot("empty"))
            assert json.loads(store.read_text()) == []
            assert (base / "site").is_dir() and (base / "site-two/public").is_dir()
        print(language, "isolated screens passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-ftpsrv-") as tmp:
        run(Path(tmp).resolve(), args.screenshots_dir.resolve())
