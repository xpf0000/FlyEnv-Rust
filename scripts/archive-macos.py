"""Archive a signed NSH release with FlyEnv and Rust dependency notices."""
import argparse
from pathlib import Path
import platform
import subprocess
import tempfile

from release_notices import ROOT, collect_notices


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--dist", type=Path, default=ROOT / "dist",
                    help="directory containing the packaged .app")
dist = parser.parse_args().dist.resolve()
app = dist / "FlyEnv Native PoC.app"
host = next(line.split(": ", 1)[1] for line in subprocess.check_output(
    ["rustc", "-vV"], text=True).splitlines() if line.startswith("host: "))
output = dist / f"FlyEnv-Native-PoC-macOS-{platform.machine()}.zip"
subprocess.run(["codesign", "--verify", "--deep", "--strict", app], check=True)
with tempfile.TemporaryDirectory(prefix="flyenv-release-notices-") as directory:
    stage = Path(directory)
    collect_notices(stage / "Licenses", "macos-app", host)
    subprocess.run(["ditto", app, stage / app.name], check=True)
    subprocess.run(["ditto", "-c", "-k", "--norsrc", stage, output], check=True)
print(output)
