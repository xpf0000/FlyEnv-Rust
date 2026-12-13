#!/usr/bin/python3
"""PHP's Core, tap and MacPorts rows. Only the private manager files are mutable."""
import json
import os
from pathlib import Path
import sys

manager = Path(sys.argv[0])
base = manager.parent
assert manager.name in ("port", "brew") and (base / "php-test").is_file()
args = sys.argv[1:]
with (base / "calls").open("a") as log:
    print(manager.name, *args, file=log)


def change():
    assert os.isatty(0) and os.isatty(1)
    with (base / "mutations").open("a") as log:
        print(manager.name, *args, file=log)
    if (base / "fail").is_file():
        sys.exit(7)


if manager.name == "port":
    if args == ["search", "--name", "--line", "--regex", "^php[0-9]*$"]:
        for name, version in [("php56", "5.6.40"), ("php84", "8.4.23"), ("php83", "8.3.32")]:
            print(f"{name}\t{version}\tlang www\tPHP: Hypertext Preprocessor")
        print("php99\t9.9\twww\tPHP: Hypertext Preprocessor")
        print("php98\t9.8\tlang www\tUnrelated package")
    elif args[0] in ("clean", "install", "uninstall"):
        change()
    else:
        sys.exit(2)
    sys.exit(0)

tap = "shivammathur/php"
active = base / "tap"
extension_tap = "shivammathur/extensions"
extensions = base / "extensions-tap"
core = "homebrew/core"
rows = {}
for source, rack, stable, installed in [
    (core, "php", "8.5.12", ["8.4.1", "8.4.2"]),
    (tap, "php", "8.5.11", []),
    (core, "php@8.4", "8.4.23", ["8.4.22"]),
    (tap, "php@8.4", "8.4.23", ["8.4.22"]),
]:
    name = source + "/" + rack
    rows[name] = dict(name=rack, full_name=rack if source == core else name,
                      versions=dict(stable=stable), installed=[dict(version=v) for v in installed],
                      linked_keg=installed[-1] if installed else None, tap=source, dependencies=[],
                      pinned=rack != "php", outdated=True)

if args == ["--prefix"]:
    print(base)
elif args == ["--cellar"]:
    print(base / "Cellar")
elif args == ["shellenv"]:
    print(f'export HOMEBREW_CELLAR="{base}/Cellar";')
elif args == ["tap"]:
    if active.exists():
        print(tap)
    if extensions.exists():
        print(extension_tap)
elif args == ["tap", extension_tap]:
    change()
    extensions.touch()
elif args == ["search", "--formula", r"/shivammathur\/extensions\/[\s\S]+8.4$/"]:
    assert extensions.exists()
    print(extension_tap + "/yaml@8.4")
    print(extension_tap + "/pecl_http@8.4")
    print(extension_tap + "/xdebug@8.4")
    print(extension_tap + "/redis@8.3")
    print("bad/repo/xdebug@8.4")
elif args == ["tap", tap]:
    change()
    active.touch()
elif args[:3] == ["search", "-q", "--formula"]:
    print("php@8.4")
    if active.exists():
        print(tap + "/php@8.4")
elif args[0] == "info" and args[-2:] == ["--json", "--formula"]:
    assert active.exists() or all(arg.startswith(core + "/") for arg in args[1:-2])
    print(json.dumps([rows[name] for name in args[1:-2]]))
elif args == ["info", "--json=v2", "--installed", "--formula"]:
    print(json.dumps(dict(formulae=[rows[core + "/php"], rows[tap + "/php@8.4"]])))
elif args[:3] == ["info", "--json=v2", "--formula"]:
    print(json.dumps(dict(formulae=[rows[name] for name in args[3:]])))
elif args[:3] == ["outdated", "--json=v2", "--formula"]:
    print(json.dumps(dict(formulae=[dict(name=rows[name]["name"]) for name in args[3:]])))
    sys.exit(1)
elif args[0] in ("install", "uninstall"):
    change()
else:
    sys.exit(2)
