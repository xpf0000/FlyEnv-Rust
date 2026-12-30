"""Stage the Windows primary and backup executables alongside the desktop runner."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from release_notices import ROOT

SOURCE = ROOT / "helper-go"


def stage_helper(stage, system, arch):
    """Build the exact OS/architecture selected by the packager. Never install."""
    if system not in ("windows", "linux") or arch not in ("arm64", "amd64"):
        raise ValueError("Unsupported FlyEnv Helper target")
    env = {**os.environ, "GOWORK": "off", "GOFLAGS": "", "GOTOOLCHAIN": "local",
           "GOPROXY": "off", "CGO_ENABLED": "0", "GOOS": system, "GOARCH": arch, "GOAMD64": "v1"}
    helper = stage / "helper"
    helper.mkdir()
    binary = helper / ("flyenv-helper.exe" if system == "windows" else "flyenv-helper")
    build = ["go", "build", "-mod=readonly", "-trimpath"]
    if system == "windows":
        build.append("-ldflags=-s -w -H windowsgui")
    subprocess.run([*build, "-o", binary, "."], cwd=SOURCE, env=env, check=True)
    binary.chmod(0o755)
    notices = stage / "Licenses"
    notices.mkdir(exist_ok=True)
    shutil.copyfile(SOURCE / "LICENSE", notices / "FlyEnv-Helper.txt")
    shutil.copyfile(SOURCE / "x-sys.LICENSE", notices / "Go-x-sys.txt")
    if system == "windows":
        shutil.copyfile(binary, helper / "flyenv-helper-backup.exe")
        winio = subprocess.check_output(
            ["go", "list", "-mod=readonly", "-m", "-f", "{{.Dir}}", "github.com/Microsoft/go-winio"],
            cwd=SOURCE, env=env, text=True).strip()
        if not winio:
            raise RuntimeError("Missing go-winio sources for the Windows license")
        shutil.copyfile(Path(winio) / "LICENSE", notices / "Go-winio.txt")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--arch", required=True, choices=("amd64", "arm64"))
    parser.add_argument("output", type=Path, help="new staging directory for helper/ and Licenses/")
    args = parser.parse_args()
    if args.output.exists() or args.output.is_symlink():
        parser.error("Select a new staging directory")
    with tempfile.TemporaryDirectory(dir=args.output.parent) as tmp:
        stage = Path(tmp) / "assets"
        stage.mkdir()
        stage_helper(stage, "windows", args.arch)
        stage.rename(args.output)


if __name__ == "__main__":
    main()
