"""Capture original macOS NodeJS version managers with isolated shell and filesystem boundaries."""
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
    parser.add_argument("--probe-resources", type=Path, default=HERE)
    args = parser.parse_args()
    common = args.probe_resources.resolve()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's Electron dependencies")
    spec = importlib.util.spec_from_file_location("composer_probe", common / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    # Keep the APFS clone and generated files in the caller's temporary tree.
    class PrivateTemp:
        @staticmethod
        def TemporaryDirectory(*, dir, prefix):
            return tempfile.TemporaryDirectory(dir=output, prefix=prefix)
    composer.tempfile = PrivateTemp
    # Reuse the pinned Composer renderer and its private Electron session. Only the
    # fixture's module entry, adapter and event recorder differ.
    with tempfile.TemporaryDirectory(dir=output, prefix="flyenv-node-versions-probe-") as staging:
        base = Path(staging)
        for name in ("host.cjs", "preload.cjs", "service-renderer.mjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "bun-deno-profiles.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(common / name)
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs", "boundaries.mjs"):
            (base / ("composer-" + suffix)).symlink_to(HERE / ("node-versions-" + suffix))
        # Use the original XTerm with a controlled IPC boundary.
        config = (common / "vite.proof.mjs").read_text()
        alias = "alias: ["
        if config.count(alias) != 1:
            raise ValueError("Missing Vite aliases")
        (base / "vite.proof.mjs").write_text(config.replace(alias, alias + """
        {find: "@/util/XTerm", replacement: resolve("src/render/util/XTerm.ts")},
        {find: "@/util/IPC", replacement: installedAdapters},
        {find: "@/components/ServiceManager/EXT/store", replacement: installedAdapters},
        """, 1))
        composer.RESOURCES = base
        shots = base / "shots"
        composer.capture(args.original_checkout.resolve(), shots)
        shutil.copyfile(shots / "composer-renderer.log", output / "node-versions-renderer.log")
        for shot in shots.glob("original-*.png"):
            shutil.copyfile(shot, output / shot.name)
