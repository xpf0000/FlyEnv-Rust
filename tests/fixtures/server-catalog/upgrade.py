#!/usr/bin/env python3
"""Controlled command boundary for a private Composer Cellar. Never invoke another manager."""
import json
import os
from pathlib import Path
import sys
import time

exe = Path(sys.argv[0])
base = exe.parent
assert exe.name == "brew" and (base / "upgrade-test").exists()
args = sys.argv[1:]
name = "homebrew/core/composer"
with (base / "calls").open("a") as log:
    print(*args, file=log)
rack = base / "Cellar/composer"
versions = sorted(item.name for item in rack.iterdir() if item.is_dir())
row = dict(name="composer", full_name="composer", tap="homebrew/core", installed=[dict(version=v) for v in versions],
           versions=dict(stable="2.8.7"), outdated="2.8.7" not in versions, dependencies=[])
linked = base / "var/homebrew/linked/mysql"
installed = [row]
if (base / "opt/mysql").exists():
    row["conflicts_with"] = ["mysql"]
    installed.append(dict(name="mysql", full_name="mysql", tap="homebrew/core", installed=[dict(version="9.6.0")],
                          linked_keg="9.6.0" if linked.exists() else None, dependencies=[], outdated=False))
if args == ["unlink", "--formula", "homebrew/core/mysql"]:
    assert os.isatty(0) and linked.is_symlink()
    if (base / "unlink-fail").exists():
        sys.exit(9)
    linked.unlink()
elif args == ["--prefix"]:
    print(base)
elif args == ["--cellar"]:
    if (base / "pause").exists() and (base / "queried").exists():
        (base / "at-final-check").touch()
        deadline = time.monotonic() + 10
        while (base / "pause").exists() and time.monotonic() < deadline:
            time.sleep(0.02)
    print(base / ("changed" if (base / "moved").exists() and (base / "queried").exists() else "Cellar"))
elif args == ["shellenv"]:
    print(f'export HOMEBREW_CELLAR="{base}/Cellar";')
elif args == ["info", "--json", "--formula", "nginx"]:
    print(json.dumps([dict(name="nginx", full_name="nginx", versions=dict(stable="1.28.0"), installed=[])]))
elif args == ["info", "--json", "--formula", "composer"]:
    if (base / "refreshing").exists():
        time.sleep(1.4)
        (base / "refreshing").unlink()
    if (base / "broken").exists():
        sys.exit(14)
    print(json.dumps([row]))
elif args == ["info", "--json=v2", "--installed", "--formula"]:
    print(json.dumps(dict(formulae=installed)))
elif args == ["info", "--json=v2", "--formula", name]:
    (base / "queried").touch()
    print(json.dumps(dict(formulae=[row])))
elif args == ["outdated", "--json=v2", "--formula", name]:
    print(json.dumps(dict(formulae=[dict(name="composer")] if row["outdated"] else [])))
    sys.exit(int(row["outdated"]))
elif args in (["upgrade", "--formula", "--verbose", name], ["cleanup", "--verbose", name]):
    assert os.isatty(0) and os.isatty(1)
    assert os.getenv("HOMEBREW_NO_AUTO_UPDATE") == os.getenv("HOMEBREW_NO_ANALYTICS") == "1"
    mode = (base / "upgrade-test").read_text().strip()
    with (base / "mutations").open("a") as log:
        print(*args, os.getenv("HOMEBREW_NO_INSTALL_CLEANUP", "absent"), file=log)
    if mode == "input":
        print("Continue? [y/n]", flush=True)
        (base / "ready").touch()
        answer = input()
        (base / "answer").write_text(answer)
        assert answer == "y"
        (base / "refreshing").touch()
    if mode == "wait":
        (base / "waiting").touch()
        time.sleep(45)
        sys.exit(15)
    if mode == "fail":
        print("Homebrew operation failed", flush=True)
        sys.exit(7)
    if mode == "refresh-failure":
        (base / "broken").touch()
    if args[0] == "upgrade":
        dest = rack / "2.8.7"
        dest.mkdir()
        (dest / "INSTALL_RECEIPT.json").write_bytes((rack / versions[0] / "INSTALL_RECEIPT.json").read_bytes())
    else:
        for version in versions[:-1]:
            (rack / version / "INSTALL_RECEIPT.json").unlink()
            (rack / version).rmdir()
    print("Done", flush=True)
else:
    sys.exit(2)
