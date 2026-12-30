"""Replay the pinned LanguageProjects Vue fixtures in the normal macOS window."""
import argparse
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation


# Same project data as tests/parity/original-renderer/lang-projects-adapters.mjs.
# These executables only answer the scanner. Nothing installs or runs a project.
LANGUAGES = {
    "node": ("node", "node server.js", "-v", "v{}", "22.14.0", "20.19.0"),
    "python": ("python3", "python3 -m http.server 3000", "--version", "Python {}", "3.13.2", "3.12.9"),
    "golang": ("go", "go run .", "version", "go version go{} darwin/arm64", "1.24.1", "1.23.7"),
}


def register(base, home, language):
    exe, command, query, output, *versions = LANGUAGES[language]
    owner = home / language
    owner.mkdir()
    (owner / "initialized").touch()
    rows = []
    for i, version in enumerate(versions):
        runtime = base / language / version
        binary = runtime / "bin" / exe
        binary.parent.mkdir(parents=True)
        binary.write_text(f'#!/bin/sh\n[ "$*" = "{query}" ] || exit 1\necho "{output.format(version)}"\n')
        binary.chmod(0o700)
        if language == "golang":
            (binary.parent / "gofmt").symlink_to("go")
        path = base / language / ("worker" if i else "api")
        path.mkdir()
        rows.append(dict(
            id=f"{language}-{i}", path=str(path), comment="CLI worker" if i else "Local API",
            binBin=str(binary), binVersion=version, binPath=str(runtime), isService=i == 0,
            commandType="command", runCommand="" if i else command, runFile="", projectPort=3000,
            additionalProjectPorts=[] if i else [4000, 5000], configPath=[], logPath=[], pidPath="",
            isSudo=False, envVarType="none", envVar="", envFile="", runInTerminal=False,
        ))
    (owner / "projects.json").write_text(json.dumps(rows))
    (owner / "preferences.json").write_text(json.dumps(dict(
        dirs=[row["binPath"] for row in rows], selected="", notes={},
    )))
    return rows


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:30000}})\n'


def press(name):
    return wait(name) + f'await app.press("id:{name}")\n'


def search(value):
    return 'await app.clear("id:project-search")\n' + f'await app.type("id:project-search",{json.dumps(value)})\n'


def visit(language):
    return press("nav-" + language) + wait(language + "-tabs") + wait("project-search")


def menu_order(language, row):
    keys = ["open", "edit"]
    if language == "node":
        keys.append("package")
    keys.extend(["terminal", "environment", "copy", "logs", "open-Terminal", "open-VSCode",
                 "open-PhpStorm", "open-WebStorm", "open-Sublime"])
    if language != "node":
        keys.append("open-PyCharm" if language == "python" else "open-GoLand")
    keys.extend(["sort", "remove"])
    ids = [f"id:project-{key}-{row}" for key in keys]
    return f'''const entries={json.dumps(ids)}.map(id=>app.layout(id))
expect(entries.length).toBe(14)
if(!entries.every((e,i)=>!!e && (!i || e.y>entries[i-1].y))) throw Error(JSON.stringify(entries))
expect(app.count("id:project-configs-{row}")).toBe(0)
'''


def verify_page(steps, home, locale, language, rows, output):
    doc = home / language / "projects.json"
    api, worker = (row["id"] for row in rows)
    empty = "暂无数据" if locale == "zh" else "No Data"
    escape = 'await app.keyboard.press("escape")\n'

    def shot(state):
        path = output / f"{locale}-{language}-{state}.png"
        return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(path))})\n'

    steps(visit(language) + wait("project-row-" + api) + wait("project-row-" + worker)
          + wait("project-link-" + api + "-3000") + f'''
expect(app.value("id:project-search")).toBe("")
expect(app.count("id:project-run-{worker}")).toBe(0)
expect(app.count("id:project-ports-{worker}")).toBe(0)
expect(Math.abs(app.layout("id:project-row-{api}").height-49.2)).toBeLessThanOrEqual(1)
expect(Math.abs(app.layout("id:project-row-{api}").width-940)).toBeLessThanOrEqual(1)
''' + shot("list"))
    if language == "node":
        steps(press("project-ports-" + api) + wait("project-link-" + api + "-5000") + f'''
for(const port of [4000,5000]) {{
  const name="id:project-link-{api}-"+port
  expect(app.accessibility(name).label).toBe("http://127.0.0.1:"+port)
  expect(Math.abs(app.layout(name).width-320)).toBeLessThanOrEqual(1)
  expect(Math.abs(app.layout(name).height-32)).toBeLessThanOrEqual(1)
}}
''' + shot("ports") + escape
              + f'await app.waitUntil(()=>!app.count("id:project-link-{api}-5000"))\n')

    # AppKit test presses have no click count. Use the keyboard route to the same row editor.
    options = "".join(wait("project-choice-" + quote(row["binBin"], safe="")) for row in rows)
    steps(search(" ") + 'await app.clear("id:project-search")\n'
          + 'await app.keyboard.press("tab")\n' * 2 + 'await app.keyboard.press("f2")\n'
          + f'if (!app.count("id:project-quick-port-{api}")) await app.keyboard.press("space")\n'
          + wait("project-quick-port-" + api)
          + f'expect(app.value("id:project-quick-port-{api}")).toBe("3000")\n'
          + press("project-quick-version-" + api) + wait("project-choice-default") + options
          + shot("quick") + escape + escape + wait("project-run-" + api))
    assert json.loads(doc.read_text()) == rows

    # One native wheel gesture can end before the last column is fully visible.
    # Wait for the right edge before hovering so the pointer stays on the target.
    steps('await app.scroll("id:project-scroll",940)\n' * 2
          + f'await app.waitUntil(()=>app.layout("id:project-more-{api}").x<={810 if locale == "zh" else 1110})\n'
          + f'await app.hover("id:project-more-{api}")\n' + wait("project-sort-" + api)
          + menu_order(language, api) + shot("menu") + press("project-sort-" + api)
          + wait("project-position-" + api) + f'await app.hover("id:project-position-{api}")\n' + shot("sort") + f'''
await app.drag("id:project-position-{api}",{{y:95}})
await app.waitUntil(()=>app.layout("id:project-row-{worker}").y<app.layout("id:project-row-{api}").y)
''' + shot("preview"))
    assert json.loads(doc.read_text()) == rows, "The preview must not persist the new order"
    steps(escape + f'await app.waitUntil(()=>!app.count("id:project-position-{api}") && app.enabled("id:project-add"))\n'
          + shot("saved"))
    assert json.loads(doc.read_text()) == rows[::-1], "Only the order should change on close"

    # An additional port alone must not match a row.
    if all("5000" not in r["path"] for r in rows):
        steps(search("5000") + wait("project-empty") + press("project-clear") + wait("project-row-" + api))
    steps(search("  local api  ") + f'await app.waitFor("text:{empty}")\n'
          + f'expect(app.count("id:project-row-{api}")).toBe(0)\n'
          + f'expect(app.count("id:project-row-{worker}")).toBe(0)\n'
          + search("  Local API  ") + wait("project-row-" + api)
          + f'expect(app.count("id:project-row-{worker}")).toBe(0)\n'
          + press("tab-service") + press("tab-projects") + wait("project-row-" + api)
          + 'expect(app.value("id:project-search")).toBe("  Local API  ")\n'
          + search("/worker") + wait("project-row-" + worker)
          + f'expect(app.count("id:project-row-{api}")).toBe(0)\n'
          + search(rows[0]["binVersion"]) + wait("project-row-" + api)
          + f'expect(app.count("id:project-row-{worker}")).toBe(0)\n')
    print(locale, language, "list, choices, menu, sort preview and save, search and tabs passed", flush=True)


