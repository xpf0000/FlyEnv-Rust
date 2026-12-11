"""Seed an existing pgAdmin 9.17 software release in an isolated test application's managed directory."""
import base64
import csv
import ctypes
import hashlib
import os
from pathlib import Path
import subprocess
import sys

root, interpreter, installed = map(Path, sys.argv[1:])
assert root.is_dir() and (root / "initialized").is_file() and not (root / "deployment").exists()
release = root / "packages" / "venv-fixture"
release.parent.mkdir(exist_ok=True)
subprocess.run([interpreter, "-I", "-m", "venv", "--copies", "--without-pip", release], check=True)
lib = Path(subprocess.check_output([release / "bin/python", "-c", "import sysconfig;print(sysconfig.get_path('purelib'))"], text=True).strip())
dist = installed / 'pgadmin4-9.17.dist-info'
with (dist / "RECORD").open(newline="") as inputs:
    for name, digest, _ in csv.reader(inputs):
        rel = Path(name)
        if not rel.parts or rel.parts[0] not in {"pgadmin4", dist.name} or ".." in rel.parts:
            continue
        if not digest.startswith("sha256=") or rel.name in {"config_local.py", "config_system.py", "config_distro.py", "direct_url.json"}:
            continue
        if rel.suffix in {".db", ".pyc"} or "__pycache__" in rel.parts:
            continue
        src, dst = installed / rel, lib / rel
        assert src.resolve() == src
        got = base64.urlsafe_b64encode(hashlib.sha256(src.read_bytes()).digest()).decode().rstrip("=")
        assert got == digest.removeprefix("sha256="), f"Modified pgAdmin distribution file: {rel}"
        dst.parent.mkdir(parents=True, exist_ok=True)
        if sys.platform == 'darwin':
            if ctypes.CDLL(None, use_errno=True).clonefile(os.fsencode(src), os.fsencode(dst), 0):
                raise OSError(ctypes.get_errno(), f"Could not clone software file {rel}")
        else:
            import shutil
            shutil.copyfile(src, dst)
# The private release takes precedence; only the already installed dependency software is shared.
(lib / "test_dependencies.pth").write_text(str(installed) + "\n")
(root / "deployment").write_text(release.name)
