"""Exercise only private FTP account files. Never call the system Helper or start the service."""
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
    owner = home / "pure-ftpd"
    owner.mkdir(parents=True)
    (owner / "initialized").touch()
    show_node_navigation(home)
    prefs = home / "module-visibility.json"
    visibility = json.loads(prefs.read_text())
    for item in ("node nginx flutter mkcert tomcat httpserver bun deno dotnet erlang golang gradle java perl roadrunner "
                 "ruby rust swoole-cli zig clickhouse mongodb neo4j qdrant rabbitmq consul etcd rnacos temporal temporal-cli sdkman").split():
        visibility["showItem"][item] = False
    visibility["showItem"]["pure-ftpd"] = True
    prefs.write_text(json.dumps(visibility))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base))
    store = owner / "pureftpd.json"
    for name in ("site", "site-two/public"):
        (base / name).mkdir(parents=True)
    preview = {"user": "preview", "pass": "DemoOnly12345678", "dir": str(base / "site")}
    editor = {"user": "editor", "pass": "ExampleOnly12345", "dir": str(base / "site-two/public")}
    for language, locale, theme, width in (("en", "en", "light", 1200), ("zh", "zh-CN", "dark", 900)):
        def shot(name):
            return capture(output, language + "-" + name)

        (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff",
            editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))))
        nav = f"await app.setViewport({width},800)\n" + press("nav-pure-ftpd") + wait("ftp-service")
        store.write_text(json.dumps([preview, editor]))
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(nav + wait("ftp-edit-preview") + wait("ftp-start") + wait("pure-ftpd-version") + 'await app.hover("id:ftp-service")\n' + shot("accounts"))
            step(press("ftp-add") + wait("ftp-user")
                 + 'await app.waitUntil(()=>app.value("id:ftp-pass").length===16)\n'
                 + shot("add") + 'await app.paste("id:ftp-user",{text:"preview"})\n'
                 + press("ftp-confirm") + wait("ftp-dialog") + shot("duplicate") + press("ftp-cancel"))
            assert json.loads(store.read_text()) == [preview, editor]
            step(press("ftp-edit-preview") + wait("ftp-pass") + shot("edit")
                 + press("ftp-cancel") + press("tab-config") + wait("pure-ftpd-config") + shot("config"))
            config = owner / "pure-ftpd.conf"
            assert config.read_bytes() == (owner / "pure-ftpd.conf.default").read_bytes()
            assert str(owner / "pureftpd.pdb") in config.read_text()
            step(press("tab-versions") + wait("tab-brew") + wait("change-brew-pure-ftpd")
                 + 'expect(app.count("id:tab-static")).toBe(0)\n' + shot("brew"))
            if Path("/opt/local/bin/port").exists():
                step(press("tab-port") + wait("change-port-pure-ftpd") + shot("port"))
            assert json.loads(store.read_text()) == [preview, editor]
            assert not (owner / "pureftpd.passwd").exists()
        print(language, "isolated screens passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-pureftp-") as tmp:
        run(Path(tmp).resolve(), args.screenshots_dir.resolve())
