"""Capture the pinned FlyEnv JSON Converter with its Vue template and Monaco editor."""
import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"


def capture(original, output):
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-original-json-renderer-", dir="/tmp") as work:
        root = Path(work)
        archive = subprocess.check_output(["git", "-C", original, "archive", PIN, "src",
                                           "package.json", "postcss.config.mjs", "tailwind.config.ts"])
        subprocess.run(["tar", "-xf", "-", "-C", root], input=archive, check=True)
        subprocess.run(["cp", "-cR", original / "node_modules", root / "node_modules"], check=True)
        for name in ("host.cjs", "preload.cjs"):
            shutil.copyfile(HERE / name, root / name)
        (root / "index.html").write_text((HERE / "index.html").read_text().replace(
            "/renderer.mjs", "/tools-renderer.mjs").replace(
            "script-src 'self'", "script-src 'self' 'wasm-unsafe-eval'").replace(
            "connect-src 'none'", "connect-src 'self'"))
        (root / "error.log").touch()
        renderer = (HERE / "tools-renderer.mjs").read_text().replace(
            "if (id !== 'base64-string-converter') AppToolStore.like = ['base64-string-converter']\n", "")
        (root / "tools-renderer.mjs").write_text(renderer
            + "\nimport {editor} from 'monaco-editor/esm/vs/editor/editor.main.js'\n"
            + "window.proofJsonModels = () => editor.getModels()\n")
        (root / "tools-adapters.mjs").write_text((HERE / "tools-adapters.mjs").read_text().replace(
            "export const AppToolModules", "import jsonConverter from './src/render/components/Tools/Json/Module.ts'\n\n"
            "export const AppToolModules").replace("[urlEncode, base64, urlParse, timestamp]",
                                                    "[urlEncode, base64, urlParse, timestamp, jsonConverter]"))
        (root / "fixture-adapters.mjs").write_text((HERE / "fixture-adapters.mjs").read_text()
            + "\nimport {parseToml, stringifyToml} from './src/shared/toml.ts'\n"
            + "export const toml = {parse: parseToml, stringify: stringifyToml}\n")
        (root / "vite.proof.mjs").write_text("import wasm from 'vite-plugin-wasm'\n"
            + (HERE / "vite.proof.mjs").read_text().replace("vue(), jsx()]", "wasm(), vue(), jsx()]"))
        shutil.copyfile(HERE / "tools-json-captures.cjs", root / "tools-captures.cjs")
        electron = root / "node_modules/electron/dist/Electron.app/Contents/MacOS/Electron"
        home = root / "sandbox-home"
        (home / "tmp").mkdir(parents=True)
        env = dict(FLYENV_CAPTURE_VIEWS="tools", HOME=str(home), TMPDIR=str(home / "tmp") + "/",
                   CFFIXED_USER_HOME=str(home), PATH="/usr/bin:/bin")
        commands = [
            ([electron, "vite.proof.mjs"], {**env, "ELECTRON_RUN_AS_NODE": "1"}),
            ([electron, f"--user-data-dir={home / 'userData'}",
              "--disable-background-networking", "--no-first-run", "host.cjs"], env),
        ]
        with (output / "original-tools-json-renderer.log").open("w") as log:
            for command, environment in commands:
                subprocess.run(command, cwd=root, env=environment, stdout=log,
                               stderr=subprocess.STDOUT, check=True, timeout=180)
        for image in root.glob("original-tools-json-*.png"):
            shutil.copyfile(image, output / image.name)
        print((output / "original-tools-json-renderer.log").read_text()[-1200:], end="")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=HERE.parents[3] / "FlyEnv")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    capture(args.original_checkout.resolve(), args.screenshots_dir.resolve())
