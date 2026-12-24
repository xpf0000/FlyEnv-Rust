"""Use the real folder panel, scoped to the test's NSH child and temporary directory."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation


def host_pid():
    processes = subprocess.check_output(["ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in processes.splitlines() if len(line.split(None, 2)) == 3]
    runner, = [p for p, parent, cmd in rows if parent == str(os.getpid()) and "nsh run App.tsx" in cmd]
    host, = [p for p, parent, cmd in rows if parent == runner and "/nsh-app-flyenv-native-macos-host --dev-server " in cmd]
    return host


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--distribution", type=Path, required=True)
    args = parser.parse_args()
    dist = args.distribution.resolve(strict=True)
    prefix = "flyenv-tomcat-picker-"
    with tempfile.TemporaryDirectory(prefix=prefix, dir="/tmp") as temp:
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
        env["PATH"] = str(dist / "bin") + os.pathsep + env["PATH"]
        folder = base / "FlyEnv-Positive-Tomcat"
        folder.mkdir()
        driver = base / "driver"
        source = Path(__file__).with_name("packaged-application.swift").read_text()
        swift = base / "driver.swift"
        swift.write_text(source.replace("flyenv-postgresql-goal-", prefix).replace("flyenv-apache-delta-", prefix))
        subprocess.run(["swiftc", swift, "-o", driver], check=True)
        registry = home / "tomcat/bases.json"
        with live_window("App.tsx", home, env=env, background=False, startup_timeout=900) as steps:
            steps('await app.waitFor("id:nav-tomcat")\nawait app.press("id:nav-tomcat")\n'
                  'await app.waitFor("id:tomcat-base-directory",{timeout:35000})')
            drive = [driver, host_pid(), "nsh-app-flyenv-native-macos-host"]
            for _ in range(2):
                steps('await app.press("id:tomcat-choose")')
                subprocess.run(drive + ["cancel-open-panel", base], check=True, timeout=60)
                steps('await app.waitUntil(()=>app.enabled("id:tomcat-choose"))')
                assert not registry.exists()
            steps('await app.press("id:tomcat-choose")')
            subprocess.run(drive + ["choose-private-folder", folder], check=True, timeout=90)
            steps('await app.waitUntil(()=>app.accessibility("id:tomcat-base-directory")?.label.includes("FlyEnv-Positive-Tomcat"))')
            assert json.loads(registry.read_text())[str(dist / "bin/catalina.sh")]["path"] == str(folder)
            assert (folder / "conf/server.xml").is_file()
            print("Cancelled twice, selected and initialized the external Tomcat base")


if __name__ == "__main__":
    main()
