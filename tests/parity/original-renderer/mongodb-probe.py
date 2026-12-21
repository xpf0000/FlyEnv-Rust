"""Capture the pinned MongoDB Vue pages with the existing isolated Electron host."""
import argparse
import importlib.util
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=Path("../FlyEnv"))
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's Electron dependencies")
    resources = HERE
    spec = importlib.util.spec_from_file_location("composer_probe", resources / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-mongodb-capture-") as staging:
        base = Path(staging)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(resources / name)
        (base / "service-renderer.mjs").symlink_to(resources / "service-renderer.mjs")
        import json
        import subprocess
        rows = []
        for name, version in (("mongodb-community", "8.2.9"), ("mongodb-community@7.0", "7.0.34")):
            root = (Path("/opt/homebrew/opt") / name).resolve(strict=True)
            binary = root / "bin/mongod"
            assert subprocess.check_output([binary, "--version"], text=True).splitlines()[0] == "db version v" + version
            rows.append(dict(path=str(root), bin=str(binary), typeFlag="mongodb", version=version, enable=True))
        template = subprocess.check_output(["git", "-C", args.original_checkout, "show",
            composer.PIN + ":static/tmpl/macOS/mongodb.conf"], text=True)
        snapshot = dict(module="mongodb", rows=rows, path=[], template=template,
                        brew=[dict(name="mongodb-community@7.0", version="7.0.34", installed=True)],
                        port=[dict(name="mongodb", version="6.0.7", installed=False)])
        (base / "bun-deno-profiles.mjs").write_text("export default " + json.dumps(snapshot))
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs", "boundaries.mjs"):
            fixture = f"mongodb-{suffix}"
            (base / f"composer-{suffix}").symlink_to(HERE / fixture)
        composer.RESOURCES = base
        output = args.screenshots_dir.resolve()
        composer.capture(args.original_checkout.resolve(), output, capture_module="mongodb")
        transcript = output / "mongodb-renderer.log"
        (output / "composer-renderer.log").rename(transcript)
if __name__ == "__main__":
    main()
