"""Capture the original RustFS Vue in isolated, local macOS Electron."""
import argparse
import importlib.util
import json
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIXTURE_ROOT = "/private/tmp/flyenv-rustfs-preview"
CONFIG = """# RustFS visual fixture, no real credentials
RUSTFS_ADDRESS=127.0.0.1:9000
RUSTFS_CONSOLE_ENABLE=true
RUSTFS_CONSOLE_ADDRESS=127.0.0.1:9001
RUSTFS_ACCESS_KEY_FILE=keys/access fixture.txt
RUSTFS_SECRET_KEY_FILE=keys/secret fixture.txt
RUSTFS_CUSTOM_FIXTURE=unchanged=with-equals
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=Path("../FlyEnv"))
    parser.add_argument("--resources", type=Path, default=Path("tests/parity/original-renderer"))
    parser.add_argument("--screenshots-dir", type=Path, default=HERE / "shots")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's Electron dependencies")

    resources = args.resources.resolve()
    spec = importlib.util.spec_from_file_location("composer_probe", resources / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-rustfs-capture-") as staging:
        base = Path(staging)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(resources / name)
        (base / "bun-deno-profiles.mjs").write_text(
            'export default { module: "rustfs", rows: [], path: [], brew: [], port: [] }\n'
            f"export const environmentTemplate = {json.dumps(CONFIG)}\n"
            f"export const fixtureRoot = {json.dumps(FIXTURE_ROOT)}\n"
        )
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs", "boundaries.mjs"):
            (base / f"composer-{suffix}").symlink_to(HERE / f"rustfs-{suffix}")
        renderer = (resources / "service-renderer.mjs").read_text()
        renderer = 'import RustfsAside from "./src/render/components/Rustfs/aside.vue"\n' + renderer
        renderer = renderer.replace('class: compact ? "aside fold" : "aside expanded" })',
            'class: compact ? "aside fold" : "aside expanded" }, () => h("div", {class:"aside-inner"}, '
            '[h("ul", {class:"menu top-menu"}, [h(RustfsAside)])]))')
        (base / "service-renderer.mjs").write_text(renderer)
        composer.RESOURCES = base
        output = args.screenshots_dir.resolve()
        composer.capture(args.original_checkout.resolve(), output, capture_module="rustfs")
        log_path = output / "composer-renderer.log"
        log = log_path.read_text().splitlines(keepends=True)
        for filename, prefix in (("layout.jsonl", "RUSTFS_LAYOUT "), ("requests.jsonl", "RUSTFS_REQUESTS ")):
            (output / filename).write_text("".join(row.removeprefix(prefix) for row in log if row.startswith(prefix)))
        log_path.unlink()


if __name__ == "__main__":
    main()
