"""Capture the pinned Neo4j Vue pages with the existing isolated Electron host."""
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
    parser.add_argument("--service-widths", action="store_true", help="Capture the stopped table at 800, 959, 960 and 1440 pt")
    parser.add_argument("--static-dimensions", action="store_true",
                        help="Measure the original Static table at supported narrow widths")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's Electron dependencies")
    resources = HERE
    spec = importlib.util.spec_from_file_location("composer_probe", resources / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-neo4j-capture-") as staging:
        base = Path(staging)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(resources / name)
        (base / "service-renderer.mjs").symlink_to(resources / "service-renderer.mjs")
        (base / "bun-deno-profiles.mjs").write_text(
            'export default { module: "neo4j", rows: [], path: [], brew: [], port: [] }\n'
        )
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs", "boundaries.mjs"):
            fixture = "static-dimensions.cjs" if args.static_dimensions and suffix == "captures.cjs" else f"neo4j-{suffix}"
            (base / f"composer-{suffix}").symlink_to(HERE / fixture)
        composer.RESOURCES = base
        output = args.screenshots_dir.resolve()
        composer.capture(args.original_checkout.resolve(), output, capture_module="neo4j",
                         capture_mode="service-widths" if args.service_widths else None)
        transcript = output / "neo4j-renderer.log"
        (output / "composer-renderer.log").rename(transcript)
        lines = transcript.read_text().splitlines(keepends=True)
        reports = (("layout.jsonl", "STATIC_DIM "),) if args.static_dimensions else (
            ("layout.jsonl", "NEO4J_LAYOUT "), ("requests.jsonl", "NEO4J_REQUESTS ")
        )
        for name, prefix in reports:
            (output / name).write_text("".join(line.removeprefix(prefix) for line in lines if line.startswith(prefix)))


if __name__ == "__main__":
    main()
