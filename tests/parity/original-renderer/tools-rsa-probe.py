"""Capture the fixed original Crypto tool pages in a local isolated Electron renderer."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"


def capture(original: Path, output: Path, tool="rsa"):
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-encryption-tools-") as work:
        root = Path(work)
        archive = subprocess.check_output([
            "git", "-C", str(original), "archive", PIN, "src", "package.json",
            "postcss.config.mjs", "tailwind.config.ts",
        ])
        subprocess.run(["tar", "-xf", "-", "-C", root], input=archive, check=True)
        subprocess.run(["cp", "-cR", str(original / "node_modules"), str(root / "node_modules")], check=True)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "tools-renderer.mjs", "fixture-adapters.mjs"):
            shutil.copyfile(HERE / name, root / name)
        (root / "index.html").write_text((HERE / "index.html").read_text().replace(
            "/renderer.mjs", "/tools-renderer.mjs"))
        (root / "error.log").touch()
        if tool == "rsa":
            with (root / "fixture-adapters.mjs").open("a") as adapter:
                adapter.write("\nexport const nodeForge={rsaGenerateKeyPair:async()=>({publicKey:'',privateKey:''})}\n")
        renderer = root / "tools-renderer.mjs"
        renderer.write_text(renderer.read_text()
            + "\nwindow.proofSelectTool = id => { AppToolStore.id = id }\n")
        shutil.copyfile(HERE / f"tools-{tool}-adapters.mjs", root / "tools-adapters.mjs")
        shutil.copyfile(HERE / f"tools-{tool}-captures.cjs", root / "tools-captures.cjs")
        env = {
            "FLYENV_CAPTURE_VIEWS": "tools",
            "HOME": str(root / "sandbox-home"),
            "TMPDIR": str(root / "sandbox-home" / "tmp") + "/",
            "CFFIXED_USER_HOME": str(root / "sandbox-home"),
            "PATH": "/usr/bin:/bin",
        }
        Path(env["HOME"], "tmp").mkdir(parents=True)
        electron = root / "node_modules/electron/dist/Electron.app/Contents/MacOS/Electron"
        try:
            subprocess.run([electron, "vite.proof.mjs"], cwd=root, check=True,
                           env={**env, "ELECTRON_RUN_AS_NODE": "1"},
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=180)
            run = subprocess.run([
                electron, f"--user-data-dir={root/'sandbox-home'/'userData'}",
                "--disable-background-networking", "--no-first-run", "host.cjs",
            ], cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                text=True, timeout=180)
            (output / "renderer.log").write_text(run.stdout)
            print(run.stdout, end="", flush=True)
            run.check_returncode()
        except subprocess.CalledProcessError as failure:
            message = failure.stdout or "Original renderer capture failed"
            (output / "failure.log").write_text(message)
            print(message, end="", flush=True)
            raise
        finally:
            for image in root.glob("original-tools-*.png"):
                shutil.copyfile(image, output / image.name)


if __name__ == "__main__":
    original = Path(__file__).resolve().parents[4] / "FlyEnv"
    capture(original.resolve(), Path("docs/v1/evidence/macos/rsa-key-generator").resolve())
