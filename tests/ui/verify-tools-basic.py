"""Drive the original HTML, Chmod, and Token workflows in a normal macOS window."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation


def open_tool(tool):
    return f'await app.press("id:tools-home")\nawait app.press("id:tools-open-{tool}")\n'


def replace(control, value):
    return (f'await app.paste("id:{control}", {{text:" "}})\n'
            'await app.keyboard.press("mod+a")\n'
            f'await app.paste("id:{control}", {{text:{json.dumps(value)}}})\n')


def verify(width, output):
    def capture(steps, state):
        if output:
            steps(f'await app.screenshot({json.dumps(str(output / f"{state}-{width}.png"))})')

    with tempfile.TemporaryDirectory(prefix="flyenv-basic-tools-") as directory:
        base = Path(directory).resolve()
        home = base / "data"
        home.mkdir()
        show_node_navigation(home)
        visibility = home / "module-visibility.json"
        settings = json.loads(visibility.read_text())
        settings["showItem"].update(tools=True, node=False)
        visibility.write_text(json.dumps(settings))
        narrow = width == 800
        (home / "settings.json").write_text(json.dumps({
            "locale": "zh-CN" if narrow else "en", "theme": "dark" if narrow else "light",
        }))
        env = application_environment(base, base / "fnm", base / "nvm")
        old_clipboard = subprocess.check_output(["/usr/bin/pbpaste"])
        try:
            with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
                steps(f'await app.setViewport({width},{600 if narrow else 800})\n'
                      'await app.waitFor("id:nav-tools")\nawait app.press("id:nav-tools")\n'
                      + open_tool("escape-html")
                      + 'await app.waitFor("id:escape-html-encode-input")\n'
                      + 'expect(app.value("id:escape-html-encode-input")).toBe("<title>FlyEnv</title>")\n'
                      + replace("escape-html-encode-input", "<&'\n中😀")
                      + 'await app.waitUntil(()=>app.value("id:escape-html-encode-result")==="&lt;&amp;&#39;\\n中😀")\n'
                      + 'await app.press("id:escape-html-encode-copy")\n'
                      + 'await app.waitUntil(()=>app.clipboard()==="&lt;&amp;&#39;\\n中😀")\n')
                capture(steps, "escape-html-encoded")
                steps(open_tool("chmod-calculator")
                      + 'await app.waitFor("id:chmod-command")\n'
                      + 'expect(app.value("id:chmod-command")).toBe("chmod 000 path")\n'
                      + 'for (const part of ["owner-read","owner-write","owner-execute","group-read","group-execute","public-read"]) await app.press("id:chmod-"+part)\n'
                      + 'expect(app.value("id:chmod-command")).toBe("chmod 754 path")\n'
                      + 'expect(app.texts()).toContain("rwxr-xr--")\n'
                      + 'await app.press("id:chmod-copy")\n'
                      + 'await app.waitUntil(()=>app.clipboard()==="chmod 754 path")\n')
                capture(steps, "chmod-754")
                steps(open_tool("TokenGenerator")
                      + 'await app.waitUntil(()=>app.value("id:token-result")?.length===64)\n'
                      + 'const slider = app.layout("id:token-length")\n'
                      + 'await app.press("id:token-length",{position:{x:slider.width-4,y:slider.height/2}})\n'
                      + 'await app.waitUntil(()=>app.value("id:token-result")?.length>400)\n'
                      + 'const token = app.value("id:token-result")\n'
                      + 'expect(token).toMatch(/^[A-MO-Za-mo-z0-9]+$/)\n'
                      + 'await app.scroll("id:token-generator-scroll",350)\n'
                      + 'await app.press("id:token-copy")\n'
                      + 'await app.waitUntil(()=>app.clipboard()===token)\n')
                capture(steps, "token-long")
        finally:
            subprocess.run(["/usr/bin/pbcopy"], input=old_clipboard, check=True)
    print(f"Basic tools passed through the macOS Tools page at {width} points.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--width", type=int, choices=(800, 1280), required=True)
    parser.add_argument("--screenshots-dir", type=Path)
    args = parser.parse_args()
    output = args.screenshots_dir.resolve() if args.screenshots_dir else None
    if output:
        output.mkdir(parents=True, exist_ok=True)
    verify(args.width, output)
