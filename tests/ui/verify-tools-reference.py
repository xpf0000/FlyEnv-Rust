"""Exercise the reference tools through the normal macOS Tools page."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window, root
from node_window import application_environment


def press(target):
    return f'await app.waitFor({json.dumps(target)})\nawait app.press({json.dumps(target)})\n'


def tool(tool_id):
    return press("id:tools-home") + press("id:tools-open-" + tool_id)


def capture(steps, output, name):
    if output:
        steps(f'await app.screenshot({json.dumps(str(output / (name + ".png")))})')


def verify(width, output):
    narrow = width == 800
    height = 600 if narrow else 800
    with tempfile.TemporaryDirectory(prefix="flyenv-reference-tools-") as directory:
        base = Path(directory).resolve()
        home = base / "data"
        home.mkdir()
        entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
        visible = {item["id"].split(".", 1)[1]: False for item in entries if item["id"].startswith("module.")}
        visible["tools"] = True
        (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
        (home / "settings.json").write_text(json.dumps({
            "locale": "zh-CN" if narrow else "en", "theme": "dark" if narrow else "light", "accent": "#409eff",
        }))
        env = application_environment(base, base / "fnm", base / "nvm")
        with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
            steps(f'await app.setViewport({width},{height})\n'
                  f'expect(app.window("main").state()?.contentBounds.size).toEqual({{width:{width},height:{height}}})\n'
                  + press("id:nav-tools") + tool("http-status-codes")
                  + 'await app.waitFor("id:http-status-100")\n')
            capture(steps, output, f"http-{width}-all")
            steps('await app.type("id:http-status-search","WebDav")\n'
                  'await app.waitFor("id:http-status-102")\n'
                  'expect(app.shows("id:http-status-207")).toBe(true)\n'
                  'expect(app.shows("id:http-status-208")).toBe(true)\n'
                  'expect(app.shows("id:http-status-100")).toBe(false)\n')
            capture(steps, output, f"http-{width}-webdav")
            steps('await app.clear("id:http-status-search")\n'
                  'await app.type("id:http-status-search","abc-no-hit")\n'
                  'await app.waitUntil(()=>!app.shows("id:http-status-102"))\n'
                  'await app.waitFor("text:Search results")\n'
                  'await app.clear("id:http-status-search")\n'
                  'await app.waitFor("id:http-status-100")\n'
                  + tool("mime-types") + 'await app.waitFor("id:mime-catalog-table")\n')
            capture(steps, output, f"mime-{width}-initial")
            steps(press("id:mime-type-select")
                  + 'await app.waitFor("id:mime-type-select-search")\n'
                  'await app.type("id:mime-type-select-search","image/jpeg")\n'
                  + press("role:option[image/jpeg]")
                  + 'await app.waitFor("id:mime-extension-result")\n'
                  'expect(app.shows("text:.jpe")).toBe(true)\n'
                  + press("id:mime-extension-select")
                  + 'await app.type("id:mime-extension-select-search",".jpg")\n'
                  + press("role:option[.jpg]")
                  + 'await app.waitFor("id:mime-type-result")\n')
            capture(steps, output, f"mime-{width}-jpeg")
            steps(tool("git-cheatsheet")
                  + 'await app.waitFor("text:Configuration")\n')
            capture(steps, output, f"git-{width}-initial")
            if not narrow:
                before = subprocess.check_output(["/usr/bin/pbpaste"])
                try:
                    command = 'git config --global user.name "[name]"'
                    steps(press("id:git-cheatsheet-copy-git-config-global-user-name-name")
                          + f'await app.waitUntil(()=>app.clipboard()==={json.dumps(command)})\n')
                    capture(steps, output, f"git-{width}-copied")
                finally:
                    subprocess.run(["/usr/bin/pbcopy"], input=before, check=True)
            steps(tool("regex-cheatsheet") + 'await app.waitFor("text:Normal characters")\n')
            capture(steps, output, f"regex-{width}-initial")
            steps('await app.scroll("id:tools-regex-cheatsheet",5000)\n'
                  'await app.waitFor("text:References and tools")\n')
            capture(steps, output, f"regex-{width}-references")
    print(f"Reference tools passed through the macOS Tools page at {width}×{height}.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--width", type=int, choices=(800, 1200), required=True)
    parser.add_argument("--screenshots-dir", type=Path)
    args = parser.parse_args()
    if args.screenshots_dir:
        args.screenshots_dir = args.screenshots_dir.resolve()
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    verify(args.width, args.screenshots_dir)
