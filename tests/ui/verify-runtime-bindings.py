"""Commit and reopen a note, a PATH slot and a command alias from each installed table on macOS."""
import argparse
import json
from pathlib import Path
import runpy
import subprocess
from tempfile import TemporaryDirectory
from urllib.parse import quote

from native_window import live_window

runtime = runpy.run_path(str(Path(__file__).with_name("verify-language-runtime.py")))
field = runtime["helpers"]["field"]
confirm = 'app.onDialog(()=>"Confirm")\n'


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:10000}})\n'


def press(name):
    return wait(name) + f'await app.press("id:{name}")\n'


def gone(name):
    return f'await app.waitUntil(()=>!app.count("id:{name}"),{{timeout:12000}})\n'


def check_marker(key, expected):
    op = "===" if expected else "!=="
    return (f'await app.waitUntil(()=>app.shows("id:environment-{key}") && '
            f'app.accessibility("id:environment-{key}")?.label{op}'
            '"Environment variables set by FlyEnv",{timeout:12000})\n')


def check(base, module, desktop_path):
    home = base / "Library/Application Support/FlyEnv"
    parent = "java" if module == "maven" else module
    env, bins = runtime["sandbox"](base, home, parent)
    owner = home / module
    profile = owner / "preferences.json"
    first = bins[0] if module != "maven" else base / "maven/2.10.0/bin/mvn"
    key = quote(str(first), safe="")
    note = "verified " + module
    alias = "local" + module.replace("-", "")
    saved = home / "command-env"
    ledger = saved / "alias.json"
    slot = saved / "env" / module
    launcher = saved / "alias" / alias
    enter = (press("nav-" + parent)
             + (press("tab-maven") + wait("tab-local") if module == "maven" else press("tab-service"))
             + wait("note-" + key)
             + f'await app.waitUntil(()=>app.enabled("id:environment-{key}"),{{timeout:20000}})\n')
    # Exercise the pinned action menu. The transient hover open/close timers
    # are tested independently in verify-language-runtime.py.
    menu = press("details-" + key) + press("command-alias-" + key) + wait("alias-list")
    managed = check_marker(key, True)
    original = superseded = ""
    if desktop_path:
        # A previous FlyEnv install selected the second release. Only the
        # first one will be managed by the Native profile in this test.
        second = bins[1] if module != "maven" else base / "maven/2.9.1/bin/mvn"
        source = Path(env["FLYENV_DATA_ROOT"]) / "env" / module
        original_link = source / "bin/python3" if module == "python" else source
        original_link.parent.mkdir(parents=True)
        original_link.symlink_to(second if module == "python" else second.parent.parent)
        link_id = original_link.lstat().st_ino
        second_key = quote(str(second), safe="")
        original = check_marker(second_key, True)
        superseded = check_marker(second_key, False)
    profiles = [(base / ".bashrc", "/bin/bash"), (base / ".zshrc", "/bin/zsh")]
    for rc, _ in profiles:
        rc.write_text("# keep\n")

    def window():
        return live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=900)

    with window() as step:
        step(enter + original + press("note-" + key) + wait("edit-note-" + key)
             + field("edit-note-" + key, "  " + note + "  ")
             + 'await app.keyboard.press("enter")\n' + gone("edit-note-" + key)
             + f'await app.waitFor("text:{note}")\n')
        before = json.loads(profile.read_text())
        [(identity, label)] = before["notes"].items()
        assert label == note and json.loads(identity) == [module, "2.10.0", str(first), str(first.parent.parent)], before
        if desktop_path:
            assert not slot.is_symlink() and not slot.exists()
            assert all(rc.read_text() == "# keep\n" for rc, _ in profiles)
        step(confirm + press("environment-" + key) + managed + superseded
             + 'await app.wait(4200)\n')
        if module == "python":
            assert not slot.is_symlink()
            for name in ("python", "python3"):
                assert (slot / "bin" / name).resolve(strict=True) == first
        else:
            assert slot.resolve(strict=True) == first.parent.parent
        step(menu)
        step(press("alias-add") + wait("alias-name") + field("alias-name", alias)
             + confirm + press("alias-save") + gone("alias-editor") + f'await app.waitFor("text:{alias}")\n')
        [record] = json.loads(ledger.read_text())
        assert record["bin"] == str(first), record
        step(press("alias-close") + gone("alias-list"))

    with window() as step:
        step(enter + managed + superseded + f'await app.waitFor("text:{note}")\nawait app.waitFor("text:{alias}")\n')
        assert json.loads(profile.read_text()) == before and launcher.is_file()
        expected = subprocess.check_output([first, "--version"])
        for rc, shell in profiles:
            assert rc.read_text().startswith("# keep\n")
            for name in [alias, first.name] + (["python"] if module == "python" else []):
                # Check resolution before invocation so a regression cannot
                # launch a system utility or an OS installer stub.
                target = launcher if name == alias else slot / "bin" / name
                result = subprocess.check_output(
                    [shell, "-fc", 'source "$1"; test "$(command -v "$2")" = "$3" && "$2" --version',
                     "test", rc, name, target],
                    env={"HOME": str(base), "PATH": "/usr/bin:/bin"}, timeout=8)
                assert result == expected and b"2.10.0" in result, (name, result)
        step(menu)
        step(confirm + press("alias-delete-" + record["id"]) + press("alias-yes")
             + gone("alias-edit-" + record["id"]) + press("alias-close") + gone("alias-list"))
        assert not launcher.exists() and json.loads(ledger.read_text()) == []
        step(confirm + press("environment-" + key) + check_marker(key, False) + original)
        if desktop_path:
            assert original_link.lstat().st_ino == link_id
            assert original_link.readlink() == (second if module == "python" else second.parent.parent)
        assert not slot.exists() and not slot.is_symlink()
        for rc, _ in profiles:
            assert str(slot) not in rc.read_text()
        step(press("note-" + key) + press("clear-note-" + key)
             + 'await app.keyboard.press("enter")\n' + gone("edit-note-" + key))
        assert json.loads(profile.read_text()) == {**before, "notes": {}}
    print(module, "note, alias and PATH commit, relaunch, Bash/Zsh resolution and removal passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    targets = [*runtime["languages"], "maven"]
    parser.add_argument("--module", action="append", choices=targets)
    parser.add_argument("--desktop-path", action="store_true", help="Check an existing FlyEnv env link alongside a Native binding")
    args = parser.parse_args()
    for name in args.module or targets:
        print("Testing", name, flush=True)
        with TemporaryDirectory(prefix="flyenv-profile-") as tmp:
            check(Path(tmp).resolve(), name, args.desktop_path)
