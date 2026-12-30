"""Verify Auto Hide, both status-item styles and automatic checks in a private macOS app."""
import argparse
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import platform
import plistlib
import shutil
import subprocess
import tempfile
import threading
import time
import zipfile

from packaged_window import await_result, launch_packaged


class Feed(BaseHTTPRequestHandler):
    def do_GET(self):
        self.server.requests.append(self.path)
        data = self.server.responses.get(self.path)
        if data is None:
            self.send_error(503)
            return
        self.send_response(200)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *args):
        pass


def release(root, config, key, version, arch):
    # The NSH command needs an entry and an archive. Only serve its metadata.
    entry = root / (version + "-" + arch)
    entry.mkdir()
    (entry / "App.tsx").write_text("export {}")
    (entry / "nsh.json").write_text(json.dumps({**config, "version": version}))
    archive = entry / f"FlyEnvNativePoC-{version}-macos-{arch}.zip"
    with zipfile.ZipFile(archive, "w") as file:
        file.writestr("fixture.txt", "No update archive will be served")
    subprocess.run(["nsh", "update-manifest", "--entry", entry, "--key", key.with_suffix(".secret"),
                    "--out", entry, archive], cwd=root, check=True, stdout=subprocess.DEVNULL)
    result = {"/" + name: (entry / name).read_bytes() for name in ("latest.json", "latest.json.sig")}
    manifest = json.loads(result["/latest.json"])
    assert manifest["id"] == config["id"] and manifest["version"] == version
    assert set(manifest["platforms"]) == {"macos-" + arch}
    return result


