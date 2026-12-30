"""Collect notices for the locked NSH release dependency graph."""
import json
from pathlib import Path
import shutil
import subprocess


ROOT = Path(__file__).resolve().parents[1]
WORKER_MANIFEST = ROOT / "crates/plugin-worker/Cargo.toml"
FEATURES = "js,editor,highlight,term,svg"


def dependencies(manifest, target, features=None):
    options = ["--locked", "--manifest-path", manifest]
    if features:
        options.extend(["--no-default-features", "--features", features])
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", *options, "--format-version", "1", "--filter-platform", target], cwd=ROOT))
    tree = subprocess.check_output(
        ["cargo", "tree", *options, "--target", target, "--edges", "normal", "--prefix", "none",
         "--format", "{p}"], cwd=ROOT, text=True)
    packages = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
    return {(pkg["name"], pkg["version"]): pkg for pkg in metadata["packages"]
            if pkg["source"] and (pkg["name"], "v" + pkg["version"]) in packages}


def collect_notices(notices, runner, target, *, include_worker=False):
    manifest = ROOT / ".nsh/rust" / runner / "Cargo.toml"
    features = FEATURES + ",net" if runner == "linux-app" else FEATURES
    if runner == "macos-app":
        # Include the math renderer and crypto used by the packaged NSH app.
        features = "js,editor,highlight,math,term,crypto,svg"
    packages = dependencies(manifest, target, features)
    worker = dependencies(WORKER_MANIFEST, target) if include_worker else {}
    for key, package in worker.items():
        if key in packages and packages[key]["source"] != package["source"]:
            raise ValueError(f"Distinct sources for Rust package {key}")
        packages[key] = package
    notices.mkdir()
    shutil.copyfile(ROOT / "docs/LICENSE-FlyEnv.txt", notices / "FlyEnv.txt")
    mime_sources = ROOT / "crates/modules/tools/src/mime"
    shutil.copyfile(mime_sources / "mime-types.LICENSE", notices / "mime-types-3.0.2.txt")
    shutil.copyfile(mime_sources / "mime-db.LICENSE", notices / "mime-db-1.54.0.txt")
    index = {}
    for (name, version), pkg in sorted(packages.items()):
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
        index[name, version] = (f"{name} {version} | {pkg['license'] or 'See license file'} | "
                                f"https://crates.io/crates/{name}/{version}")
    (notices / "Rust-dependencies.txt").write_text("\n".join(index.values()) + "\n", encoding="utf-8")
    if include_worker:
        if not worker:
            raise ValueError("Native worker dependency graph is empty")
        (notices / "Rust-plugin-worker-dependencies.txt").write_text(
            "\n".join(index[key] for key in sorted(worker)) + "\n", encoding="utf-8")
