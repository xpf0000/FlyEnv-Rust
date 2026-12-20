"""Capture and exercise the pinned Capturer overlay through the original Vue entry."""
from pathlib import Path
import argparse
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"


def capture(original, output, mask):
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-capturer-") as work:
        root = Path(work)
        archive = subprocess.check_output(["git", "-C", original, "archive", PIN, "src",
                                           "package.json", "postcss.config.mjs", "tailwind.config.ts"])
        subprocess.run(["tar", "-xf", "-", "-C", root], input=archive, check=True)
        subprocess.run(["cp", "-cR", original / "node_modules", root / "node_modules"], check=True)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs"):
            shutil.copyfile(HERE / name, root / name)
        (root / "index.html").write_text((HERE / "index.html").read_text().replace(
            "/renderer.mjs", "/tools-renderer.mjs"))
        (root / "error.log").touch()
        vite = root / "vite.proof.mjs"
        vite.write_text(vite.read_text().replace("Index|AsyncComponent|Element", r"Index|AsyncComponent|Element|IPC").replace(r"core\/(?:AppTool|Base)",r"components\/Setup\/store|core\/(?:AppTool|Base)"))
        shutil.copyfile(HERE / "fixture-adapters.mjs", root / "fixture-adapters.mjs")
        shutil.copyfile(HERE / "capturer-overlay.mjs", root / "tools-renderer.mjs")
        source = (root / "src/render/util/Index.ts").read_text()
        utils = "import { reactive } from 'vue'\n"
        for fn in ("reactiveBind", "loadImage"):
            start = source.index("export function " + fn)
            utils += source[start:source.index("\n}", start)+2] + "\n"
        (root / "helpers.ts").write_text(utils)
        (root / "tools-adapters.mjs").write_text("""
export * from './helpers.ts'
export const uuid = () => crypto.randomUUID()
export default {
  async send(command) {
    if (command !== 'Capturer:stopCheckWindowInPoint') throw Error(command)
    return command
  },
  off() {}
}
""")
        shutil.copyfile(HERE / "capturer-overlay.cjs", root / "tools-captures.cjs")
        electron = root / "node_modules/electron/dist/Electron.app/Contents/MacOS/Electron"
        home = root / "sandbox-home"
        (home / "tmp").mkdir(parents=True)
        env = dict(FLYENV_MASK_PROBE="1" if mask else "0", FLYENV_CAPTURE_VIEWS="tools", HOME=str(home), TMPDIR=str(home / "tmp") + "/",
                   CFFIXED_USER_HOME=str(home), PATH="/usr/bin:/bin")
        try:
            subprocess.run([electron, "vite.proof.mjs"], cwd=root, check=True,
                           env={**env, "ELECTRON_RUN_AS_NODE": "1"},
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=180)
            result = subprocess.run([electron, f"--user-data-dir={home/'userData'}",
                                     "--force-device-scale-factor=2", "--disable-background-networking", "--no-first-run", "host.cjs"],
                                    cwd=root, env=env, stdout=subprocess.PIPE,
                                    stderr=subprocess.STDOUT, text=True, timeout=180)
            (output / "renderer.log").write_text(result.stdout)
            print(result.stdout, end="", flush=True)
            result.check_returncode()
        except subprocess.CalledProcessError as failure:
            (output / "failure.log").write_text(failure.stdout or "Build failed")
            raise
        finally:
            for shot in root.glob("original-overlay*.png"):
                shutil.copyfile(shot, output / shot.name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=HERE.parents[3] / "FlyEnv")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--mask", action="store_true")
    args = parser.parse_args()
    capture(args.original_checkout.resolve(), args.screenshots_dir.resolve(), args.mask)
