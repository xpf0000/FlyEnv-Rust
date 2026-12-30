"""Install an upstream .NET toolchain in the isolated macOS app and remove it offline."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import socket
import subprocess
from tempfile import TemporaryDirectory
import time

from native_window import live_window
from runtime_archive import installed_receipt
from node_window import application_environment, show_node_navigation


ui = runpy.run_path(str(Path(__file__).with_name("verify-bun-deno.py")))
wait, press, action = (ui[key] for key in ("wait", "press", "action"))


def verify(base, output, supplied):
    home = base / "app"
    owner = home / "dotnet"
    owner.mkdir(parents=True)
    show_node_navigation(home)
    file = home / "module-visibility.json"
    settings = json.loads(file.read_text())
    settings["showItem"].update(dotnet=True, node=False)
    file.write_text(json.dumps(settings))
    (home / "settings.json").write_text(json.dumps(dict(locale="en", theme="light", accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base))
    env.update(DOTNET_CLI_HOME=str(base), DOTNET_CLI_TELEMETRY_OPTOUT="1")
    entry = press("nav-dotnet") + wait("dotnet-tabs") + press("tab-versions") + wait("tab-static")
    cache = owner / "cache"
    versions = cache / "releases-index.json"
    if supplied:
        (owner / "initialized").touch()
        cache.mkdir()
        subprocess.run(["/bin/cp", "-c", str(supplied), str(cache / supplied.name)], check=True)

    def shot(name):
        return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(output / ("dotnet-" + name + ".png")))})\n'

    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(entry + wait("static-catalog"))
        deadline = time.monotonic() + 45
        while not versions.is_file() and time.monotonic() < deadline:
            time.sleep(.3)
        listing = json.loads(versions.read_text())
        target = "10.0.405"
        assert any(row.get("latest-sdk") == target for row in listing["releases-index"])
        if supplied:
            assert supplied.name == "dotnet-" + target + ".tar.gz" or supplied.name == f"dotnet-sdk-{target}-osx-arm64.tar.gz"
            archive = cache / ("dotnet-" + target + ".tar.gz")
            if supplied.name != archive.name:
                (cache / supplied.name).rename(archive)
            # Mark only the app's private archive copy. Publication creates
            # a fresh file and must leave the original cache metadata alone.
            subprocess.run(["/usr/bin/xattr", "-w", "com.apple.quarantine",
                            "0081;6652c900;FlyEnvTest;", archive], check=True)
        package = "package-" + target
        install = action(package, "Install .NET-" + target)
        retry = action(package, "Retry .NET-" + target)
        uninstall = action(package, "Uninstall .NET-" + target)
        folder = owner / "packages" / ("dotnet-" + target)
        binary = folder / "dotnet"
        receipt = folder / ".flyenv-install.json"
        key = "select-poc-" + target
        extracting = ('await app.waitFor("text:Installing 100%", {timeout:30000})\n'
                      + action(package, "Cancel .NET-" + target))
        steps(install + shot("live-list") + press(package)
              + (action(package, "Cancel .NET-" + target) + shot("downloading") if not supplied else
                 extracting + shot("cached") + press("tab-service") + press("tab-versions")
                 + extracting + shot("reattached")))
        deadline = time.monotonic() + 660
        while not receipt.is_file() and time.monotonic() < deadline:
            time.sleep(.25)
        if not receipt.is_file():
            steps('throw Error(app.texts().join(" · "))')
        archive = cache / ("dotnet-" + target + ".tar.gz")
        with archive.open("rb") as f:
            checksum = hashlib.file_digest(f, "sha256").hexdigest()
        installed_receipt(receipt, binary, f"https://builds.dotnet.microsoft.com/dotnet/Sdk/{target}/dotnet-sdk-{target}-osx-arm64.tar.gz")
        if supplied:
            for path, marked in ((archive, True), (binary, False)):
                attrs = subprocess.check_output(["/usr/bin/xattr", path], text=True).splitlines()
                assert ("com.apple.quarantine" in attrs) == marked, (path, attrs)
            with supplied.open("rb") as f:
                assert hashlib.file_digest(f, "sha256").hexdigest() == checksum
        assert subprocess.check_output([binary, "--version"], env=env, cwd=base, timeout=8, text=True).strip() == target
        steps(uninstall + shot("installed") + press("tab-service") + wait(key) + shot("managed"))
    with socket.socket() as closed:
        closed.bind(("127.0.0.1", 0))
        offline = f"http://127.0.0.1:{closed.getsockname()[1]}"
        env.update(HTTPS_PROXY=offline, https_proxy=offline)
        with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
            steps(entry + uninstall + press(package) + wait("version-delete-force")
                  + shot("removal") + press("version-delete-cancel") + uninstall)
            assert binary.is_file()
            steps(press(package) + press("version-delete-force") + wait("version-delete-input")
                  + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
                  + shot("confirmed") + press("version-delete-confirm") + install
                  + press("tab-service")
                  + 'await app.waitUntil(()=>app.texts().includes("No Data"))\n'
                  + f'expect(app.count("id:{key}")).toBe(0)\n' + shot("removed"))
            assert not folder.exists() and archive.is_file()
            if supplied:
                # Only corrupt the private copy. The cached catalog still
                # admits the same release while the proxy is unreachable.
                archive.write_bytes(b"invalid gzip")
                steps(press("tab-versions") + install + press(package)
                      + 'await app.waitFor("text:Error", {timeout:30000})\n' + retry + shot("failure"))
                assert not archive.exists() and not folder.exists()
                subprocess.run(["/bin/cp", "-c", str(supplied), str(archive)], check=True)
                steps(press(package) + extracting + shot("retry") + press(package)
                      + 'await app.waitFor("text:Cancelled", {timeout:45000})\n' + retry + shot("cancel"))
                assert not folder.exists() and not list(folder.parent.glob(".transfer-*"))
                with archive.open("rb") as saved:
                    assert hashlib.file_digest(saved, "sha256").hexdigest() == checksum
    print(".NET", target, checksum, "used archive cache" if supplied else "downloaded online", "and removed offline", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--verified-cache", type=Path, help="Prefill the cache with a separately verified SDK archive")
    args = parser.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-dotnet-static-") as temp:
        verify(Path(temp).resolve(), output, args.verified_cache)
