"""Compare the four registered desktop pages to the pinned search renderer using an isolated HOME."""
import argparse
import json
import os
from pathlib import Path
import platform
import tempfile
from urllib.parse import quote

from migration_probes import top_error
from file_toolbar import file_toolbar
from native_window import live_window
from search_window import empty_switch_hint, file_tooltips, show_search_navigation
from node_window import application_environment

PROFILES = {
    "elasticsearch": (("9.4.4", "8.19.27"), "bin/elasticsearch", "Version: {}, Build: tar"),
    "meilisearch": (("1.51.0", "1.24.0"), "meilisearch", "meilisearch {}"),
    "typesense": (("30.2", "29.1"), "typesense-server", "Typesense {}"),
    "zincsearch": (("0.4.10", "0.4.5"), "zincsearch", "Zinc version v{}"),
}
TABS = {
    "elasticsearch": [(f"config-{i}", f"elasticsearch-config-{i}") for i in range(3)]
                     + [("logs", "elasticsearch-log")],
    "meilisearch": [("config", "meilisearch-config-editor"), ("logs", "meilisearch-log")],
    "typesense": [("config", "typesense-config-editor"), ("logs", "typesense-server-log")],
    "zincsearch": [("config", "zincsearch-config-editor"), ("logs", "zincsearch-log-editor"),
                   ("error-log", "zincsearch-log-editor")],
}
CONFIG = {
    "meilisearch": ("meilisearch.toml", "meilisearch.default.toml",
                    'http_addr = "localhost:7700"\nenv = "development"\nlog_level = "INFO"\n'),
    "typesense": ("typesense-server.ini", "typesense-server.ini.default", "[server]\napi-port = 8108\n"),
    "zincsearch": ("zincsearch.env", "zincsearch.env.default", "ZINC_SERVER_PORT=4080\n"),
}
SIZES = [(1200, "en", "light"), (800, "zh", "dark"), (1480, "zh", "light")]


def put(path, body):
    path.parent.mkdir(exist_ok=True, parents=True)
    path.write_text(body if isinstance(body, str) else json.dumps(body))


def wait(name):
    return 'await app.waitFor("id:' + name + '", {timeout:25000})\n'


def press(name):
    return wait(name) + 'await app.press("id:' + name + '")\n'


def scan_fixture(module, dist, v):
    """Only the banner and installation layout are exercised for this row."""
    _, executable, banner = PROFILES[module]
    binary = dist / executable
    put(binary, f"#!/bin/sh\necho '{banner.format(v)}'\nexit {int(module == 'typesense')}\n")
    binary.chmod(0o755)
    if module == "elasticsearch":
        for item in ["bin/elasticsearch-env", "jdk.app/Contents/Home/bin/java", f"lib/elasticsearch-{v}.jar"]:
            put(dist / item, "fixture")
        for name in ["elasticsearch.yml", "jvm.options", "log4j2.properties"]:
            put(dist / "config" / name, "# " + name + "\n")
        put(dist / "logs/elasticsearch.log", "Search engine ready\n")
    return binary


