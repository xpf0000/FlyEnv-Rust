"""Install an upstream Zig toolchain in the isolated macOS app and remove it offline."""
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


def verify(base, output):
    home = base / "app"
    owner = home / "zig"
    owner.mkdir(parents=True)
    show_node_navigation(home)
    file = home / "module-visibility.json"
    settings = json.loads(file.read_text())
    settings["showItem"].update(zig=True, node=False)
    file.write_text(json.dumps(settings))
    (home / "settings.json").write_text(json.dumps(dict(locale="en", theme="light", accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base))
    entry = press("nav-zig") + wait("zig-tabs") + press("tab-versions") + wait("tab-static")
    cache = owner / "cache"
    versions = cache / "versions-mac-arm64.json"

    def shot(name):
        return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(output / ("zig-" + name + ".png")))})\n'

    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(entry + wait("static-catalog"))
        deadline = time.monotonic() + 45
        while not versions.is_file() and time.monotonic() < deadline:
            time.sleep(.3)
        listing = json.loads(versions.read_text())
        target = next(v for v in listing if "-dev." not in v)
        dev = next(v for v in listing if "-dev." in v)
        package = "package-" + target
        install = action(package, "Install Zig-" + target)
        uninstall = action(package, "Uninstall Zig-" + target)
        folder = owner / "packages" / ("zig-" + target)
        binary = folder / "zig"
        receipt = folder / ".flyenv-install.json"
        key = "select-poc-" + target
        steps(install + wait("copy-package-" + dev) + shot("live-list") + press(package)
              + action(package, "Cancel Zig-" + target) + shot("downloading"))
        deadline = time.monotonic() + 240
        while not receipt.is_file() and time.monotonic() < deadline:
            time.sleep(.25)
        if not receipt.is_file():
            steps('throw Error(app.texts().join(" · "))')
        archive = cache / ("zig-" + target + ".tar.xz")
        with archive.open("rb") as f:
            checksum = hashlib.file_digest(f, "sha256").hexdigest()
        installed_receipt(receipt, binary, f"https://ziglang.org/download/{target}/zig-aarch64-macos-{target}.tar.xz")
        assert subprocess.check_output([binary, "version"], env=env, cwd=base, timeout=8, text=True).strip() == target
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
    print("Zig", target, checksum, "installed and removed offline; developer release", dev, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    output = parser.parse_args().screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-zig-static-") as temp:
        verify(Path(temp).resolve(), output)
