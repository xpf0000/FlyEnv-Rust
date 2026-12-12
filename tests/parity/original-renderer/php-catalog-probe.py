"""Capture shared PHP and PHP-FPM sources using the pinned isolated Vue renderer on macOS."""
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
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-php-catalog-probe-") as staging:
        base = Path(staging)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "service-renderer.mjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "bun-deno-profiles.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(HERE / name)
        for suffix in ("page.mjs", "boundaries.mjs"):
            (base / ("composer-" + suffix)).symlink_to(HERE / ("php-service-" + suffix))
        (base / "composer-captures.cjs").symlink_to(HERE / "php-catalog-captures.cjs")
        # Compose only the in-memory adapters. The Vue sources and event handlers are unchanged.
        adapter = (HERE / "php-service-adapters.mjs").read_text()
        assert adapter.count("export function I18nT(key)") == 1
        adapter = adapter.replace("export function I18nT(key)", "function serviceText(key)")
        assert adapter.count("export default {") == 1
        adapter = adapter.replace("export default {", "const serviceBoundary = {")
        (base / "composer-adapters.mjs").write_text(adapter + "\n" + (HERE / "php-catalog-rows.mjs").read_text())
        composer.RESOURCES = base
        shots = base / "shots"
        composer.capture(args.original_checkout.resolve(), shots)
        output.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(shots / "composer-renderer.log", output / "php-catalog-renderer.log")
        for shot in shots.glob("original-*.png"):
            shutil.copyfile(shot, output / shot.name)
