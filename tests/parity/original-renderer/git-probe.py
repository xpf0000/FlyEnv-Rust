"""Replay the pinned Git Vue window or the original macOS command checks."""

import argparse
import importlib.util
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

RESOURCES = Path(__file__).resolve().parent
PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"


def capture(original, output):
    spec = importlib.util.spec_from_file_location("composer_probe", RESOURCES / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    with TemporaryDirectory(prefix="flyenv-git-capture-") as staging:
        base = Path(staging)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "ruby-perl-adapters.mjs",
                     "bun-deno-profiles.mjs"):
            (base / name).symlink_to(RESOURCES / name)
        (base / "service-renderer.mjs").symlink_to(RESOURCES / "git-renderer.mjs")
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs", "boundaries.mjs"):
            (base / f"composer-{suffix}").symlink_to(RESOURCES / f"git-{suffix}")
        composer.RESOURCES = base
        composer.capture(original, output, capture_module="git")


def runtime(original):
    subprocess.run(["node", RESOURCES / "git-runtime.cjs", original, PIN], check=True, timeout=30)
    subprocess.run(["node", RESOURCES / "git-login-env.mjs", original], check=True, timeout=45)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=RESOURCES.parents[3] / "FlyEnv")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--screenshots-dir", type=Path)
    mode.add_argument("--runtime", action="store_true")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's Electron dependencies")
    original = args.original_checkout.resolve()
    if args.runtime:
        runtime(original)
    else:
        capture(original, args.screenshots_dir.resolve())
