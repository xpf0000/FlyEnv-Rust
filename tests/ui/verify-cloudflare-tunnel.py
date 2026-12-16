"""Local Cloudflare Tunnel screens. Never start a tunnel or use real credentials."""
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
    owner = home / "cloudflare-tunnel"
    owner.mkdir(parents=True)
    (owner / "initialized").touch()
    show_node_navigation(home)
    prefs = home / "module-visibility.json"
    visibility = json.loads(prefs.read_text())
    for item in ("node nginx flutter mkcert tomcat httpserver bun deno dotnet erlang golang gradle java perl roadrunner "
                 "ruby rust swoole-cli zig clickhouse mongodb neo4j qdrant rabbitmq consul etcd rnacos temporal temporal-cli sdkman").split():
        visibility["showItem"][item] = False
    visibility["showItem"]["cloudflare-tunnel"] = True
    prefs.write_text(json.dumps(visibility))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base))
    store = owner / "tunnels.json"
    for language, locale, theme, width in (("en", "en", "light", 1200), ("zh", "zh-CN", "dark", 900)):
        def shot(name):
            return capture(output, language + "-" + name)

        (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff",
            editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))))
        nav = f"await app.setViewport({width},800)\n" + press("nav-cloudflare-tunnel") + wait("tunnel-add")
        store.write_text("[]")
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(nav + shot("empty") + press("tunnel-add") + wait("tunnel-token") + shot("add")
                 + press("tunnel-cancel"))
        rule = dict(id="first", subdomain="dashboard", zoneName="example.test", zoneId="zone",
                    localService="localhost:8080", protocol="http")
        item = dict(id="one", tunnelId="remote", accountId="account", apiToken="short",
                    cloudflaredBin="/fixture/cloudflared", tunnelName="FlyEnv-Tunnel-1a2a940f1d7f",
                    revision="v1", dns=[rule], pid=1234, busy=True)
        store.write_text(json.dumps([item]))
        (owner / "one-error.log").write_text("synthetic diagnostic\n")
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(nav + wait("tunnel-menu-first") + shot("locked") + press("tunnel-add")
                 + 'expect(app.count("id:tunnel-dialog")).toBe(0)\n'
                 + press("tunnel-expand-one") + shot("collapsed") + press("tunnel-expand-one"))
            step(press("tunnel-menu-one") + wait("tunnel-edit-one") + shot("menu")
                 + press("tunnel-edit-one") + wait("tunnel-client-input") + shot("edit") + press("tunnel-cancel"))
            step(press("tunnel-menu-one") + press("tunnel-logs-one") + wait("tunnel-log-close") + shot("log")
                 + press("tunnel-log-close"))
            step(press("tunnel-menu-first") + press("tunnel-edit-first") + wait("tunnel-subdomain")
                 + shot("rule") + 'await app.paste("id:tunnel-subdomain", {text:"preview"})\n'
                 + press("tunnel-confirm") + 'await app.waitUntil(()=>app.count("id:tunnel-dialog")===0)\n'
                 + shot("saved"))
        updated, = json.loads(store.read_text())
        assert updated["revision"] != "v1" and updated["apiToken"] == "short"
        assert updated["dns"][0]["id"] == "first" and "preview" in updated["dns"][0]["subdomain"]
        assert not updated.get("pid") and not updated.get("busy")
        print(language, "isolated screens passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-tunnel-") as tmp:
        run(Path(tmp).resolve(), args.screenshots_dir.resolve())
