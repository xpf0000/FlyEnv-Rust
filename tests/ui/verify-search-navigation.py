"""Check all search rows together, with and without the official OpenSearch plugin."""
import argparse
import json
import os
from pathlib import Path
import platform
import runpy
import tempfile
from urllib.parse import quote

from native_window import live_window
from search_window import empty_switch_hint

UI = Path(__file__).resolve().parent
PLUGIN = runpy.run_path(str(UI / "verify-opensearch-plugin.py"))
ENGINES = runpy.run_path(str(UI / "verify-search-engines.py"))
PROFILES = ENGINES["PROFILES"]
ORDER = ["elasticsearch", "meilisearch", "opensearch", "typesense", "zincsearch"]
wait, press, absent = (PLUGIN[key] for key in ("wait", "press", "absent"))


def visible(path, modules):
    data = json.loads(path.read_text())
    data["showItem"].update({module: module in modules for module in ORDER})
    path.write_text(json.dumps(data))


def verify_rows(modules, theme):
    return "".join(wait("nav-" + name) + wait("switch-" + name) for name in modules) + """
const names = """ + json.dumps(modules) + """
const rows = names.map(key => app.layout("id:nav-" + key))
// Aside/Index.vue, light.scss and dark.scss. The full four-button toolbar
// sits above the scrolling list, with an extra 1pt border in dark mode.
expect(rows[0].y).toBe(""" + str(144 if theme == "dark" else 143) + """)
for (const name of ["exit", "app-log", "group", "fold"]) {
  expect(app.layout("id:sidebar-" + name).y).toBe(42)
}
for (let i = 1; i < rows.length; i++) {
  expect(rows[i].y - rows[i-1].y).toBe(45)
}
for (let i = 0; i < rows.length; i++) {
  const toggle = app.layout("id:switch-" + names[i])
  expect(rows[i].x).toBe(27)
  expect(toggle.x).toBe(213)
  expect(toggle.width).toBe(40)
  expect(toggle.height).toBe(32)
  expect(Math.abs(toggle.y + toggle.height / 2 - rows[i].y - 22.5) <= 0.5).toBe(true)
  expect(toggle.x >= rows[i].x + rows[i].width - 1).toBe(true)
}
"""


def toolbar_hints(zh):
    hints = {
        "exit": "停止所有已启动的服务并退出FlyEnv" if zh else "Stop all running services and exit FlyEnv",
        "app-log": "App日志" if zh else "App Log",
        "group": "启动或停止所有已显示的服务" if zh else "Start or stop all displayed services",
        "fold": "收起侧边栏" if zh else "Collapse sidebar",
    }
    return "".join(
        f'await app.hover("id:sidebar-{name}")\nawait app.wait(250)\n'
        f'expect(app.texts().includes({json.dumps(hint)})).toBe(false)\n'
        f'await app.waitUntil(()=>app.texts().includes({json.dumps(hint)}),{{timeout:2500}})\n'
        for name, hint in hints.items()
    ) + 'await app.hover("id:tab-service")\n'


