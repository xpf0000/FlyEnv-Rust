"""Exercise the real macOS archive on private copies, without building or launching NSH."""
import argparse
import hashlib
import json
from pathlib import Path
import plistlib
import runpy
import stat
import subprocess
import sys
import tempfile


release = runpy.run_path(str(Path(__file__).with_name("archive-macos.py")))
APP = release["APP"]
HELPER = Path("Contents/Helpers") / release["WORKER"]


def runtime_info(binary, private):
    root = private.resolve() / "plugin-data" / "ai-memory"
    root.mkdir(parents=True, mode=0o700)
    requests = [
        {"id": 1, "method": "initialize", "args": {
            "pluginId": "ai-memory", "moduleId": "ai-memory", "dataRoot": str(root),
            "installGeneration": "test", "workerGeneration": "archive-probe"}},
        {"id": 2, "method": "runtimeInfo", "args": []},
        {"id": 3, "method": "close", "args": None},
    ]
    data = "".join(json.dumps(item) + "\n" for item in requests)
    output = subprocess.check_output([binary], cwd=private, env={}, text=True, input=data, timeout=15)
    assert list(map(json.loads, output.splitlines())) == [
        {"id": 1, "result": True},
        {"id": 2, "result": {"outcome": "success", "data": {"dataRoot": str(root)}}},
        {"id": 3, "result": True},
    ]


def test_archive(app, worker):
    with tempfile.TemporaryDirectory(prefix="flyenv-private-archive-") as directory:
        private = Path(directory)
        source = private / APP
        subprocess.run(["ditto", app, source], check=True)
        output = release["archive"](private, worker)
        release["verify"](source)
        assert not (source / HELPER).exists()
        unpacked = private / "unpacked"
        subprocess.run(["ditto", "-x", "-k", output, unpacked], check=True)
        binary = unpacked / APP / HELPER
        release["verify_input"](unpacked / APP)
        release["verify"](binary)
        site = Path("Contents/Resources/helper/flyenv-helper")
        assert not (source / site).exists()
        nested = unpacked / APP / site
        release["verify_site_helper"](nested)
        assert stat.S_IMODE(nested.stat().st_mode) == 0o755
        assert "com.apple.quarantine" not in subprocess.check_output(["xattr", nested], text=True).splitlines()
        assert subprocess.check_output(["plutil", "-extract", "FlyEnvHelperProtocolVersion",
            "raw", unpacked / APP / "Contents/Info.plist"], text=True).strip() == "51"
        prompt = Path("Contents/Helpers/FlyEnv.app")
        assert not (source / prompt).exists()
        inside = unpacked / APP / prompt
        assert inside.is_dir() and not inside.is_symlink()
        release["verify"](inside)
        release["verify_native"](inside / "Contents/MacOS/applet", "Helper prompt")
        properties = plistlib.loads((inside / "Contents/Info.plist").read_bytes())
        assert properties["CFBundleName"] == "FlyEnv Password Prompt"
        assert properties["CFBundleIdentifier"] == "com.flyenv.native.poc.helper-prompt"
        assert properties["FlyEnvHelperAuthorization"] == "production"
        assert properties["LSUIElement"] is True
        icon = inside / "Contents/Resources" / properties["CFBundleIconFile"]
        assert icon.read_bytes() == (release["ROOT"] / "crates/platform/src/elevation/prompt/Icon.icns").read_bytes()
        runtime_info(binary, private)
        licenses = unpacked / "Licenses"
        graph = (licenses / "Rust-dependencies.txt").read_text().splitlines()
        subset = (licenses / "Rust-plugin-worker-dependencies.txt").read_text().splitlines()
        assert len(graph) == len(set(graph)) and set(subset) <= set(graph)
        assert {"rustix", "unicode-normalization", "serde_json", "uuid"} <= {
            line.split()[0] for line in subset}
        assert any(licenses.glob("rustix-*/LICENSE*"))
        for name, version in (("mime-types", "3.0.2"), ("mime-db", "1.54.0")):
            notice = release["ROOT"] / "crates/modules/tools/src/mime" / (name + ".LICENSE")
            assert (licenses / f"{name}-{version}.txt").read_bytes() == notice.read_bytes()
        migration = unpacked / "Migration Tools" / "llama.cpp"
        for name in ("README.md", "Version Notes.md", "export.py", "Export.cjs"):
            assert (migration / name).read_bytes() == (
                release["ROOT"] / "scripts" / "legacy-llama" / name).read_bytes()
        help_text = subprocess.check_output([sys.executable, migration / "export.py", "--help"], text=True)
        assert "--version-notes" in help_text
        digest = hashlib.sha256(output.read_bytes()).digest()
        linked = private / "worker-link"
        linked.symlink_to(worker)
        try:
            release["archive"](private, linked)
        except ValueError as error:
            assert "executable worker" in str(error)
        else:
            raise AssertionError("a symlink was accepted as a release helper")
        assert hashlib.sha256(output.read_bytes()).digest() == digest
        assert not list(private.glob(".flyenv-release-*"))
        print(f"Signed helper and bundle verified after extraction, runtimeInfo passed. "
              f"{len(subset)} worker dependencies among {len(graph)} packages. "
              "Invalid helper rejected and prior archive preserved.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--app", required=True, type=Path, help="ad hoc signed NSH input")
    parser.add_argument("--worker", required=True, type=Path, help="locally built native worker")
    args = parser.parse_args()
    test_archive(args.app.resolve(), args.worker.resolve())
