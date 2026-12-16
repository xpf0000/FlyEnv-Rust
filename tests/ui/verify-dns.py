"""Exercise the normal DNS entry. Bind only loopback, never change the host resolver."""
import argparse
import json
from pathlib import Path
import runpy
import subprocess
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

ui = runpy.run_path(str(Path(__file__).with_name("verify-bun-deno.py")))
press, wait, label = (ui[k] for k in ("press", "wait", "label"))


def run(base, shots, locale, width, theme):
    home = base / "app"
    home.mkdir(parents=True)
    show_node_navigation(home)
    prefs = home / "module-visibility.json"
    visibility = json.loads(prefs.read_text())
    visibility["showItem"].update({name: False for name in (
        "node", "nginx", "flutter", "mkcert", "tomcat", "httpserver", "bun", "deno", "dotnet",
        "erlang", "golang", "gradle", "java", "perl", "roadrunner", "ruby", "rust", "swoole-cli",
        "zig", "clickhouse", "mongodb", "neo4j", "qdrant", "rabbitmq", "consul", "etcd", "rnacos",
        "temporal", "temporal-cli", "sdkman")})
    visibility["showItem"]["dns"] = True
    prefs.write_text(json.dumps(visibility))
    (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    config = home / "dns/dns.json"

    def shot(name):
        return f'await app.wait(320)\nawait app.screenshot({json.dumps(str(shots / (locale + "-" + name + ".png")))})\n'

    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(f'await app.setViewport({width},800)\n' + press("nav-dns") + wait("dns-start") + wait("dns-clear")
             + shot("idle") + press("dns-clear"))
        defaults = json.loads(config.read_text())
        assert defaults == json.loads(config.with_name("dns.default.json").read_text())
        assert defaults["resolveIP"]["phpmyadmin.test"] == "127.0.0.1"
        assert defaults["resolveServer"][0] == ("1.1.1.1" if locale == "en" else "223.5.5.5")
        step(press("tab-config") + wait("dns-config-editor") + shot("config")
             + press("tab-common") + wait("common-bind") + shot("common")
             + press("common-bind") + shot("bind") + 'await app.press("role:option[0.0.0.0]")\n'
             + press("tab-service") + wait("dns-start"))
        config.write_text(json.dumps(dict(defaults, bind="127.0.0.1", extra="keep"), indent=2))
        step(press("tab-config") + press("tab-common") + wait("common-bind") + label("127.0.0.1")
             + press("common-bind") + label("0.0.0.0") + shot("bind-custom")
             + 'await app.press("text:0.0.0.0")\nawait app.waitUntil(()=>app.enabled("id:config-save"))\n'
             + press("config-save") + wait("notice-close") + press("notice-close"))
        saved = json.loads(config.read_text())
        assert saved == dict(defaults, extra="keep")
        config.write_text(json.dumps(dict(saved, bind="127.0.0.1"), indent=2))
        step(press("tab-service") + wait("dns-fixed-ip") + label("127.0.0.1") + shot("fixed"))
        assert json.loads(config.read_text())["bind"] == "127.0.0.1"
        step(press("dns-start") + 'await app.wait(600)\n' + shot("start-result"))
        # Some macOS hosts deny binding UDP 53 without a privileged helper.
        # Only query a listener after this app explicitly reports ownership.
        if (shots / (locale + "-running.png")).exists():
            (shots / (locale + "-running.png")).unlink()
        step('if(app.count("id:dns-stop")){\n' + shot("running") + '}else{\n' + wait("dns-start") + '}\n')
        if (shots / (locale + "-running.png")).exists():
            result = subprocess.run(["/usr/bin/dig", "+short", "+tries=1", "+time=2", "@127.0.0.1",
                                     "phpmyadmin.test", "A"], capture_output=True, text=True, check=True)
            assert "127.0.0.1" in result.stdout
            step(label("phpmyadmin.test") + shot("history") + press("dns-clear") + press("dns-stop") + wait("dns-start"))
            print(locale, "loopback query passed")
        else:
            print(locale, "listener did not start, inspect start-result")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    shots = parser.parse_args().screenshots_dir.resolve()
    shots.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-dns-") as tmp:
        for locale, width, theme in (("en", 1200, "light"), ("zh-CN", 900, "dark")):
            run(Path(tmp).resolve() / locale, shots, locale, width, theme)
