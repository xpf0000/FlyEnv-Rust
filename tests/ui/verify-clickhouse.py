"""Check ClickHouse's original four-page macOS workflow against an isolated database."""
import argparse
import json
from pathlib import Path
import runpy
import shutil
import socket
import subprocess
from tempfile import TemporaryDirectory
import time
from urllib.parse import quote
import urllib.request
from xml.sax.saxutils import escape

from native_window import live_window, root
from node_window import application_environment, show_node_navigation


helpers = runpy.run_path(str(root / "tests/ui/verify-dotnet-projects.py"))
wait, press, label = (helpers[name] for name in ("wait", "press", "label"))
RELEASES = ["26.11.19.9-stable", "26.10.30.10-stable", "26.9.54.4-stable",
            "26.8.64.6-lts", "26.3.77.6-lts"]


def visibility(home):
    show_node_navigation(home)
    path = home / "module-visibility.json"
    setup = json.loads(path.read_text())
    setup["showItem"].update(clickhouse=True, node=False)
    path.write_text(json.dumps(setup))


def capture(output, name):
    return "await app.wait(250)\n" + f"await app.screenshot({json.dumps(str(output / (name + '.png')))})\n"


def verify_empty(base, output):
    home = base / "empty"
    cache = home / "clickhouse/cache"
    cache.mkdir(parents=True)
    (cache.parent / "initialized").touch()
    (cache / "versions-mac-arm64.json").write_text(json.dumps(RELEASES))
    visibility(home)
    env = application_environment(base, base/"fnm", base/"nvm")
    for locale, theme, width, language in (("en", "light", 1200, "en"), ("zh-CN", "dark", 900, "zh")):
        (home/"settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff")))
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(f"await app.setViewport({width},800)\n" + press("nav-clickhouse") + wait("clickhouse-tabs")
                 + wait("tab-static") + capture(output, language+"-clickhouse-empty-default")
                 + press("tab-service") + label("暂无数据" if language == "zh" else "No Data")
                 + capture(output, language+"-clickhouse-empty-service"))


def free_ports():
    with socket.socket() as first, socket.socket() as second:
        first.bind(("127.0.0.1", 0))
        second.bind(("127.0.0.1", 0))
        return first.getsockname()[1], second.getsockname()[1]


def query(binary, tcp, sql):
    return subprocess.check_output([
        binary, "client", "--host", "127.0.0.1", "--port", str(tcp), "--user", "default",
        "--password", "private-fixture", "--query", sql,
    ], text=True, timeout=10).strip()


