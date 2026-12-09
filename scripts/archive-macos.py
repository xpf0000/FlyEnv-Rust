"""Archive a signed NSH release with FlyEnv and Rust dependency notices."""
import argparse
import json
from pathlib import Path
import platform
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--dist", type=Path, default=root / "dist",
                    help="directory containing the packaged .app")
dist = parser.parse_args().dist.resolve()
app = dist / "FlyEnv Native PoC.app"
manifest = root / ".nsh/rust/macos-app/Cargo.toml"
features = "js,editor,highlight,term,svg"
host = next(line.split(": ", 1)[1] for line in subprocess.check_output(
    ["rustc", "-vV"], text=True).splitlines() if line.startswith("host: "))
output = dist / f"FlyEnv-Native-PoC-macOS-{platform.machine()}.zip"
subprocess.run(["codesign", "--verify", "--deep", "--strict", app], check=True)
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1", "--manifest-path", manifest,
     "--filter-platform", host], cwd=root))
tree = subprocess.check_output(
    ["cargo", "tree", "--locked", "--manifest-path", manifest, "--target", host,
     "--no-default-features", "--features", features, "--edges", "normal",
     "--prefix", "none", "--format", "{p}"], cwd=root, text=True)
packages = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
with tempfile.TemporaryDirectory(prefix="flyenv-release-notices-") as directory:
    stage = Path(directory)
    notices = stage / "Licenses"
    notices.mkdir()
    shutil.copyfile(root / "docs/LICENSE-FlyEnv.txt", notices / "FlyEnv.txt")
    index = []
    for pkg in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        name, version = pkg["name"], pkg["version"]
        if (name, "v" + version) not in packages or not pkg["source"]:
            continue
        source = Path(pkg["manifest_path"]).parent
        files = [f for f in source.iterdir() if f.is_file() and
                 f.name.lower().startswith(("license", "licence", "copying", "copyright", "notice"))]
        if pkg.get("license_file"):
            declared = (source / pkg["license_file"]).resolve()
            if declared.is_file():
                files.append(declared)
        for folder in ("licenses", "LICENSES"):
            if (source / folder).is_dir():
                files.extend(f for f in (source / folder).rglob("*") if f.is_file())
        package_dir = notices / f"{name}-{version}"
        for item in set(files):
            target = package_dir / (item.relative_to(source) if item.is_relative_to(source) else item.name)
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(item, target)
        index.append(f"{name} {version} | {pkg['license'] or 'See license file'} | "
                     f"https://crates.io/crates/{name}/{version}")
    (notices / "Rust-dependencies.txt").write_text("\n".join(index) + "\n")
    subprocess.run(["ditto", app, stage / app.name], check=True)
    subprocess.run(["ditto", "-c", "-k", "--norsrc", stage, output], check=True)
print(output)
