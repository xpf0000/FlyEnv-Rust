"""Observe version probe calls, preferred rows, sidebar order and both sides of the fold breakpoint."""
import argparse
import json
from pathlib import Path
import runpy
import shlex
from tempfile import TemporaryDirectory
import time

from governance_window import PROFILES, catalog, installed, key, press, profile, put, use_desktop_json, wait
from native_window import live_window

UI = Path(__file__).resolve().parent
navigation = runpy.run_path(str(UI / "verify-search-navigation.py"))


def unique_ids(bins, selected):
    result = ""
    for binary in bins:
        ident = key(binary)
        result += (wait("service-version-" + ident)
                   + f'expect(app.count("id:service-start-{ident}")).toBe(1)\n'
                   + f'expect(app.accessibility("id:select-{ident}")?.selected).toBe({str(binary == selected).lower()})\n')
    return result


def instrument(path, counter, banner):
    put(path, f'#!/bin/sh\nprintf "%s\\n" "$*" >> {shlex.quote(str(counter))}\necho {shlex.quote(banner)}\n')
    path.chmod(0o700)


def verify(base, flags, out):
    home, root, env = profile(base, flags[0], visible=flags)
    use_desktop_json(home)
    settings = home / "user.json"
    prefs = json.loads(settings.read_text())
    prefs["server"] = {}
    versions, binaries, counts, failing = {}, {}, {}, {}
    for module in flags:
        versions[module], exe, banner = PROFILES[module]
        catalog(home, module, versions[module])
        pair = binaries[module] = installed(root, module)
        counters = counts[module] = [base / f"{module}-{i}" for i in range(3)]
        for idx, binary in enumerate(pair):
            instrument(binary, counters[idx], banner.format(versions[module][idx]))
        bad = failing[module] = root / "app" / module / ("broken candidate " + "very-long-folder-" * 4) / exe
        instrument(bad, counters[2], "unrecognized")
        duplicate = root / "app" / module / "a-symlink" / exe
        duplicate.parent.mkdir()
        duplicate.symlink_to(pair[0])
        prefs["server"][module] = dict(current=dict(bin=str(root / "obsolete"), version="0.0.1", path=str(root)))
    put(settings, prefs)
    cache = home / "version-cache/probes.json"
    assert not cache.exists()

    def shots(module, state):
        path = out / (module + "-" + state + ".png")
        return f'await app.wait(400)\nawait app.screenshot({json.dumps(str(path))})\n'

    def history():
        return {name: [len(c.read_text().splitlines()) if c.is_file() else 0 for c in counts[name]] for name in flags}

    def session(stage, expected, bad=True):
        before = history()
        with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
            step(navigation["verify_rows"](flags, "light") + shots("governance", stage))
            for module in flags:
                first, second = binaries[module]
                target = "open-invalid-" + key(failing[module])
                toggle = "switch-" + module
                step(press("nav-" + module) + wait("tab-service") + press("tab-service")
                     + wait("service-start-" + key(first)) + wait("service-start-" + key(second))
                     + 'await app.waitUntil(()=>app.enabled("id:service-refresh"))\n'
                     + unique_ids([first, second], first)
                     + f'expect(app.enabled("id:{toggle}")).toBe(true)\n'
                     + f'expect(app.layout("id:service-version-{key(first)}").y < '
                     + f'app.layout("id:service-version-{key(second)}").y).toBe(true)\n')
                if bad:
                    step(wait(target) + wait("details-" + key(failing[module]))
                         + f'expect(app.count("id:service-start-{key(failing[module])}")).toBe(0)\n'
                         + f'expect(app.enabled("id:environment-{key(failing[module])}")).toBe(false)\n')
                    if stage == "cold":
                        step(f'await app.hover("id:{target}")\n'
                             + f'await app.waitFor("text:"+app.accessibility("id:{target}").description)\n'
                             + wait("installation-overflow-" + key(failing[module])) + shots(module, "issue"))
                else:
                    step(wait("service-version-" + key(failing[module]))
                         + f'expect(app.count("id:{target}")).toBe(0)\n')
                saved = json.loads(settings.read_text())["server"][module]["current"]
                assert saved["bin"] == str(first), saved
            until = time.monotonic() + 15
            while (not cache.exists() or any(str(binary) not in cache.read_text()
                                              for name in flags for binary in binaries[name])):
                assert time.monotonic() < until, (stage, history())
                time.sleep(.3)
            if stage in ("changed", "fixed"):
                time.sleep(2.5)
        after = history()
        for name in flags:
            delta = [b - a for a, b in zip(before[name], after[name], strict=True)]
            print(name, stage, "probe calls for primary, secondary, invalid/repaired", delta, flush=True)
            assert delta[:2] == expected[:2] and delta[2] >= expected[2]
            if not bad:
                assert delta[2] == expected[2]
            for path in counts[name]:
                assert set(path.read_text().splitlines()) == {"version" if name == "consul" else "--version"}

    session("cold", [1, 1, 1])
    session("warm", [0, 0, 1])
    for module in flags:
        second = binaries[module][1]
        replacement = second.with_name("replacement")
        put(replacement, second.read_text() + "\n# replaced\n")
        replacement.chmod(0o700)
        replacement.replace(second)
    session("changed", [0, 1, 1])
    for module in flags:
        instrument(failing[module], counts[module][2], PROFILES[module][2].format(versions[module][1]))
    session("fixed", [0, 0, 1], False)
    session("reopened", [0, 0, 0], False)