def isolated(base, home, run, module, lang, theme, empty, *, seed_config=True):
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base), FLYENV_DATA_ROOT=str(run),
               HOMEBREW_NO_AUTO_UPDATE="1", CARGO_BUILD_JOBS="2")
    env.pop("PORTABLE_EXECUTABLE_DIR", None)
    home.mkdir(parents=True, exist_ok=True)
    show_search_navigation(home, module)
    put(home / "settings.json", dict(locale="zh-CN" if lang == "zh" else "en", theme=theme, accent="#409eff",
                                    editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2)))
    manager = base / "managers/bin"
    (manager.parent / "Cellar").mkdir(parents=True, exist_ok=True)
    versions = PROFILES[module][0]
    formula = "typesense-server" if module == "typesense" else module
    tap = "typesense/tap" if module == "typesense" else "homebrew/core"
    full = f"{tap}/{formula}" if module == "typesense" else formula
    rows = [dict(name=formula, full_name=full, tap=tap, installed=[], versions=dict(stable=versions[0]))]
    for tool in ("brew", "port"):
        launcher = manager / tool
        put(launcher, """#!/bin/sh
prefix=$(dirname "$(dirname "$0")")
case "$1" in
    --cellar) echo "$prefix/Cellar" ;;
    --prefix) echo "$prefix" ;;
    info) echo 'CATALOG' ;;
    search) echo 'FORMULA' ;;
    tap) [ "$#" = 1 ] && echo typesense/tap ;;
    installed|version) exit 0 ;;
    *) exit 1 ;;
esac
""".replace("CATALOG", json.dumps(rows)).replace("FORMULA", full))
        launcher.chmod(0o755)
    env["PATH"] = str(manager) + os.pathsep + env["PATH"]
    owner = home / module
    put(owner / "initialized", "")
    arch = "arm64" if platform.machine() == "arm64" else "amd64"
    put(owner / "cache" / f"versions-mac-{arch}.json", versions)
    bins = []
    if not empty:
        for v in versions:
            relative = {"elasticsearch": f"elasticsearch/v{v}", "meilisearch": "meilisearch-" + v}.get(module, f"{module}/{v}")
            dist = run / "app" / relative
            bins.append(scan_fixture(module, dist, v))
            if module == "typesense":
                put(owner / "log/typesense.log", "Search engine ready\n")
            elif module != "elasticsearch":
                for stream in ("out", "error"):
                    put(owner / f"{module}-{v}-start-{stream}.log", "Search engine ready\n")
    if seed_config and module in CONFIG:
        name, default, text = CONFIG[module]
        put(owner / name, text)
        put(owner / default, text)
    put(owner / "preferences.json", dict(dirs=[str(p.parent) for p in bins], selected="", notes={}))
    return env, bins



def log_path(module, tab, run, binary):
    if module == "elasticsearch":
        return binary.parent.parent / "logs/elasticsearch.log"
    server = run / "server" / module
    if module == "typesense":
        return server / "log/typesense.log"
    stream = "error" if tab == "error-log" or module == "meilisearch" else "out"
    return server / f"{module}-{PROFILES[module][0][0]}-start-{stream}.log"


def main_toolbar(log, width, tool, ai):
    right = width - (63 if tool or ai else 43)
    code = file_toolbar(log, right=right)
    for name, shown in (("tool", tool), ("ai", ai)):
        code += f'expect(app.shows("id:float-{name}")).toBe({json.dumps(shown)})\n'
        if shown:
            code += f'expect(app.layout("id:float-{name}").x > {right}).toBe(true)\n'
    return code


def reload_edge(name):
    return (f'await app.waitUntil(()=>app.enabled("id:{name}"))\n'
            f'await app.press("id:{name}",{{position:{{x:49,y:26}}}})\n'
            'expect(app.shows("id:tools-workspace")).toBe(false)\n'
            'expect(app.shows("id:float-ai-close")).toBe(false)\n')


def observe_log(step, shot, path, tab):
    neighbors = {p: p.read_bytes() for p in path.parent.glob("*.log") if p != path}
    seen = lambda label: f'app.texts().join("").includes({json.dumps(label)})'
    marker = "追加-" + tab
    replacement = "轮转-" + tab
    step('await app.waitUntil(()=>app.enabled("id:log-clear") && ' + seen("Search engine ready") + ')\n'
         'expect(app.count("id:log-search")).toBe(0)\n')
    with path.open("a") as writer:
        writer.write(marker + "\n")
    step(f'await app.waitUntil(()=>{seen(marker)})\n')
    previous = path.with_suffix(".1")
    path.rename(previous)
    path.write_text(replacement + "\n")
    step(reload_edge("log-refresh") + f'await app.waitUntil(()=>{seen(replacement)} && !{seen(marker)})\n'
         + shot("rotated-" + tab) + 'app.onDialog(()=>"Cancel")\n' + press("log-clear") + 'await app.wait(400)\n')
    assert path.read_text() == replacement + "\n"
    step('app.onDialog(()=>"Confirm")\n' + press("log-clear")
         + f'await app.waitUntil(()=>!{seen(replacement)})\n' + press("message-close"))
    assert path.read_bytes() == b"" and marker in previous.read_text()
    assert all(neighbor.read_bytes() == contents for neighbor, contents in neighbors.items())
    print(path.name, "append, rotation, cancel, clear and", len(neighbors), "siblings verified", flush=True)


