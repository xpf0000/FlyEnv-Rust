"""Collect notices for the locked NSH release dependency graph."""
import json
from pathlib import Path
import shutil
import subprocess


ROOT = Path(__file__).resolve().parents[1]
FEATURES = "js,editor,highlight,term,svg"


def collect_notices(notices, runner, target):
    manifest = ROOT / ".nsh/rust" / runner / "Cargo.toml"
    features = FEATURES + ",net" if runner == "linux-app" else FEATURES
    options = ["--locked", "--manifest-path", manifest, "--no-default-features", "--features", features]
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", *options, "--format-version", "1", "--filter-platform", target], cwd=ROOT))
    tree = subprocess.check_output(
        ["cargo", "tree", *options, "--target", target, "--edges", "normal", "--prefix", "none",
         "--format", "{p}"], cwd=ROOT, text=True)
    packages = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
    notices.mkdir()
    shutil.copyfile(ROOT / "docs/LICENSE-FlyEnv.txt", notices / "FlyEnv.txt")
    index = []
    for pkg in sorted(metadata["packages"], key=lambda item: (item["name"], item["version"])):
        name, version = pkg["name"], pkg["version"]
        if (name, "v" + version) not in packages or not pkg["source"]:
            continue
        source = Path(pkg["manifest_path"]).parent
        files = [file for file in source.iterdir() if file.is_file() and
                 file.name.lower().startswith(("license", "licence", "copying", "copyright", "notice"))]
        if pkg.get("license_file"):
            declared = (source / pkg["license_file"]).resolve()
            if declared.is_file():
                files.append(declared)
        for folder in ("licenses", "LICENSES"):
            if (source / folder).is_dir():
                files.extend(file for file in (source / folder).rglob("*") if file.is_file())
        package_dir = notices / f"{name}-{version}"
        for item in sorted(set(files)):
            target_path = package_dir / (item.relative_to(source) if item.is_relative_to(source) else item.name)
            target_path.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(item, target_path)
        index.append(f"{name} {version} | {pkg['license'] or 'See license file'} | "
                     f"https://crates.io/crates/{name}/{version}")
    (notices / "Rust-dependencies.txt").write_text("\n".join(index) + "\n", encoding="utf-8")
