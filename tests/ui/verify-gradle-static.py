"""Install an upstream Gradle toolchain in the isolated macOS app and remove it offline."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import socket
import subprocess
from tempfile import TemporaryDirectory
from urllib.parse import quote
import time

from native_window import live_window
from runtime_archive import installed_receipt
from node_window import application_environment, show_node_navigation


ui = runpy.run_path(str(Path(__file__).with_name("verify-bun-deno.py")))
wait, press, action = (ui[key] for key in ("wait", "press", "action"))


def verify(base, output):
    home = base / "app"
    owner = home / "gradle"
    owner.mkdir(parents=True)
    show_node_navigation(home)
    file = home / "module-visibility.json"
    settings = json.loads(file.read_text())
    settings["showItem"].update(gradle=True, node=False)
    file.write_text(json.dumps(settings))
    (home / "settings.json").write_text(json.dumps(dict(locale="en", theme="light", accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base))
    env.update(SDKMAN_DIR=str(base / ".sdkman"), GRADLE_USER_HOME=str(base / ".gradle"),
               JAVA_TOOL_OPTIONS="-Duser.home=" + str(base))
    entry = press("nav-gradle") + wait("gradle-tabs") + press("tab-versions") + wait("tab-static")
    cache = owner / "cache"
    versions = cache / "versions-mac-arm64.json"

    def shot(name):
        return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(output / ("gradle-" + name + ".png")))})\n'

    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(entry + wait("static-catalog"))
        deadline = time.monotonic() + 45
        while not versions.is_file() and time.monotonic() < deadline:
            time.sleep(.3)
        listing = json.loads(versions.read_text())
        target = "9.4.1"
        assert target in listing
        package = "package-" + target
        install = action(package, "Install Gradle-" + target)
        uninstall = action(package, "Uninstall Gradle-" + target)
        folder = owner / "packages" / ("gradle-" + target)
        binary = folder / "bin/gradle"
        receipt = folder / ".flyenv-install.json"
        key = "select-poc-" + target
        steps(install + shot("live-list") + press(package)
              + action(package, "Cancel Gradle-" + target) + shot("downloading"))
        deadline = time.monotonic() + 650
        while not receipt.is_file() and time.monotonic() < deadline:
            time.sleep(.25)
        if not receipt.is_file():
            steps('throw Error(app.texts().join(" · "))')
        archive = cache / ("gradle-" + target + ".zip")
        with archive.open("rb") as f:
            checksum = hashlib.file_digest(f, "sha256").hexdigest()
        installed_receipt(receipt, binary, f"https://services.gradle.org/distributions/gradle-{target}-bin.zip")
        assert checksum == "2ab2958f2a1e51120c326cad6f385153bb11ee93b3c216c5fccebfdfbb7ec6cb"
        assert "Gradle " + target in subprocess.check_output([binary, "--version"], env=env, cwd=base, timeout=16, text=True)
        steps(uninstall + shot("installed") + press("tab-service") + wait(key) + shot("managed"))
    with socket.socket() as closed:
        closed.bind(("127.0.0.1", 0))
        offline = f"http://127.0.0.1:{closed.getsockname()[1]}"
        # A Java failure must not strand a verified distribution. Force the
        # next probe to read the broken environment instead of the warm success.
        (home / "version-cache/probes.json").unlink(missing_ok=True)
        env.update(HTTPS_PROXY=offline, https_proxy=offline, JAVA_HOME=str(base / "missing-jvm"))
        with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
            disabled = "open-invalid-" + quote(str(binary), safe="")
            steps(entry + uninstall + press("tab-service") + wait(disabled)
                  + f'expect(app.count("id:{key}")).toBe(0)\n' + shot("missing-java")
                  + press("tab-versions") + uninstall + press(package) + wait("version-delete-force")
                  + shot("removal") + press("version-delete-cancel") + uninstall)
            assert binary.is_file()
            steps(press(package) + press("version-delete-force") + wait("version-delete-input")
                  + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
                  + shot("confirmed") + press("version-delete-confirm") + install
                  + press("tab-service")
                  + 'await app.waitUntil(()=>app.texts().includes("No Data"))\n'
                  + f'expect(app.count("id:{key}")).toBe(0)\n' + shot("removed"))
            assert not folder.exists() and archive.is_file()
    print("Gradle", target, checksum, "installed online and removed offline", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    output = parser.parse_args().screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-gradle-static-") as temp:
        verify(Path(temp).resolve(), output)
