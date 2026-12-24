"""Real macOS catalog, publication and confirmed removal in an isolated Tomcat window."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation


def click(name):
    return f'await app.waitFor("id:{name}")\nawait app.press("id:{name}")\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--progress", action="store_true")
    args = parser.parse_args()
    version = args.version
    assert len(version.split(".")) == 3 and all(s.isdecimal() for s in version.split("."))
    shots = args.screenshots_dir.resolve()
    shots.mkdir(exist_ok=True, parents=True)
    package = "package-" + version

    def action(verb):
        return (f'await app.waitUntil(()=>app.count("id:{package}")>0 && app.enabled("id:{package}") && '
                f'app.accessibility("id:{package}")?.label==="{verb} Tomcat-{version}",{{timeout:80000}})\n')

    def shot(name):
        return f'await app.screenshot({json.dumps(str(shots / ("tomcat-" + name + ".png")))})\n'

    with tempfile.TemporaryDirectory(prefix="tomcat-static-") as temp:
        base = Path(temp).resolve()
        home = base / "app"
        home.mkdir()
        show_node_navigation(home)
        visibility = home / "module-visibility.json"
        settings = json.loads(visibility.read_text())
        settings["showItem"].update(tomcat=True, node=False)
        visibility.write_text(json.dumps(settings))
        env = application_environment(base, base / "fnm", base / "nvm")
        env["JAVA_HOME"] = os.environ["JAVA_HOME"]
        root = home / "tomcat"
        binary = root / "packages" / ("tomcat-" + version) / "bin/catalina.sh"
        with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
            steps(click("nav-tomcat") + click("tab-versions") + 'await app.waitFor("id:tab-static")\n'
                  + 'expect(app.count("id:tab-port")).toBe(0)\n' + action("Install") + shot("catalog"))
            if args.progress:
                positive = ('await app.waitUntil(()=>app.texts().some(t=>/Downloading [1-9][0-9]*(?:[.][0-9]+)?(?:%| KiB| MiB)/.test(t)),{timeout:22000})\n'
                            'console.log("progress",app.texts().filter(t=>/Downloading/.test(t)))\n')
                steps(click(package) + action("Cancel") + positive + shot("downloading") + click("tab-service")
                      + click("tab-versions") + action("Cancel") + positive + shot("reattached")
                      + click(package) + action("Retry") + shot("cancelled"))
                assert not binary.exists()
                assert not list((root / "packages").glob(".transfer-*"))
                print("PASS live download, return and cancel", version)
                return
            steps(click(package) + click("tab-service") + click("tab-versions") + action("Uninstall") + shot("installed"))
            assert binary.is_file()
            output = subprocess.check_output([binary, "version"], env=env, text=True)
            assert "Apache Tomcat/" + version in output
            steps(click("tab-service") + 'await app.waitFor("id:tomcat-base-directory")\n' + shot("first"))
            assert json.loads((root / "preferences.json").read_text())["selected"] == str(binary)
            config = root / "profiles" / ("tomcat" + version.split(".")[0]) / "conf/server.xml"
            saved = config.read_bytes()
            steps(click("tab-versions") + action("Uninstall") + click(package) + click("version-delete-cancel"))
            assert binary.is_file()
            steps(click(package) + click("version-delete-force")
                  + 'await app.paste("id:version-delete-input",{text:"force delete"})\n'
                  + 'expect(app.enabled("id:version-delete-confirm")).toBe(false)\n'
                  + click("version-delete-back") + click("version-delete-force")
                  + 'expect(app.value("id:version-delete-input")).toBe("")\n'
                  + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
                  + click("version-delete-confirm") + action("Install"))
            assert not binary.parent.parent.exists() and config.read_bytes() == saved
            print("Installed, verified, cancelled removal, removed and preserved server.xml", version)


if __name__ == "__main__":
    main()
