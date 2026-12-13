"""Compare the shared macOS editor with the original Node, Python and Go ProjectEdit drawers."""
import argparse
import json
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation


ui = runpy.run_path(str(Path(__file__).with_name("verify-language-list.py")))
languages, register, visit, wait, press = (ui[name] for name in ("LANGUAGES", "register", "visit", "wait", "press"))
ESC = 'await app.keyboard.press("escape")\n'
CLOSED = 'await app.waitUntil(()=>!app.count("id:project-save"))\n'


def value(field, expected):
    return f'expect(app.value("id:project-{field}")).toBe({json.dumps(str(expected))})\n'


def fill(field, text):
    # Paste the filename as one input so the original empty-command watcher sees the whole basename.
    return (wait("project-" + field) + f'await app.clear("id:project-{field}")\n'
            + f'await app.paste("id:project-{field}",{{text:{json.dumps(str(text))}}})\n')


def scroll(distance):
    return f'await app.scroll("id:project-editor-fields",{distance})\nawait app.wait(200)\n'


def choice(row):
    return "project-choice-" + quote(row["binBin"], safe="")


def edit(row):
    key = row["id"]
    return (wait("project-row-" + key) + 'await app.scroll("id:project-scroll",940)\n' * 2
            + press("project-more-" + key) + press("project-edit-" + key) + wait("project-comment"))


def drawer(width):
    # Original Vue drawer width 550, nav 55, body inset 12, card inset 20.
    return f'''
await app.wait(350)
expect(Math.abs(app.layout("id:project-editor-fields").width-550)).toBeLessThanOrEqual(1)
expect(Math.abs(app.layout("id:project-editor-fields").y-55)).toBeLessThanOrEqual(1)
expect(Math.abs(app.layout("id:project-comment").x-({width}-550+32))).toBeLessThanOrEqual(1)
expect(Math.abs(app.layout("id:project-comment").height-42)).toBeLessThanOrEqual(1)
expect(Math.abs(app.layout("id:project-command").height-120)).toBeLessThanOrEqual(1)
'''


