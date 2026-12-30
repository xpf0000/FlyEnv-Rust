"""Check macOS App language project tabs, real discovery and the Site picker without installs."""
import argparse
import json
import os
from pathlib import Path
import runpy
import tempfile

from native_window import live_window
from site_window import nav

ui = runpy.run_path(str(Path(__file__).with_name("verify-ruby-perl.py")))
wait, press, field, label = (ui[k] for k in ("wait", "press", "field", "label"))
parser = argparse.ArgumentParser(description=__doc__)
for key in ("node", "python", "go", "screenshots-dir"):
    parser.add_argument("--" + key, type=Path, required=True)
args = parser.parse_args()
out = args.screenshots_dir.resolve()
out.mkdir(parents=True, exist_ok=True)
cases = [
    ("node", "Node Projects", "VitePress", args.node),
    ("python", "Python Projects", "Flask", args.python),
    ("golang", "Go Projects", "Go (Standard)", args.go),
]


def shot(name):
    return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(out / ("app-" + name + ".png")))})\n'


with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-lang-app-") as tmp:
    base = Path(tmp).resolve()
    home, env = ui["sandbox"](base, dict(module="node", brew=[]))
    visible = home / "module-visibility.json"
    prefs = json.loads(visible.read_text())
    prefs["showItem"].update(hosts=True, node=True, python=True, golang=True)
    visible.write_text(json.dumps(prefs))
    paths = []
    for _, _, _, executable in cases:
        assert executable.is_absolute() and os.access(executable, os.X_OK)
        paths.append(str(executable.parent))
    env["PATH"] = os.pathsep.join([str(base / "managers"), *paths, env["PATH"]])
    more = (press("site-more") + wait("site-create-project") + press("site-create-project")
            + wait("site-new-project"))
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        for module, title, framework, executable in cases:
            prefix = module + "-create-"
            search = prefix + "search"
            runtime = prefix + "runtime-input"
            steps(wait("nav-" + module) + press("nav-" + module) + wait(module + "-tabs")
                  + label(title) + press("tab-create") + wait(search) + shot(module)
                  + field(search, framework.upper() + " 12") + wait(prefix + "suggestion-" + framework)
                  + 'await app.keyboard.press("escape")\n' + wait(prefix + "card-" + framework)
                  + press(prefix + "clear") + f'expect(app.value("id:{search}")).toBe("")\n'
                  + field(search, framework) + wait(prefix + "suggestion-" + framework)
                  + 'await app.keyboard.press("enter")\n' + press(prefix + "card-" + framework)
                  + wait(prefix + "choose") + shot(module + "-initial"))
            expected = json.dumps("-" + str(executable.resolve(strict=True)))
            steps(f'await app.waitUntil(()=>app.value("id:{runtime}")?.endsWith({expected}),{{timeout:30000}})\n'
                  + f'expect(app.value("id:{prefix}version-input")).toBe("latest")\n'
                  + f'expect(app.enabled("id:{prefix}confirm")).toBe(false)\n'
                  + press(runtime) + label("Versions set using environment variables")
                  + shot(module + "-versions") + 'await app.keyboard.press("escape")\n'
                  + press(prefix + "cancel"))
            print(module, "real installed list, default and latest passed", flush=True)
        # The last language can leave Site outside the virtualized sidebar.
        steps(nav + wait("site-table-empty"))
        steps(more + wait("php-create-search"))
        for module, _, framework, _ in cases:
            prefix = module + "-create-"
            steps(press("site-create-tab-" + module) + wait(prefix + "card-" + framework)
                  + f'expect(app.value("id:{prefix}search")).toBe({json.dumps(framework)})\n'
                  + shot(module + "-picker") + press(prefix + "card-" + framework)
                  + wait(prefix + "choose") + press(prefix + "close") + wait("site-new-project"))
        steps(press("site-create-close") + more + wait("golang-create-card-Go (Standard)")
              + press("site-create-close"))
    for file in [home / "hosts/host.json", *(home / key / "projects.json" for key, *_ in cases)]:
        assert not file.exists() or not json.loads(file.read_text())
    print("Site menu, shared queries, remembered segment and unchanged projects passed")
