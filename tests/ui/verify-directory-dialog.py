"""Run the directory dialog tests with macOS screenshot capture enabled."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
output = parser.parse_args().screenshots_dir.resolve()
output.mkdir(parents=True, exist_ok=True)
here = Path(__file__).resolve().parent
suite = (here / "Directory.test.tsx").read_text()
marker = 'const screenshots = ""'
assert suite.count(marker) == 1
with tempfile.TemporaryDirectory(prefix="flyenv-directory-dialog-") as private:
    env = dict(os.environ, FLYENV_POC_HOME=private, FLYENV_DATA_ROOT=str(Path(private) / "legacy"))
    with tempfile.NamedTemporaryFile(mode="w", dir=here, prefix="DirectoryCapture", suffix=".test.tsx") as test:
        test.write(suite.replace(marker, "const screenshots = " + json.dumps(str(output))))
        test.flush()
        subprocess.run(["nsh", "test", test.name, "--target", "macos"], cwd=here.parents[1], env=env, check=True)
