"""Opt-in Homebrew integration. Only use with explicit permission for the dry-run changes."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

from native_window import live_window
from node_window import application_environment, show_node_navigation


def click(key):
    return f'await app.waitFor("id:{key}",{{timeout:40000}})\nawait app.press("id:{key}")\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--approved-install", action="store_true")
    parser.add_argument("--version", required=True)
    args = parser.parse_args()
    out = args.screenshots_dir.resolve()
    out.mkdir(exist_ok=True, parents=True)
    key = "change-brew-tomcat%4010"
    binary = Path("/opt/homebrew/opt/tomcat@10/libexec/bin/catalina.sh")
    if binary.parent.parent.parent.is_symlink() or binary.exists():
        raise RuntimeError("Expected tomcat@10 to be absent")

    def shot(name):
        return f'await app.screenshot({json.dumps(str(out / ("tomcat-brew-" + name + ".png")))})\n'

    with tempfile.TemporaryDirectory(prefix="flyenv-tomcat-brew-") as temp:
        base = Path(temp).resolve()
        home = base / "app"
        home.mkdir()
        show_node_navigation(home)
        visibility = home / "module-visibility.json"
        settings = json.loads(visibility.read_text())
        settings["showItem"].update(tomcat=True, node=False)
        visibility.write_text(json.dumps(settings))
        env = application_environment(base, base / "fnm", base / "nvm")
        env.update(HOME=str(Path.home()), HOMEBREW_NO_AUTO_UPDATE="1", HOMEBREW_NO_ANALYTICS="1",
                   HOMEBREW_NO_AUTOREMOVE="1", HOMEBREW_NO_INSTALL_CLEANUP="1", HOMEBREW_NO_INSTALLED_DEPENDENTS_CHECK="1")
        with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
            def done(name):
                deadline = time.monotonic() + 480
                while True:
                    step(shot(name))
                    if time.monotonic() >= deadline:
                        raise TimeoutError("Homebrew task did not finish")
                    # Wait for actual publication/removal before the terminal's final status.
                    if binary.exists() == (name == "install"):
                        break
                    time.sleep(8)
                step('await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:70000})\n'
                     + shot(name) + click("brew-task-end") + f'await app.waitFor("id:{key}",{{timeout:30000}})')

            step(click("nav-tomcat") + click("tab-versions") + click("tab-brew")
                 + f'await app.waitFor("id:{key}",{{timeout:60000}})\n' + shot("before")
                 + f'expect(app.accessibility("id:{key}").label).toBe("Install")\n'
                 + f'expect(app.texts().includes({json.dumps(args.version)})).toBe(true)\n'
                 + 'expect(app.count("id:tab-port")).toBe(0)')
            if not args.approved_install:
                return
            assert "tomcat@10" not in subprocess.check_output(["brew", "list", "--formula"], env=env, text=True).split()
            step(click(key) + 'await app.waitFor("id:brew-task-terminal")\n'
                 + click("tab-service") + click("tab-versions") + 'await app.waitFor("id:brew-task-terminal")')
            done("install")
            version = subprocess.check_output([binary, "version"], env=env, text=True)
            assert "Apache Tomcat/" + args.version in version
            print("Installed", binary.resolve(), args.version, flush=True)
            step('app.onDialog(()=>"Cancel")\n' + click(key) + 'await app.wait(500)\n' + shot("cancel"))
            assert binary.exists()
            step('app.onDialog(d=>JSON.stringify(d).includes("uninstall --formula --verbose homebrew/core/tomcat@10")?"Confirm":"Cancel")\n'
                 + click(key) + 'await app.waitFor("id:brew-task-terminal")')
            done("remove")
            assert not binary.exists()
            step(shot("after") + f'expect(app.accessibility("id:{key}").label).toBe("Install")')
            print("Confirmed Tomcat removal", flush=True)


if __name__ == "__main__":
    main()
