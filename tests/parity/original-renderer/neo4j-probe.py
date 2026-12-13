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
            (base / f"composer-{suffix}").symlink_to(HERE / f"neo4j-{suffix}")
        composer.RESOURCES = base
        output = args.screenshots_dir.resolve()
        composer.capture(args.original_checkout.resolve(), output, capture_module="neo4j")
        transcript = output / "neo4j-renderer.log"
        (output / "composer-renderer.log").rename(transcript)
        lines = transcript.read_text().splitlines(keepends=True)
        for name, prefix in (("layout.jsonl", "NEO4J_LAYOUT "), ("requests.jsonl", "NEO4J_REQUESTS ")):
            (output / name).write_text("".join(line.removeprefix(prefix) for line in lines if line.startswith(prefix)))


if __name__ == "__main__":
    main()
