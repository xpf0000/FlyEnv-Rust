"""Add both Helper executables and licenses to an NSH Windows desktop zip."""
import argparse
from pathlib import Path, PurePosixPath
import shutil
import tempfile
from zipfile import ZIP_DEFLATED, ZipFile

from package_helper import stage_helper
from release_notices import collect_notices

TARGETS = {"x86_64-pc-windows-msvc": ("amd64", 0x8664),
           "aarch64-pc-windows-msvc": ("arm64", 0xAA64),
           "x86_64-pc-windows-gnu": ("amd64", 0x8664)}


def check_archive(stock, machine):
    """Locate the original desktop, never replace an already packaged helper."""
    runners = []
    names = set()
    for entry in stock.infolist():
        name = PurePosixPath(entry.filename)
        key = str(name).casefold()
        if (name.is_absolute() or ".." in name.parts or "\\" in entry.filename or ":" in entry.filename
                or key in names or any(p.endswith((" ", ".")) for p in name.parts)):
            raise ValueError("Ambiguous Windows archive path")
        names.add(key)
        if name.name == "FlyEnv.exe":
            runners.append(name)
    if len(runners) != 1:
        raise ValueError("Use a stock NSH desktop zip packaged with --name FlyEnv")
    parent = runners[0].parent
    for folder in ("helper", "Licenses"):
        prefix = str(parent / folder).casefold()
        if any(key == prefix or key.startswith(prefix + "/") for key in names):
            raise ValueError("Use a stock NSH zip without helper or license assets")
    with stock.open(str(runners[0])) as exe:
        header = exe.read(64)
        if len(header) != 64 or header[:2] != b"MZ":
            raise ValueError("Expected a Windows desktop executable")
        offset = int.from_bytes(header[60:64], "little")
        exe.seek(offset)
        pe = exe.read(6)
        if pe[:4] != b"PE\0\0" or int.from_bytes(pe[4:6], "little") != machine:
            raise ValueError("The stock Windows executable does not match the selected Rust target")
    return parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, help="stock nsh package --target windows --name FlyEnv zip")
    parser.add_argument("--target", choices=TARGETS, required=True)
    args = parser.parse_args()
    source = args.archive.resolve(strict=True)
    arch, machine = TARGETS[args.target]
    output = source.with_name(f"FlyEnv-Native-PoC-Windows-{arch}.zip")
    if source == output:
        parser.error("Use a separate stock zip")
    with ZipFile(source) as stock, tempfile.TemporaryDirectory(dir=output.parent) as tmp:
        try:
            parent = check_archive(stock, machine)
        except ValueError as error:
            parser.error(str(error))
        stage = Path(tmp)
        collect_notices(stage / "Licenses", "windows-app", args.target)
        stage_helper(stage, "windows", arch)
        archive = stage / output.name
        with ZipFile(archive, "w", compression=ZIP_DEFLATED) as release:
            for item in stock.infolist():
                with stock.open(item) as reader, release.open(item, "w") as writer:
                    shutil.copyfileobj(reader, writer)
            for folder in ("helper", "Licenses"):
                for file in sorted((stage / folder).rglob("*")):
                    if file.is_file():
                        release.write(file, str(parent / file.relative_to(stage).as_posix()))
        archive.replace(output)
    print(output)


if __name__ == "__main__":
    main()
