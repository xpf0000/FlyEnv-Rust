"""Create isolated clusters for tests that must configure a private port before first start."""
from pathlib import Path
import shutil
import subprocess


def prepare_cluster(binary: Path, directory: Path):
    directory.mkdir(mode=0o700, parents=True, exist_ok=True)
    if directory.is_symlink() or any(directory.iterdir()):
        raise ValueError("Expected an empty private test directory")
    subprocess.run([binary.with_name("initdb"), "-D", directory, "-U", "root", "--locale=C",
                    "--encoding=UTF8", "--auth-local=trust", "--auth-host=scram-sha-256"],
                   env={"HOME": str(directory), "LC_ALL": "C", "PATH": "/usr/bin:/bin"},
                   check=True, timeout=90, stdout=subprocess.DEVNULL)
    shutil.copyfile(directory / "postgresql.conf", directory / "postgresql.conf.default")
    major = (directory / "PG_VERSION").read_text().strip()
    (directory / ".flyenv-owned").write_text(f"postgresql {major}\n")
