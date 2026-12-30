"""Replay the original Composer/Maven views in the isolated language-pair capture slot on macOS."""
from pathlib import Path
import argparse
import json
import shutil
import subprocess
import sys
import tempfile

RESOURCES = Path(__file__).resolve().parent
PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"


def profile(module, versions):
    rows = []
    for version in versions:
        root = "/private/tmp/flyenv-composer/" + module + "/" + version
        binary = root + ("/composer" if module == "composer" else "/bin/mvn")
        rows.append(dict(version=version, path=root, bin=binary, typeFlag=module, enable=True))
    return dict(module=module, rows=rows, aliasDialogs=True, path=[str(Path(rows[1]["bin"]).parent)],
                brew=[dict(name=module, version=versions[0], installed=False)], port=[],
                static=[dict(name=module.title()+"-"+v, version=v, installed=i == 0, url="") for i,v in enumerate(versions)])


def capture(original, output, *, capture_module=None, capture_mode=None, prepare=None):
    output.mkdir(parents=True, exist_ok=True)
    snapshots = {"composer": profile("composer", ["2.8.7", "2.7.9"]),
                 "maven": profile("maven", ["3.9.9", "3.9.6"])}
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-composer-renderer-") as work:
        root = Path(work)
        src = subprocess.check_output(["git", "-C", original, "archive", PIN, "src", "package.json",
                                       "postcss.config.mjs", "tailwind.config.ts"])
        subprocess.run(["tar", "-xf", "-", "-C", root], input=src, check=True)
        if prepare:
            prepare(root, original, PIN)
        subprocess.run(["cp", "-cR", original / "node_modules", root / "node_modules"], check=True)
        # Keep the common Vite aliases, Electron sandbox and original source unchanged.
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "service-renderer.mjs",
                     "service-adapters.mjs", "fixture-adapters.mjs", "bun-deno-profiles.mjs"):
            shutil.copyfile(RESOURCES / name, root / name)
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs"):
            shutil.copyfile(RESOURCES / ("composer-" + suffix), root / ("bun-deno-" + suffix))
        shutil.copyfile(RESOURCES / "ruby-perl-adapters.mjs", root / "common-adapters.mjs")
        boundaries = (RESOURCES / "composer-boundaries.mjs").read_text()
        config = root / "vite.proof.mjs"
        original_config = config.read_text()
        if original_config.count("plugins: [") != 1:
            raise ValueError("Missing shared Vite probe plugin array")
        config.write_text(original_config.replace("plugins: [", "plugins: [" + boundaries + ",", 1))
        (root / "index.html").write_text((RESOURCES / "index.html").read_text().replace(
            "/renderer.mjs", "/service-renderer.mjs"))
        (root / "error.log").touch()  # Watched by the isolated host, never opened by these views.
        (root / "bun-deno-snapshots.json").write_text(json.dumps(snapshots))
        electron = root / "node_modules/electron/dist/Electron.app/Contents/MacOS/Electron"
        home = root / "sandbox-home"
        (home / "tmp").mkdir(parents=True)
        env = dict(FLYENV_CAPTURE_VIEWS="bun-deno", HOME=str(home), TMPDIR=str(home/"tmp")+"/",
                   CFFIXED_USER_HOME=str(home), PATH="/usr/bin:/bin")
        if capture_module:
            env["FLYENV_CAPTURE_MODULE"] = capture_module
        if capture_mode:
            env["FLYENV_CAPTURE_MODE"] = capture_mode
        subprocess.run([electron, "vite.proof.mjs"], cwd=root, check=True,
                       env={**env, "ELECTRON_RUN_AS_NODE": "1"})
        result = subprocess.run([electron, f"--user-data-dir={home/'userData'}",
                                 "--disable-background-networking", "--no-first-run", "host.cjs"],
                                cwd=root, env=env, stdout=subprocess.PIPE, text=True, timeout=180)
        print(result.stdout, end="", flush=True)
        result.check_returncode()
        (output / "composer-renderer.log").write_text(result.stdout)
        for shot in root.glob("original-*.png"):
            shutil.copyfile(shot, output / shot.name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=RESOURCES.parents[3] / "FlyEnv")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's Electron dependencies")
    capture(args.original_checkout.resolve(), args.screenshots_dir.resolve())