def verify_editor(steps, home, locale, language, rows, output):
    width = 900 if locale == "zh" else 1200
    doc = home / language / "projects.json"
    unchanged = doc.read_bytes()
    api = rows[0]
    placeholder = "选择版本" if locale == "zh" else "Select Version"
    options = press("project-runtime") + wait("project-choice-default") + "".join(wait(choice(row)) for row in rows)

    def shot(state):
        path = output / f"{locale}-{language}-{state}.png"
        return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(path))})\n'

    steps(visit(language) + wait("project-row-" + api["id"]))
    if language == "node":
        steps(press("project-add") + wait("project-command") + drawer(width) + value("comment", "")
              + value("directory", "") + value("command", "") + f'await app.waitFor("text:{placeholder}")\n'
              + 'expect(app.accessibility("id:project-service").checked).toBe("true")\n'
              + 'expect(app.accessibility("id:project-sudo").checked).toBe("false")\n'
              + shot("add") + options + shot("versions") + ESC
              + 'await app.waitUntil(()=>!app.count("id:project-choice-default"))\n' + wait("project-save")
              + scroll(730) + value("port", "3000") + press("project-cancel") + CLOSED)
        assert doc.read_bytes() == unchanged

    # Keep the same visible values and horizontal scroll position as original-*-edit.png.
    steps(edit(api) + drawer(width) + value("comment", "Local API") + value("directory", api["path"])
          + value("command", api["runCommand"])
          + f'await app.waitFor({json.dumps("text:" + api["binVersion"] + "-" + api["binBin"])},{{timeout:30000}})\n'
          + shot("edit") + fill("comment", "unsaved") + press("project-service")
          + 'expect(app.count("id:project-command")).toBe(0)\n' + wait("project-runtime")
          + (shot("nonservice") if language == "node" else "") + press("project-service")
          + value("command", api["runCommand"]) + scroll(730)
          + value("port-0", "4000") + value("port-1", "5000") + ESC + CLOSED)
    assert doc.read_bytes() == unchanged
    print(locale, language, "edit, hidden service fields, Esc and unchanged registration passed", flush=True)
    if language != "node":
        return

    project = home.parent / "node" / "demo"
    project.mkdir()
    files = {"app.ini": "enabled=1\n", "api.log": "original log\n", "app.env": "MODE=local\n"}
    for file, content in files.items():
        (project / file).write_text(content)
    command = "node --version\nnode server.js"
    environment = "MODE=local\nPORT=3000"
    steps(press("project-add") + fill("directory", project) + fill("comment", "  New service  ")
          + options + press(choice(api)) + press("project-mode-file")
          + fill("file", "bin/launch") + value("directory", project) + shot("file")
          + press("project-mode-command") + value("command", "./launch")
          + fill("command", command) + press("project-mode-file") + value("file", "bin/launch")
          + press("project-mode-command") + value("command", command) + scroll(730)
          + press("project-port-add") + fill("port-0", "4000") + press("project-port-add")
          + fill("port-1", "4000") + press("project-save") + wait("project-port-1")
          + 'await app.waitUntil(()=>app.texts().some(s=>s.includes("65535")))\n' + shot("duplicate"))
    assert doc.read_bytes() == unchanged and not (project / ".flyenv").exists()
    steps(fill("port-0", "04100") + 'expect(app.texts().some(s=>s.includes("65535"))).toBe(false)\n'
          + press("project-port-remove-1") + value("port-0", "04100") + shot("ports")
          + press("project-env-mode-specify") + fill("env", environment) + shot("environment")
          + press("project-env-mode-file") + fill("env-file", "app.env")
          + press("project-env-mode-none") + 'expect(app.count("id:project-env-file")).toBe(0)\n'
          + press("project-env-mode-specify") + value("env", environment)
          + press("project-env-mode-file") + value("env-file", "app.env") + scroll(940) * 2)
    for kind, name, path in (("config", "Settings", "app.ini"), ("log", "Output", "api.log")):
        add = press("project-" + kind + "-add")
        steps(add + fill(kind + "-name-0", "  " + name + "  ") + fill(kind + "-path-0", "  " + path + "  ")
              + add + fill(kind + "-name-1", "discard") + press("project-" + kind + "-remove-1")
              + f'expect(app.count("id:project-{kind}-path-1")).toBe(0)\n')
    steps(scroll(940) + fill("pid", "  api.pid  ") + shot("files") + press("project-save") + CLOSED)
    saved = json.loads(doc.read_text())
    assert len(saved) == 3 and saved[1:] == rows
    created = saved[0]
    assert created["id"] and created["id"] not in {row["id"] for row in rows}
    expected = dict(api, id=created["id"], path=str(project), comment="New service", runCommand=command,
                    runFile="bin/launch", additionalProjectPorts=[4100], envVarType="file", envFile="app.env",
                    envVar=environment, configPath=[{"name": "Settings", "path": "app.ini"}],
                    logPath=[{"name": "Output", "path": "api.log"}], pidPath="api.pid")
    assert created == expected, (created, expected)
    assert (project / ".flyenv").is_file()
    steps(edit(created) + value("comment", "New service") + value("command", command)
          + options + press("project-choice-default") + f'await app.waitFor("text:{placeholder}")\n'
          + scroll(730) + value("port-0", "4100") + press("project-port-remove-0")
          + value("env-file", "app.env") + scroll(940) * 2 + value("config-name-0", "Settings")
          + value("log-path-0", "api.log") + value("pid", "api.pid") + shot("restored")
          + press("project-save") + CLOSED)
    assert json.loads(doc.read_text()) == [
        dict(expected, binBin="", binPath="", binVersion="", additionalProjectPorts=[]), *rows,
    ]
    for file, content in files.items():
        assert (project / file).read_text() == content
    print(locale, "Node add, binding, duplicate correction, launch, environment, file rows and reopen passed", flush=True)


def run(base, locale, output):
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update({name: True for name in languages})
    visibility.write_text(json.dumps(settings))
    zh = locale == "zh"
    (home / "settings.json").write_text(json.dumps(dict(
        locale="zh-CN" if zh else "en", theme="dark" if zh else "light", accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base), GVM_ROOT=str(base / "gvm"),
               GOENV="off", GOTOOLCHAIN="local", GOPROXY="off", GOTELEMETRY="off")
    projects = {name: register(base, home, name) for name in languages}
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(f'await app.setViewport({900 if zh else 1200},800)\n')
        for name, rows in projects.items():
            verify_editor(steps, home, locale, name, rows, output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    for locale in ("zh", "en"):
        with TemporaryDirectory(prefix="flyenv-", dir="/tmp") as temporary:
            run(Path(temporary).resolve(), locale, output)
