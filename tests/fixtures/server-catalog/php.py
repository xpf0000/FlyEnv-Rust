#!/usr/bin/python3
"""PHP's Core, tap and MacPorts rows. Only the private manager files are mutable."""
import json
import os
from pathlib import Path
import shutil
import sys
import time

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
    hold = base / ("hold-" + manager.name)
    if hold.is_file():
        (base / (manager.name + "-waiting")).touch()
        print(f"{manager.name} waiting for input", flush=True)
        try:
            assert input() == "continue"
        except KeyboardInterrupt:
            sys.exit(130)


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
formula_test = (base / "formula-writes").is_file()
for source, rack, stable, installed in [
    (core, "php", "8.5.12", ["8.4.1", "8.4.2"]),
    (tap, "php", "8.5.11", []),
    (core, "php@8.4", "8.4.23", ["8.4.22"]),
    (tap, "php@8.4", "8.4.23", ["8.4.22"]),
]:
    name = source + "/" + rack
    # Extension fixtures have a single core PHP keg, not two sources for one rack.
    if (base / "extensions-updates").exists() and source == tap:
        installed = []
    if formula_test and rack == "php@8.4":
        installed = []
        for keg in (base / "Cellar" / rack).glob("*/INSTALL_RECEIPT.json"):
            if json.loads(keg.read_text())["source"]["tap"] == source:
                installed.append(keg.parent.name)
    rows[name] = dict(name=rack, full_name=rack if source == core else name,
                      versions=dict(stable=stable), installed=[dict(version=v) for v in installed],
                      linked_keg=installed[-1] if installed else None, tap=source, dependencies=[],
                      pinned=rack != "php", outdated=True)

extension_rows = {}
if (base / "extensions-updates").is_file() and extensions.exists():
    for rack, library in [("yaml@8.4", "yaml.so"), ("xdebug@8.4", "xdebug.so"),
                          ("pecl_http@8.4", "http.so"), ("phpredis@8.4", "redis.so")]:
        name = extension_tap + "/" + rack
        directory = base / "Cellar" / rack
        installed = [v for v in ("1.0", "1.1", "2.0") if (directory / v / "INSTALL_RECEIPT.json").is_file()]
        extension_rows[name] = library
        rows[name] = dict(name=rack, full_name=name, tap=extension_tap, versions=dict(stable="2.0"),
                          installed=[dict(version=v) for v in installed], dependencies=[], pinned=False, revision=1,
                          outdated=bool(installed) and "2.0" not in installed)


def change_extension(name):
    action = args[0]
    expected = [action] + ([] if action == "cleanup" else ["--formula"]) + ["--verbose", name]
    assert args == expected
    assert os.getenv("HOMEBREW_NO_AUTO_UPDATE") == os.getenv("HOMEBREW_NO_ANALYTICS") == "1"
    change()
    if action == "install" and (base / "fail-extension-install").exists():
        sys.exit(7)
    rack = rows[name]["name"]
    directory = base / "Cellar" / rack
    if action == "cleanup":
        assert len(rows[name]["installed"]) > 1
        for item in rows[name]["installed"][:-1]:
            old = directory / item["version"]
            (old / "INSTALL_RECEIPT.json").unlink()
            old.rmdir()
        return
    keg = directory / "2.0"
    modules = keg / "lib/php/modules"
    modules.mkdir(parents=True, exist_ok=True)
    (keg / "INSTALL_RECEIPT.json").write_text(json.dumps({"source": {"tap": extension_tap}}))
    if not (base / "extensions-no-library").exists():
        (keg / "lib/first.so").write_text("ignore")
        (modules / extension_rows[name]).write_text(rack + " 2.0")
    opt = base / "opt" / rack
    opt.parent.mkdir(exist_ok=True)
    if opt.is_symlink():
        opt.unlink()
    opt.symlink_to(keg, target_is_directory=True)


if args == ["--prefix"]:
    print(base)
elif args == ["--cellar"]:
    print(base / "Cellar")
elif args == ["shellenv"]:
    print(f'export HOMEBREW_CELLAR="{base}/Cellar";')
elif args == ["tap"]:
    deadline = time.monotonic() + 15
    while (base / "hold-catalog").exists():
        if time.monotonic() >= deadline:
            sys.exit(8)
        time.sleep(0.05)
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
    if extension_rows:
        print(extension_tap + "/phpredis@8.4")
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
    names = args[1:-2]
    assert active.exists() or all(name.startswith(core + "/") for name in names)
    for name in names:
        if name.startswith(tap + "/") and (base / ("restricted-" + rows[name]["name"])).exists():
            if len(names) == 1 and name.endswith("@8.4"):
                print("Warning: Fixture PHP catalog warning mentions an untrusted tap other/example.", file=sys.stderr)
            sys.exit(f"Error: Refusing to load formula {name} from untrusted tap {tap}.\n"
                     f"Run `brew trust --formula {name}` or `brew trust {tap}` to trust it.")
    print(json.dumps([rows[name] for name in names]))
elif args == ["trust", extension_tap]:
    change()
    if (base / "fail-extension-trust").exists():
        sys.exit(9)
elif args[0] == "trust":
    assert args[:2] == ["trust", "--formula"] and len(args) == 3
    assert args[2] in (tap + "/php", tap + "/php@8.4")
    change()
    deadline = time.monotonic() + 30
    while (base / "hold-trust").exists():
        if time.monotonic() >= deadline:
            sys.exit(8)
        time.sleep(0.05)
    (base / ("restricted-" + rows[args[2]]["name"])).unlink(missing_ok=True)
elif args == ["info", "--json=v2", "--installed", "--formula"]:
    installed = [rows[core + "/php"]]
    installed.extend(rows[name] for name in (core + "/php@8.4", tap + "/php@8.4")
                     if rows[name]["installed"])
    installed.extend(rows[name] for name in extension_rows if rows[name]["installed"])
    print(json.dumps(dict(formulae=installed)))
elif args[:3] == ["info", "--json=v2", "--formula"]:
    print(json.dumps(dict(formulae=[rows[name] for name in args[3:]])))
elif args[:3] == ["outdated", "--json=v2", "--formula"]:
    outdated = [dict(name=rows[name]["name"]) for name in args[3:] if rows[name]["outdated"]]
    print(json.dumps(dict(formulae=outdated)))
    sys.exit(1 if outdated else 0)
elif args[0] in ("install", "upgrade", "cleanup") and args[-1] in extension_rows:
    change_extension(args[-1])
elif formula_test and args[0] in ("install", "uninstall"):
    action = args[0]
    assert args == [action, "--formula", "--verbose", core + "/php@8.4"]
    assert os.getenv("HOMEBREW_NO_AUTO_UPDATE") == "1"
    change()
    keg = base / "Cellar/php@8.4/8.4.23"
    if action == "install":
        keg.mkdir(parents=True)
        (keg / "INSTALL_RECEIPT.json").write_text(json.dumps({"source": {"tap": core}}))
        fpm = keg / "sbin/php-fpm"
        fpm.parent.mkdir()
        fpm.write_text("#!/bin/sh\nprintf 'PHP 8.4.23 (fpm-fcgi)\\n'\n")
        fpm.chmod(0o700)
    else:
        shutil.rmtree(keg)
elif args[0] in ("install", "uninstall"):
    change()
else:
    sys.exit(2)
