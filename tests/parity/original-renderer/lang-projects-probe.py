"""Capture original macOS Node, Python and Go Projects with isolated in-memory state."""
import argparse
import importlib.util
from pathlib import Path
import shutil
import sys
import tempfile

HERE = Path(__file__).resolve().parent

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=HERE.parents[3] / "FlyEnv")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--files-only", action="store_true", help="Replay the configuration and log drawers")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's Electron dependencies")
    spec = importlib.util.spec_from_file_location("composer_probe", HERE / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    output = args.screenshots_dir.resolve()
    # Reuse the pinned Composer renderer and its private Electron session. Only the
    # fixture's module entry, adapter and event recorder differ.
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-lang-projects-probe-") as staging:
        base = Path(staging)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "service-renderer.mjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "bun-deno-profiles.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(HERE / name)
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs", "boundaries.mjs"):
            (base / ("composer-" + suffix)).symlink_to(HERE / ("lang-projects-" + suffix))
        composer.RESOURCES = base
        shots = base / "shots"
        composer.capture(args.original_checkout.resolve(), shots, capture_mode="files" if args.files_only else None)
        output.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(shots / "composer-renderer.log", output / "lang-projects-renderer.log")
        for shot in shots.glob("original-*.png"):
            shutil.copyfile(shot, output / shot.name)
