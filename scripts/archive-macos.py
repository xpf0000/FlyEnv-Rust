"""Archive a signed NSH release and its native plugin worker."""
import argparse
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tempfile

from release_notices import ROOT, WORKER_MANIFEST, collect_notices


APP = "FlyEnv Native PoC.app"
WORKER = "flyenv-plugin-worker"


def build_worker():
    # Use Cargo's artifact path even when the workspace has a custom target directory.
    output = subprocess.check_output([
        "cargo", "build", "--locked", "--release", "--manifest-path", WORKER_MANIFEST,
        "--bin", WORKER, "--message-format=json-render-diagnostics",
    ], cwd=ROOT, text=True)
    for event in map(json.loads, output.splitlines()):
        if (event["reason"] == "compiler-artifact" and event["target"]["name"] == WORKER
                and event.get("executable")):
            return Path(event["executable"])
    raise RuntimeError("Cargo did not report the native plugin worker executable")


def build_site_helper(directory):
    binary = directory / "flyenv-helper"
    subprocess.run(["go", "build", "-mod=readonly", "-trimpath", "-o", binary, "."],
                   cwd=ROOT / "helper-go", check=True,
                   env={**os.environ, "CGO_ENABLED": "1", "GOOS": "darwin",
                        "GOARCH": {"arm64": "arm64", "x86_64": "amd64"}[platform.machine()]})
    subprocess.run(["codesign", "--force", "--sign", "-", "--identifier",
                    "flyenv-helper", binary], check=True)
    verify(binary)
    return binary


def verify(path):
    subprocess.run(["codesign", "--verify", "--deep", "--strict", path], check=True)


def verify_input(app):
    verify(app)
    info = subprocess.check_output(
        ["codesign", "-dv", "--verbose=4", app], stderr=subprocess.STDOUT, text=True)
    if "Signature=adhoc" not in info.splitlines():
        raise ValueError("This local archive workflow only supports ad hoc NSH signatures")


def embed_worker(bundle, worker):
    helpers = bundle / "Contents/Helpers"
    if helpers.parent.is_symlink() or helpers.is_symlink():
        raise ValueError("The NSH bundle must use a local Helpers directory")
    helpers.mkdir(exist_ok=True)
    binary = helpers / WORKER
    if binary.exists() or binary.is_symlink():
        raise ValueError("The plugin worker is already present in the NSH input")
    if worker.is_symlink() or not worker.is_file() or not worker.stat().st_mode & 0o111:
        raise ValueError("Expected an executable worker from the locked workspace")
    architectures = subprocess.check_output(["lipo", "-archs", worker], text=True).split()
    if platform.machine() not in architectures:
        raise ValueError("The plugin worker must support the native CPU architecture")
    shutil.copyfile(worker, binary)
    binary.chmod(0o755)
    # Sign nested code first. Re-seal only the staging copy of the NSH app.
    subprocess.run(["codesign", "--force", "--sign", "-", "--identifier",
                    "com.flyenv.native.poc.plugin-worker", binary], check=True)
    subprocess.run(["codesign", "--force", "--sign", "-",
                    "--preserve-metadata=identifier,entitlements,flags,runtime", bundle], check=True)
    verify(binary)
    verify(bundle)


def archive(dist, worker=None, site_helper=None):
    app = dist / APP
    verify_input(app)
    if worker is None:
        worker = build_worker()
    host = next(line.split(": ", 1)[1] for line in subprocess.check_output(
        ["rustc", "-vV"], text=True).splitlines() if line.startswith("host: "))
    output = dist / f"FlyEnv-Native-PoC-macOS-{platform.machine()}.zip"
    # A failed signature, notice collection or zip must leave the last archive intact.
    with tempfile.TemporaryDirectory(prefix=".flyenv-release-", dir=dist) as directory:
        stage = Path(directory) / "stage"
        stage.mkdir()
        bundle = stage / APP
        subprocess.run(["ditto", app, bundle], check=True)
        if site_helper is None:
            site_helper = build_site_helper(stage.parent)
        verify(site_helper)
        destination = bundle / "Contents/Resources/helper/flyenv-helper"
        if (destination.parent.parent.is_symlink() or destination.parent.is_symlink()
                or destination.exists() or destination.is_symlink() or site_helper.is_symlink()):
            raise ValueError("Unexpected site helper path")
        destination.parent.mkdir(exist_ok=True, parents=True)
        shutil.copy2(site_helper, destination)
        verify(destination)
        info = bundle / "Contents/Info.plist"
        if info.is_symlink() or not info.is_file():
            raise ValueError("Expected a local application property list")
        subprocess.run(["plutil", "-replace", "FlyEnvHelperProtocolVersion",
                        "-integer", "51", info], check=True)
        embed_worker(bundle, worker)
        collect_notices(stage / "Licenses", "macos-app", host, include_worker=True)
        shutil.copyfile(ROOT / "helper-go/LICENSE", stage / "Licenses/FlyEnv-Helper.txt")
        shutil.copyfile(ROOT / "helper-go/x-sys.LICENSE", stage / "Licenses/Go-x-sys.txt")
        migration = stage / "Migration Tools" / "llama.cpp"
        migration.mkdir(parents=True)
        for name in ("README.md", "Version Notes.md", "export.py", "Export.cjs"):
            shutil.copyfile(ROOT / "scripts" / "legacy-llama" / name, migration / name)
        zipped = stage.parent / output.name
        subprocess.run(["ditto", "-c", "-k", "--norsrc", stage, zipped], check=True)
        zipped.replace(output)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dist", type=Path, default=ROOT / "dist",
                        help="directory containing the packaged .app")
    parser.add_argument("--site-helper", type=Path, help="pre-signed build of helper-go (default builds local sources)")
    args = parser.parse_args()
    dist = args.dist.resolve()
    if not (dist / APP).is_dir():
        parser.error("Run nsh package --target macos first")
    print(archive(dist, site_helper=args.site_helper))


if __name__ == "__main__":
    main()
