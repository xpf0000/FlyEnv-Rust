"""Drive an isolated AppKit installer and check the contents of a private pasteboard.

Build a temporary NSH 0.8.1 host offline. Only the pasteboard name changes.
A marker proves that the attached host loaded this copy before any copy key.
"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from unittest.mock import patch
import uuid

import native_window

ROOT = native_window.root
ENTRY = "tests/ui/HelperCapture.tsx"
TRANSCRIPT = "tests/parity/original-renderer/helper-terminal.json"

# Read exactly the named test board. No fallback to a general pasteboard.
READER = r"""#import <AppKit/AppKit.h>
#include <stdio.h>
#include <string.h>
int main(int argc, const char **argv) {
  @autoreleasepool {
    if (argc != 3) return 2;
    NSString *name = [NSString stringWithUTF8String:argv[1]];
    if (![name hasPrefix:@"com.flyenv.helper.test."] || [name length] != 55) return 3;
    NSPasteboard *board = [NSPasteboard pasteboardWithName:name];
    if (!strcmp(argv[2],"close")) {
      [board releaseGlobally];
    } else if (!strcmp(argv[2],"reset")) {
      [board clearContents];
      [board setString:@"test-only" forType:NSPasteboardTypeString];
    } else if (!strcmp(argv[2],"read")) {
      NSString *text = [board stringForType:NSPasteboardTypeString];
      if (!text) return 4;
      fputs([text UTF8String], stdout);
    } else return 5;
  }
  return 0;
}
"""


def prepare(work, name):
    app = work / "fixture"
    for folder in ("src", "assets", "contracts", ".nsh/rust"):
        shutil.copytree(ROOT / folder, app / folder)
    for path in (ENTRY, TRANSCRIPT, "rust-toolchain.toml", "tsconfig.json"):
        (app / path).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / path, app / path)
    config = json.loads((ROOT / "nsh.json").read_text())
    config.update(id="com.flyenv.helper.copytest", name="FlyEnv Selection Test")
    config["dependencies"]["flyenv-native"]["path"] = str(ROOT / "ext/flyenv-native")
    (app / "nsh.json").write_text(json.dumps(config))

    cargo = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    packages = list((cargo / "registry/src").glob("index.*/nsh-platform-macos-0.8.1"))
    if len(packages) != 1:
        raise RuntimeError("Expected one cached crates.io nsh-platform-macos 0.8.1")
    local = work / "platform"
    shutil.copytree(packages[0], local)
    general = "NSPasteboard::generalPasteboard()"
    private = f'NSPasteboard::pasteboardWithName(&objc2_foundation::NSString::from_str("{name}"))'
    count = 0
    for path in (local / "src").rglob("*.rs"):
        code = path.read_text()
        if general in code:
            count += code.count(general)
            path.write_text(code.replace(general, private))
    if count != 13 or any("generalPasteboard" in p.read_text() for p in (local / "src").rglob("*.rs")):
        raise RuntimeError("Review the host's pasteboard calls before using this test")
    entry = local / "src/app.rs"
    anchor = "pub fn set_ui_sets(sets: Vec<nsh_core::element::Registry>) {"
    marker = f'std::fs::write(std::env::var_os("FLYENV_BOARD_MARKER").unwrap(), "{name}").unwrap();'
    entry.write_text(entry.read_text().replace(anchor, anchor + "\n    " + marker))
    (app / ".cargo").mkdir()
    (app / ".cargo/config.toml").write_text(
        '[patch.crates-io]\nnsh-platform-macos = { path = "../platform" }\n'
        '[profile.dev.package.nsh-platform-macos]\nincremental = false\ndebug = 0\n'
    )
    (work / "board.m").write_text(READER)
    subprocess.run(["xcrun", "clang", "-fobjc-arc", "-framework", "AppKit", work / "board.m",
                    "-o", work / "board"], check=True)
    return app


def exercise(work, system, name, board):
    marker = work / "active"
    marker.unlink(missing_ok=True)
    env = dict(os.environ, FLYENV_BOARD_MARKER=str(marker), CARGO_NET_OFFLINE="true",
               CARGO_TARGET_DIR=str(work / "target"),
               CARGO_BUILD_BUILD_DIR=os.environ.get("CARGO_BUILD_BUILD_DIR",
                                                    os.environ.get("CARGO_TARGET_DIR", str(ROOT / "target"))))
    transcript = json.loads((ROOT / TRANSCRIPT).read_text())[system]
    prompt = transcript["prompt"]
    message = transcript["result"].strip()
    label = json.dumps("text:" + prompt.strip())
    with tempfile.TemporaryDirectory() as home, native_window.live_window(
        ENTRY, Path(home), env=env, startup_timeout=900
    ) as step:
        if marker.read_text() != name:
            raise RuntimeError("Refusing to copy without the private test host")

        def check(actions, expected):
            board("reset")
            if board("read") != "test-only":
                raise RuntimeError("Missing private test board")
            step(actions + "\nawait app.wait(150)")
            copied = board("read")
            if copied != expected:
                raise AssertionError((system, copied, expected))
            print(system, "copied", repr(copied), flush=True)

        # The AppKit driver starts at the row midpoint. At 800x640 a 60 pt
        # drag to the left reaches the start only for the short macOS prompt.
        part = {"macos": "Passw", "linux": " passwor"}[system]
        check(f"""
