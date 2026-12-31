"""Resolve a governance module's actual service-row alias and PATH after reopening an isolated App.tsx."""
import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from governance_window import PROFILES, SIZES, fixture, put

UI = Path(__file__).resolve().parent
RUNTIME = runpy.run_path(str(UI / "verify-runtime-bindings.py"))
wait, press, marker, field, confirm, gone = (RUNTIME[key] for key in
                                             ("wait", "press", "check_marker", "field", "confirm", "gone"))
MODULES = list(PROFILES)


def prepare(base, module):
    home, _, env, bins = fixture(base, module, SIZES[0])
    put(home / module / "preferences.json", dict(dirs=[], selected="", notes={}))
    return home, env, bins[0], PROFILES[module][0][0]


def check(base, module):
    home, env, first, version = prepare(base, module)
    root = first.parent.parent if first.parent.name == "bin" else first.parent
    assert first.resolve(strict=True) == first and base in root.parents
    suffix = quote(str(first), safe="")
    profile = home / module / "preferences.json"
    old = json.loads(profile.read_text())
    old["notes"] = {str(first): "previous private note"}
    profile.write_text(json.dumps(old))
    commands = home / "command-env"
    ledger = commands / "alias.json"
    slot = commands / "env" / module
    alias = "local" + module.replace("-", "")
    launcher = commands / "alias" / alias
    note = "verified " + module
    enter = (press("nav-" + module) + press("tab-service") + wait("note-" + suffix)
             + f'await app.waitUntil(()=>app.enabled("id:environment-{suffix}"),{{timeout:16000}})\n')
    menu = press("details-" + suffix) + press("command-alias-" + suffix) + wait("alias-list")
    profiles = [(base / ".bashrc", "/bin/bash"), (base / ".zshrc", "/bin/zsh")]
    for path, _ in profiles:
        path.write_text("# keep\n")

    def window():
        return live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1200)

    with window() as step:
        step(enter + 'await app.waitFor("text:previous private note")\n' + press("note-" + suffix) + wait("edit-note-" + suffix)
             + field("edit-note-" + suffix, "  " + note + "  ")
             + 'await app.keyboard.press("enter")\n' + gone("edit-note-" + suffix)
             + f'await app.waitFor("text:{note}")\n')
        before = json.loads(profile.read_text())
        [(identity, label)] = before["notes"].items()
        assert label == note and json.loads(identity) == [module, version, str(first), str(root)]
        step('app.onDialog(()=>"Cancel")\n' + press("environment-" + suffix) + marker(suffix, False))
        assert all(rc.read_text() == "# keep\n" for rc, _ in profiles)
        assert not slot.is_symlink()
        step(confirm + press("details-" + suffix) + press("command-path-" + suffix)
             + marker(suffix, True) + 'await app.wait(4200)\n')
        assert slot.resolve(strict=True) == root
        step(menu)
        step(press("alias-add") + wait("alias-name") + field("alias-name", alias)
             + confirm + press("alias-save") + gone("alias-editor") + f'await app.waitFor("text:{alias}")\n')
        [record] = json.loads(ledger.read_text())
        assert record["bin"] == str(first)
        step(press("alias-close") + gone("alias-list"))

    # Simulate another release occupying exactly the same executable.
    # Only the banner changes, so the alias and PATH still resolve to this test program.
    if version != "1.52.1":
        original = first.read_bytes()
        first.write_bytes(original.replace(version.encode(), b"1.52.1"))
        with window() as step:
            step(enter + 'await app.waitFor("text:1.52.1")\n'
                 + f'expect(app.texts().includes("{note}")).toBe(false)\n')
        first.write_bytes(original)
    with window() as step:
        step(enter + marker(suffix, True) + f'await app.waitFor("text:{note}")\nawait app.waitFor("text:{alias}")\n')
        assert json.loads(profile.read_text()) == before and launcher.is_file()
        for rc, shell in profiles:
            assert rc.read_text().startswith("# keep\n")
            for name, target in [(alias, launcher), (first.name, slot / first.relative_to(root))]:
                # Never invoke any other installation, including a real system service.
                result = subprocess.run(
                    [shell, "-fc", 'source "$1"; test "$(command -v "$2")" = "$3" || exit 125; "$2" --version',
                     "test", rc, name, target], env={"HOME": str(base), "PATH": "/usr/bin:/bin"},
                    timeout=8, capture_output=True)
                assert result.returncode == 0 and version.encode() in result.stdout, (name, result)
        step(menu)
        step(confirm + press("alias-delete-" + record["id"]) + press("alias-yes")
             + gone("alias-edit-" + record["id"]) + press("alias-close") + gone("alias-list"))
        assert not launcher.exists() and json.loads(ledger.read_text()) == []
        step(confirm + press("environment-" + suffix) + marker(suffix, False))
        assert not slot.exists() and not slot.is_symlink()
        assert all(str(slot) not in path.read_text() for path, _ in profiles)
        step(press("note-" + suffix) + press("clear-note-" + suffix)
             + 'await app.keyboard.press("enter")\n' + gone("edit-note-" + suffix))
        assert json.loads(profile.read_text()) == {**before, "notes": {}}
    print(module, "note, alias, PATH, relaunch, Bash and Zsh lookup, removal verified", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--module", action="append", choices=MODULES)
    args = parser.parse_args()
    os.umask(0o077)
    for name in args.module or MODULES:
        with tempfile.TemporaryDirectory(prefix="flyenv-profile-") as temp:
            check(Path(temp).resolve(), name)
