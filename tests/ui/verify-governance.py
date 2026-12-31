"""Exercise all five desktop pages against governance-probe.py in isolated profiles."""
import argparse
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from file_toolbar import file_toolbar
from governance_window import PROFILES, SIZES, fixture, key, press, wait
from native_window import live_window
from search_window import empty_switch_hint, file_tooltips


def streams(module, version):
    if module == "consul":
        return [("logs", "consul-log", "consul.log", "tab3")]
    if module == "temporal":
        return [(target, "temporal-log-editor",
                 f"temporal-{version}-start-{name}.log" if i < 2 else f"temporal-ui-start-{name}.log",
                 "tab3" + (f"-{i}" if i else ""))
                for i, (target, name) in enumerate([("logs", "out"), ("server-error", "error"),
                                                     ("ui-out", "out"), ("ui-error", "error")])]
    if module == "temporal-cli":
        return [("logs", "temporal-cli-log-editor", f"temporal-cli-{version}-start-out.log", "tab3")]
    return [("logs" if module == "rnacos" and i == 0 else name, f"{module}-{name}-log",
             f"{module}-{version}-start-{name}.log", "tab3" if i == 0 else "tab4" if module == "etcd" else "tab3-1")
            for i, name in enumerate(["out", "error"])]


def show_menu(suffix):
    # A scan can replace a row under the pointer. Approach it again from
    # outside the row, without bypassing the onHover or touching actions.
    return (f'for(let i=0;i<3 && !app.count("id:command-path-{suffix}");i++){{\n'
            'await app.hover("id:tab-service")\nawait app.wait(350)\n'
            f'await app.hover("id:details-{suffix}")\nawait app.wait(500)}}\n' + wait("command-path-" + suffix))


def hints(module, zh, log=False):
    # The editor changes under the pointer when switching between targets.
    # Leave the footer first, so the next enter event belongs to this page.
    return ('await app.hover("id:tab-service")\nawait app.wait(380)\n'
            + file_tooltips(module, zh, log))


def observe_log(step, path):
    original = {p: p.read_bytes() for p in path.parent.glob("*.log") if p != path}
    with path.open("a") as log:
        log.write("new-line-追加\n")
    step('await app.waitUntil(()=>app.texts().join("").includes("new-line-追加"))\n')
    old = path.with_suffix(".1")
    path.rename(old)
    path.write_text("log-rotated\n")
    step(press("log-refresh") + 'await app.waitUntil(()=>app.texts().join("").includes("log-rotated"))\n'
         'expect(app.texts().join("").includes("new-line-追加")).toBe(false)\n'
         'app.onDialog(()=>"Cancel")\n' + press("log-clear") + 'await app.wait(350)\n')
    assert path.read_text() == "log-rotated\n"
    step('app.onDialog(()=>"Confirm")\n' + press("log-clear")
         + 'await app.waitUntil(()=>!app.texts().join("").includes("log-rotated"))\n' + press("message-close"))
    assert path.read_bytes() == b"" and "new-line-追加" in old.read_text()
    assert all(p.read_bytes() == body for p, body in original.items())
    print("Append, rotate, cancel and clear", path.name, flush=True)


