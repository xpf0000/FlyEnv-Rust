"""Run the fixed original FlyEnv site backup paths on isolated directories."""
import argparse
import os
from pathlib import Path
import platform
import subprocess
import tempfile


BASELINE = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
TESTS = Path(__file__).resolve().parent


def run_original(original):
    if platform.system() != "Darwin":
        raise ValueError("Run this macOS parity check on macOS")
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=original, text=True).strip()
    if revision != BASELINE:
        raise ValueError(f"Expected original FlyEnv at {BASELINE}")
    subprocess.run(["git", "diff", "--quiet", BASELINE, "--", "src"], cwd=original, check=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-original-site-backup-") as scratch:
        env = dict(os.environ, NODE_PATH=str(original / "node_modules"))
        for fixture in ("OriginalHostFile.mjs", "OriginalImport.mjs"):
            subprocess.run(["node", TESTS / fixture, original, scratch], cwd=scratch,
                           env=env, check=True, timeout=30)
        app = TESTS.parents[2]
        rust_env = dict(
            os.environ,
            FLYENV_LEGACY_SITE_ENCRYPTED=str(Path(scratch) / "generated-host.json"),
            FLYENV_LEGACY_SITE_PLAINTEXT=str(Path(scratch) / "generated-host-plain.json"),
        )
        subprocess.run(
            ["cargo", "test", "--locked", "-p", "flyenv-application", "--lib",
             "legacy_site_backup::tests::decodes_backups_written_by_the_fixed_original_host_registry",
             "--", "--ignored"],
            cwd=app,
            env=rust_env,
            check=True,
            timeout=180,
        )


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--original", type=Path, default=TESTS.parents[3] / "FlyEnv")
    run_original(args.parse_args().original.resolve())
