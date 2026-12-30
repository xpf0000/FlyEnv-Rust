"""Compare all three renderer sizes with one real owner and an idle version row."""
import argparse
import json
import os
from pathlib import Path
import runpy
import tempfile
from urllib.parse import quote

from native_window import live_window
from panel_button import panel_button

HERE = Path(__file__).resolve().parent
LIFECYCLE = runpy.run_path(str(HERE / "verify-search-consumers.py"))
ENGINES = runpy.run_path(str(HERE / "verify-search-engines.py"))
press, wait = LIFECYCLE["press"], LIFECYCLE["wait"]
WEB = {"meilisearch": "meilisearch-open-web", "zincsearch": "zincsearch-web"}


def capture(module, source, base, dest, size):
    width, lang, theme = size
    home, env, binary, ports = LIFECYCLE["prepare"](module, source, base)
    # Both versions are discovered through the configured directories. The Vue
    # fixture has neither version on PATH.
    env["PATH"] = env["PATH"].removeprefix(str(binary.parent) + os.pathsep)
    ENGINES["put"](home / "settings.json", dict(locale="zh-CN" if lang == "zh" else "en",
                                                theme=theme, accent="#409eff"))
    version = ENGINES["PROFILES"][module][0][1]
    other = ENGINES["scan_fixture"](module, base / "alternate", version)
    prefs = home / module / "preferences.json"
    data = json.loads(prefs.read_text())
    data["dirs"].append(str(other.parent))
    ENGINES["put"](prefs, data)
    suffix, idle = (quote(str(item), safe="") for item in (binary, other))
    start, stop = "service-start-" + suffix, "service-stop-" + suffix
    key = f"native-{module}-{width}-{lang}-{theme}-running.png"
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        def checked(active):
            if width == 800:
                return ""
            return ('await app.waitUntil(()=>String(app.accessibility("id:switch-' + module
                    + '")?.checked)==="' + str(active).lower() + '")\n')

        def web(active):
            return "".join('expect(!!app.accessibility("id:' + widget + '")).toBe('
                           + str(active and module == owner).lower() + ')\n' for owner, widget in WEB.items())

        step(f'await app.setViewport({width},{600 if width == 800 else 800})\n'
             + press("nav-" + module) + press("tab-service") + wait("service-version-" + idle)
             + wait(start) + checked(False) + web(False)
             + f'await app.waitUntil(()=>app.enabled("id:{start}"))\n' + press(start))
        pid = LIFECYCLE["owned"](binary, ports)
        step(wait(stop) + f'await app.waitUntil(()=>app.enabled("id:{stop}"),{{timeout:18000}})\n'
             + checked(True) + web(True)
             + (panel_button(WEB[module]) if module in WEB else "")
             + f'expect(app.accessibility("id:select-{suffix}")?.selected).toBe(true)\n'
             + f'expect(!!app.accessibility("id:service-stop-{idle}")).toBe(false)\n'
             # Vue triggers the start action without hovering the command cells.
             + 'await app.hover("id:tab-service")\n'
             + 'await app.wait(420)\nawait app.screenshot(' + json.dumps(str(dest / key)) + ')\n')
        if module in WEB and theme == "light":
            hovered = dest / key.replace("-running", "-panel")
            step(f'await app.hover("id:{WEB[module]}")\nawait app.wait(250)\n'
                 + f'await app.screenshot({json.dumps(str(hovered))})\n')
        assert LIFECYCLE["owned"](binary, ports) == pid
        step(press(stop))
        LIFECYCLE["released"](pid, ports)
        step(wait(start) + checked(False) + web(False))
        assert json.loads(prefs.read_text())["selected"] == str(binary)
        print(key, "owned PID", pid, "released", ports, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--module", choices=tuple(ENGINES["PROFILES"]), required=True)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--width", type=int, choices=[s[0] for s in ENGINES["SIZES"]])
    args = parser.parse_args()
    os.umask(0o077)
    output = args.screenshots_dir.resolve()
    output.mkdir(exist_ok=True, parents=True)
    for size in ENGINES["SIZES"]:
        if args.width and size[0] != args.width:
            continue
        with tempfile.TemporaryDirectory(prefix="flyenv-search-active-", dir="/tmp") as temp:
            capture(args.module, args.binary.resolve(strict=True), Path(temp).resolve(), output, size)
