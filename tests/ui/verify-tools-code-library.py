"""Exercise Code Library persistence through the registered macOS Tools page."""
import argparse
import json
from pathlib import Path
import tempfile
from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser()
parser.add_argument("--width", type=int, choices=[800, 1200], default=1200)
args = parser.parse_args()

with tempfile.TemporaryDirectory(prefix="flyenv-tools-code-library-") as temporary:
    base = Path(temporary).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    flags = json.loads((home / "module-visibility.json").read_text())
    flags["showItem"].update({"tools": True, "node": False})
    (home / "module-visibility.json").write_text(json.dumps(flags))
    env = application_environment(base, base / "fnm", base / "nvm")
    enter = ('await app.scroll("id:sidebar",3000)\nawait app.waitFor("id:nav-tools")\n'
             'await app.press("id:nav-tools")\nawait app.waitFor("id:tools-page")\n'
             'await app.press("id:tools-open-CodeLibrary")\nawait app.waitFor("id:tools-code-library-page")\n')
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(f'await app.setViewport({args.width},800)\n' + enter +
              'await app.press("id:tools-code-library-add-group")\n'
              'await app.waitFor("id:tools-code-library-group-dialog")\n'
              'await app.paste("id:tools-code-library-group-name",{text:"Examples"})\n'
              'await app.press("id:tools-code-library-group-save")\n'
              'await app.waitUntil(()=>app.texts().includes("Examples"))\n'
              'await app.press("id:tools-code-library-add-item")\n'
              'await app.waitFor("id:tools-code-library-item-dialog")\n'
              'await app.paste("id:tools-code-library-item-name",{text:"Hello"})\n'
              'await app.paste("id:tools-code-library-item-comment",{text:"Smoke test"})\n'
              'await app.paste("id:tools-code-library-item-value",{text:"print(1)"})\n'
              'await app.press("id:tools-code-library-item-save")\n'
              'await app.waitUntil(()=>app.texts().includes("Hello"))\n')
        stored = json.loads((home / "tools" / "code-library.json").read_text())
        assert any(group["name"] == "Examples" for group in stored["group"])
        assert any(item["name"] == "Hello" for item in stored["items"])
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(f'await app.setViewport({args.width},800)\n' + enter +
              'await app.waitUntil(()=>app.texts().includes("Hello"))\n'
              'expect(app.texts().includes("Examples")).toBe(true)\n')
print(f"Native Code Library create, persistence, and restart readback passed at {args.width} points.")
