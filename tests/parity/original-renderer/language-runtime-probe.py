"""Replay the original language tabs, selected aside icon and service table in Electron."""
import argparse
import importlib.util
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent


def capture(destination, full, empty_path=False, app_dir=False):
    spec = importlib.util.spec_from_file_location("composer", HERE / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    with TemporaryDirectory(prefix="flyenv-language-renderer-") as folder:
        base = Path(folder)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(HERE / name)
        for part in ("page.mjs", "boundaries.mjs", "captures.cjs"):
            (base / ("composer-" + part)).symlink_to(HERE / ("language-runtime-" + part))
        (base / "bun-deno-profiles.mjs").symlink_to(HERE / "language-runtime-profiles.mjs")
        adapter = HERE / "runtime-pages-adapters.mjs"
        if app_dir:
            # Replay the real predicates, replacing just the asynchronous fetchPATH result.
            store = subprocess.check_output([
                "git", "-C", HERE.parents[3] / "FlyEnv", "show",
                composer.PIN + ":src/render/components/ServiceManager/EXT/store.ts",
            ], text=True)
            methods = store[store.index("  isInEnv(item: SoftInstalled) {"):store.index("  showAlias(item: SoftInstalled) {")]
            assert "isInAppEnv(item: SoftInstalled)" in methods
            methods = methods.replace("item: SoftInstalled", "item").replace("const arr: string[]", "const arr")
            code = adapter.read_text()
            start = code.index("ServiceActionStore.isInEnv =")
            end = code.index("\n", code.index("ServiceActionStore.isInAppEnv ="))
            (base / "composer-adapters.mjs").write_text(
                'import { dirname, join, normalize } from "./src/render/util/path-browserify"\n' + code[:start]
                + 'Object.assign(ServiceActionStore, { allPath: profile.path, appPath: profile.appPath,\n'
                + methods + '})\n' + code[end:])
        else:
            (base / "composer-adapters.mjs").symlink_to(adapter)
        # Reuse the same isolated Electron host, CSS, Element Plus locale and Pinia adapters.
        # Mount the actual selected aside.vue inside the original menu ancestors.
        renderer = (HERE / "service-renderer.mjs").read_text()
        anchor = 'h(ElAside, { width: "280px", class: compact ? "aside fold" : "aside expanded" })'
        assert renderer.count(anchor) == 1
        (base / "service-renderer.mjs").write_text(
            'import { SelectedAside } from "@proof/service-page"\n' +
            renderer.replace(anchor, 'h(SelectedAside, { compact })'))
        composer.RESOURCES = base
        mode = ("full" if full else "quick") + ("-empty-path" if empty_path else "")
        composer.capture(HERE.parents[3] / "FlyEnv", destination.resolve(),
                         capture_mode="app-dir" if app_dir else mode)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--full", action="store_true")
    parser.add_argument("--app-dir", action="store_true", help="Replay the three Bun versions and Node failure")
    parser.add_argument("--empty-path", action="store_true", help="Compare the first visit before adding a row to PATH")
    args = parser.parse_args()
    capture(args.screenshots_dir, args.full, args.empty_path, args.app_dir)
