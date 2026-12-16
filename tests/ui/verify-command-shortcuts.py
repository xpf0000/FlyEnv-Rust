"""macOS Command Shortcuts, using a private profile and real native storage.

The renderer is built into FlyEnv. Only the declared manifest is read from the
official archive. No packaged scripts, preset commands, or terminal apps run.
"""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import secrets
import shutil
import struct
import subprocess
import sys
import tempfile

from native_window import live_window
from node_window import application_environment

ROOT = Path(__file__).resolve().parents[2]
KEY = "command-shortcuts"
VERSION = "0.1.3"
ARCHIVE = ROOT.parent / "FlyEnv/dist/plugins-release" / f"{KEY}-{VERSION}.flyenv-plugin"
REFERENCE = ROOT / "docs/v1/evidence/macos/original/command-shortcuts/shots/receipts.jsonl"
STORAGE = "flyenv-plugin-command-shortcuts-v1.json"
SETTLE = "await app.wait(380)\n"


def profile(base, locale, theme):
    home = base / "data"
    home.mkdir(mode=0o700)
    records = json.loads((ROOT / "docs/v1/INVENTORY.json").read_text())["entries"]
    visible = {r["id"].split(".", 1)[1]: False for r in records if r["id"].startswith("module.")}
    visible[KEY] = True
    (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
    (home / "settings.json").write_text(json.dumps({
        "locale": locale, "theme": theme, "accent": "#409eff",
        "editorConfig": {"theme": "vs-dark", "fontSize": 16, "lineHeight": 2},
    }))
    raw = subprocess.check_output(["/usr/bin/tar", "-xOf", ARCHIVE, f"{KEY}/plugin.json"],
                                  env={"LC_ALL": "C"})
    info = json.loads(raw)
    assert (info["id"], info["version"], info["apiVersion"]) == (KEY, VERSION, 1)
    assert info["module"]["typeFlag"] == KEY
    folder = home / "plugins" / KEY / VERSION
    for owner in ("render", "fork"):
        assert info["entry"][owner] == f"{owner}/index.mjs"
        (folder / owner).mkdir(parents=True)
        (folder / owner / "index.mjs").touch(mode=0o600)
    (folder / "plugin.json").write_bytes(raw)
    secret = secrets.token_hex(32)
    private = home / ".plugin-install-secret"
    private.write_text(secret)
    private.chmod(0o600)
    token = sha256(f"{secret}:{KEY}:{VERSION}:".encode() + raw).hexdigest()
    state = home / "plugins.json"
    state.write_text(json.dumps({"version": 2, "sources": [], "plugins": {KEY: {
        "activeVersion": VERSION, "installToken": token, "source": "official", "enabled": True,
    }}}))
    state.chmod(0o600)
    env = application_environment(base, base / "fnm", base / "nvm")
    for key in list(env):
        if key.startswith(("FLYENV_PLUGIN_", "FLYENV_MCP_", "FLYENV_AI_", "XDG_")) or key.lower() in (
                "http_proxy", "https_proxy", "all_proxy", "codex_home", "claude_config_dir"):
            del env[key]
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base), ZDOTDIR=str(base),
               FLYENV_PLUGIN_REGISTRY_URL="http://127.0.0.1:1/unused",
               NO_PROXY="127.0.0.1,localhost", no_proxy="127.0.0.1,localhost")
    return home, env


def value(key):
    return json.dumps("id:shortcuts-" + key)


def wait(key):
    return f"await app.waitFor({value(key)})\n"


def press(key):
    return wait(key) + f"await app.press({value(key)})\n"


def absent(key):
    return f"await app.waitUntil(()=>!app.shows({value(key)}))\n"


def enter(key, content):
    return wait(key) + f"await app.type({value(key)}, {json.dumps(content)})\n"


def save(kind):
    return press("dialog-save") + absent(kind + "-dialog")


def scroll(key, dy):
    return f"await app.scroll({value(key)},{dy})\n" + SETTLE


def drag(key, dy):
    return wait(key) + f"await app.drag({value(key)}, {{y:{dy}}})\n" + SETTLE


def folders(storage):
    data = json.loads(storage.read_text())
    assert data["version"] == 1
    ids = [row["id"] for row in data["folders"]]
    ids += [cmd["id"] for row in data["folders"] for cmd in row["commands"]]
    assert all(ids) and len(ids) == len(set(ids))
    return data["folders"]


def without_ids(items):
    return [(r["name"], r["path"], [(c["description"], c["command"]) for c in r["commands"]])
            for r in items]