await app.setViewport(800,640)
await app.press("id:allow-drag")
await app.press("id:{system}")
await app.waitFor("id:helper-fix")
await app.press("id:helper-fix")
await app.waitFor("id:helper-pty")
await app.wait(500)
const prompt = {label}
await app.drag(app.shows(prompt)?prompt:prompt+" ",{{x:-60}})
await app.wait(100)
expect(app.accessibility("id:helper-confirm").disabled).toBe(true)
await app.keyboard.press("ctrl+c")
expect(app.accessibility("id:helper-confirm").disabled).toBe(true)
""", part)
        check("""
await app.waitFor("id:helper-close",{timeout:9500})
await app.wait(250)
await app.keyboard.press("ctrl+c")
""", part)

        # Expected grid widths come from the original renderer at 800x640.
        cols = {"macos": 63, "linux": 61}[system]
        mixed = prompt[(len(prompt.strip()) + 1) // 2:] + "\n" + message
        keys = ["ctrl+c", "ctrl+shift+c"]
        if system == "macos":
            # End on just the first space after the automatic break.
            check(f"""
await app.drag("text:"+{json.dumps(message[:cols])},{{x:-257,y:19}})
await app.wait(110)
await app.keyboard.press("ctrl+c")
""", message[32:64])
            keys.append("cmd+c")
        for shortcut in keys:
            check(f"""
const first = app.texts().find(t=>t.length>10 && {json.dumps(message)}.startsWith(t))
expect(first.length).toBe({cols})
await app.drag("text:"+first,{{x:240,y:19}})
await app.wait(110)
await app.keyboard.press("{shortcut}")
""", message[(cols + 1) // 2:])
            check(f"""
const prompt = {label}
await app.drag(app.shows(prompt)?prompt:prompt+" ",{{x:240,y:38}})
await app.wait(110)
await app.keyboard.press("{shortcut}")
""", mixed)
        step('await app.press("id:helper-confirm")')


def verify():
    name = "com.flyenv.helper.test." + uuid.uuid4().hex
    with tempfile.TemporaryDirectory(prefix="flyenv-private-board-") as folder:
        work = Path(folder).resolve()
        app = prepare(work, name)

        def board(action):
            return subprocess.check_output([work / "board", name, action]).decode("utf-8")

        try:
            with patch.object(native_window, "root", app):
                for system in ("macos", "linux"):
                    exercise(work, system, name, board)
        finally:
            board("close")
    print("Verified 15 private pasteboard writes in AppKit")


if __name__ == "__main__":
    verify()
