"""Capture original macOS PHP Extensions with private storage and in-memory PHP rows."""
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
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's Electron dependencies")
    spec = importlib.util.spec_from_file_location("composer_probe", HERE / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    output = args.screenshots_dir.resolve()
    # Reuse the pinned Composer renderer and its private Electron session. Only the
    # fixture's module entry, adapter and event recorder differ.
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-php-extension-probe-") as staging:
        base = Path(staging)
        for name in ("host.cjs", "preload.cjs", "service-renderer.mjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "bun-deno-profiles.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(HERE / name)
        (base / "composer-page.mjs").symlink_to(HERE / "php-service-page.mjs")
        (base / "composer-captures.cjs").symlink_to(HERE / "php-extension-captures.cjs")
        # Keep the original terminal, including FitAddon and its log replay.
        # Its relative IPC import is isolated separately from the Vue aliases.
        config = (HERE / "vite.proof.mjs").read_text()
        assert config.count("InstalledVersionNote|NodeFn|XTerm") == 1
        (base / "vite.proof.mjs").write_text(config.replace("InstalledVersionNote|NodeFn|XTerm",
                                                           "InstalledVersionNote|NodeFn"))
        boundaries = (HERE / "php-service-boundaries.mjs").read_text()
        boundaries = boundaries.replace('resolveId(id, from = "") {', '''resolveId(id, from = "") {
    if (id === "./IPC" && from.endsWith("/util/XTerm.ts")) return installedAdapters''')
        assert boundaries.count('"./Extends.vue", ') == 1
        boundaries = boundaries.replace('"./Extends.vue", ', '')
        boundaries = boundaries.replace('id === "./FastCgiWorkers.vue"', """
      (from.includes("/PHP/") && ["./Extension/Local/index.vue", "./Extension/Windows/index.vue", "./Windows/controller",
        "@/components/VersionManager/brew/PackageTerminal.vue"].includes(id)) ||
      id === "./FastCgiWorkers.vue" """)
        boundaries = boundaries.replace('id.endsWith("/ModuleCustomer")', """id.endsWith("/ModuleCustomer") ||
      id.endsWith("/VersionManager/brew/Controller")""")
        (base / "composer-boundaries.mjs").write_text(boundaries)
        adapter = (HERE / "php-service-adapters.mjs").read_text()
        assert adapter.count("export default {") == 1
        adapter = adapter.replace("export default {", "const serviceBoundary = {")
        (base / "composer-adapters.mjs").write_text(adapter + "\n" + (HERE / "php-extension-adapters.mjs").read_text())
        composer.RESOURCES = base
        shots = base / "shots"
        composer.capture(args.original_checkout.resolve(), shots)
        output.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(shots / "composer-renderer.log", output / "php-extension-renderer.log")
        for shot in shots.glob("original-*.png"):
            shutil.copyfile(shot, output / shot.name)