def failure(step, shot, suffix):
    # Only short-lived --version fixtures are present. No process should
    # survive or replace a real installation when the Start button is pressed.
    step(press("tab-service") + press("service-start-" + suffix)
         + top_error("Operation failed", window_width=1200) + 'await app.hover("id:message-error")\n'
         + 'await app.wait(3200)\nexpect(app.count("id:message-error")).toBe(1)\n'
         + shot("failed") + press("message-close") + wait("service-start-" + suffix)
         + 'await app.waitUntil(()=>app.count("id:message-error")===0)\n')
    step(press("service-start-" + suffix) + top_error("Operation failed", window_width=1200)
         + 'await app.hover("id:tab-service")\n'
         + 'await app.waitUntil(()=>app.count("id:message-error")===0,{timeout:6000})\n'
         + wait("service-start-" + suffix))
    print("Two failure attempts, one localized error each, hover, close and timeout verified", flush=True)


def verify(base, module, shots, size, empty, run, interactions):
    width, lang, theme = size
    home = base / "Library/Application Support/FlyEnv"
    env, bins = isolated(base, home, run, module, lang, theme, empty)
    # Both default buttons, each button alone at minimum width, and the
    # no-floater desktop from the toolbar reference screenshots.
    tool = width == 1200 or (width == 800 and module in ("elasticsearch", "zincsearch"))
    ai = width == 1200 or (width == 800 and not tool)
    prefs = home / "settings.json"
    put(prefs, {**json.loads(prefs.read_text()), "showTool": tool, "showAIRobot": ai})
    if module in CONFIG:
        server = run / "server" / module
        server.mkdir(parents=True)
        for child in (home / module).iterdir():
            if child.name == "log" or child.name.endswith(".log") or child.name in CONFIG[module][:2]:
                child.rename(server / child.name)
    key = f"native-{module}-{width}-{lang}-{theme}"
    print("opening", key, "empty" if empty else "installed", flush=True)

    def shot(name):
        path = shots / f"{key}-{name}.png"
        return 'await app.wait(420)\n' + f'await app.screenshot({json.dumps(str(path))})\n'

    with live_window("App.tsx", home, env=env, startup_timeout=2400, private_profile=True) as step:
        step(f'await app.setViewport({width},{600 if width == 800 else 800})\n'
             + press("nav-" + module) + wait("tab-versions") + wait("tab-service") + wait("tab-static") + shot("initial-empty" if empty else "initial"))
        if empty:
            if width < 960:
                # The compact sidebar is locked to icons and has no service switch.
                sidebar = ('expect(app.layout("id:sidebar").width).toBe(45)\n'
                           'expect(app.enabled("id:sidebar-fold")).toBe(false)\n'
                           f'expect(app.count("id:switch-{module}")).toBe(0)\n')
            else:
                sidebar = wait("switch-" + module) + empty_switch_hint(module, lang.startswith("zh"))
            step(wait("tab-static") + press("tab-service") + wait("service-controls-heading")
                 + sidebar + shot("empty")
                 + 'const entries = app.texts().filter(v=>["Add To PATH","Set Alias","添加到环境变量","设置别名"].includes(v))\n'
                 + 'expect(entries.length).toBe(0)\nconsole.log("empty service menu",entries)\n')
            if module == "elasticsearch":
                for tab, editor in TABS[module]:
                    step(press("tab-" + tab) + wait(editor) + shot("empty-" + tab))
            return
        suffix = quote(str(bins[0]), safe="")
        step(press("tab-service") + wait("service-controls-heading") + wait("service-alias-heading")
             + wait("service-version-" + suffix) + wait("service-start-" + suffix)
             + f'await app.waitUntil(()=>app.accessibility("id:select-{suffix}")?.selected===true)\n'
             + 'expect(app.enabled("id:select-' + suffix + '")).toBe(false)\n' + shot("service"))
        if interactions and width == 1200:
            step(press("sidebar-fold") + 'await app.waitUntil(()=>app.layout("id:sidebar")?.width===45)\n'
                 + shot("folded") + press("sidebar-fold") + 'await app.waitUntil(()=>app.layout("id:sidebar")?.width===280)\n'
                 + press("service-directories") + wait("scan-directories") + shot("directories")
                 + press("close-scan-directories") + 'await app.waitUntil(()=>!app.shows("id:scan-directories"))\n'
                 + 'await app.hover("id:tab-service")\nawait app.wait(400)\n')
            step(f'await app.hover("id:details-{suffix}")\n' + wait("command-path-" + suffix)
                 + wait("command-alias-" + suffix)
                 + 'await app.waitFor("text:Add To PATH")\nawait app.waitFor("text:Set Alias")\n'
                 + f'const frames = ["details-", "command-path-", "command-alias-"].map(prefix=>app.layout("id:"+prefix+"{suffix}"))\n'
                 + 'console.log("service menu frames",frames)\n'
                 + 'const entries=app.texts().filter(v=>["Add To PATH","Set Alias"].includes(v))\n'
                 + 'expect(entries.join("|")).toBe("Add To PATH|Set Alias")\nconsole.log("row service menu",entries)\n'
                 + 'expect(frames[1].y < frames[2].y).toBe(true)\n'
                 + f'expect(!!app.accessibility("id:command-open-{suffix}")).toBe(false)\n'
                 + shot("menu")
                 # ServiceManager/EXT/index.vue in the 1200pt English reference.
                 + 'const [button, first, last] = frames\n'
                 + 'const observed = [button.x,button.y,button.width,button.height,first.x,first.y,first.width,last.y+last.height-first.y]\n'
                 + 'const source = [1112,204.40625,28,28,950,204.5,150,71.1875]\n'
                 + 'expect(observed.every((n,i)=>Math.abs(n-source[i])<=.5)).toBe(true)\n'
                 + press("command-alias-" + suffix) + wait("alias-list")
                 + press("alias-add") + wait("alias-name") + shot("alias")
                 + press("alias-cancel") + press("alias-close"))
            note = "edit-note-" + suffix
            step(press("note-" + suffix) + wait(note) + f'await app.paste("id:{note}",{{text:"  迁移核验  "}})\n'
                 + f'await app.submit("id:{note}")\n' + 'await app.waitFor("text:迁移核验")\n'
                 + press("note-" + suffix) + f'await app.paste("id:{note}",{{text:"discard"}})\n'
                 + 'await app.keyboard.press("escape")\nawait app.waitFor("text:迁移核验")\n')
            step(press("service-refresh") + 'await app.waitUntil(()=>app.enabled("id:service-refresh"))\n'
                 + 'await app.waitFor("text:迁移核验")\n')
        step(press("tab-versions") + wait("tab-static") + wait("copy-package-" + PROFILES[module][0][0]) + shot("static"))
        if module in ("typesense", "meilisearch"):
            step(press("tab-brew") + 'await app.wait(1200)\n' + shot("brew"))
        else:
            step('expect(!!app.accessibility("id:tab-brew")).toBe(false)\n')
        for i, (tab, editor) in enumerate(TABS[module], 2):
            step(press("tab-" + tab) + wait(editor) + shot("tab" + str(i))
                 + main_toolbar(tab in ("logs", "error-log"), width, tool, ai))
            if interactions and module == "elasticsearch" and tab == "config-0":
                path = bins[0].parent.parent / "config/elasticsearch.yml"
                path.write_text("# external update at the right edge\n")
                step(reload_edge("config-reload") +
                     'await app.waitUntil(()=>app.texts().join("").includes("external update at the right edge"))\n')
            if interactions and width >= 1200:
                step(file_tooltips(module, lang == "zh", tab in ("logs", "error-log")))
            if interactions and width == 1200 and tab in ("logs", "error-log"):
                observe_log(step, shot, log_path(module, tab, run, bins[0]), tab)
            if tab == "config" and module == "meilisearch":
                step(press("tab-common") + wait("common-group-General")
                     + 'await app.hover("id:tab-config")\nawait app.wait(900)\n' + shot("common"))
                if interactions and width == 1200:
                    # Compare the rendered column pitch, including the 16pt gap,
                    # at each Tailwind breakpoint from Conf/common.vue.
                    for viewport, columns in [(1023, 2), (1024, 3), (1279, 3), (1280, 4),
                                              (1535, 4), (1536, 5), (1200, 3)]:
                        step(f'await app.setViewport({viewport},800)\n'
                             + 'await app.waitUntil(()=>{const a=app.layout("id:common-db_path"),'
                             + 'b=app.layout("id:common-env"),pane=app.layout("id:common-scroll");'
                             + f'return !!a && !!b && !!pane && Math.abs((b.x-a.x)*{columns}-pane.width)<={columns+1}'
                             + '},{timeout:7000})\n')
                    print("Verified 2, 3, 4 and 5 columns at each breakpoint", flush=True)
                last = "experimental_max_number_of_batched_tasks"
                step('await app.scroll("id:common-scroll",3200)\nawait app.wait(1250)\n'
                     + f'await app.waitUntil(()=>{{const field=app.layout("id:common-{last}"), pane=app.layout("id:common-scroll");'
                     + 'return !!field && !!pane && field.y>=pane.y && field.y+field.height<=pane.y+pane.height+1},{timeout:13500})\n'
                     + wait("common-group-Experimental") + shot("experimental"))
                if width == 800:
                    step(f'expect(app.enabled("id:common-{last}")).toBe(false)\n'
                         + f'await app.press("text:{last}")\n'
                         + f'await app.waitUntil(()=>app.enabled("id:common-{last}"))\n'
                         + f'await app.paste("id:common-{last}",{{text:"1"}})\n'
                         + 'await app.keyboard.press("mod+a")\n'
                         + f'await app.paste("id:common-{last}",{{text:"73"}})\n'
                         + press("config-save") + wait("message-success") + press("message-close"))
                    toml = run / "server/meilisearch/meilisearch.toml"
                    assert last + " = 73" in toml.read_text()
                    print("800pt bottom field enabled, edited and saved in the shared TOML", flush=True)
                step('await app.hover("id:tab-common")\nawait app.scroll("id:common-scroll",-3200)\n'
                     + 'await app.wait(1250)\n' + shot("returned-top"))
                step('await app.waitUntil(()=>{const head=app.layout("id:common-group-General"), pane=app.layout("id:common-scroll");'
                     + 'return !!head && !!pane && head.y>=pane.y && head.y+head.height<=pane.y+pane.height},{timeout:14000})\n'
                     + press("common-group-General") + 'await app.wait(650)\n'
                     + press("common-group-Security") + shot("collapsed") + press("tab-code"))
        if interactions and width == 1200:
            failure(step, shot, suffix)
    if interactions and width == 1200:
        with live_window("App.tsx", home, env=env, startup_timeout=1200, private_profile=True) as step:
            step(press("nav-" + module) + wait("service-controls-heading")
                 + f'await app.waitUntil(()=>app.accessibility("id:select-{suffix}")?.selected===true)\n'
                 + 'await app.waitFor("text:迁移核验")\n' + shot("reopened")
                 + press("note-" + suffix) + press("clear-note-" + suffix)
                 + f'await app.submit("id:{note}")\n' + wait("note-" + suffix)
                 + 'await app.waitUntil(()=>!app.texts().includes("迁移核验"))\n')
    print("verified", key, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--module", choices=list(PROFILES), action="append")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--full", action="store_true")
    parser.add_argument("--interactions", action="store_true")
    parser.add_argument("--empty", action="store_true")
    args = parser.parse_args()
    shots = args.screenshots_dir.resolve()
    shots.mkdir(parents=True, exist_ok=True)
    for name in args.module or PROFILES:
        for size in SIZES if args.full else SIZES[:1]:
            for empty in ([False, True] if args.full else [args.empty]):
                with tempfile.TemporaryDirectory(prefix="flyenv-profile-") as temp, \
                     tempfile.TemporaryDirectory(prefix="flyenv-search-", dir="/tmp") as data:
                    verify(Path(temp).resolve(), name, shots, size, empty, Path(data).resolve(), args.interactions)
