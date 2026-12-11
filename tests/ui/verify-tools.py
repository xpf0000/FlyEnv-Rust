"""Exercise normal Tools navigation, conversions, and persisted favorites on macOS."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()


def shot(name):
    if not args.screenshots_dir:
        return ""
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    return f'await app.screenshot({json.dumps(str((args.screenshots_dir / name).resolve()))})\n'


with tempfile.TemporaryDirectory(prefix="flyenv-tools-appkit-") as temporary:
    base = Path(temporary).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    path = home / "module-visibility.json"
    flags = json.loads(path.read_text())
    flags["showItem"].update({"tools": True, "node": False})
    path.write_text(json.dumps(flags))
    preferences = home / "tools" / "app.tools.json"
    env = application_environment(base, base / "fnm", base / "nvm")
    enter = ('await app.waitFor("id:nav-tools")\nawait app.press("id:nav-tools")\n'
             'await app.waitFor("id:tools-page")\n')
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + 'await app.waitFor("id:tools-open-base64-string-converter")\n'
              'await app.type("id:tools-search","open Base64 String Converter please")\n'
              'await app.waitUntil(()=>!app.shows("id:tools-open-url-parse"))\n'
              'await app.press("id:tools-open-base64-string-converter")\n'
              'await app.waitFor("id:base64-encode-input")\n'
              'await app.paste("id:base64-encode-input",{text:"😀"})\n'
              'await app.waitUntil(()=>app.value("id:base64-encode-result")==="8J+YgA==")\n'
              'await app.press("id:base64-encode-url-safe")\n'
              'await app.waitUntil(()=>app.value("id:base64-encode-result")==="8J-YgA")\n'
              'await app.paste("id:base64-decode-input",{text:"Z#g=="})\n'
              'await app.waitFor("text:Invalid base64 string")\n'
              'await app.press("id:base64-decode-url-safe")\n'
              'await app.waitUntil(()=>app.value("id:base64-decode-result")==="f")\n'
              + shot("tools-base64.png") +
              'await app.press("id:tools-favorite")\nawait app.waitFor("text:Remove from Favorites")\n'
              'await app.press("id:tools-home")\nawait app.waitFor("id:tools-featured-base64-string-converter")\n'
              'await app.press("id:tools-open-url-parse")\nawait app.waitFor("id:url-parse-input")\n'
              'await app.press("id:url-parse-input")\nawait app.keyboard.press("mod+a")\n'
              'await app.paste("id:url-parse-input",{text:"https://user:pass@[::1]:3000/a?tag=one&tag=two&space=a+b"})\n'
              'await app.waitUntil(()=>app.value("id:url-param-tag")==="two")\n'
              'expect(app.value("id:url-param-space")).toBe("a b")\n'
              'expect(app.value("id:url-hostname")).toBe("[::1]")\n' + shot("tools-url.png") +
              'await app.press("id:tools-home")\nawait app.press("id:tools-open-url-encode")\n'
              'await app.waitUntil(()=>app.value("id:uri-encode-result")==="Hello%20world%20%3A)")\n'
              'await app.waitFor("id:uri-decode-input")\nawait app.press("id:uri-decode-input")\n'
              'await app.keyboard.press("mod+a")\nawait app.paste("id:uri-decode-input",{text:"a%2Bb"})\n'
              'await app.waitUntil(()=>app.value("id:uri-decode-result")==="a+b")\n' + shot("tools-uri.png"))
        assert json.loads(preferences.read_text())["like"] == ["base64-string-converter"]
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + 'await app.waitFor("id:tools-featured-base64-string-converter")\n'
              'await app.press("id:tools-featured-base64-string-converter")\n'
              'await app.waitFor("text:Remove from Favorites")\n'
              'await app.press("id:tools-favorite")\nawait app.waitFor("text:Add to Favorites")\n'
              'await app.press("id:tools-home")\n'
              'await app.waitUntil(()=>!app.shows("id:tools-featured-base64-string-converter"))')
        assert json.loads(preferences.read_text())["like"] == []
    print("Normal Tools window converted Unicode, parsed URL fields, and persisted favorites across windows.")