def verify(base, binaries, output, archive=None, panel=None):
    home = base / "app"
    owner = home / "clickhouse"
    cache = owner / "cache"
    cache.mkdir(parents=True)
    (owner / "initialized").touch()
    (cache / "versions-mac-arm64.json").write_text(json.dumps(RELEASES))
    if archive:
        shutil.copyfile(archive, cache / "clickhouse-26.3.77.6-lts.bin")
    if panel:
        companion = owner / "ch-ui"
        (companion / "cache").mkdir(parents=True)
        (companion / "initialized").touch()
        shutil.copyfile(panel, companion / "cache/ch-ui-2.35.0.bin")
    candidates = []
    for index, original in enumerate(binaries):
        private = base / "versions" / str(index) / "clickhouse"
        private.parent.mkdir(parents=True)
        subprocess.run(["/bin/cp", "-c", original.resolve(strict=True), private], check=True)
        candidates.append(private)
    (owner / "preferences.json").write_text(json.dumps(dict(
        selected=str(candidates[0]), notes={}, dirs=[str(path.parent) for path in candidates],
    )))
    visibility(home)
    env = application_environment(base, base/"fnm", base/"nvm")
    http, tcp = free_ports()

    def shot(name):
        return capture(output, name)

    def row(verb, binary):
        return verb + "-" + quote(str(binary), safe="")

    def replace(text):
        return (
            'await app.paste("id:clickhouse-config-editor",{text:" "})\n'
            'await app.keyboard.press("mod+a")\n' +
            f'await app.paste("id:clickhouse-config-editor",{{text:{json.dumps(text)}}})\n' +
            'await app.keyboard.press("mod+s")\n'
            'await app.waitUntil(()=>app.texts().some(text=>text.startsWith("Saved")))\n' +
            press("notice-close")
        )

    enter = press("nav-clickhouse") + wait("clickhouse-tabs")
    def appearance(locale, theme):
        settings = dict(locale=locale, theme=theme, accent="#409eff",
                        editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))
        (home/"settings.json").write_text(json.dumps(settings))

    appearance("en", "light")
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(enter + press("tab-service") + wait(row("service-start", candidates[0])) + shot("en-clickhouse-stopped"))
        step(press("tab-versions") + wait("tab-static") + shot("en-clickhouse-static")
             + 'expect(!!app.accessibility("id:tab-brew")).toBe(false)\n'
             + 'expect(!!app.accessibility("id:tab-port")).toBe(false)\n')
        if archive:
            step(press("package-26.3.77.6-lts")
                 + 'await app.waitFor("label:Uninstall ClickHouse-26.3.77.6-lts", {timeout:60000})\n'
                 + shot("en-clickhouse-static-installed"))
        step(press("tab-config") + wait("clickhouse-config-editor") + shot("en-clickhouse-config-initial"))
        config = (owner/"config.xml").read_text().replace(">8123<", f">{http}<").replace(">9000<", f">{tcp}<")
        step(replace(config) + shot("en-clickhouse-config") + press("tab-users.xml") + wait("clickhouse-config-editor"))
        users = (owner/"users.xml").read_text().replace("<password></password>", "<password>private-fixture</password>")
        step(replace(users) + shot("en-clickhouse-users") + press("tab-service")
             + press(row("service-start", candidates[0])) + wait("clickhouse-web") + shot("en-clickhouse-running"))
        if panel:
            step(press("tab-logs") + press("tab-ch-ui-start-error") + wait("clickhouse-log-editor")
                 + shot("en-clickhouse-companion-log-before-start") + press("tab-service"))
            with socket.socket() as occupant:
                occupant.bind(("127.0.0.1", 3488))
                occupant.listen()
                step(press("clickhouse-web")
                     + 'await app.waitUntil(()=>app.texts().some(text=>text.includes("CH-UI cannot use port 3488")), {timeout:60000})\n'
                     + shot("en-clickhouse-panel-retry") + press("message-close"))
            step(press("clickhouse-web"))
            deadline = time.monotonic() + 90
            while True:
                try:
                    with urllib.request.urlopen("http://127.0.0.1:3488/", timeout=2) as response:
                        assert response.status == 200
                    break
                except OSError:
                    if time.monotonic() >= deadline:
                        raise
                    time.sleep(0.2)
        query(candidates[0], tcp, "CREATE TABLE ui_probe (id UInt32) ENGINE = MergeTree ORDER BY id")
        query(candidates[0], tcp, "INSERT INTO ui_probe VALUES (27)")
        assert query(candidates[0], tcp, "SELECT id FROM ui_probe") == "27"
        step(press("tab-logs") + wait("clickhouse-log-editor") + shot("en-clickhouse-log"))
        for stream in ("error", "start-out", "start-error", "ch-ui-start-out", "ch-ui-start-error"):
            capture = "" if panel and stream.startswith("ch-ui-") else shot("en-clickhouse-"+stream)
            step(press("tab-"+stream) + wait("clickhouse-log-editor") + capture)
        step(press("tab-service") + press(row("select", candidates[1]))
             + f'await app.waitUntil(()=>app.accessibility({json.dumps("id:"+row("select", candidates[1]))})?.selected===true)\n')
        step(press(row("service-start", candidates[1])) + wait(row("service-stop", candidates[1])))
        assert query(candidates[1], tcp, "SELECT id FROM ui_probe") == "27"
        step(press(row("service-stop", candidates[1])) + wait(row("service-start", candidates[1])))

    appearance("zh-CN", "dark")
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step('await app.setViewport(900,800)\n' + enter + press("tab-service") + label("备注")
             + label("服务") + wait(row("service-start", candidates[1])) + shot("zh-clickhouse-stopped"))
        step(press(row("service-start", candidates[1])) + wait("clickhouse-web") + shot("zh-clickhouse-running"))
        assert query(candidates[1], tcp, "SELECT id FROM ui_probe") == "27"
        step(press("tab-versions") + wait("tab-static") + shot("zh-clickhouse-static")
             + press("tab-config") + wait("clickhouse-config-editor") + shot("zh-clickhouse-config")
             + press("tab-users.xml") + wait("clickhouse-config-editor") + shot("zh-clickhouse-users")
             + press("tab-logs") + wait("clickhouse-log-editor") + shot("zh-clickhouse-log"))
        for stream in ("error", "start-out", "start-error", "ch-ui-start-out", "ch-ui-start-error"):
            capture = "" if panel and stream.startswith("ch-ui-") else shot("zh-clickhouse-"+stream)
            step(press("tab-"+stream) + wait("clickhouse-log-editor") + capture)
        step(press("tab-service") + press(row("service-stop", candidates[1])) + wait(row("service-start", candidates[1])))
    for port in (http, tcp, 3488) if panel else (http, tcp):
        with socket.socket() as probe:
            assert probe.connect_ex(("127.0.0.1", port)) != 0
    assert escape(str(owner/"data")) in (owner/"config.xml").read_text()

    verify_empty(base, output)
    print("ClickHouse AppKit four pages, two engines, native SQL, data retention and six logs passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--clickhouse", type=Path, nargs=2, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--release-archive", type=Path)
    parser.add_argument("--panel-archive", type=Path)
    options = parser.parse_args()
    output = options.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-clickhouse-window-") as profile:
        verify(Path(profile).resolve(), options.clickhouse, output, options.release_archive, options.panel_archive)
