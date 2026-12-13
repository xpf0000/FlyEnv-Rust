"""Capture the pinned ClickHouse Vue pages in an isolated, local macOS Electron session."""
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
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-clickhouse-capture-") as staging:
        base = Path(staging)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "service-renderer.mjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(resources / name)
        (base / "bun-deno-profiles.mjs").write_text(
            'export default { module: "clickhouse", rows: [], path: [], brew: [], port: [] }\n'
        )
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs", "boundaries.mjs"):
            (base / f"composer-{suffix}").symlink_to(HERE / f"clickhouse-{suffix}")
        composer.RESOURCES = base
        output = args.screenshots_dir.resolve()
        composer.capture(args.original_checkout.resolve(), output, capture_module="clickhouse")
        (output / "composer-renderer.log").rename(output / "clickhouse-renderer.log")
        log_lines = (output / "clickhouse-renderer.log").read_text().splitlines(keepends=True)
        for name, prefix in (("layout.jsonl", "CLICKHOUSE_LAYOUT "),
                             ("requests.jsonl", "CLICKHOUSE_REQUESTS ")):
            lines = [line.removeprefix(prefix) for line in log_lines if line.startswith(prefix)]
            (output / name).write_text("".join(lines))


if __name__ == "__main__":
    main()
