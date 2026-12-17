"""Prove that the pinned original reopens a copied, synthetic IndexedDB."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[3]
ORIGINAL = ROOT.parent / "FlyEnv"
PROBE = Path(__file__).with_name("Probe.cjs")


def main():
    with tempfile.TemporaryDirectory(prefix="flyenv-original-llama-") as directory:
        private = Path(directory).resolve()
        env = dict(os.environ, HOME=str(private), CFFIXED_USER_HOME=str(private),
                   FLYENV_LLAMA_ORIGINAL=str(ORIGINAL), FLYENV_LLAMA_PROBE=str(private))
        electron = ORIGINAL / "node_modules/.bin/electron"
        subprocess.run([electron, PROBE], cwd=private,
                       env=dict(env, FLYENV_LLAMA_PHASE="write"), check=True, timeout=60)
        target = private / "copied-session"
        target.mkdir(mode=0o700)
        shutil.copytree(private / "original-session/IndexedDB", target / "IndexedDB")
        subprocess.run([electron, PROBE], cwd=private,
                       env=dict(env, FLYENV_LLAMA_PHASE="read"), check=True, timeout=60)


if __name__ == "__main__":
    main()
