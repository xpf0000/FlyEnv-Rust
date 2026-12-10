"""Check V1 behavior records against the pinned original tree and local artifacts."""
import argparse
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
TRACKER = ROOT / "docs/v1/MIGRATION-TRACKER.json"


def check(ledger, original):
    tree = subprocess.check_output(
        ["git", "-C", original, "ls-tree", "-rz", "--name-only", ledger["baseline"]]
    ).decode().split("\0")
    sources = set(tree)
    seen = set()
    for item in ledger["behaviors"]:
        name = item["id"]

        def require(condition, message):
            if not condition:
                raise ValueError(f"{name}: {message}")

        def local(path):
            parts = Path(path)
            require(not parts.is_absolute() and ".." not in parts.parts
                    and (ROOT / parts).is_file(), f"missing reference {path}")

        require(name and name not in seen, "empty or duplicate ID")
        seen.add(name)
        require(item["owner"] and item["depends"] is not None, "missing owner or dependencies")
        require(item["source"] and all(s in sources for s in item["source"]), "original source")
        local(item["acceptance"])
        state = item["status"]
        require(state in {"MISSING", "IN_PROGRESS", "IMPLEMENTED", "VERIFIED", "BLOCKED", "N/A"}, "status")
        require(item["strategy"] in {"REUSE", "ADAPT", "ALREADY_FIXED", "REDESIGN", "DEFERRED", "NOT_APPLICABLE"}, "strategy")
        if item["strategy"] == "DEFERRED":
            local(item["approval"])
        for path in item["implementation"] + item["evidence"] + list(item["reviews"].values()):
            local(path)
        platforms = item["platforms"]
        require(set(platforms) == {"macos", "windows", "linux"}, "platform coverage")
        require(all(p in {"OS_VERIFIED", "FIXTURE_VERIFIED", "COMPILED_ONLY", "NOT_RUN", "N/A"}
                    for p in platforms.values()), "platform state")
        if state in {"IMPLEMENTED", "VERIFIED"}:
            require(item["implementation"] and item["reviews"].get("pre"), "missing implementation or pre-review")
        if state == "VERIFIED":
            require(item["reviews"].get("post") and item["evidence"]
                    and "OS_VERIFIED" in platforms.values(), "missing verified workflow or post-review")
            for finding in item["findings"]:
                require(finding["resolution"].strip(), "open review finding")
    if not seen:
        raise ValueError("empty behavior ledger")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", type=Path, default=ROOT.parent / "FlyEnv")
    try:
        check(json.loads(TRACKER.read_text()), parser.parse_args().original)
    except (OSError, KeyError, ValueError, TypeError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
    print("Migration behavior references checked")
