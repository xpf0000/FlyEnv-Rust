"""Archive the stock NSH Linux tarball with the bundled FlyEnv Helper and notices."""
import argparse
from pathlib import Path
import tarfile
import tempfile

from release_notices import collect_notices
from package_helper import stage_helper


TARGETS = {"aarch64-unknown-linux-gnu": ("arm64", 183), "x86_64-unknown-linux-gnu": ("x64", 62)}
RUNNER = "FlyEnv Native PoC/FlyEnvNativePoC"
HELPER = "FlyEnv Native PoC/helper"


def check_archive(stock, machine):
    runner = stock.getmember(RUNNER)
    if not runner.isfile() or not runner.mode & 0o111:
        raise ValueError(f"The stock archive must contain executable {RUNNER}")
    with stock.extractfile(runner) as executable:
        header = executable.read(20)
    if header[:6] != b"\x7fELF\x02\x01" or int.from_bytes(header[18:20], "little") != machine:
        raise ValueError("The stock Linux executable does not match the selected Rust target")
    if any(member.name == HELPER or member.name.startswith(HELPER + "/") for member in stock):
        raise ValueError("Use the stock NSH archive without a Helper directory")
    if any(member.name.split("/", 1)[0] == "Licenses" for member in stock):
        raise ValueError("Use the stock NSH archive without a Licenses directory")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, help="stock tar.gz produced by nsh package --target linux")
    parser.add_argument("--target", required=True, choices=TARGETS, help="Rust target used to build the runner")
    args = parser.parse_args()
    arch, machine = TARGETS[args.target]
    output = args.archive.resolve(strict=True).with_name(f"FlyEnv-Native-PoC-Linux-{arch}.tar.gz")
    if output == args.archive.resolve():
        parser.error("the stock archive must have a different filename from the release archive")
    with tarfile.open(args.archive, "r:gz") as stock:
        try:
            check_archive(stock, machine)
        except (KeyError, ValueError) as error:
            parser.error(str(error))
        with tempfile.TemporaryDirectory(prefix=".flyenv-release-", dir=output.parent) as directory:
            stage = Path(directory)
            notices = stage / "Licenses"
            collect_notices(notices, "linux-app", args.target)
            stage_helper(stage, "linux", "arm64" if arch == "arm64" else "amd64")
            archive = stage / output.name
            with tarfile.open(archive, "w:gz") as release:
                for member in stock.getmembers():
                    if member.isfile():
                        with stock.extractfile(member) as source:
                            release.addfile(member, source)
                    else:
                        release.addfile(member)
                release.add(stage / "helper", arcname=HELPER)
                release.add(notices, arcname="Licenses")
            archive.replace(output)
    print(output)


if __name__ == "__main__":
    main()