def overlay_pairs(base, shots, reference, locale, theme):
    """Exercise the same single-module sidebar as the pinned renderer."""
    language = locale.split("-")[0]
    prefix = f"{language}-{theme}-"
    original = {}
    for line in (reference / "composer-renderer.log").read_text().splitlines():
        if line.startswith(prefix):
            key, data = line.split(" ", 1)
            original[key] = json.loads(data)
    plugin = PLUGIN["seed"](base) / "bin/opensearch"
    home, env = PLUGIN["profile"](base, "opensearch", locale, theme)
    plugin.rename(plugin.with_name("unavailable"))
    visible(home / "module-visibility.json", ["meilisearch"])
    owner = home / "meilisearch"
    arch = "arm64" if platform.machine() == "arm64" else "amd64"
    ENGINES["put"](owner / "initialized", "")
    ENGINES["put"](owner / f"cache/versions-mac-{arch}.json", PROFILES["meilisearch"][0])

    def hover(name, suffix, delay=800):
        key = prefix + suffix
        popup = original[key]
        assert (reference / ("original-" + key + ".png")).is_file()
        target = json.dumps("id:" + name)
        text = json.dumps(popup["content"])
        path = json.dumps(str(shots / ("native-" + key + ".png")))
        values = json.dumps([popup["box"][k] for k in ("x", "y", "width", "height")])
        return f"""
{{
  // Move clear of the last trigger just as the Electron probe does.
  await app.hover("id:tab-service")
  await app.wait(630)
  const bounds = app.layout({target})!
  const expected = {values}
  const actual = [bounds.x, bounds.y, bounds.width, bounds.height]
  expect(actual.every((n,i)=>Math.abs(n-expected[i])<=0.5)).toBe(true)
  const started = Date.now()
  await app.hover({target})
  if ({delay} > 0) {{
    // The attach driver takes time to move the pointer. Anchor the
    // pre-delay observation to the start of that action.
    const remaining = {delay} - 160 - (Date.now()-started)
    if (remaining>0) await app.wait(remaining)
    const elapsed = Date.now()-started
    console.log("early hover check", {json.dumps(key)}, elapsed)
    expect(elapsed < {delay}).toBe(true)
    expect(app.texts().includes({text})).toBe(false)
  }}
  await app.waitUntil(()=>app.texts().includes({text}),{{timeout:2000}})
  await app.wait(250)
  console.log({json.dumps(key)}, actual.join(","), {text})
  await app.screenshot({path})
}}
"""

    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(press("nav-meilisearch") + wait("tab-static") + wait("switch-meilisearch")
             + 'await app.waitUntil(()=>!app.enabled("id:switch-meilisearch"))\nawait app.wait(850)\n'
             + hover("switch-meilisearch", "empty-switch", 400)
             + hover("sidebar-exit", "empty-exit") + hover("sidebar-app-log", "empty-log")
             + hover("sidebar-group", "empty-group") + hover("sidebar-fold", "empty-fold"))
        step(press("sidebar-fold")
             + 'await app.waitUntil(()=>app.layout("id:sidebar")?.width===45)\nawait app.wait(500)\n'
             + hover("nav-meilisearch", "fold-name", 0)
             + hover("sidebar-group", "fold-group") + hover("sidebar-fold", "fold-fold"))
    print(locale, "8 sidebar labels and trigger boxes verified", flush=True)


def verify(base, shots, locale, theme, title):
    plugin = PLUGIN["seed"](base) / "bin/opensearch"
    home, env = PLUGIN["profile"](base, "opensearch", locale, theme)
    parked = plugin.rename(plugin.with_name("unavailable"))
    visibility = home / "module-visibility.json"
    arch = "arm64" if platform.machine() == "arm64" else "amd64"
    for name, (versions, _, _) in PROFILES.items():
        owner = home / name
        (owner / "cache").mkdir(parents=True)
        (owner / "initialized").touch()
        (owner / f"cache/versions-mac-{arch}.json").write_text(json.dumps(versions))
    visible(visibility, ORDER)

    def shot(state):
        filename = str(shots / f"navigation-{locale}-{theme}-{state}.png")
        return 'await app.wait(440)\nawait app.screenshot(' + json.dumps(filename) + ')\n'

    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(verify_rows(ORDER, theme) + PLUGIN["displayed"](title) + shot("enabled"))
        for name in ORDER:
            tab = "tab-brew" if name == "opensearch" else "tab-static"
            step(press("nav-" + name)
                 + f'await app.waitUntil(()=>app.accessibility("id:nav-{name}")?.selected===true)\n'
                 + wait(tab) + press("tab-service") + wait("service-controls-heading")
                 + empty_switch_hint(name, locale != "en"))
        step(toolbar_hints(locale != "en"))
        # Index.vue checks the stored version on each mount. A refresh of an
        # open service table, even when still empty, must not change the tab.
        for name in ORDER:
            tab = "tab-brew" if name == "opensearch" else "tab-static"
            step(press("nav-" + name) + wait(tab))
            if name != "opensearch":
                # The plugin fixture blocks all non-loopback traffic. A user
                # refresh without a cache should remove the old row, then
                # re-entering the empty list should query the restored cache.
                first = "copy-package-" + PROFILES[name][0][0]
                step(wait(first))
                cached = home / name / f"cache/versions-mac-{arch}.json"
                hidden = cached.rename(cached.with_suffix(".parked"))
                try:
                    empty = "No available version" if locale == "en" else "无可用版本"
                    step(press("catalog-refresh") + absent(first) + PLUGIN["displayed"](empty)
                         + absent("notice-error") + absent("message-error") + shot(name + "-offline"))
                finally:
                    hidden.rename(cached)
                step(press("tab-service") + wait("service-controls-heading") + press("tab-versions") + wait(first))
            step(press("tab-service")
                 + wait("service-controls-heading") + press("service-refresh")
                 + 'await app.waitUntil(()=>app.enabled("id:service-refresh"))\n'
                 + wait("service-controls-heading") + absent(tab))
        step(press("nav-meilisearch") + wait("tab-static") + press("tab-service")
             + press("sidebar-fold") + 'await app.waitUntil(()=>app.layout("id:sidebar")?.width===45)\n'
             + "".join(wait("nav-" + name) + absent("switch-" + name) for name in ORDER)
             + f'expect(app.layout("id:nav-elasticsearch").y).toBe({199 if theme == "dark" else 198})\n'
             + 'expect(app.layout("id:nav-elasticsearch").x).toBe(0)\n'
             + "".join(f'expect(app.layout("id:sidebar-{name}").y).toBe({42 + index * 38})\n'
                       for index, name in enumerate(("exit", "app-log", "group", "fold")))
             + shot("folded")
             + 'await app.hover("id:nav-zincsearch")\nawait app.wait(160)\n'
             + 'expect(app.texts().includes("ZincSearch")).toBe(true)\n'
             + 'await app.hover("id:sidebar-fold")\n'
             + 'await app.waitUntil(()=>!app.texts().includes("ZincSearch"))\n'
             + 'await app.waitUntil(()=>app.texts().includes('
             + json.dumps("Expand sidebar" if locale == "en" else "展开侧边栏") + '))\n'
             + press("sidebar-fold")
             + 'await app.waitUntil(()=>app.layout("id:sidebar")?.width===280)\n')
        step(verify_rows(ORDER, theme))
    parked.rename(plugin)
    state = home / "plugins.json"
    plugins = json.loads(state.read_text())
    plugins["plugins"]["opensearch"]["enabled"] = False
    state.write_text(json.dumps(plugins))
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(verify_rows(list(PROFILES), theme) + absent("nav-opensearch") + PLUGIN["displayed"](title) + shot("disabled"))
    visible(visibility, [])
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(wait("sidebar-fold") + shot("hidden") + "".join(absent("nav-" + name) for name in ORDER)
             + 'expect(app.texts().includes(' + json.dumps(title) + ')).toBe(false)\n')
    print(locale, "search order, switches, per-module tab, fold, disabled plugin and empty group verified")


