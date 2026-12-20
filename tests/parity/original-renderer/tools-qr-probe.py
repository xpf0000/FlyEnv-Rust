"""Capture and exercise the pinned QR Code Generator through the original Vue entry."""
from pathlib import Path
import argparse
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"


def capture(original, output, wifi=False):
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-qr-tools-") as work:
        root = Path(work)
        archive = subprocess.check_output(["git", "-C", original, "archive", PIN, "src",
                                           "package.json", "postcss.config.mjs", "tailwind.config.ts"])
        subprocess.run(["tar", "-xf", "-", "-C", root], input=archive, check=True)
        subprocess.run(["cp", "-cR", original / "node_modules", root / "node_modules"], check=True)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "tools-renderer.mjs"):
            shutil.copyfile(HERE / name, root / name)
        (root / "index.html").write_text((HERE / "index.html").read_text().replace(
            "/renderer.mjs", "/tools-renderer.mjs"))
        (root / "error.log").touch()
        renderer = root / "tools-renderer.mjs"
        renderer.write_text(renderer.read_text().replace("AppToolStore.like = ['base64-string-converter']", "AppToolStore.like = []"))
        shutil.copyfile(HERE / "fixture-adapters.mjs", root / "fixture-adapters.mjs")
        (root / "tools-adapters.mjs").write_text(
            f"import qr from './src/render/components/Tools/{'Wifi' if wifi else ''}QRCodeGenerator/Module.ts'\n"
            + (HERE / "tools-adapters.mjs").read_text().replace(
                "[urlEncode, base64, urlParse, timestamp]", "[urlEncode, base64, urlParse, timestamp, qr]")
            + "\nexport const MessageError = console.error\n")
        shutil.copyfile(HERE / ("tools-wifi-captures.cjs" if wifi else "tools-qr-captures.cjs"), root / "tools-captures.cjs")
        electron = root / "node_modules/electron/dist/Electron.app/Contents/MacOS/Electron"
        home = root / "sandbox-home"
        (home / "tmp").mkdir(parents=True)
        env = dict(FLYENV_CAPTURE_VIEWS="tools", HOME=str(home), TMPDIR=str(home / "tmp") + "/",
                   CFFIXED_USER_HOME=str(home), PATH="/usr/bin:/bin")
        try:
            subprocess.run([electron, "vite.proof.mjs"], cwd=root, check=True,
                           env={**env, "ELECTRON_RUN_AS_NODE": "1"},
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=180)
            result = subprocess.run([electron, f"--user-data-dir={home/'userData'}",
                                     "--disable-background-networking", "--no-first-run", "host.cjs"],
                                    cwd=root, env=env, stdout=subprocess.PIPE,
                                    stderr=subprocess.STDOUT, text=True, timeout=180)
            (output / "renderer.log").write_text(result.stdout)
            print(result.stdout, end="", flush=True)
            result.check_returncode()
        except subprocess.CalledProcessError as failure:
            (output / "failure.log").write_text(failure.stdout or "Build failed")
            raise
        finally:
            for shot in root.glob("original-tools-*.png"):
                shutil.copyfile(shot, output / shot.name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=HERE.parents[3] / "FlyEnv")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--wifi", action="store_true")
    args = parser.parse_args()
    capture(args.original_checkout.resolve(), args.screenshots_dir.resolve(), args.wifi)