def verify(base, module, shots, size, empty, actions):
    home, run, env, bins = fixture(base, module, size, empty)
    width, lang, theme = size
    version = PROFILES[module][0][0]
    name = f"native-{module}-{width}-{lang}-{theme}"
    print("Opening", name, "empty" if empty else "installed", flush=True)

    def shot(suffix):
        path = shots / f"{name}-{suffix}.png"
        return f'await app.wait(420)\nawait app.screenshot({json.dumps(str(path))})\n'

    with live_window("App.tsx", home, env=env, startup_timeout=1800, private_profile=True) as step:
        step(f'await app.setViewport({width},{600 if width == 800 else 800})\n'
             + press("nav-" + module) + wait("tab-service") + wait("tab-versions")
             + wait("tab-static") + press("tab-service") + wait("service-controls-heading"))
        if empty:
            step((empty_switch_hint(module, lang == "zh") if width > 960 else
                  'expect(app.layout("id:sidebar").width).toBe(45)\n')
                 + shot("empty") + 'console.log("empty",app.texts().slice(-12))\n')
            if module in ("etcd", "rnacos"):
                step(press("tab-config") + wait(module + "-config-editor") + wait("config-save")
                     + 'await app.waitUntil(()=>app.enabled("id:config-reveal"))\n')
            if module == "temporal":
                step(press("tab-config") + press("tab-ui") + wait("temporal-config-editor")
                     + 'await app.waitUntil(()=>app.enabled("id:config-reveal"))\n'
                     + press("tab-logs") + wait("tab-ui-error") + 'expect(app.count("id:tab-server-out")).toBe(0)\n')
            return
        suffix = key(bins[0])
        step(wait("service-alias-heading") + wait("service-version-" + suffix) + wait("service-start-" + suffix)
             + f'await app.waitUntil(()=>app.accessibility("id:select-{suffix}")?.selected===true)\n'
             + f'expect(app.enabled("id:select-{suffix}")).toBe(false)\n'
             + 'await app.hover("id:tab-service")\n' + shot("service")
             + show_menu(suffix)
             + wait("command-alias-" + suffix)
             + f'const menu=["details-","command-path-","command-alias-"].map(k=>app.layout("id:"+k+"{suffix}"))\n'
             + 'console.log("menu",menu)\nexpect(menu[1].y<menu[2].y).toBe(true)\n'
             + f'expect(!!app.accessibility("id:command-open-{suffix}")).toBe(false)\n'
             + shot("menu") + 'await app.hover("id:tab-service")\nawait app.wait(400)\n')
        if actions and width == 1200:
            step(press("service-directories") + wait("scan-directories") + shot("directories")
                 + press("close-scan-directories") + 'await app.waitUntil(()=>!app.shows("id:scan-directories"))\n'
                 + show_menu(suffix)
                 + press("command-alias-" + suffix) + press("alias-add") + wait("alias-name")
                 + shot("alias") + press("alias-cancel") + press("alias-close"))
            note = "edit-note-" + suffix
            step(press("note-" + suffix) + wait(note) + f'await app.paste("id:{note}",{{text:"  迁移核验  "}})\n'
                 + f'await app.submit("id:{note}")\nawait app.waitFor("text:迁移核验")\n'
                 + press("note-" + suffix) + f'await app.paste("id:{note}",{{text:"discard"}})\n'
                 + 'await app.keyboard.press("escape")\n' + press("service-refresh")
                 + 'await app.waitUntil(()=>app.enabled("id:service-refresh"))\nawait app.waitFor("text:迁移核验")\n')
        step(press("tab-versions") + wait("tab-static") + wait("copy-package-" + version)
             + shot("static") + 'console.log("Static",app.texts().slice(-14))\n')
        if module in ("consul", "etcd", "rnacos"):
            formula = {"consul": "hashicorp/tap/consul", "rnacos": "r-nacos/r-nacos/r-nacos"}.get(module, module)
            step(press("tab-brew") + wait("change-brew-" + key(formula)) + shot("brew")
                 + 'console.log("Homebrew",app.texts().slice(-12))\n')
        else:
            step('expect(app.count("id:tab-brew")).toBe(0)\n')
        if module == "consul":
            step(press("tab-port") + wait("change-port-consul") + shot("port")
                 + 'console.log("MacPorts",app.texts().slice(-12))\n')
        else:
            step('expect(app.count("id:tab-port")).toBe(0)\n')
        for tab, suffix in [("config", "tab2")] + ([("ui", "tab2-1")] if module == "temporal" else []):
            step(press("tab-" + tab) + wait(module + "-config-editor") + wait("config-save")
                 + 'await app.waitUntil(()=>app.enabled("id:config-reveal") && app.enabled("id:config-default"))\n' + shot(suffix)
                 + file_toolbar())
            if actions and width >= 1200:
                step(hints(module, lang == "zh"))
        for tab, editor, log, suffix in streams(module, version):
            step(press("tab-" + tab) + wait(editor)
                 + f'await app.waitUntil(()=>app.texts().join("").includes("{log} ready"))\n'
                 + shot(suffix) + file_toolbar(True))
            if actions and width >= 1200:
                step(hints(module, lang == "zh", True))
            if actions and width == 1200:
                observe_log(step, run / "server" / module / log)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--module", action="append", choices=PROFILES)
    parser.add_argument("--width", type=int, action="append")
    parser.add_argument("--empty", action="store_true")
    parser.add_argument("--full", action="store_true")
    parser.add_argument("--actions", action="store_true")
    args = parser.parse_args()
    shots = args.screenshots_dir.resolve()
    shots.mkdir(parents=True, exist_ok=True)
    for display in SIZES:
        if display[0] not in (args.width or ([s[0] for s in SIZES] if args.full else [1200])):
            continue
        for flag in args.module or PROFILES:
            for blank in ([False, True] if args.full else [args.empty]):
                with TemporaryDirectory(prefix="flyenv-profile-") as temp:
                    verify(Path(temp).resolve(), flag, shots, display, blank, args.actions)
