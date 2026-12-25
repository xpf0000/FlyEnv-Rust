"""Capture original macOS PHP and PHP-FPM views with in-memory service and file state."""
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
    parser.add_argument("--sidebar", action="store_true", help="Mount both real PHP sidebar rows")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's Electron dependencies")
    spec = importlib.util.spec_from_file_location("composer_probe", HERE / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    output = args.screenshots_dir.resolve()
    # Reuse the pinned Composer renderer and its private Electron session. Only the
    # fixture's module entry, adapter and event recorder differ.
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-php-service-probe-") as staging:
        base = Path(staging)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "service-renderer.mjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "bun-deno-profiles.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(HERE / name)
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs", "boundaries.mjs"):
            (base / ("composer-" + suffix)).symlink_to(HERE / ("php-service-" + suffix))
        if args.sidebar:
            def stage(name, content):
                (base / name).unlink()
                (base / name).write_text(content)

            boundaries = (HERE / "php-service-boundaries.mjs").read_text()
            stage("composer-boundaries.mjs", boundaries.replace('find: "@/util/IPC"',
                r'find: /^(?:@\/core\/ASide|@\/components\/LanguageProjects\/setup|@\/util\/(?:Element|IPC))$/'))
            stage("composer-adapters.mjs", (HERE / "php-service-adapters.mjs").read_text().replace(
                "run: i === 1,", "run: false,") + """
export const AppServiceModule = {}
export const AsideSetup = () => ({ showItem: true, currentPage: "/php", nav() {}, stopNav() {} })
export const ProjectSetup = () => ({ project: [], fetching: false })
export const MessageSuccess = () => {}
export const MessageWarning = () => {}
""")
            renderer = (HERE / "service-renderer.mjs").read_text().replace(
                'import ServicePage from', """import PhpAside from "./src/render/components/PHP/aside.vue"
import FpmAside from "./src/render/components/PHPFPM/aside.vue"
import { ElScrollbar } from "element-plus"
import ServicePage from""")
            stage("service-renderer.mjs", renderer.replace(
                'class: compact ? "aside fold" : "aside expanded" }),',
                """class: compact ? "aside fold" : "aside expanded" },
    () => h("div", { class: "aside-inner" }, [
      h(ElScrollbar, {}, () => h("ul", { class: "menu top-menu" }, [h(PhpAside), h(FpmAside)])),
    ])),"""))
            stage("composer-captures.cjs", (HERE / "php-sidebar-captures.cjs").read_text())
        composer.RESOURCES = base
        shots = base / "shots"
        composer.capture(args.original_checkout.resolve(), shots)
        output.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(shots / "composer-renderer.log", output / "php-service-renderer.log")
        for shot in shots.glob("original-*.png"):
            shutil.copyfile(shot, output / shot.name)
