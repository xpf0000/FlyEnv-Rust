"""Search pages run a private Homebrew fixture in the application terminal on macOS."""
import argparse
import json
import os
from pathlib import Path
import runpy
import shlex
import shutil
import tempfile
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment
from search_window import show_search_navigation, verify_system_copy

UI = Path(__file__).parent
PLUGIN = runpy.run_path(str(UI / "verify-opensearch-plugin.py"))
ENGINES = runpy.run_path(str(UI / "verify-search-engines.py"))
press, wait = ENGINES["press"], ENGINES["wait"]
FORMULAE = {
    "meilisearch": ("meilisearch", "1.51.0"),
    "typesense": ("typesense/tap/typesense-server", "30.2"),
    "opensearch": ("opensearch", "2.19.0"),
}
TAP = "typesense/homebrew-tap"
TERMINAL = wait("brew-task-terminal") + 'expect(app.count("id:terminal-hide")).toBe(0)\n'
DONE = 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:22000})\n'
DISMISS = press("brew-task-end") + 'await app.waitUntil(()=>!app.count("id:brew-task-terminal"))\n'


def private_brew(base, module):
    manager = base / "controlled"
    (manager / "Cellar").mkdir(parents=True)
    (manager / "fixture").write_text(module)
    brew = manager / "brew"
    shutil.copyfile(root / "tests/fixtures/search-catalog/brew.py", brew)
    brew.chmod(0o700)
    if module == "opensearch":
        PLUGIN["seed"](base)
        home, env = PLUGIN["profile"](base, module, "en", "light", controlled_brew=True)
    else:
        home = base / "data"
        owner = home / module
        (owner / "cache").mkdir(parents=True)
        show_search_navigation(home, module)
        (owner / "initialized").touch()
        (owner / "cache/versions-mac-arm64.json").write_text(json.dumps([FORMULAE[module][1]]))
        (home / "settings.json").write_text(json.dumps(dict(locale="en", theme="light", accent="#409eff")))
        env = application_environment(base, base / "fnm", base / "nvm")
        env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base))
        # A PATH or process identity regression may never fall through to the
        # user's real brew. Only the fixture under this root may run.
        policy = ('(version 1)(allow default)(deny network-outbound (remote ip "*:*"))'
                  '(allow network-outbound (remote ip "localhost:*"))'
                  '(deny file-write* (subpath "/opt/homebrew") (subpath "/usr/local") (subpath "/opt/local"))'
                  '(deny process-exec (regex #"/brew$"))'
                  f'(allow process-exec (literal {json.dumps(str(brew))}))')
        wrapper = manager / "nsh"
        tool = shutil.which("nsh")
        assert tool
        wrapper.write_text('#!/bin/sh\nexec /usr/bin/sandbox-exec -p ' + shlex.quote(policy)
                           + ' ' + shlex.quote(tool) + ' "$@"\n')
        wrapper.chmod(0o700)
        env["CARGO_NET_OFFLINE"] = "true"
    env.update(HOMEBREW_NO_AUTO_UPDATE="1", HOMEBREW_CACHE=str(base / "cache"), XDG_CONFIG_HOME=str(base / "xdg"),
               PATH=str(manager) + os.pathsep + env["PATH"])
    assert shutil.which("brew", path=env["PATH"]) == str(brew)
    return home, env, manager


def taps(step, manager, home, target, shot):
    attempted = home / "typesense/brew-initiated.json"
    repair = "repair-trust-" + quote(FORMULAE["typesense"][0] + "@29", safe="")
    sibling = "change-brew-" + quote(FORMULAE["typesense"][0] + "@29", safe="")
    blocked = "change-brew-" + quote(FORMULAE["typesense"][0] + "@28", safe="")
    (manager / "restricted").touch()
    # Both read requests must be in flight independently. Delay info and
    # observe a tap prompt. Then delay tap and observe a published formula.
    (manager / "hold-info").touch()
    step('app.onDialog(()=>"Cancel")\n' + press("tab-brew") + wait("catalog-add-tap")
         + 'await app.waitUntil(()=>JSON.stringify(app.dialogs()).includes("brew tap typesense/homebrew-tap"))\n'
         + 'await app.wait(600)\n' + f'expect(app.count("id:{target}")).toBe(0)\n')
    assert (manager / "in-info").is_file() and not (manager / "timeout-info").exists()
    (manager / "hold-info").unlink()
    step(wait(target) + shot("missing-tap"))
    (manager / "hold-tap").touch()
    step(press("catalog-refresh") + 'await app.waitUntil(()=>!app.enabled("id:catalog-add-tap"))\n'
         + f'await app.waitUntil(()=>app.enabled("id:{target}"),{{timeout:14000}})\n'
         + 'expect(app.enabled("id:catalog-add-tap")).toBe(false)\n' + shot("slow-tap"))
    assert (manager / "in-tap").is_file() and not (manager / "timeout-tap").exists()
    (manager / "hold-tap").unlink()
    step('await app.waitUntil(()=>app.enabled("id:catalog-add-tap"))\n')
    assert not (manager / "tapped").exists() and json.loads(attempted.read_text()) is True
    step('const before=app.dialogs().length\napp.onDialog(()=>"Cancel")\n'
         + press("tab-static") + press("tab-brew") + wait("catalog-add-tap")
         + 'await app.wait(600)\nexpect(app.dialogs().length).toBe(before)\n')
    step('app.onDialog(()=>"Confirm")\n' + press("catalog-add-tap") + wait("terminal-hide")
         + press("terminal-hide") + wait(repair) + wait(target)
         + 'await app.waitUntil(()=>!app.count("id:catalog-add-tap"))\n'
         + f'expect(app.enabled("id:{target}")).toBe(true)\n'
         + f'expect(app.count("id:{sibling}")).toBe(0)\n'
         + f'expect(app.count("id:{blocked}")).toBe(0)\n' + shot("partial"))
    assert (manager / "tapped").is_file()
    assert "trust --formula" not in (manager / "calls").read_text()
    (manager / "deny").touch()
    step(press(repair) + TERMINAL + DONE + shot("trust-denied") + DISMISS + wait(repair))
    assert (manager / "restricted").exists()
    (manager / "deny").unlink()
    step(press(repair) + TERMINAL + DONE + DISMISS + wait(sibling) + wait(target)
         + f'expect(app.count("id:{repair}")).toBe(0)\n' + shot("trust-recovered"))
    assert not (manager / "restricted").exists()
    commands = (manager / "calls").read_text().splitlines()
    assert commands.count("tap " + TAP) == 1
    assert commands.count("trust --formula typesense/tap/typesense-server@29") == 2
    assert not any("elsewhere/" in line for line in commands)
    print("Typesense tap cancel, persisted choice, explicit tap, independent install, trust and error rows", flush=True)


