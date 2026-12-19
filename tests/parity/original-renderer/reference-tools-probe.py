"""Capture the four pinned reference tools in a read-only macOS Electron renderer."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"


def capture(original, output):
    assert subprocess.check_output(["git", "-C", original, "rev-parse", "HEAD"], text=True).strip() == PIN
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-reference-tools-") as temp:
        root = Path(temp)
        archive = subprocess.check_output(["git", "-C", original, "archive", PIN, "src", "package.json",
                                           "postcss.config.mjs", "tailwind.config.ts", "yarn.lock"])
        subprocess.run(["tar", "-xf", "-", "-C", root], input=archive, check=True)
        subprocess.run(["cp", "-cR", original / "node_modules", root / "node_modules"], check=True)
        for name in ("host.cjs", "preload.cjs", "reference-tools-renderer.mjs", "reference-tools-adapters.mjs",
                     "reference-tools-vite.mjs"):
            shutil.copyfile(HERE / name, root / name)
        shutil.copyfile(HERE / "reference-tools-captures.cjs", root / "tools-captures.cjs")
        (root / "index.html").write_text((HERE / "index.html").read_text()
            .replace("/renderer.mjs", "/reference-tools-renderer.mjs")
            .replace("script-src 'self'", "script-src 'self' 'wasm-unsafe-eval'"))
        (root / "error.log").touch()  # the common isolated host watches this fixture
        electron = root / "node_modules/electron/dist/Electron.app/Contents/MacOS/Electron"
        home = root / "sandbox-home"
        (home / "tmp").mkdir(parents=True)
        env = dict(FLYENV_CAPTURE_VIEWS="tools", HOME=str(home), TMPDIR=str(home / "tmp") + "/",
                   CFFIXED_USER_HOME=str(home), PATH="/usr/bin:/bin")
        node_env = {**env, "ELECTRON_RUN_AS_NODE": "1"}
        mime_data = subprocess.check_output([electron, "-e", """
const mime = require('mime-types')
const assert = require('node:assert/strict')
assert.equal(require('mime-types/package.json').version, '3.0.2')
assert.equal(require('mime-db/package.json').version, '1.54.0')
assert.equal(Object.keys(mime.types).length, 1239)
assert.equal(Object.keys(mime.extensions).length, 1015)
console.log(JSON.stringify({ types: mime.types, extensions: mime.extensions }))
"""], cwd=root, env=node_env)
        (root / "reference-mime-data.json").write_bytes(mime_data)
        subprocess.run([electron, "reference-tools-vite.mjs"], cwd=root, env=node_env, check=True)
        result = subprocess.run([electron, f"--user-data-dir={home / 'userData'}",
                                 "--disable-background-networking", "--no-first-run", "host.cjs"],
                                cwd=root, env=env, stdout=subprocess.PIPE, text=True, timeout=180)
        print(result.stdout, end="", flush=True)
        result.check_returncode()
        log = [line.removeprefix("REFERENCE_TOOLS ") for line in result.stdout.splitlines()
               if line.startswith("REFERENCE_TOOLS ")]
        for line in log:
            json.loads(line)
        (output / "layout.jsonl").write_text("\n".join(log) + "\n")
        for shot in root.glob("original-reference-*.png"):
            shutil.copyfile(shot, output / shot.name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=Path("../FlyEnv"))
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's Electron dependencies")
    capture(args.original_checkout.resolve(), args.screenshots_dir.resolve())
