"""Run the official package template and edit its settings in disposable macOS directories."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--sdk", type=Path, required=True)
source = parser.parse_args().sdk.resolve(strict=True)
if not (source / "bin/flutter").is_file():
    parser.error("--sdk must be an unpacked Flutter SDK")
build = subprocess.run([
    "cargo", "test", "--offline", "--locked", "-p", "flyenv-interpreters",
    "--lib", "--no-run", "--message-format=json",
], check=True, text=True, stdout=subprocess.PIPE)
exe, = [row["executable"] for row in map(json.loads, build.stdout.splitlines())
        if row.get("executable") and row["target"]["name"] == "flyenv_interpreters"]
with tempfile.TemporaryDirectory(prefix="flutter-real-") as tmp:
    home = Path(tmp).resolve()
    (home / "isolated-flutter-test").touch()
    sdk = home / "flutter"
    subprocess.run(["/bin/cp", "-cR", str(source), str(sdk)], check=True)
    env = dict(PATH="/usr/bin:/bin:/usr/sbin:/sbin", HOME=str(home), CFFIXED_USER_HOME=str(home),
               TMPDIR=str(home), PUB_CACHE=str(home / ".pub-cache"), FLUTTER_SUPPRESS_ANALYTICS="true",
               DART_SUPPRESS_ANALYTICS="true", CI="true", FLYENV_TEST_FLUTTER=str(sdk / "bin/flutter"),
               LANG="en_US.UTF-8")
    env.update({key: os.environ[key] for key in ("HTTPS_PROXY", "HTTP_PROXY", "NO_PROXY") if key in os.environ})
    result = subprocess.run([exe, "official_sdk_project", "--ignored", "--nocapture"],
                            env=env, text=True, cwd=home, stdout=subprocess.PIPE, check=True)
    print(result.stdout)
    if "1 passed" not in result.stdout:
        raise RuntimeError("Missing official SDK project test")
