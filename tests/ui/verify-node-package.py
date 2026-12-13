"""Exercise a registered project's package drawer, clipboard and error recovery in App.tsx."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path)
screens = parser.parse_args().screenshots_dir
if screens:
    screens = screens.resolve()
    screens.mkdir(parents=True, exist_ok=True)

with tempfile.TemporaryDirectory(prefix="flyenv-node-package-") as tmp:
    base = Path(tmp).resolve()
    home, project = base / "home", base / "my project"
    home.mkdir()
    project.mkdir()
    package = project / "package.json"
    manifest = {"scripts":{"test":"node fixtures/check.js","build":"node build.js"},
                "dependencies":{"@example/pkg":"^3.0.0"},"devDependencies":{"example-dev":"2.1.0"}}
    package.write_text(json.dumps(manifest))
    show_node_navigation(home)
    with live_window("App.tsx", home, env=application_environment(base,base/"fnm",base/"nvm")) as steps:
        steps('await app.waitFor("id:nav-node")\nawait app.press("id:nav-node")\n'
              'await app.waitFor("id:project-add")\nawait app.press("id:project-add")\n'
              + f'await app.type("id:project-directory",{json.dumps(str(project))})\n'
              + 'await app.press("id:project-service")\nawait app.press("id:project-save")\n'
                'await app.waitUntil(()=>!app.shows("id:project-save"))')
        saved = json.loads((home/"node/projects.json").read_text())[0]
        more = "id:project-more-" + saved["id"]
        button = "id:project-package-" + saved["id"]
        steps('await app.scroll("id:project-scroll",940)\n' + f'await app.press("{more}")\nawait app.waitFor("{button}")\n'
              f'await app.press("{button}")\nawait app.waitFor("text:@example/pkg")\n'
              'expect(app.texts()).toContain("example-dev")\nawait app.press("id:package-copy-test")\n'
              'await app.waitFor("text:Copied")\nawait app.waitFor("id:package-message")\n'
              + ('await app.screenshot('+json.dumps(str(screens/"node-package.png"))+')' if screens else ''))
        assert subprocess.check_output(["pbpaste"],text=True) == "node fixtures/check.js"
        assert json.loads(package.read_text()) == manifest
        package.write_text("{invalid")
        steps('await app.press("id:package-reload")\nawait app.waitUntil(()=>app.texts().some(v=>v.includes("Invalid package.json")))\n'
              'expect(app.count("id:package-copy-test")).toBe(0)')
        package.unlink()
        steps('await app.press("id:package-reload")\nawait app.waitFor("text:No package.json in this project.")')
        package.write_text(json.dumps(manifest))
        steps('await app.press("id:package-reload")\nawait app.waitFor("id:package-copy-build")\n'
              'await app.press("id:package-back")\n' + f'await app.waitFor("{more}")')
    print("Node package drawer, system clipboard, malformed/missing manifest and retry passed",flush=True)
