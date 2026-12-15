"""Capture the original ZincSearch Vue in an isolated macOS Electron window."""
import argparse
import importlib.util
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIXTURE_ROOT = "/private/tmp/flyenv-zincsearch-preview"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=Path("../FlyEnv"))
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--shared-widths", action="store_true",
                        help="Capture the two shared tables at 800 and 960 point window widths")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's Electron dependencies")

    resources = HERE
    spec = importlib.util.spec_from_file_location("composer_probe", resources / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    original = args.original_checkout.resolve()
    output = args.screenshots_dir.resolve()

    fork = subprocess.check_output(
        ["git", "-C", original, "show", composer.PIN + ":src/fork/module/ZincSearch/index.ts"],
        text=True,
    )
    match = re.search(r"const content = `(# ZincSearch Environment Variables[\s\S]*?)`", fork)
    assert match is not None
    template = match[1].replace(chr(36) + "{dataDir}", FIXTURE_ROOT + "/server/zincsearch/data")
    template = re.sub(r"^ZINC_FIRST_ADMIN_PASSWORD=.*$", "ZINC_FIRST_ADMIN_PASSWORD=visual-fixture-only",
                      template, flags=re.M)
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-zincsearch-capture-") as staging:
        base = Path(staging)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "service-renderer.mjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(resources / name)
        (base / "bun-deno-profiles.mjs").write_text(
            'export default { module: "zincsearch", rows: [], path: [], brew: [], port: [] }\n'
            f"export const environmentTemplate = {json.dumps(template)}\n"
            f"export const fixtureRoot = {json.dumps(FIXTURE_ROOT)}\n"
            f"export const sharedWidths = {json.dumps(args.shared_widths)}\n"
        )
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs", "boundaries.mjs"):
            (base / f"composer-{suffix}").symlink_to(HERE / f"zincsearch-{suffix}")
        composer.RESOURCES = base
        composer.capture(original, output, capture_module="zincsearch",
                         capture_mode="shared-widths" if args.shared_widths else None)
        log_path = output / "composer-renderer.log"
        log = log_path.read_text().splitlines(keepends=True)
        for filename, prefix in (("layout.jsonl", "ZINCSEARCH_LAYOUT "), ("requests.jsonl", "ZINCSEARCH_REQUESTS ")):
            (output / filename).write_text("".join(row.removeprefix(prefix) for row in log if row.startswith(prefix)))
        log_path.unlink()


if __name__ == "__main__":
    main()
