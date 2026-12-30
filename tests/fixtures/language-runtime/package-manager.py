#!/usr/bin/env python3
"""Writable Brew and Port fixtures. All mutations are in a private test prefix."""
import json
import os
from pathlib import Path
import sys
import time

exe = Path(sys.argv[0])
base = exe.parent
if not (base / "catalog-fixture.json").is_file() or exe.name not in ("brew", "port"):
    sys.exit(120)
data = json.loads((base / "catalog-fixture.json").read_text())
args = sys.argv[1:]
command = " ".join([exe.name, *args])
with (base / "calls").open("a") as log:
    print(command, file=log)
name, tool = data["formula"], data["port"]
keg = base / "Cellar" / name / data["version"]
binary = keg / "bin" / data["executable"]
receipt = keg / "INSTALL_RECEIPT.json"
row = dict(name=name, full_name=name, tap="homebrew/core", versions=dict(stable=keg.name),
           installed=[dict(version=keg.name)] if receipt.exists() else [], outdated=False)
if args[0] in ("install", "uninstall", "clean"):
    if not (os.isatty(0) and os.isatty(1) and os.getuid() != 0):
        sys.exit(121)
    with (base / "pty").open("a") as log:
        print(command, file=log)
    print("Private PTY", command, flush=True)
if command == "brew --prefix":
    print(base)
elif command == "brew --cellar":
    print(base / "Cellar")
elif args[0] == "shellenv":
    print(f'export HOMEBREW_CELLAR="{base}/Cellar";')
elif command == data.get("search"):
    print(name)
elif command == data["info"]:
    rows = [row]
    if data.get("search"):
        rows.insert(0, dict(full_name=data["module"], versions=dict(stable=data["stable"]), installed=[]))
    print(json.dumps(rows))
elif command in (f"brew info --json=v2 --formula homebrew/core/{name}",
                 "brew info --json=v2 --installed --formula"):
    print(json.dumps(dict(formulae=[row])))
elif command == f"brew outdated --json=v2 --formula homebrew/core/{name}":
    print(json.dumps(dict(formulae=[])))
elif command in (f"brew install --formula --verbose homebrew/core/{name}",
                 f"brew uninstall --formula --verbose homebrew/core/{name}"):
    for flag in ("NO_AUTO_UPDATE", "NO_ANALYTICS", "NO_INSTALL_CLEANUP"):
        assert os.environ["HOMEBREW_" + flag] == "1"
    if args[0] == "install":
        time.sleep(.8)
        binary.parent.mkdir(parents=True)
        receipt.write_text(json.dumps(dict(source=dict(tap="homebrew/core"))))
        binary.write_text('#!/bin/sh\n[ "$*" = "' + data["arg"] + '" ] || exit 1\necho "' + data["banner"] + '" >&2\n')
        binary.chmod(0o700)
    else:
        binary.unlink()
        binary.parent.rmdir()
        receipt.unlink()
        keg.rmdir()
elif command == data["port_search"]:
    print(tool, data["port_version"], data["category"], data["description"], sep="\t")
    print(data["ignored"], "26.2.5", data["category"], "Unrelated port", sep="\t")
elif command == "port installed ruby33":
    print("The following ports are currently installed:\n  ruby33 @3.3.5_0 (active)")
elif command == f"port clean -v {tool}":
    if (base / "fail-clean").exists():
        sys.exit(23)
elif command in (f"port install -v {tool}", f"port uninstall --follow-dependents -v {tool}"):
    (base / "port-action").write_text(args[0])
else:
    sys.exit(2)
