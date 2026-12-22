"""Capture the pinned ClickHouse Vue pages in an isolated, local macOS Electron session."""
import argparse
import json
import importlib.util
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=Path("../FlyEnv"))
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--service-dirs", type=Path, nargs=2, metavar=("STABLE", "LTS"))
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
        if args.service_dirs:
            # Only change fixture data, keeping the pinned Vue hierarchy and controls.
            adapter = base / "composer-adapters.mjs"
            text = adapter.read_text().replace("versions.slice(0, 2)", "[versions[0], versions[4]]")
            a = text.index("  const path = (i ?")
            b = text.index("  return { path", a)
            text = text[:a] + "  const path = " + json.dumps([str(d.resolve()) for d in args.service_dirs]) + "[i]\n" + text[b:]
            text = text.replace("row.bin === installed[1].bin", "false").replace("row.bin === installed[0].bin", "false")
            adapter.unlink()
            adapter.write_text(text)
            capture = base / "composer-captures.cjs"
            text = capture.read_text().replace('[900, "zh", "dark"]', '[800, "en", "light"], [1440, "en", "light"]')
            text = text.replace('lang + "-clickhouse-"', 'width + "-clickhouse-"')
            capture.unlink()
            capture.write_text(text[:text.index('    await click(button)')] + '  }\n}\n')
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
