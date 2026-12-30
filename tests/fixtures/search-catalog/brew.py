#!/usr/bin/python3
"""Private, offline Brew implementation for the search version pages and PTY."""
import json
import os
from pathlib import Path
import sys
import time

root = Path(sys.argv[0]).resolve().parent
if root.name != "controlled" or not root.parent.name.startswith("flyenv-search-brew-"):
    sys.exit(120)
module = (root / "fixture").read_text()
formula, version = {
    "meilisearch": ("meilisearch", "1.51.0"),
    "typesense": ("typesense/tap/typesense-server", "30.2"),
    "opensearch": ("opensearch", "2.19.0"),
}[module]
qualified = formula if "/" in formula else "homebrew/core/" + formula
tap, sibling, broken = "typesense/tap", "typesense/tap/typesense-server@29", "typesense/tap/typesense-server@28"
args = sys.argv[1:]
if not args:
    sys.exit(2)
with (root / "calls").open("a") as log:
    print(*args, file=log)
def gate(name):
    if not (root / ("hold-" + name)).exists():
        return
    (root / ("in-" + name)).touch()
    deadline = time.monotonic() + 20
    while (root / ("hold-" + name)).exists():
        if time.monotonic() >= deadline:
            (root / ("timeout-" + name)).touch()
            sys.exit(33)
        time.sleep(.05)


rack = formula.split("/")[-1]
receipt = root / "Cellar" / rack / version / "INSTALL_RECEIPT.json"
identity = tap if module == "typesense" else "homebrew/core"
if args == ["--prefix"]:
    print(root)
elif args == ["--cellar"]:
    print(root / "Cellar")
elif args[0] == "shellenv":
    print(f'export HOMEBREW_CELLAR="{root}/Cellar";')
elif args == ["tap"]:
    gate("tap")
    if (root / "tapped").is_file():
        print(tap)
elif args == ["tap", "typesense/homebrew-tap"] and module == "typesense":
    (root / "tapped").touch(exist_ok=False)
elif args[:3] == ["search", "-q", "--formula"]:
    if module == "typesense":
        print(sibling, broken, "elsewhere/tap/typesense-server@30", sep="\n")
    elif module == "meilisearch":
        print(formula)
elif args == ["info", "--json=v2", "--formula", qualified]:
    if (root / "metadata-failed").exists():
        sys.exit("isolated-upgrade-metadata-failed")
    assert receipt.exists()
    row = dict(name=rack, full_name=formula, tap=identity, versions=dict(stable=version),
               installed=[dict(version=version)], linked_keg=version, outdated=False)
    print(json.dumps(dict(formulae=[row], casks=[])))
elif args[:3] == ["info", "--json", "--formula"]:
    gate("info")
    requested = args[3:]
    if any(name not in (formula, qualified, sibling, broken) for name in requested):
        sys.exit("Unexpected family")
    if (root / "empty").exists():
        print("[]")
        sys.exit(0)
    if (root / "query-failed").exists() or broken in requested:
        sys.exit("isolated-metadata-rejected")
    if sibling in requested and (root / "restricted").exists():
        sys.exit(f"Error: Refusing to load formula {sibling} from untrusted tap {tap}.")
    rows = []
    for name in requested:
        current = name.removeprefix("homebrew/core/") if sys.version_info >= (3, 9) else name.replace("homebrew/core/", "")
        stable = "29.1" if name == sibling else version
        installed = [{"version": stable}] if name != sibling and (root / "installed").exists() else []
        rows.append(dict(name=current.split("/")[-1], full_name=current, versions=dict(stable=stable),
                         tap=tap if module == "typesense" else "homebrew/core", installed=installed,
                         linked_keg=stable if installed else None))
    print(json.dumps(rows))
elif args == ["trust", "--formula", sibling] and module == "typesense":
    if (root / "deny").exists():
        sys.exit(19)
    (root / "restricted").unlink()
elif args[0] in ("install", "uninstall") and args[1:] == ["--formula", "--verbose", qualified]:
    assert all(os.environ.get("HOMEBREW_" + key) == "1" for key in ("NO_AUTO_UPDATE", "NO_INSTALL_CLEANUP", "NO_ANALYTICS"))
    if module == "typesense":
        assert (root / "tapped").exists()
    (root / "waiting").write_text(args[0])
    print("isolated", args[0], qualified, flush=True)
    deadline = time.monotonic() + 35
    while (root / "pause").exists():
        if time.monotonic() > deadline:
            sys.exit(18)
        time.sleep(.05)
    path = root / "installed"
    if args[0] == "install":
        receipt.parent.mkdir(parents=True, exist_ok=False)
        receipt.write_text(json.dumps(dict(source=dict(tap=identity))))
        path.touch(exist_ok=False)
    else:
        receipt.unlink()
        receipt.parent.rmdir()
        path.unlink()
elif args[0] == "outdated":
    print('{"formulae":[],"casks":[]}')
else:
    sys.exit(2)