def verify(app, root, server):
    info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
    assert info["CFBundleIdentifier"] == "com.flyenv.native.poc"
    # The tray launches exercise the original, unconfigured bundle. A
    # regression in opt-out must never reach a real feed during this test.
    source = Path("Contents/Resources/nsh/assets/nsh-updater.json")
    assert not (app / source).exists(), "Use the local test build without a release feed"
    copy = root / "Private Test.app"
    shutil.copytree(app, copy, symlinks=True, copy_function=shutil.copy)
    subprocess.run(["/usr/bin/codesign", "--verify", "--strict", "--deep", copy], check=True)
    program = copy / "Contents/MacOS" / info["CFBundleExecutable"]
    assert program.resolve() == program and program.parent == copy / "Contents/MacOS"
    helper = root / "controls"
    subprocess.run(["/usr/bin/swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", helper],
                   check=True)
    inventory = Path(__file__).resolve().parents[2] / "docs/v1/INVENTORY.json"
    hidden = {e["id"].removeprefix("module."): False for e in json.loads(inventory.read_bytes())["entries"]
              if e["id"].startswith("module.")}
    assert "startup-group" in hidden and "nginx" in hidden

    @contextmanager
    def launch(name, *, group_count=None, **changes):
        base = root / name
        home = base / "data"
        for path in [home, base / "user", base / "legacy"]:
            path.mkdir(parents=True, exist_ok=group_count is not None)
        modules = {**hidden, "startup-group": group_count is not None}
        (home / "module-visibility.json").write_text(json.dumps({"onboardingVersion": 1, "showItem": modules}))
        group_file = home / "startup-group/flyenv-startup-groups.json"
        if group_count:
            # Seed only the directory the app initialized on the first run.
            assert group_file.is_file() and group_file.resolve() == group_file
            groups = [{"id": f"fixture-{n}", "name": f"General Test {n:02}", "createdAt": n, "updatedAt": n,
                       "items": []} for n in range(1, group_count + 1)]
            group_file.write_text(json.dumps({"groups": groups}))
        prefs = {"locale": "en", "theme": "light", "accent": "#409eff", **changes}
        settings = home / "settings.json"
        original = json.dumps(prefs).encode()
        settings.write_bytes(original)
        with launch_packaged(program, base, home) as child:
            actual = subprocess.check_output(["/bin/ps", "-p", str(child.pid), "-o", "comm="], text=True)
            assert Path(actual.strip()).resolve() == program

            def drive(action, control):
                assert child.poll() is None
                subprocess.run([helper, str(child.pid), info["CFBundleIdentifier"], action, control],
                               check=True, timeout=20)

            yield drive
            assert child.poll() is None and settings.read_bytes() == original
            if group_count is not None:
                assert len(json.loads(group_file.read_bytes())["groups"]) == group_count

    # Start with the unaltered bundle, in new data directories with no services.
    with launch("groups", group_count=0, autoHide=False, autoCheck=False) as drive:
        drive("general-state", "visible")
    for count in (14, 17):
        with launch("groups", group_count=count, autoHide=True, trayStyle="classic", autoCheck=False) as drive:
            drive("general-state", "hidden")
            drive("general-overflow", str(count))
    with launch("classic", autoHide=True, trayStyle="classic", locale="zh-CN", autoCheck=False) as drive:
        drive("general-state", "hidden")
        drive("choose-classic-tray-command", "显示主界面")
        drive("general-state", "visible")
    for command, target in [("dismiss", "hidden"), ("show", "visible"), ("exit", "sheet")]:
        with launch("modern-" + command, autoHide=True, trayStyle="modern", autoCheck=False) as drive:
            drive("general-state", "hidden")
            drive("general-modern", command)
            time.sleep(0.7)  # Allow a possible exit confirmation sheet to appear.
            drive("general-state", target)
            if target == "sheet":
                drive("general-cancel", "sheet")
                drive("general-state", "visible")
    print("PASS normal startup, Classic Show, Modern dismissal, Show and Exit with cancellation", flush=True)

    # Only the disposable copy receives the test feed. The UI bundle stays unchanged.
    key = root / "fixture"
    subprocess.run(["nsh", "keygen", key], check=True, cwd=root, capture_output=True)
    version = info["CFBundleShortVersionString"]
    newer = str(int(version.split(".")[0]) + 1) + ".0.0"
    arch = {"arm64": "aarch64", "x86_64": "x86_64"}[platform.machine()]
    other = "x86_64" if arch == "aarch64" else "aarch64"
    feed = {"url": f"http://127.0.0.1:{server.server_port}/latest.json",
            "publicKey": key.with_suffix(".pub").read_text().strip()}
    config = {"id": info["CFBundleIdentifier"], "version": version,
              "name": info["CFBundleName"], "updater": feed}
    update = release(root, config, key, newer, arch)
    current = release(root, config, key, version, arch)
    older = release(root, config, key, "0.0.0", arch)
    incompatible = release(root, config, key, newer, other)
    key.with_suffix(".secret").unlink()
    asset = copy / source
    assert asset.resolve() == asset and not asset.is_symlink()
    asset.write_text(json.dumps({"id": config["id"], "version": version, **feed}))
    subprocess.run(["/usr/bin/codesign", "--force", "--sign", "-", copy], check=True)
    subprocess.run(["/usr/bin/codesign", "--verify", "--strict", "--deep", copy], check=True)
    bundle = Path("Contents/Resources/nsh/bundle.nshc")
    assert (app / bundle).read_bytes() == (copy / bundle).read_bytes()

    def check(name, responses, prompt=False, **preferences):
        server.responses, server.requests = responses, []
        expected = [] if preferences.get("autoCheck") is False else ["/latest.json"]
        if expected and responses:
            expected.append("/latest.json.sig")
        with launch(name, **preferences) as drive:
            if expected:
                await_result(lambda: len(server.requests) >= len(expected), f"Feed was not read for {name}")
            if prompt:
                drive("general-state", "sheet")
                drive("general-cancel", "sheet")
            drive("general-state", "visible")
            time.sleep(0.6)
            drive("general-state", "visible")
        assert server.requests == expected, (name, expected, server.requests)
        print("PASS", name, server.requests, "prompt", prompt, flush=True)

    check("default", update, prompt=True)
    check("enabled", update, prompt=True, autoCheck=True, locale="zh-CN")
    check("disabled", update, autoCheck=False)
    check("current", current, autoCheck=True)
    check("older", older, autoCheck=True)
    check("other-architecture", incompatible, autoCheck=True)
    check("unavailable", {}, autoCheck=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--app", type=Path, required=True)
    bundle = parser.parse_args().app.resolve(strict=True)
    subprocess.run(["/usr/bin/codesign", "--verify", "--strict", "--deep", bundle], check=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-release-general-", dir="/tmp") as directory:
        with ThreadingHTTPServer(("127.0.0.1", 0), Feed) as host:
            host.responses, host.requests = {}, []
            thread = threading.Thread(target=host.serve_forever, daemon=True)
            thread.start()
            try:
                verify(bundle, Path(directory).resolve(), host)
            finally:
                host.shutdown()
                thread.join()
    subprocess.run(["/usr/bin/codesign", "--verify", "--strict", "--deep", bundle], check=True)