def grid(width, ids, columns):
    # Desktop breakpoints use the window width. Keep all probes at or above 800.
    first, second, third = (f"app.layout({value('folder-' + key)})" for key in ids)
    same_row = f"Math.abs({first}.y-{second}.y)<2"
    third_in_row = f"Math.abs({first}.y-{third}.y)<2"
    return (f"await app.setViewport({width},800)\n" + SETTLE
            + f"expect({same_row}).toBe({json.dumps(columns > 1)})\n"
            + f"expect({third_in_row}).toBe({json.dumps(columns == 3)})\n"
            + f"expect({first}.x < {second}.x).toBe({json.dumps(columns > 1)})\n")


def run(base, output, reference, seed_only):
    language, width, theme = (reference[key] for key in ("lang", "width", "theme"))
    home, env = profile(base, "en" if language == "en" else "zh-CN", theme)
    storage = home / STORAGE
    invalid = json.dumps({"version": 2, "folders": []})
    storage.write_text(invalid)
    storage.chmod(0o600)
    original = reference["beforeReorder"]["folders"]
    orchard, atlas = original
    if seed_only:
        assert len(orchard["commands"]) == 5 and not atlas["commands"]
        print(language, "private installation fixture prepared")
        return
    states = {}
    def shot(state):
        if output is None:
            return SETTLE
        target = base / f"{language}-{width}-{theme}-{KEY}-{state}.png"
        states[state] = target
        pointer = 'await app.hover("id:shortcuts-add-folder")\n' if state in ("catalog", "commands-reordered", "folders-reordered") else ""
        return pointer + SETTLE + f"await app.screenshot({json.dumps(str(target))})\n"

    def required(kind, a, b):
        return (wait(kind + "-dialog") + shot(kind + "-new") + press("dialog-save")
                + wait(a + "-required") + wait(b + "-required") + shot(kind + "-required"))

    def window():
        return live_window("App.tsx", home, env=env, startup_timeout=1200)

    start = (f"await app.setViewport({width},800)\n" + 'await app.waitFor("id:nav-command-shortcuts")\n'
             + 'await app.press("id:nav-command-shortcuts")\n' + wait("page"))
    with window() as step:
        step(start + wait("load-error") + f'expect(app.enabled({value("add-folder")})).toBe(false)\n'
             + shot("load-error"))
        assert storage.read_text() == invalid
        storage.unlink()
        step(press("retry") + wait("empty") + shot("empty") + press("empty-add")
             + required("folder", "name", "path"))
        assert not storage.exists()
        step(enter("name", "  " + orchard["name"] + "  ") + enter("path", orchard["path"])
             + save("folder") + shot("folder"))
        first, = folders(storage)
        assert without_ids([first]) == [(orchard["name"], orchard["path"], [])]
        a = first["id"]
        step(press("edit-folder-" + a) + wait("folder-dialog") + shot("folder-edit"))
        # Force an actual failed rename in this private root. Restore the file
        # before retrying so the second save exercises the original dialog.
        previous = base / "first.json"
        storage.rename(previous)
        storage.mkdir()
        try:
            step(press("dialog-save") + wait("dialog-error")
                 + wait("folder-dialog") + f'expect(app.value({value("name")})).toBe("Orchard")\n'
                 + shot("save-error"))
        finally:
            storage.rmdir()
            previous.rename(storage)
        step(save("folder") + absent("dialog-error"))
        assert folders(storage) == [first]
        for index, command in enumerate(orchard["commands"]):
            add = press("add-command-" + a)
            if not index:
                add += required("command", "description", "command")
            step(add + enter("description", " " + command["description"] + " ")
                 + enter("command", command["command"]) + save("command"))
            current, = folders(storage)
            assert len(current["commands"]) == index + 1
            saved = current["commands"][index]
            assert (saved["description"], saved["command"]) == (command["description"], command["command"])
            if not index:
                step(shot("command") + press("edit-command-" + saved["id"]) + wait("command-dialog")
                     + shot("command-edit") + press("dialog-cancel") + absent("command-dialog"))
        step(press("add-folder") + enter("name", atlas["name"]) + enter("path", atlas["path"])
             + save("folder") + wait("move-folder-" + a) + shot("catalog"))
        before = folders(storage)
        assert without_ids(before) == without_ids(original)
        b = before[1]["id"]
        ids = [item["id"] for item in before[0]["commands"]]
        for kind, key in [("command", ids[0]), ("folder", a)]:
            step(press("delete-" + kind + "-" + key) + wait("confirm") + shot(kind + "-delete")
                 + press("cancel") + absent("confirm"))
            assert folders(storage) == before
        # Follow the actual viewport. AppKit can retain momentum and the
        # first drag can auto-scroll, moving the next handle out of view.
        def align(view, anchor, target):
            return f"""
{{
  const offset = () => app.layout({value(anchor)}).y - app.layout({value(view)}).y
  for (let attempt = 0; attempt < 5 && Math.abs(offset() - ({target})) > 2; attempt++) {{
    await app.scroll({value(view)}, Math.round((offset() - ({target})) * 1.5))
    await app.wait(950)
  }}
  console.log("{view.split('-')[0]} target {target}, actual", offset())
  expect(Math.abs(offset() - ({target})) <= 2).toBe(true)
}}
"""

        commands = "commands-" + a
        first_row = "move-command-" + ids[0]
        card = "folder-" + a
        # 5 × 56 + 4 × 8 - 248 = 64 points of vertical overflow.
        step(align(commands, first_row, 18 - 64) + shot("commands-scrolled"))
        # The two folder cards fill 920 points in the 720-point view.
        step(align("folders", card, 20 - 200) + shot("folders-scrolled")
             + align("folders", card, 20))
        for i, key in enumerate(ids[:-1]):
            handle = "move-command-" + key
            step(align(commands, handle, 18) + drag(handle, 64 * (len(ids)-1-i)))
            order = [item["id"] for item in folders(storage)[0]["commands"]]
            assert order == ids[i+1:] + ids[i::-1], (i, [ids.index(k) for k in order])
        step(shot("commands-reordered") + drag("move-folder-" + a, 448) + shot("folders-reordered"))
        reordered = folders(storage)
        assert without_ids(reordered) == without_ids(reference["catalog"]["folders"])
        assert [r["id"] for r in reordered] == [b, a]
        print(language, "dialogs, write retry, both orders persisted", flush=True)

    with window() as step:
        step(start + wait("folder-" + b) + wait("folder-" + a)
             + f'expect(app.layout({value("folder-"+b)}).y < app.layout({value("folder-"+a)}).y).toBe(true)\n')
        assert folders(storage) == reordered
        # Explicitly absent synthetic path. The invalid-directory branch must
        # stop before any Finder call. Never press the terminal or run controls.
        missing = base / "not created"
        step(press("add-folder") + enter("name", "Unavailable") + enter("path", str(missing))
             + save("folder") + scroll("folders", 1500))
        with_missing = folders(storage)
        c = with_missing[2]["id"]
        assert not missing.exists() and with_missing[2]["path"] == str(missing)
        step(press("path-" + c) + 'await app.waitFor("id:notice-close")\n'
             + 'await app.press("id:notice-close")\n' + scroll("folders", -1500))
        assert folders(storage) == with_missing and not missing.exists()
        step(grid(width, (b, a, c), 1) + grid(1280, (b, a, c), 2) + grid(1536, (b, a, c), 3))
        step(press("delete-folder-" + c) + wait("confirm") + press("delete") + absent("confirm")
             + SETTLE + absent("folder-" + c))
        assert folders(storage) == reordered
    if output is not None:
        assert list(states) == reference["states"]
        output.mkdir(parents=True, exist_ok=True)
        checksums = set()
        for target in states.values():
            if struct.unpack(">II", target.read_bytes()[16:24]) != (width, 800):
                subprocess.run(["/usr/bin/sips", "--resampleWidth", str(width), target], check=True,
                               stdout=subprocess.DEVNULL)
            png = target.read_bytes()
            assert struct.unpack(">II", png[16:24]) == (width, 800)
            digest = sha256(png).digest()
            assert digest not in checksums, target.name
            checksums.add(digest)
            shutil.copyfile(target, output / target.name)
    print(language, "reopen, absent path, 1/2/3 columns and deletion verified", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--language", choices=("en", "zh"))
    parser.add_argument("--screenshots-dir", type=Path)
    parser.add_argument("--seed-only", action="store_true")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS")
    for line in REFERENCE.read_text().splitlines():
        reference = json.loads(line)
        if not args.language or reference["lang"] == args.language:
            with tempfile.TemporaryDirectory(prefix="flyenv-shortcuts-") as tmp:
                run(Path(tmp).resolve(), args.screenshots_dir, reference, args.seed_only)


if __name__ == "__main__":
    main()
