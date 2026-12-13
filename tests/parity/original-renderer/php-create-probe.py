"""Capture original macOS PHP New Project with isolated shell and filesystem boundaries."""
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
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's Electron dependencies")
    spec = importlib.util.spec_from_file_location("composer_probe", HERE / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    output = args.screenshots_dir.resolve()
    # Reuse the pinned Composer renderer and its private Electron session. Only the
    # fixture's module entry, adapter and event recorder differ.
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-php-create-probe-") as staging:
        base = Path(staging)
        for name in ("host.cjs", "preload.cjs", "service-renderer.mjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "bun-deno-profiles.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(HERE / name)
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs", "boundaries.mjs"):
            (base / ("composer-" + suffix)).symlink_to(HERE / ("php-create-" + suffix))
        # Use the original XTerm with a controlled IPC boundary.
        config = (HERE / "vite.proof.mjs").read_text()
        alias = "alias: ["
        if config.count(alias) != 1:
            raise ValueError("Missing Vite aliases")
        (base / "vite.proof.mjs").write_text(config.replace(alias, alias + """
        {find: "@/util/XTerm", replacement: resolve("src/render/util/XTerm.ts")},
        {find: "@/util/IPC", replacement: installedAdapters},
        """, 1))
        composer.RESOURCES = base
        shots = base / "shots"
        composer.capture(args.original_checkout.resolve(), shots)
        output.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(shots / "composer-renderer.log", output / "php-create-renderer.log")
        for shot in shots.glob("original-*.png"):
            shutil.copyfile(shot, output / shot.name)