def exercise(base, module, out):
    home, env, manager = private_brew(base, module)
    name, version = FORMULAE[module]
    full = name if "/" in name else "homebrew/core/" + name
    target = "change-brew-" + quote(name, safe="")
    marker = manager / "installed"
    clean = ('await app.wait(150)\nexpect(app.count("id:notice-error")).toBe(0)\n'
             'expect(app.texts().join(" ").includes("refreshing the lists failed")).toBe(false)\n')
    calls = manager / "calls"

    def shot(key):
        return 'await app.wait(300)\nawait app.screenshot(' + json.dumps(str(out / f"{module}-{key}.png")) + ')\n'

    def state(label):
        return (wait(target) + f'await app.waitUntil(()=>app.accessibility("id:{target}")?.label==="{label}"'
                f' && app.enabled("id:{target}"),{{timeout:18000}})\n')

    def copy(step, action):
        command = press("copy-catalog-brew-" + quote(name, safe="") + "-" + version)
        verify_system_copy(step, command + wait("message-success"), f"brew {action} {name}")
        step(press("message-close"))

    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        try:
            step(press("nav-" + module) + wait("tab-versions") + wait("tab-brew"))
            if module == "typesense":
                taps(step, manager, home, target, shot)
            else:
                step(press("tab-brew") + state("Install"))
            step(state("Install") + 'expect(app.count("id:tab-port")).toBe(0)\n' + shot("brew"))
            copy(step, "install")
            if module == "opensearch":
                step('app.onDialog(()=>"Cancel")\n' + press(target) + 'await app.wait(450)\n')
                assert not marker.exists() and "install --formula" not in calls.read_text()
            (manager / "pause").touch()
            step('app.onDialog(()=>"Confirm")\nconst before=app.dialogs().length\n' + press(target)
                 + TERMINAL + f'expect(app.dialogs().length-before).toBe({int(module == "opensearch")})\n'
                 + press("tab-service") + wait("service-controls-heading") + press("tab-versions")
                 + TERMINAL + shot("reattached"))
            assert (manager / "waiting").read_text() == "install" and not marker.exists()
            (manager / "pause").unlink()
            step(DONE + clean + shot("completed") + DISMISS + state("Uninstall"))
            assert marker.exists()
            copy(step, "uninstall")
            step('app.onDialog(()=>"Cancel")\n' + press(target) + 'await app.wait(400)\n')
            assert marker.exists() and "uninstall --formula" not in calls.read_text()
            step('app.onDialog(()=>"Confirm")\n' + press(target) + TERMINAL + DONE + clean + DISMISS + state("Install"))
            assert not marker.exists()
            commands = calls.read_text().splitlines()
            for action in ("install", "uninstall"):
                assert commands.count(f"{action} --formula --verbose {full}") == 1
            assert sum(line.startswith("info --json --formula") for line in commands) >= 3
            assert f"info --json=v2 --formula {full}" in commands
            if module == "meilisearch":
                # Success of the PTY alone does not establish success of both refreshes.
                (manager / "metadata-failed").touch()
                step(press(target) + TERMINAL + DONE + wait("notice-error")
                     + 'expect(app.texts().join(" ").includes("refreshing the lists failed")).toBe(true)\n'
                     + shot("refresh-failed") + DISMISS + state("Uninstall"))
                assert marker.exists()
                (manager / "metadata-failed").unlink()
                step('if (app.count("id:notice-close")) await app.press("id:notice-close")\n'
                     + press("catalog-refresh") + state("Uninstall")
                     + 'app.onDialog(()=>"Confirm")\n' + press(target) + TERMINAL + DONE + clean + DISMISS + state("Install"))
                assert not marker.exists()
            print(module, full, "copy, guarded install, reattach, refresh, uninstall cancel/confirm", flush=True)
        finally:
            if calls.exists():
                (out / f"{module}-calls.txt").write_text(calls.read_text())


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--module", choices=list(FORMULAE), action="append")
    cli.add_argument("--screenshots-dir", type=Path, required=True)
    args = cli.parse_args()
    shots = args.screenshots_dir.resolve()
    shots.mkdir(exist_ok=True, parents=True)
    for engine in args.module or FORMULAE:
        with tempfile.TemporaryDirectory(prefix="flyenv-search-brew-") as temp:
            exercise(Path(temp).resolve(), engine, shots)
