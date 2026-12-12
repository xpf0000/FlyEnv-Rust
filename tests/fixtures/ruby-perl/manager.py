#!/usr/bin/env python3
"""Serve only the read-only Ruby/Perl catalogs from the paired renderer input."""
import json
from pathlib import Path
import re
import sys

exe = Path(sys.argv[0])
args = sys.argv[1:]
snapshot = json.loads((exe.parent / "fixture.json").read_text())
with (exe.parent / "calls").open("a") as log:
    print(exe.name, *args, file=log)

if exe.name == "brew":
    if args == ["shellenv"]:
        print(f'export HOMEBREW_CELLAR="{exe.parent}/Cellar";')
    elif args == ["--cellar"]:
        print(exe.parent / "Cellar")
    elif args == ["--prefix"]:
        print(exe.parent)
    elif args == ["search", "-q", "--formula", "/^ruby@[0-9.]+$/"] and snapshot["module"] == "ruby":
        print("ruby@3.3")
    elif args[:3] == ["info", "--json", "--formula"]:
        versions = {r["name"]: r["version"] for r in snapshot["brew"]}
        print(json.dumps([dict(full_name=name, versions=dict(stable=versions[name]), installed=[])
                          for name in args[3:]]))
    else:
        sys.exit(2)
elif exe.name == "port":
    if args[:4] == ["search", "--name", "--line", "--regex"]:
        category, description = {
            "ruby": ("lang ruby", "Powerful and clean object-oriented scripting language"),
            "perl": ("lang", "Practical Extraction and Report Language"),
        }[snapshot["module"]]
        for row in snapshot["port"]:
            if re.fullmatch(args[4], row["name"]):
                print(row["name"], row["version"], category, description, sep="\t")
    elif args[0] == "installed":
        print("None of the specified ports are installed.")
    else:
        sys.exit(2)
else:
    sys.exit(2)
