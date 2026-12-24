"""Verify login-only discovery, stale selection fallback and invalid rows on macOS."""
import argparse
import json
import os
from pathlib import Path
import shlex
import shutil
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--distributions", type=Path, nargs=2, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    out = args.screenshots_dir.resolve()
    out.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-tomcat-discovery-", dir="/tmp") as temp:
        base = Path(temp).resolve()
        home = base / "app"
        home.mkdir()
        show_node_navigation(home)
        visibility = home / "module-visibility.json"
        settings = json.loads(visibility.read_text())
        settings["showItem"].update(tomcat=True, node=False)
        visibility.write_text(json.dumps(settings))
        env = application_environment(base, base / "fnm", base / "nvm")
        env["ZDOTDIR"] = str(base)
        roots = [base / name for name in ("nine", "ten", "broken")]
        for root, src in zip(roots, [*args.distributions, args.distributions[1]]):
            for file in ("bin/catalina.sh", "bin/setclasspath.sh", "bin/version.sh",
                         "bin/bootstrap.jar", "lib/catalina.jar"):
                (root / file).parent.mkdir(exist_ok=True, parents=True)
                shutil.copy2(src / file, root / file)
        (roots[2] / "lib/catalina.jar").write_bytes(b"invalid")
        bins = [root / "bin/catalina.sh" for root in roots]
        nine, ten, bad = [quote(str(path), safe="") for path in bins]
        prefs = home / "tomcat/preferences.json"

        def run(name, available, selected, choose=False):
            login = os.pathsep.join(str(bins[i].parent) for i in available)
            (base / ".zprofile").write_text(f'export PATH={shlex.quote(login)}:"$PATH"\n')
            with live_window("App.tsx", home, env=env, startup_timeout=900, background=True,
                             reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
                script = ('await app.waitFor("id:nav-tomcat")\nawait app.press("id:nav-tomcat")\n'
                          f'await app.waitFor("id:open-invalid-{bad}",{{timeout:35000}})\n'
                          f'expect(app.count("id:select-{bad}")).toBe(0)\n')
                if selected:
                    script += f'await app.waitUntil(()=>app.accessibility("id:select-{selected}")?.selected===true)\n'
                else:
                    for key in (nine, ten):
                        script += f'expect(app.count("id:select-{key}")).toBe(0)\n'
                if choose:
                    script += (f'await app.press("id:select-{nine}")\n'
                               f'await app.waitUntil(()=>app.accessibility("id:select-{nine}")?.selected===true)\n')
                path = json.dumps(str(out / f"tomcat-discovery-{name}.png"))
                step(script + f'await app.wait(500)\nawait app.screenshot({path})')
                if selected:
                    assert json.loads(prefs.read_text())["selected"] == str(bins[0 if choose or selected == nine else 1])
                print("PASS", name, flush=True)

        run("choose", [0, 1, 2], ten, True)
        run("reopen", [0, 1, 2], nine)
        run("fallback", [1, 2], ten)
        run("invalid", [2], None)


if __name__ == "__main__":
    main()