def two_installations(base, shared_root):
    # Do not start any of these version-only fixtures.
    primary = PLUGIN["seed"](base) / "bin/opensearch"
    bins = {"opensearch": [PLUGIN["seed"](base / letter) / "bin/opensearch" for letter in "ab"]}
    home, env = PLUGIN["profile"](base, "opensearch", "en", "light", duplicates=True)
    if shared_root:
        bins["opensearch"][0] = primary
    else:
        primary.rename(primary.with_name("unavailable"))
    visibility = home / "module-visibility.json"
    visible(visibility, ORDER)
    data = json.loads(visibility.read_text())
    data["showItem"]["startup-group"] = True
    visibility.write_text(json.dumps(data))
    arch = "arm64" if platform.machine() == "arm64" else "amd64"
    for name, (versions, _, _) in PROFILES.items():
        roots = ("legacy/app", "b") if shared_root else ("a", "b")
        bins[name] = [ENGINES["scan_fixture"](name, base / root / name, versions[0]) for root in roots]
        ENGINES["put"](home / name / f"cache/versions-mac-{arch}.json", versions)
    for name, pair in bins.items():
        (home / name).mkdir(exist_ok=True)
        (home / name / "initialized").touch()
    return home, env, bins


def command_lookup(base, shots):
    home, env, bins = two_installations(base, False)
    # The desktop searches the resolved directory of which, not the symlink's
    # target name. The selected program must still be the named Meilisearch.
    actual = bins["meilisearch"][0]
    renamed = actual.with_name("different-command")
    renamed.write_text("#!/bin/sh\nexit 2\n")
    renamed.chmod(0o700)
    link = base / "linked/meilisearch"
    link.parent.mkdir()
    link.symlink_to(renamed)
    dirs = [link.parent]
    for first, second in bins.values():
        if first != actual:
            dirs.append(first.parent)
        dirs.append(second.parent)
    env["PATH"] = os.pathsep.join([*(str(d) for d in dirs), env["PATH"]])
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        for name in ORDER:
            a, b = [quote(str(path), safe="") for path in bins[name]]
            step(press("nav-" + name) + press("tab-service") + wait("service-version-" + a)
                 + absent("service-version-" + b)
                 + f'await app.waitUntil(()=>app.accessibility("id:select-{a}")?.selected===true)\n'
                 + 'await app.screenshot(' + json.dumps(str(shots / ("which-" + name + ".png"))) + ')\n')
            profile = json.loads((home / name / "preferences.json").read_text())
            assert profile["selected"] == str(bins[name][0]), (name, profile)
    print("Five first PATH matches, including a renamed symlink target, verified")


