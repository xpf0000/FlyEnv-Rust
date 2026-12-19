"""Exercise native custom-link lifecycle in the Tools module on macOS."""
import json
from pathlib import Path
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

with tempfile.TemporaryDirectory(prefix="flyenv-tools-custom-") as temporary:
    base = Path(temporary).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    flags = home / "module-visibility.json"
    values = json.loads(flags.read_text())
    values["showItem"].update({"tools": True, "node": False})
    flags.write_text(json.dumps(values))
    preferences = home / "tools" / "app.tools.json"
    env = application_environment(base, base / "fnm", base / "nvm")
    enter = ('await app.scroll("id:sidebar",3000)\nawait app.waitFor("id:nav-tools")\nawait app.press("id:nav-tools")\n'
             'await app.waitFor("id:tools-page")\n')
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter +
              'await app.press("id:tools-add")\nawait app.waitFor("id:tools-custom-dialog")\n'
              'await app.paste("id:tools-custom-label",{text:"Docs"})\n'
              'await app.paste("id:tools-custom-url",{text:"https://example.com/docs"})\n'
              'await app.press("id:tools-custom-save")\n'
              'await app.waitUntil(()=>app.texts().includes("Docs"))\n'
              'await app.press("text:Docs >> nth=0")\nawait app.waitFor("id:tools-custom-open")\n'
              'await app.press("id:tools-custom-open")\n'
              'await app.press("id:tools-home")\nawait app.waitFor("text:Docs")\n'
              'await app.press("text:✎ >> nth=0")\nawait app.waitFor("id:tools-custom-dialog")\n'
              'await app.clear("id:tools-custom-label")\nawait app.paste("id:tools-custom-label",{text:"Docs Card"})\n'
              'await app.press("id:tools-custom-save")\nawait app.waitUntil(()=>app.texts().includes("Docs Card"))\n'
              'await app.press("text:☆ >> nth=0")\n'
              'await app.press("text:Docs Card >> nth=0")\nawait app.waitFor("text:Remove from Favorites")\nawait app.waitFor("id:tools-custom-open")\n'
              'await app.press("id:tools-custom-edit")\nawait app.waitFor("id:tools-custom-dialog")\n'
              'await app.clear("id:tools-custom-label")\nawait app.paste("id:tools-custom-label",{text:"Docs Updated"})\n'
              'await app.press("id:tools-custom-save")\nawait app.waitUntil(()=>app.texts().includes("Docs Updated"))\n'
              'app.onDialog(() => "Confirm")\nawait app.press("id:tools-custom-delete")\n'
              'await app.waitUntil(()=>!app.texts().includes("Docs Updated"))\n')
        saved = json.loads(preferences.read_text())
        assert saved["custom"] == []
        assert saved["like"] == []
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + 'await app.waitUntil(()=>!app.texts().includes("Docs Updated"))')
    print("Native custom-link add, edit, favorite, delete, persistence, and restart readback passed.")
