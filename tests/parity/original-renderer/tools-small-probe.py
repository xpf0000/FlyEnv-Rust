"""Capture and exercise the three pinned, local-only Tools through the original Vue entry."""
from pathlib import Path
import argparse
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"


def capture(original, output, *, scenario="tools-small", preview=False):
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-small-tools-") as work:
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
        with renderer.open("a") as f:
            f.write("\nwindow.proofSelectTool = id => { AppToolStore.id = id }\n")
        adapters = (HERE / "fixture-adapters.mjs").read_text().replace(
            "tools,toolType,util", "tools,toolType,util,token-generator").replace(
            "clipboard = { writeText: unavailable }",
            "clipboard = { writeText: text => { window.proofCopied = text } }")
        (root / "fixture-adapters.mjs").write_text(adapters)
        (root / "tools-adapters.mjs").write_text((HERE / f"{scenario}-adapters.mjs").read_text())
        shutil.copyfile(HERE / f"{scenario}-captures.cjs", root / "tools-captures.cjs")
        if scenario == "file-info":
            shutil.copyfile(output / "source.txt", root / "source.txt")
        if preview:
            assert scenario == "base64-file"
            fixture = HERE.parents[2] / "docs/v1/evidence/macos/base64-file-converter/original"
            shutil.copyfile(fixture / "original-tools-base64-file-1440-empty.png", root / "preview.png")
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
    parser.add_argument("--scenario", choices=["tools-small", "keycode", "base64-file", "file-info"], default="tools-small")
    parser.add_argument("--preview", action="store_true")
    args = parser.parse_args()
    capture(args.original_checkout.resolve(), args.screenshots_dir.resolve(), scenario=args.scenario, preview=args.preview)