def installed(base, shots, shared_root):
    # The group editor asks the modules for startup targets before any of the
    # five pages mount.
    home, env, bins = two_installations(base, shared_root)
    for name, pair in bins.items():
        dirs = [p.parent for p in pair]
        alias = base / ("alias-" + name)
        alias.symlink_to(dirs[0], target_is_directory=True)
        ENGINES["put"](home / name / "preferences.json",
                       dict(dirs=[str(path) for path in [*dirs, alias]], selected="", notes={}))

    def rows(name, selected):
        a, b = [quote(str(p), safe="") for p in bins[name]]
        choice = [a, b][selected]
        return (press("nav-" + name) + wait("service-controls-heading")
                + wait("service-version-" + a) + wait("service-version-" + b)
                + f'expect(app.count("id:service-version-{a}")).toBe(1)\n'
                + f'expect(app.layout("id:service-version-{b}").y < app.layout("id:service-version-{a}").y).toBe(true)\n'
                + f'await app.waitUntil(()=>app.accessibility("id:select-{choice}")?.selected===true)\n')

    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(press("nav-startup-group") + press("group-add") + wait("group-name")
             + 'await app.type("id:group-name","Check search targets")\n'
             + press("group-next") + wait("group-editor-body")
             + 'await app.wait(900)\n'
             + 'for(let i=0;i<5 && !app.count("id:group-module-elasticsearch");i++){\n'
             + '  await app.scroll("id:group-editor-body",420)\n  await app.wait(700)\n}\n')
        for name in ORDER:
            key = quote(str(bins[name][1]), safe="")
            step(press("group-module-" + name) + wait("group-candidate-" + name + "-" + key)
                 + press("group-module-" + name))
        step('app.onDialog(()=>"Confirm")\n' + press("group-cancel") + absent("group-editor-body"))
        for name in ORDER:
            step(rows(name, 1) + press("tab-logs") + absent("service-controls-heading"))
        for name in ORDER:
            editor = "opensearch-log" if name == "opensearch" else ENGINES["TABS"][name][-1][1]
            step(press("nav-" + name) + wait(editor) + absent("service-controls-heading")
                 + 'await app.screenshot(' + json.dumps(str(shots / ("return-" + name + ".png"))) + ')\n')
            profile = json.loads((home / name / "preferences.json").read_text())
            assert profile["selected"] == str(bins[name][1]), (name, profile)
    for name in ORDER:
        file = home / name / "preferences.json"
        profile = json.loads(file.read_text())
        profile["selected"] = str(bins[name][0])
        file.write_text(json.dumps(profile))
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        for name in ORDER:
            step(rows(name, 0))
            assert json.loads((home / name / "preferences.json").read_text())["selected"] == str(bins[name][0])
    print("Five cold startup scans, duplicate paths, tied versions, retained tabs and explicit choices verified",
          "with overlapping app and custom roots" if shared_root else "with custom roots")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--installed", action="store_true")
    mode.add_argument("--overlays", type=Path, help="Compare with original-renderer/search-probe.py --overlays")
    args = parser.parse_args()
    os.umask(0o077)
    shots = args.screenshots_dir.resolve()
    shots.mkdir(exist_ok=True, parents=True)
    if args.installed:
        for shared_root in (False, True):
            folder = shots / ("overlapping" if shared_root else "custom")
            folder.mkdir(exist_ok=True)
            with tempfile.TemporaryDirectory(prefix="flyenv-search-navigation-") as temp:
                installed(Path(temp).resolve(), folder, shared_root)
        with tempfile.TemporaryDirectory(prefix="flyenv-search-navigation-") as temp:
            command_lookup(Path(temp).resolve(), shots)
        raise SystemExit(0)
    for mode in [("en", "light", "Search Engine"), ("zh-CN", "dark", "搜索引擎")]:
        with tempfile.TemporaryDirectory(prefix="flyenv-search-navigation-") as temp:
            if args.overlays:
                overlay_pairs(Path(temp).resolve(), shots, args.overlays, *mode[:2])
            else:
                verify(Path(temp).resolve(), shots, *mode)
