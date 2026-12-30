"""Check V1 migration record consistency against the fixed original and local artifacts."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess
import sys

import migration_acceptance as acceptance
import migration_parity as parity

ROOT = Path(__file__).resolve().parents[1]
RECORDS = ROOT / "docs/v1"
BASELINE = parity.BASELINE
BEHAVIOR_DIRECTORY = Path("docs/v1/migration")
MAX_BEHAVIOR_FILE_KIB = 32
MAX_BEHAVIOR_FILE_BYTES = MAX_BEHAVIOR_FILE_KIB * 1024
PLATFORMS = {"macos", "windows", "linux"}
RUN_STATES = {"OS_VERIFIED", "FIXTURE_VERIFIED", "COMPILED_ONLY"}
# Bind the exact inputs embedded by include_str! or TSX imports to the
# implementation digest. They cannot stand in for the consuming code.
EMBEDDED_INPUTS = (
    ("ME-UI", {"src/components/Conf/CommonFields.tsx", "src/modules/MeiliSearch/Common.tsx"},
        {"assets/icons/element-plus/Folder.svg"}),
    ("RR6", {"crates/modules/interpreters/src/roadrunner_service.rs"},
        {"crates/modules/interpreters/src/roadrunner.yaml"}),
    ("HLP02", {"crates/platform/build.rs"}, {"helper-go/build-darwin.sh"}),
    ("HLP02", {"crates/platform/build.rs", "crates/platform/src/elevation/prompt.rs"},
        {"crates/platform/src/elevation/prompt/build.sh",
         "crates/platform/src/elevation/prompt/main.applescript",
         "crates/platform/src/elevation/prompt/Icon.icns"}),
    ("HLP02", {"crates/platform/src/elevation.rs"},
        {"crates/platform/src/install-helper.sh",
         "crates/platform/src/helper/flyenv-helper-init.sh",
         "crates/platform/src/helper/com.flyenv.helper.plist"}),
    ("HLP02", {"crates/platform/src/helper/linux.rs"},
        {"crates/platform/src/helper/linux-install.sh"}),
    ("HLP05", {"crates/platform/src/windows_helper.rs"},
        {"crates/platform/src/windows_helper/ActionPipe.cs",
         "crates/platform/src/windows_helper/HostsFile.cs",
         "crates/platform/src/windows_helper/broker.ps1",
         "crates/platform/src/windows_helper/child.ps1",
         "crates/platform/src/windows_helper/disable.ps1",
         "crates/platform/src/windows_helper/health.ps1",
         "crates/platform/src/windows_helper/install.ps1",
         "crates/platform/src/windows_helper/login.ps1",
         "crates/platform/src/windows_helper/path.ps1",
         "crates/platform/src/windows_helper/certificate.ps1",
         "crates/platform/src/windows_helper/shell.ps1",
         "crates/platform/src/windows_helper/fly-env.ps1",
         "crates/platform/src/windows_helper/recover.ps1",
         "crates/platform/src/windows_helper/runner.ps1",
         "crates/platform/src/windows_helper/stop.ps1",
         "crates/platform/src/windows_helper/task.ps1"}),
    ("HLP05", {"crates/platform/src/windows_environment/native.rs"},
        {"crates/platform/src/windows_environment/broadcast.ps1",
         "crates/platform/src/windows_environment/path-read.ps1",
         "crates/platform/src/windows_environment/shell-user.ps1",
         "crates/platform/src/windows_environment/variables.ps1"}),
    ("HLP05", {"crates/core/src/language_projects/shell/bash.rs"},
        {"crates/core/src/language_projects/shell/fly-env.sh"}),
    ("HLP05", {"crates/modules/tools/src/windows_env/native.rs"},
        {"crates/modules/tools/src/windows_env/sysdm.ps1"}),
    ("HLP05", {"crates/modules/php/src/windows.rs"},
        {"crates/modules/php/src/cacert.pem"}),
    ("HLP05", {"crates/modules/php/src/disabled.rs"},
        {"crates/modules/php/src/disable-functions.txt"}),
    ("HLP06", {"crates/modules/tools/src/port/windows.rs"},
        {"crates/modules/tools/src/port/list.ps1",
         "crates/modules/tools/src/port/tcp.ps1"}),
    (
        "hosts.split-dns",
        {"crates/platform/src/elevation.rs"},
        {"crates/platform/src/install-helper.sh", "crates/platform/src/helper/flyenv-helper-init.sh",
         "crates/platform/src/helper/com.flyenv.helper.plist"},
    ),
    (
        "hosts.nginx-sites",
        {"crates/modules/hosts/src/nginx.rs", "src/modules/Hosts/SiteRewrite.tsx"},
        {"contracts/site-rewrites.json"},
    ),
    (
        "hosts.nginx-sites",
        {"crates/modules/nginx/src/prepare.rs"},
        {"crates/modules/nginx/src/macos/nginx.conf.in", "crates/modules/nginx/src/macos/nginx-legacy.conf.in"},
    ),
)


def require(condition, message):
    if not condition:
        raise ValueError(message)


def nonblank(value):
    return isinstance(value, str) and bool(value.strip())


def strings(value):
    return isinstance(value, list) and all(nonblank(item) for item in value)


def check_baseline(value):
    require(value == BASELINE, "baseline must equal the full fixed original commit " + BASELINE)


def artifact(root, path, prefix=None, suffix=None):
    require(nonblank(path), "empty reference")
    relative = Path(path)
    require(not relative.is_absolute() and ".." not in relative.parts and path == relative.as_posix(),
            f"invalid reference {path}")
    if prefix:
        require(relative.is_relative_to(prefix), f"{path} must be under {prefix}")
    if suffix:
        require(path.endswith(suffix), f"{path} must end in {suffix}")
    actual = (root / relative).resolve()
    require(actual == root.resolve() / relative, f"indirect reference {path}")
    require(actual.is_file() and actual.stat().st_size > 0, f"missing or empty reference {path}")
    # Logs may be large and supplementary evidence may be binary.
    with actual.open("rb") as stream:
        require(any(chunk.strip() for chunk in iter(lambda: stream.read(65536), b"")), f"blank reference {path}")
    return actual


def check_inventory(catalog, sources, root=ROOT):
    check_baseline(catalog["baseline"]["legacy"])
    entries = catalog["entries"]
    require(isinstance(entries, list) and entries, "empty inventory")
    ids = set()
    groups = Counter()
    for entry in entries:
        name = entry["id"]
        require(nonblank(name) and "." in name and name not in ids, f"duplicate or invalid inventory ID {name}")
        ids.add(name)
        groups[name.split(".", 1)[0]] += 1
        src = entry["source"]
        require(src in sources, f"{name}: missing original source {src}")
        targets = list(entry.get("entryPoints", {}).values())
        if "page" in entry:
            targets.append(entry["page"])
        for target in targets:
            resolved = str(Path(src).parent / target)
            require(resolved in sources, f"{name}: missing original entry point {resolved}")
        if "current" in entry:
            artifact(root, entry["current"])
        evidence = entry.get("v1Evidence", [])
        require(strings(evidence), f"{name}: invalid native evidence references")
        for path in evidence:
            artifact(root, path, "docs/v1/evidence")
    require(dict(groups) == catalog["counts"], "inventory counts differ from entries")
    for kind, pattern in [("module", r"src/render/components/[^/]+/Module\.ts"),
                          ("tool", r"src/render/components/Tools/[^/]+/Module\.ts")]:
        registered = {s for s in sources if re.fullmatch(pattern, s)}
        recorded = [e["source"] for e in entries if e["id"].startswith(kind + ".")]
        require(set(recorded) == registered and len(recorded) == len(registered),
                f"{kind} inventory differs from fixed registration glob")


def check_reviews(item, root, complete):
    reviews = item["reviews"]
    require(isinstance(reviews, dict) and reviews.keys() <= {"pre", "post"}, "invalid review stages")
    for stage, path in reviews.items():
        artifact(root, path, "docs/v1/reviews", "-" + stage + ".md")
    if not complete:
        return
    required = ["pre", "post"] if item["status"] == "VERIFIED" else ["pre"]
    for stage in required:
        require(stage in reviews, "missing " + stage + " review")
        decision = item.get("reviewDecisions", {}).get(stage, {})
        reviewer = decision.get("reviewer")
        require(nonblank(reviewer) and reviewer.strip().casefold() != item["owner"].strip().casefold()
                and decision.get("result") == "APPROVED", f"no independent approved {stage} review")
        body = (root / reviews[stage]).read_text()
        require(item["id"] in body and reviewer in body, f"{stage} review omits behavior ID or reviewer")
    findings = item.get("findings")
    require(isinstance(findings, list), "missing review findings list")
    for finding in findings:
        stage = finding.get("stage", "pre")
        require(stage in {"pre", "post"}, "unknown finding stage")
        if stage in required:
            resolution = finding.get("resolution")
            require(nonblank(resolution) and resolution.strip().upper() not in {"OPEN", "PENDING", "TODO"} and
                    str(finding.get("status", "RESOLVED")).upper() in {"RESOLVED", "CLOSED"},
                    f"open {stage}-review finding")


def check_runs(item):
    platforms = item["platforms"]
    require(set(platforms) == PLATFORMS and set(platforms.values()) <= RUN_STATES | {"NOT_RUN", "N/A"},
            "invalid platform states")
    executed = {os for os, state in platforms.items() if state in RUN_STATES}
    runs = item.get("platformRuns", {})
    require(isinstance(runs, dict) and set(runs) == executed, "each executed platform needs its own run record")
    used = set()
    for os, run in runs.items():
        path = run["artifact"]
        require(path in item["evidence"] and path not in used, f"{os}: missing or reused execution artifact")
        require(nonblank(run.get("command")) and type(run.get("exitCode")) is int and run["exitCode"] == 0,
                f"{os}: missing command or unsuccessful execution")
        require(os in Path(path).parts, f"{os}: artifact must be filed under the executed platform")
        used.add(path)
    if item["status"] == "VERIFIED":
        require("OS_VERIFIED" in platforms.values(), "no verified OS workflow")


def check_item(item, sources, root):
    require(nonblank(item["owner"]) and strings(item["depends"]), "missing owner or dependencies")
    require(strings(item["source"]) and item["source"] and set(item["source"]) <= sources, "missing original source")
    artifact(root, item["acceptance"], "docs/v1/modules", ".md")
    state = item["status"]
    require(state in {"MISSING", "IN_PROGRESS", "IMPLEMENTED", "VERIFIED", "BLOCKED", "N/A"}, "unknown status")
    strategy = item["strategy"]
    require(strategy in {"REUSE", "ADAPT", "ALREADY_FIXED", "REDESIGN", "DEFERRED", "NOT_APPLICABLE"}, "unknown strategy")
    complete = state in {"IMPLEMENTED", "VERIFIED"}
    if strategy == "DEFERRED":
        require(not complete, "deferred item cannot be implemented or verified")
        approval = json.loads(artifact(root, item["approval"], "docs/v1/approvals", ".json").read_text())
        require(approval.get("behavior") == item["id"] and approval.get("decision") == "DEFERRED"
                and approval.get("approvedBy") == "user" and nonblank(approval.get("source"))
                and nonblank(approval.get("statement")), "missing scoped user deferral")
    require(strings(item["implementation"]), "invalid implementation list")
    embedded = set()
    for behavior, consumers, inputs in EMBEDDED_INPUTS:
        if item["id"] == behavior and consumers.issubset(item["implementation"]):
            embedded.update(inputs)
    for path in item["implementation"]:
        artifact(root, path)
        rel = Path(path)
        native = ((path == "App.tsx" or rel.parts[0] in {"src", "crates", "ext", "plugins"})
                  and rel.suffix in {".tsx", ".ts", ".rs", ".json", ".toml"})
        helper = (rel.parts[0] == "helper-go" and rel.suffix == ".go"
                  and not rel.name.endswith("_test.go") and "testdata" not in rel.parts)
        require(native or helper or path in embedded,
                f"invalid native implementation {path}")
    require(not complete or item["implementation"], "missing implementation")
    require(strings(item["evidence"]), "invalid evidence list")
    for path in item["evidence"]:
        artifact(root, path, "docs/v1/evidence")
    check_reviews(item, root, complete)
    check_runs(item)


def check_behaviors(items, sources, root):
    require(isinstance(items, list) and items, "empty behavior ledger")
    seen = set()
    for item in items:
        name = item["id"]
        require(nonblank(name) and name not in seen, f"empty or duplicate behavior ID {name}")
        seen.add(name)
        try:
            check_item(item, sources, root)
        except (KeyError, ValueError, TypeError, OSError) as error:
            raise ValueError(f"{name}: {error}") from error


def load_behaviors(root, locations=None):
    old_tracker = root / BEHAVIOR_DIRECTORY.parent / "MIGRATION-TRACKER.json"
    require(not old_tracker.exists() and not old_tracker.is_symlink(),
            f"{old_tracker.relative_to(root)}: put behavior records in {BEHAVIOR_DIRECTORY}/ by work package")
    paths = sorted((root / BEHAVIOR_DIRECTORY).rglob("*.json"))
    require(paths, "empty migration directory")
    behaviors = []
    for path in paths:
        relative = path.relative_to(root)
        parts = relative.relative_to(BEHAVIOR_DIRECTORY).parts
        require(len(parts) <= 2, f"{relative}: expected a package or package/topic JSON file")
        package = path.stem if len(parts) == 1 else parts[0]
        record = artifact(root, relative.as_posix(), BEHAVIOR_DIRECTORY, ".json")
        require(record.stat().st_size <= MAX_BEHAVIOR_FILE_BYTES,
                f"{relative}: exceeds {MAX_BEHAVIOR_FILE_KIB} KiB, split this package by topic")
        try:
            entries = json.loads(record.read_text(encoding="utf-8"), object_pairs_hook=acceptance.read_unique)
        except ValueError as error:
            raise ValueError(f"{relative}: {error}") from error
        require(isinstance(entries, list) and entries, f"{relative}: expected a nonempty behavior array")
        for item in entries:
            require(isinstance(item, dict) and item.get("acceptance") == f"docs/v1/modules/{package}.md",
                    f"{relative}: record must refer to docs/v1/modules/{package}.md")
        if locations is not None:
            locations.update({i["id"]: str(relative) for i in entries})
        behaviors.extend(entries)
    return behaviors


def check_mailpit_fields(vue, typescript):
    """Compare the FlyEnv form declaration, without interpreting Mailpit engine options."""
    rows = re.findall(r"name: '(MP_\w+)',\s+value: '([^']*)',(.*?)\n    }", vue, re.S)
    require(len(rows) == 44, "cannot identify pinned Mailpit form fields")
    expected = {
        "defaults": [(key, value) for key, value, _ in rows],
        "files": [key for key, _, body in rows if "isFile: true" in body],
        "booleans": [key for key, _, body in rows if "options:" in body],
    }
    for name, pattern in (("defaults", r"(\{.*?\})"),
                          ("files", r"new Set\((\[.*?\])\)"),
                          ("booleans", r"(\[.*?\])")):
        match = re.search(rf"^export const {name}\s*=\s*{pattern}", typescript, re.M | re.S)
        require(match, f"missing Mailpit {name} declaration")
        actual = json.loads(match[1], object_pairs_hook=list)
        if actual != expected[name]:
            mismatch = next((i for i, pair in enumerate(zip(actual, expected[name]))
                             if pair[0] != pair[1]), min(len(actual), len(expected[name])))
            raise ValueError(f"Mailpit {name} differ from pinned Config.vue at item {mismatch + 1}: "
                             f"expected {expected[name][mismatch:mismatch+1]}, got {actual[mismatch:mismatch+1]}")


def check(original, target=None):
    tree = parity.git(original, "ls-tree", "-rzl", BASELINE)
    sources = set()
    for blob in tree.split(b"\0"):
        if blob:
            header, path = blob.split(b"\t", 1)
            mode, kind, _, size = header.split()
            if mode in {b"100644", b"100755"} and kind == b"blob" and int(size) > 0:
                sources.add(path.decode())
    catalog = json.loads((RECORDS / "INVENTORY.json").read_text(), object_pairs_hook=acceptance.read_unique)
    check_inventory(catalog, sources)
    registry = json.loads(parity.git(original, "show", BASELINE + ":plugins/registry.json"))
    official = {"plugin." + p["id"] for p in registry["plugins"]}
    require(official == {e["id"] for e in catalog["entries"] if e["id"].startswith("plugin.")},
            "plugin inventory differs from original registry")
    locations = {}
    items = load_behaviors(ROOT, locations)
    check_behaviors(items, sources, ROOT)
    acceptance.audit(ROOT, catalog, items, artifact, target)
    parity.evaluate(ROOT, catalog, items, locations, artifact, target)
    if target and acceptance.target_entry(catalog, target)["id"] == "module.mailpit":
        vue = parity.git(original, "show", BASELINE + ":src/render/components/MailPit/Config.vue")
        check_mailpit_fields(vue.decode(), (ROOT / "src/modules/Mailpit/Fields.ts").read_text())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", type=Path, default=ROOT.parent / "FlyEnv")
    parser.add_argument("--self-test", action="store_true", help="also run gate regression tests")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--plan", help="print acceptance scenarios for one inventory ID without changing records")
    mode.add_argument("--target", help="also require strict macOS closure for this inventory ID")
    mode.add_argument("--probe", help="run isolated shared NSH probes for this target")
    parser.add_argument("--output", type=Path, help="per-target JSON probe receipt")
    parser.add_argument("--template", action="store_true", help="emit an unfilled JSON report with --plan")
    parser.add_argument("--include", action="append", default=[], choices=sorted(acceptance.RULES),
                        help="add a confirmed conditional group to --plan or --probe")
    parser.add_argument("--only", action="append", default=[], help="rerun a named probe, repeatable")
    args = parser.parse_args()
    if args.template and args.plan is None:
        parser.error("--template requires --plan")
    if args.include and args.plan is None and args.probe is None:
        parser.error("--include applies to --plan or --probe")
    if (args.probe is None and (args.only or args.output)) or (args.probe is not None and not args.output):
        parser.error("--probe requires --output; --only and --output require --probe")
    try:
        if args.plan is not None or args.probe is not None:
            catalog = json.loads((RECORDS / "INVENTORY.json").read_text(), object_pairs_hook=acceptance.read_unique)
            entry = acceptance.target_entry(catalog, args.probe if args.plan is None else args.plan)
            if args.probe is not None:
                acceptance.run_probes(ROOT, entry, args.output, args.only, args.include)
                sys.exit(0)
            planned = acceptance.plan(ROOT, entry, args.include)
            locations = {}
            parity.evaluate(ROOT, catalog, load_behaviors(ROOT, locations), locations, artifact, entry["id"], planned)
            print(json.dumps(acceptance.template(planned) if args.template else planned, ensure_ascii=False, indent=2))
            sys.exit(0)
        check(args.original, args.target)
        if args.self_test:
            subprocess.run([sys.executable, "-B", str(ROOT / "scripts/test-check-migration.py")], check=True)
    except (OSError, KeyError, TypeError, AttributeError, ValueError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
    print("Checked V1 inventory and migration behavior records")
