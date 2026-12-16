"""Exercise the Cloudflared macOS client without creating or starting a tunnel."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

tools = runpy.run_path(str(Path(__file__).with_name("verify-temporal.py")))
wait, press, capture = (tools[key] for key in ("wait", "press", "capture"))
VERSION = "2026.12.0"
SHA256 = "898c3fbb9660b56c1badc03e9cb978e9c503c206dc9ce611126da681de726d60"
PACKAGE = "package-" + VERSION
ROW = "service-version-poc-" + VERSION


def run(base, output, archive):
    home = base / "app"
    owner = home / "cloudflared"
    cache = owner / "cache"
    cache.mkdir(parents=True)
    (owner / "initialized").touch()
    if archive:
        assert hashlib.sha256(archive.read_bytes()).hexdigest() == SHA256
        shutil.copyfile(archive, cache / f"cloudflared-{VERSION}.tgz")
    show_node_navigation(home)
    prefs = home / "module-visibility.json"
    visibility = json.loads(prefs.read_text())
    for item in ("node nginx flutter mkcert tomcat httpserver bun deno dotnet erlang golang gradle java perl roadrunner "
                 "ruby rust swoole-cli zig clickhouse mongodb neo4j qdrant rabbitmq consul etcd rnacos temporal temporal-cli sdkman").split():
        visibility["showItem"][item] = False
    visibility["showItem"]["cloudflared"] = True
    prefs.write_text(json.dumps(visibility))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base))
    binary = owner / "packages" / ("cloudflared-" + VERSION) / "cloudflared"
    for language, locale, theme, width in (("en", "en", "light", 1200), ("zh", "zh-CN", "dark", 900)):
        def shot(name):
            return capture(output, language + "-" + name)

        (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff",
            editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))))
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(f"await app.setViewport({width},800)\n" + press("nav-cloudflared") + wait("cloudflared-tabs"))
            step(wait("service-refresh") + shot("initial") + press("tab-versions") + wait("tab-brew")
                 + 'expect(app.count("id:tab-port")).toBe(0)\n')
            if language == "en":
                step(wait("tab-static") + press("tab-static") + wait(PACKAGE) + shot("static") + press(PACKAGE))
                for _ in range(6):
                    step('try {await app.waitUntil(()=>app.accessibility("id:' + PACKAGE +
                         '")?.label.startsWith("Uninstall "), {timeout:15000})} catch {}\n')
                    if binary.exists():
                        break
                receipt = json.loads((binary.parent / ".flyenv-install.json").read_text())
                assert receipt["sha256"] == SHA256
            step(press("tab-static") + wait(PACKAGE) + shot("installed")
                 + press("tab-service") + wait(ROW) + shot("client")
                 + 'expect(app.count("id:service-controls-heading")).toBe(0)\n')
            assert binary.stat().st_mode & 0o111
            output_text = subprocess.check_output([binary, "--version"], env=env, text=True, timeout=8)
            assert "cloudflared version " + VERSION in output_text
            if language == "zh":
                step(press("tab-versions") + press("tab-static") + press(PACKAGE)
                     + press("version-delete-force") + wait("version-delete-input")
                     + 'await app.paste("id:version-delete-input", {text:"Force Delete"})\n'
                     + shot("remove") + press("version-delete-confirm")
                     + f'await app.waitUntil(()=>app.accessibility("id:{PACKAGE}")?.label.startsWith("安装 "))\n')
                assert not binary.parent.exists()
                step(press("tab-service") + shot("after-removal"))
        print(language, VERSION, "client version verified", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-cloudflared-") as tmp:
        run(Path(tmp).resolve(), args.screenshots_dir.resolve(), args.archive)
