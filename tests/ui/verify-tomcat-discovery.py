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
    parser.add_argument("--selection-only", action="store_true", help="Recheck selection and profile initialization with complete distributions")
    parser.add_argument("--boundary-only", action="store_true", help="Check mode retention and removal of all valid rows")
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
        env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base), SHELL="/bin/zsh")
        inherited = env["PATH"]
        roots = [base / name for name in ("nine", "ten", "broken")]
        for root, src in zip(roots, [*args.distributions, args.distributions[1]]):
            shutil.copytree(src, root)
        (roots[2] / "lib/catalina.jar").write_bytes(b"invalid")
        probe = roots[0] / "bin/version.sh"
        probe.chmod(0o644)
        bins = [root / "bin/catalina.sh" for root in roots]
        nine, ten, bad = [quote(str(path), safe="") for path in bins]
        prefs = home / "tomcat/preferences.json"

        def run(name, available, selected, choose=False):
            env["JAVA_HOME"] = "relative-jdk" if name == "bad-java" else os.environ["JAVA_HOME"]
            # Only the first hit exists solely in the login PATH. Include the remaining
            # entries in the GUI environment to cover coexistence with inherited paths.
            login = str(bins[available[0]].parent)
            env["PATH"] = os.pathsep.join([*(str(bins[i].parent) for i in available[1:]), inherited])
            (base / ".zprofile").write_text(f'export PATH={shlex.quote(login)}:"$PATH"\n')
            with live_window("App.tsx", home, env=env, startup_timeout=900, background=True,
                             reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
                open_page = 'await app.waitFor("id:nav-tomcat")\nawait app.press("id:nav-tomcat")\n'
                if name == "invalid":
                    open_page += ('await app.waitFor("id:tab-static",{timeout:15000})\n'
                                  'await app.press("id:tab-service")\n')
                if name == "bad-java":
                    step(open_page +
                         'await app.waitUntil(()=>app.texts().some(t=>t.includes("JAVA_HOME")),{timeout:35000})\n'
                         'await app.waitUntil(()=>app.enabled("id:switch-tomcat"))\n'
                         'expect(String(app.accessibility("id:switch-tomcat")?.checked)).toBe("false")\n'
                         + f'expect(app.count("id:select-{ten}")+app.count("id:select-{nine}")).toBe(0)\n'
                         + f'await app.screenshot({json.dumps(str(out / "tomcat-discovery-bad-java.png"))})')
                    print("PASS", name, flush=True)
                    return
                script = (open_page +
                          f'await app.waitFor("id:open-invalid-{bad}",{{timeout:35000}})\n'
                          f'expect(app.count("id:select-{bad}")).toBe(0)\n')
                if selected:
                    script += f'await app.waitUntil(()=>app.accessibility("id:select-{selected}")?.selected===true)\n'
                else:
                    script += ('await app.waitFor("id:switch-tomcat")\n'
                               'expect(app.enabled("id:switch-tomcat")).toBe(false)\n'
                               'expect(String(app.accessibility("id:switch-tomcat")?.checked)).toBe("false")\n')
                    for key in (nine, ten):
                        script += f'expect(app.count("id:select-{key}")).toBe(0)\n'
                if choose:
                    script += (f'await app.press("id:select-{nine}")\n'
                               f'await app.waitUntil(()=>app.accessibility("id:select-{nine}")?.selected===true)\n')
                if selected:
                    major = 9 if choose or selected == nine else 10
                    script += (f'await app.waitUntil(()=>app.accessibility("id:tomcat-base-directory")?.label.includes("tomcat{major}"))\n'
                               'expect(app.count("id:notice-error")+app.count("id:message-error")).toBe(0)\n')
                path = json.dumps(str(out / f"tomcat-discovery-{name}.png"))
                step(script + f'await app.wait(500)\nawait app.screenshot({path})')
                if selected:
                    assert json.loads(prefs.read_text())["selected"] == str(bins[0 if choose or selected == nine else 1])
                print("PASS", name, flush=True)

        if not args.boundary_only and not args.selection_only:
            run("bad-java", [0, 1, 2], None)
        run("choose", [0, 1, 2], ten, True)
        assert probe.stat().st_mode & 0o777 == 0o644
        if not args.boundary_only:
            run("reopen", [0, 1, 2], nine)
            run("fallback", [1, 2], ten)
        if not args.selection_only:
            run("invalid", [2], None)
        assert probe.stat().st_mode & 0o777 == 0o644


if __name__ == "__main__":
    main()
