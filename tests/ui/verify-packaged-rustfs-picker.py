"""Verify the real NSOpenPanel RustFS directory choice in a private packaged macOS instance."""
import argparse
from hashlib import file_digest
import json
from pathlib import Path
import plistlib
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from urllib.parse import quote
import zipfile


ROOT = Path(__file__).resolve().parents[2]
from node_window import show_node_navigation
from packaged_window import await_result, launch_workspace_app

BUNDLE_ID = "com.flyenv.native.poc"
STABLE = "1.0.7"
SHA256 = "4b8c7cf06c9b1c640bf48efdb92f0ab6857cac2836f591f3642c81d2d2f0813f"


def prepare(base, archive):
    home = base / "app"
    module = home / "rustfs"
    module.mkdir(parents=True)
    (module / "initialized").touch()
    for folder in (base / "user", base / "legacy"):
        folder.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    modes = json.loads(visibility.read_text())
    modes["showItem"] = {key: False for key in modes["showItem"]}
    modes["showItem"]["rustfs"] = True
    visibility.write_text(json.dumps(modes))
    (home / "settings.json").write_text('{"locale":"en","theme":"light","accent":"#409eff"}')

    # Exact canonical paths, same official version, separate discovery rows.
    binaries = []
    for location in ("Install A", "Install B"):
        folder = base / location
        folder.mkdir()
        binaries.append(folder / "rustfs")
    first, second = binaries
    with zipfile.ZipFile(archive) as package, package.open("rustfs") as source, first.open("xb") as target:
        shutil.copyfileobj(source, target)
    first.chmod(0o700)
    subprocess.run(["/bin/cp", "-c", first, second], check=True)
    assert first.stat().st_ino != second.stat().st_ino
    (module / "preferences.json").write_text(json.dumps({
        "selected": str(first), "dirs": [str(first.parent), str(second.parent)], "notes": {},
    }))
    return module, first, second


def verify(program, archive, base, helper_source):
    module, first, second = prepare(base, archive)
    helper = base / "rustfs-packaged-controls"
    subprocess.run(["/usr/bin/swiftc", helper_source, "-o", helper], check=True, timeout=120)
    destinations = (
        base / "FlyEnv-Positive-RustFS A ' 卷",
        base / "FlyEnv-Positive-RustFS B ' 卷",
    )
    for folder in destinations:
        folder.mkdir()
        (folder / "keep.txt").write_text(f"Private fixture {folder.name}")
    store = module / "storage.json"
    default = module / "data"

    def drive(pid, action, name):
        subprocess.run([helper, str(pid), BUNDLE_ID, action, str(name)], check=True, timeout=18)

    def select(pid, binary, path):
        row = "select-" + quote(str(binary), safe="")
        drive(pid, "press", row)
        drive(pid, "selected", row)
        drive(pid, "enabled", "rustfs-edit-dir")
        drive(pid, "wait-label", path)

    def pinned(path):
        stat = path.stat()
        return dict(path=str(path), dev=stat.st_dev, inode=stat.st_ino)

    def choose(pid, directory, expected):
        drive(pid, "press", "rustfs-edit-dir")
        drive(pid, "choose-private-folder", directory)
        drive(pid, "enabled", "rustfs-edit-dir")
        drive(pid, "wait-label", directory)
        await_result(lambda: store.is_file() and json.loads(store.read_text()) == expected,
                     "The picker did not persist the expected canonical path for the captured binary")

    def cancel(pid, expected_path):
        previous = store.read_bytes() if store.is_file() else None
        drive(pid, "press", "rustfs-edit-dir")
        drive(pid, "cancel-folder-panel", "Cancel")
        drive(pid, "enabled", "rustfs-edit-dir")
        drive(pid, "wait-label", expected_path)
        current = store.read_bytes() if store.is_file() else None
        assert current == previous, "Cancelling the real folder chooser changed RustFS storage settings"

    with launch_workspace_app(helper, program, base) as pid:
        drive(pid, "press", "nav-rustfs")
        drive(pid, "press", "tab-service")
        select(pid, first, default)
        cancel(pid, default)
        expected = {str(first): pinned(destinations[0])}
        choose(pid, destinations[0], expected)
        cancel(pid, destinations[0])
        select(pid, second, default)
        expected[str(second)] = pinned(destinations[1])
        choose(pid, destinations[1], expected)
        select(pid, first, destinations[0])
        print(f"Private app PID {pid}: actual native choose, two Cancel actions and distinct same-version folders.",
              flush=True)
    with launch_workspace_app(helper, program, base) as pid:
        drive(pid, "press", "nav-rustfs")
        drive(pid, "press", "tab-service")
        select(pid, second, destinations[1])
        select(pid, first, destinations[0])
        cancel(pid, destinations[0])
        print(f"Private app PID {pid}: both selections survived reopening; native Cancel preserved their bytes.",
              flush=True)
    assert json.loads(store.read_text()) == expected
    assert not default.exists(), "Opening the chooser should not create a data volume"
    for folder in destinations:
        assert list(folder.iterdir()) == [folder / "keep.txt"]
        assert (folder / "keep.txt").read_text() == f"Private fixture {folder.name}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--app", required=True, type=Path, help="Locally built, signed .app with RustFS")
    parser.add_argument("--archive", required=True, type=Path, help=f"Official rustfs-{STABLE}.zip (arm64)")
    parser.add_argument("--helper-source", default=ROOT / "tests/ui/packaged-application.swift", type=Path)
    options = parser.parse_args()
    if sys.platform != "darwin" or subprocess.check_output(["/usr/bin/uname", "-m"], text=True).strip() != "arm64":
        parser.error("The AppKit chooser verification requires macOS arm64.")
    bundle = options.app.resolve(strict=True)
    app = plistlib.loads((bundle / "Contents/Info.plist").read_bytes())
    if app.get("CFBundleIdentifier") != BUNDLE_ID:
        parser.error("Use the private locally built FlyEnv candidate.")
    subprocess.run(["/usr/bin/codesign", "--verify", "--deep", "--strict", bundle], check=True, timeout=20)
    program = bundle / "Contents/MacOS" / app["CFBundleExecutable"]
    archive = options.archive.resolve(strict=True)
    with archive.open("rb") as source:
        assert file_digest(source, "sha256").hexdigest() == SHA256, "Unexpected official RustFS archive SHA-256"
    with TemporaryDirectory(prefix="flyenv-release-rustfs-", dir="/tmp") as directory:
        verify(program, archive, Path(directory).resolve(), options.helper_source.resolve(strict=True))


if __name__ == "__main__":
    main()