def run(base, locale, output):
    zh = locale == "zh"
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update({name: True for name in LANGUAGES})
    visibility.write_text(json.dumps(settings))
    (home / "settings.json").write_text(json.dumps(dict(
        locale="zh-CN" if zh else "en", theme="dark" if zh else "light", accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base), GVM_ROOT=str(base / "gvm"),
               GOENV="off", GOTOOLCHAIN="local", GOPROXY="off", GOTELEMETRY="off")
    projects = {name: register(base, home, name) for name in LANGUAGES}
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(f'await app.setViewport({900 if zh else 1200},800)\n')
        for name, rows in projects.items():
            verify_page(steps, home, locale, name, rows, output)
        # Each language retained a different version filter. Clearing one cannot clear another.
        for name, rows in projects.items():
            api, worker = (row["id"] for row in rows)
            steps(visit(name) + wait("project-row-" + api)
                  + f'expect(app.value("id:project-search")).toBe("{rows[0]["binVersion"]}")\n'
                  + f'expect(app.count("id:project-row-{worker}")).toBe(0)\n'
                  + press("project-clear") + wait("project-row-" + worker)
                  + f'expect(app.layout("id:project-row-{worker}").y<app.layout("id:project-row-{api}").y).toBe(true)\n')
            assert json.loads((home / name / "projects.json").read_text()) == rows[::-1]
        print(locale, "cross-language filters and persisted order passed", flush=True)


    if zh:
        return
    # A damaged old record shares its root with every other row. A filter
    # must keep the identity of the last row and the license uses the total.
    doc = home / "node" / "projects.json"
    template = projects["node"][0]
    records = [dict(template, id=f"edge-{i}", comment=f"shared root #{i:02d}") for i in range(30)]
    records[0].update(projectPort=70000, additionalProjectPorts=[49139, 49139, "broken"])
    doc.write_text(json.dumps(records))
    snapshot = doc.stat().st_mtime_ns
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps("await app.setViewport(1480,800)\n" + visit("node") +
              wait("project-invalid-ports-edge-0") + press("project-ports-edge-0") +
              wait("project-link-edge-0-49139") + """
expect(app.count("id:project-link-edge-0-49139")).toBe(1)
expect(app.count("id:project-link-edge-0-70000")).toBe(0)
expect(app.count("id:project-quick-port-edge-0")).toBe(0)
await app.keyboard.press("escape")
await app.waitUntil(()=>!app.count("id:project-link-edge-0-49139"))
""")
        steps(search("shared root #29") + wait("project-row-edge-29") + """
expect(app.count("id:project-row-edge-0")).toBe(0)
await app.hover("id:project-more-edge-29")
""" + press("project-edit-edge-29") + wait("project-comment") + """
expect(app.value("id:project-comment")).toBe("shared root #29")
await app.keyboard.press("escape")
await app.waitUntil(()=>!app.count("id:project-comment"))
""")
        steps(search("missing item") + wait("project-empty") + """
await app.waitUntil(()=>app.enabled("id:project-add") && app.accessibility("id:project-add").label==="The free edition supports three projects.")
""" + press("project-add") + wait("license-status"))
    assert doc.stat().st_mtime_ns == snapshot and json.loads(doc.read_text()) == records
    print("Shared root, damaged ports, filter identity, no rewrite and license count passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    for locale in ("zh", "en"):
        with TemporaryDirectory(prefix="flyenv-", dir="/tmp") as temporary:
            run(Path(temporary).resolve(), locale, output)
