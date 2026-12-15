"""Verify the original Http Serve renderer or its loopback HTTP service."""

import argparse
import importlib.util
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

RESOURCES = Path(__file__).resolve().parent
PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"


def capture(original, output):
    spec = importlib.util.spec_from_file_location("composer_probe", RESOURCES / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    with TemporaryDirectory(prefix="flyenv-http-serve-capture-") as staging:
        base = Path(staging)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(RESOURCES / name)
        renderer = (RESOURCES / "service-renderer.mjs").read_text()
        aside = 'h(ElAside, { width: "280px", class: compact ? "aside fold" : "aside expanded" }),'
        assert renderer.count(aside) == 1
        renderer = renderer.replace(aside, '''h(ElAside, { width: "280px", class: compact ? "aside fold" : "aside expanded" }, () => [
          h("div", { class: "aside-inner" }, [h("ul", { class: "menu top-menu" }, [h(HttpAside)])]),
        ]),''')
        import_aside = 'import HttpAside from "./src/render/components/HttpServe/aside.vue"\n'
        (base / "service-renderer.mjs").write_text(import_aside + renderer)
        (base / "bun-deno-profiles.mjs").write_text(
            'export default { module: "http-serve", rows: [], path: [], brew: [], port: [] }\n'
        )
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs", "boundaries.mjs"):
            (base / f"composer-{suffix}").symlink_to(RESOURCES / f"http-serve-{suffix}")
        composer.RESOURCES = base
        composer.capture(original, output, capture_module="http-serve")
        log = (output / "composer-renderer.log").read_text().splitlines()
        layout = [line.removeprefix("HTTP_LAYOUT ") for line in log if line.startswith("HTTP_LAYOUT ")]
        assert layout, "Expected measured windows in the original renderer log"
        (output / "layout.jsonl").write_text("\n".join(layout) + "\n")


def runtime(original):
    with TemporaryDirectory(prefix="flyenv-pinned-http-runtime-") as staging:
        base = Path(staging)
        for path in ("src/main/core/HttpServer.ts", "src/shared/network.ts"):
            (base / Path(path).name).write_bytes(
                subprocess.check_output(["git", "-C", original, "show", f"{PIN}:{path}"])
            )
        (base / "node_modules").symlink_to(original / "node_modules", target_is_directory=True)
        (base / "runtime.cjs").write_bytes((RESOURCES / "http-serve-runtime.cjs").read_bytes())
        subprocess.run([
            original / "node_modules/.bin/esbuild", base / "HttpServer.ts", "--bundle", "--platform=node",
            "--format=cjs", f"--alias:@shared/network={base / 'network.ts'}", f"--outfile={base / 'upstream.cjs'}",
        ], check=True)
        subprocess.run(["node", base / "runtime.cjs"], check=True, timeout=30)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=RESOURCES.parents[3] / "FlyEnv")
    result = parser.add_mutually_exclusive_group(required=True)
    result.add_argument("--screenshots-dir", type=Path)
    result.add_argument("--runtime", action="store_true")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's dependencies")
    original = args.original_checkout.resolve()
    if args.runtime:
        runtime(original)
    else:
        capture(original, args.screenshots_dir.resolve())


if __name__ == "__main__":
    main()