def breakpoints(base, module, out):
    home, root, env = profile(base, module)
    versions = PROFILES[module][0]
    catalog(home, module, versions)
    bins = installed(root, module)
    selected = key(bins[0])
    with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
        step(press("nav-" + module) + wait("tab-service") + press("tab-service") + wait("service-start-" + selected))
        for width in [961, 960, 959]:
            sidebar = 45 if width < 960 else 280
            path = out / f"native-{module}-{width}-en-light-service.png"
            step(f'await app.setViewport({width},800)\n'
                 + f'await app.waitUntil(()=>app.layout("id:sidebar")?.width==={sidebar})\n'
                 + 'await app.hover("id:tab-service")\nawait app.wait(550)\n'
                 + f'expect(app.count("id:switch-{module}")).toBe({int(width >= 960)})\n'
                 + unique_ids(bins, bins[0])
                 + f'console.log("{module}",{width},app.layout("id:sidebar"),app.layout("id:tab-service"),'
                 + f'app.layout("id:details-{selected}"))\n'
                 + f'await app.screenshot({json.dumps(str(path))})\n')
        # Increasing the viewport enables expansion. It leaves a collapsed
        # sidebar collapsed until the user unfolds it.
        step('await app.setViewport(1200,800)\n'
             + 'await app.waitUntil(()=>app.enabled("id:sidebar-fold"))\n'
             + 'expect(app.layout("id:sidebar").width).toBe(45)\n'
             + press("sidebar-fold") + 'await app.waitUntil(()=>app.layout("id:sidebar").width===280)\n'
             + 'await app.wait(400)\n' + press("sidebar-fold")
             + 'await app.waitUntil(()=>app.layout("id:sidebar").width===45)\n')
    print(module, "959 folded, 960 expanded with inset, 961 expanded, manual folding", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--module", action="append", choices=PROFILES)
    parser.add_argument("--breakpoints", action="store_true")
    args = parser.parse_args()
    shots = args.screenshots_dir.resolve()
    shots.mkdir(parents=True, exist_ok=True)
    names = args.module or list(PROFILES)
    if args.breakpoints:
        for flag in names:
            with TemporaryDirectory(prefix="flyenv-profile-") as tmp:
                breakpoints(Path(tmp).resolve(), flag, shots)
    else:
        with TemporaryDirectory(prefix="flyenv-profile-") as tmp:
            verify(Path(tmp).resolve(), names, shots)
