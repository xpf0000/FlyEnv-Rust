"""Incremental bidirectional review for the existing migration ledger."""
from functools import lru_cache
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

import migration_acceptance as acceptance

BOUNDARY = "3cca37462e839e5d330dd2ed3ff314ec2deebfe0"
BASELINE = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
GROUPS = {
    "core": "WORKFLOW FAILURE", "ui": "UI", "files": "FILESYSTEM DATA",
    "service": "PROCESS LIFECYCLE", "versions": "NETWORK", "static": "FILESYSTEM CACHE",
    "dependency": "DEPENDENCY", "config": "CONFIG FILESYSTEM", "database": "DATA",
    "tasks": "LIFECYCLE", "cache": "CACHE PERFORMANCE", "terminal": "PROCESS",
    "packages": "DEPENDENCY PERMISSION", "logs": "FILESYSTEM", "panels": "PLATFORM",
}
CATEGORIES = set(" ".join(GROUPS.values()).split())
APPROVALS = {"USER_APPROVED", "PROJECT_REQUIRED", "PLATFORM_REQUIRED"}


def categories(groups):
    return {c for g in groups for c in GROUPS.get(g, "").split()}


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def string(value):
    return isinstance(value, str) and bool(value.strip())


def digest(data):
    return hashlib.sha256(data).hexdigest()


def fingerprint(value):
    return digest(json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":")).encode())


def git(root, *args, data=None):
    try:
        return subprocess.check_output(["git", "-C", root, *args], input=data, stderr=subprocess.PIPE,
                                       env=dict(os.environ, GIT_NO_LAZY_FETCH="1"))
    except subprocess.CalledProcessError as error:
        raise ValueError(f"Git evidence unavailable ({args[:2]}), restore local history: "
                         f"{error.stderr.decode(errors='replace').strip()}") from error


def snapshot(root):
    """Read only frozen JSON blobs in one batch. HEAD may already include the delta."""
    paths = git(root, "ls-tree", "-r", "--name-only", BOUNDARY, "docs/v1/migration",
                "docs/v1/INVENTORY.json", str(acceptance.DIRECTORY)).decode().splitlines()
    paths = [p for p in paths if p.endswith(".json")]
    data = git(root, "cat-file", "--batch", data="".join(f"{BOUNDARY}:{p}\n" for p in paths).encode())
    records = {}
    offset = 0
    for path in paths:
        end = data.index(b"\n", offset)
        size = int(data[offset:end].split()[2])
        records[path] = json.loads(data[end+1:end+1+size])
        offset = end+size+2
    inventory = records.pop("docs/v1/INVENTORY.json")
    entries = {e["id"]: e for e in inventory["entries"]}
    reports = {Path(p).stem: v for p, v in records.items() if p.startswith(str(acceptance.DIRECTORY))}
    old = {i["id"]: (p, i) for p, rows in records.items() if p.startswith("docs/v1/migration/")
           for i in rows}
    changed = set(git(root, "diff", "--no-ext-diff", "--no-renames", "--diff-filter=MDT", "--name-only", "-z", BOUNDARY,
                      "--", "src", "crates", "ext", "plugins", "App.tsx", "docs/v1/evidence",
                      "docs/v1/reviews").decode().split("\0"))
    # Appending another behavior's review does not invalidate existing decisions.
    for path in list(changed):
        if path.startswith("docs/v1/reviews/") and (root / path).is_file():
            if (root / path).read_bytes().startswith(git(root, "show", BOUNDARY + ":" + path)):
                changed.remove(path)
    return entries, reports, old, changed


def read_plans(root):
    plans = {}
    for path in (root / "docs/v1/reviews").rglob("*-pre.md"):
        for line in path.read_text().splitlines():
            if line.startswith("PARITY "):
                row = json.loads(line[7:], object_pairs_hook=acceptance.read_unique)
                bid = row["behavior"]
                require(bid not in plans, f"{path}: duplicate parity plan {bid}, merge scope")
                plans[bid] = (str(path.relative_to(root)), row)
    return plans


@lru_cache(maxsize=256)
def commit(root, sha):
    require(isinstance(sha, str) and re.fullmatch("[0-9a-f]{40}", sha), "expected full Rust SHA")
    require(git(root, "cat-file", "-t", sha).strip() == b"commit", f"{sha} is not a commit")
    git(root, "merge-base", "--is-ancestor", sha, "HEAD")


def basis(root, item, plan, effect, artifact):
    source = effect["origin"]
    change = effect["change"]
    require(change in {"SAME", "INTERNAL", "ADD", "REMOVE", "ORDER", "COUNT", "DEFAULT",
                       "TRIGGER", "BLOCK", "MODIFY"}, "unresolved difference")
    require(plan["legacy"] == BASELINE and plan["source"] in item["source"], "invalid fixed original reference")
    require(all(string(value) for value in (plan["expected"], plan["scope"], effect["actual"])),
            "missing expected/actual or impact scope")
    if source == "ORIGINAL":
        require(change == "SAME" and effect["actual"] == plan["expected"], "difference lacks authorization")
        return
    if source == "EQUIVALENT":
        require(change == "INTERNAL" and string(effect.get("equivalence")), "missing equivalence rationale")
        return
    if source == "EXISTING_RUST":
        require(change == "SAME" and plan["expected"] == effect["actual"],
                "existing behavior cannot authorize differences")
        path = effect["consumer"]
        require(path in item["implementation"] and path not in plan["dirty"]
                and git(root, "show", plan["start"] + ":" + path) == (root / path).read_bytes(),
                "new or changed consumer cannot claim existing behavior")
        return
    require(source in APPROVALS, "unresolved or unauthorized origin")
    ref = effect["authority"]
    quote = ref["quote"]
    require(string(quote) and len(quote.strip()) >= 8, "missing authority quotation")
    if source == "PROJECT_REQUIRED":
        path = ref["path"]
        require(path == "AGENTS.md" or path.startswith(("docs/", ".agents/")), "invalid rule path")
        artifact(root, path)
        require(quote in git(root, "show", plan["start"] + ":" + path).decode()
                and quote in (root / path).read_text(), "rule missing at task start or withdrawn")
    else:
        path = artifact(root, ref["path"], "docs/v1/approvals" if source == "USER_APPROVED"
                        else "docs/v1/evidence/macos", ".json")
        decision = json.loads(path.read_text(), object_pairs_hook=acceptance.read_unique)
        require(decision["behavior"] == item["id"] and decision["target"] == plan["target"]
                and decision["scope"] == plan["scope"] and decision["statement"] == quote
                and string(decision["source"]) and decision["decision"] == change, "unscoped decision")
        if source == "USER_APPROVED":
            require(decision["approvedBy"] == "user", "missing user decision")
        else:
            require(decision["platform"] == "macos" and string(decision["necessity"])
                    and decision["source"] in item["evidence"], "missing platform necessity evidence")
            evidence = artifact(root, decision["source"], "docs/v1/evidence/macos")
            require(evidence != path, "platform authority cannot cite itself")
            return digest(path.read_bytes()), digest(evidence.read_bytes())
        return digest(path.read_bytes())


@lru_cache(maxsize=512)
def case_revision(root, revision):
    require(re.fullmatch(r"[0-9a-f]{8,40}", revision), "invalid case revision")
    commit(root, git(root, "rev-parse", "--verify", revision + "^{commit}").decode().strip())


def check_reuse(root, historical, plan, aid, case, data):
    path = case["artifact"]
    reason = f"{aid} invalid historical reuse; match the frozen case or supply fresh evidence"
    require(historical and path in historical["evidence"] and aid in acceptance.assertions(historical)
            and string(case.get("impact")), reason)
    index = acceptance.DIRECTORY / (plan["target"] + ".json")
    frozen = json.loads(git(root, "show", f"{BOUNDARY}:{index}"))
    require(any(old["behavior"] == plan["behavior"] and old["assertion"] == aid
                and old["artifact"] == path and old["quote"] == case["quote"]
                and case["revision"].startswith(old["revision"]) and old["revision"].encode() in data
                for old in frozen["checks"].values()), reason)
    require(data == git(root, "show", f"{BOUNDARY}:{path}"), reason)


def verify(root, item, pre, plan, artifact, entry, report, historical):
    bid = item["id"]
    require(item["status"] == "VERIFIED" and item["platforms"]["macos"] == "OS_VERIFIED"
            and item["strategy"] != "NOT_APPLICABLE", "expected verified macOS behavior")
    require(plan["platform"] == "macos" and item["reviews"]["pre"] == pre
            and plan["reviewer"] == item["reviewDecisions"]["pre"]["reviewer"], "wrong pre review or platform")
    commit(root, plan["start"])
    require(isinstance(plan["dirty"], dict), "record task-start changes or {} for clean")
    for path, sha in plan["dirty"].items():
        require(string(path) and not Path(path).is_absolute() and ".." not in Path(path).parts
                and re.fullmatch("[0-9a-f]{64}", sha), "missing starting file digest")
    cats = plan["categories"]
    require(isinstance(cats, list) and cats and len(set(cats)) == len(cats) and set(cats) <= CATEGORIES,
            "invalid categories")
    effect = item["parity"]
    require(effect["open"] == [], "resolve open parity findings")
    consumer = entry.get("current")
    if effect["origin"] == "EXISTING_RUST":
        require(consumer and effect["consumer"] == consumer, "wrong existing consumer")
    authority = basis(root, item, plan, effect, artifact)
    ids = acceptance.assertions(item)
    directions = [plan["forward"], plan["reverse"]]
    require(len(set(directions)) == 2 and set(directions) <= ids, "missing distinct forward/reverse assertions")
    proof = effect["proof"]
    require(set(proof) == set(directions), "missing or extra directional evidence")
    files = {p: digest((root / p).read_bytes()) for p in item["implementation"]}
    for run in item["platformRuns"].values():
        files[run["artifact"]] = digest((root / run["artifact"]).read_bytes())
    if consumer:
        files[consumer] = digest(artifact(root, consumer).read_bytes())
    for aid in directions:
        case = proof[aid]
        path = case["artifact"]
        require(path in item["evidence"], "unlinked directional evidence")
        data = artifact(root, path, "docs/v1/evidence/macos").read_bytes()
        files[path] = digest(data)
        quote = case["quote"]
        commit(root, case["revision"])
        require(string(quote) and len(quote.strip()) >= 8 and quote.encode() in data, f"{aid} missing observation")
        marker = f"PARITY {plan['target']} {bid} {aid} {case['revision']} {quote}"
        if case.get("result") == "CLOSED":
            check_reuse(root, historical, plan, aid, case, data)
        else:
            require(case.get("result", "PASSED") == "PASSED" and marker.encode() in data.splitlines(),
                    f"{aid} observation not bound to target, behavior and assertion")
    require(len({(v["artifact"], v["quote"]) for v in proof.values()}) == 2, "repeat directional observation")
    cases = {k: v for k, v in report.get("checks", {}).items() if v["behavior"] == bid}
    for case in cases.values():
        case_revision(root, case["revision"])
        files[case["artifact"]] = digest((root / case["artifact"]).read_bytes())
    if report.get("probes"):
        files[report["probes"]] = digest((root / report["probes"]).read_bytes())
    seal = fingerprint([plan, item, authority, files, cases, report.get("excluded")])
    reviewer = item["reviewDecisions"]["post"]["reviewer"]
    lines = (root / item["reviews"]["post"]).read_text().splitlines()
    prefix = f"PARITY {plan['target']} {bid} "
    expected = f"{prefix}{reviewer} APPROVED {seal}"
    require([line for line in lines if line.startswith(prefix)] == [expected],
            f"missing or stale independent post review; verify scope, authority and observations then record {expected}")
    return set(cats)


def close(root, entry, items, plans, needed, required, artifact, report=None, old=None, paths=None):
    name = entry["id"]
    related = acceptance.related_items(entry, items)
    covered = set()
    for bid in sorted(needed):
        pre, plan = plans.get(bid, ("docs/v1/reviews/*-pre.md", {}))
        try:
            require(plan, "missing reviewed plan; add PARITY to pre review")
            require(plan["target"] == name and bid in related, "missing behavior or wrong consumer; restore binding")
            historical = (old or {}).get(bid, (None, None))[1]
            covered.update(verify(root, related[bid], pre, plan, artifact, entry, report or {}, historical))
        except (KeyError, ValueError, TypeError, AttributeError, OSError) as error:
            raise ValueError(f"{name}/{bid} {plan.get('categories', sorted(required))} {pre} "
                             f"{(paths or {}).get(bid, 'docs/v1/migration')}: {error}; reconcile parity record") from error
    require(required <= covered, f"{name}: add reviewed behavior for {sorted(required-covered)} in docs/v1/reviews")


def frozen_document_owner(previous, draft, frozen):
    """Resolve only an open, handbook-only match, using both frozen component trees."""
    kind, slug = previous["id"].split(".", 1)
    if (kind != "module" or previous["status"] != "IN_PROGRESS" or draft["status"] != "IN_PROGRESS"
            or "acceptanceTarget" in draft or Path(draft["acceptance"]).stem != slug
            or draft["id"].startswith(slug + ".") or previous["source"] in draft["source"]):
        return None
    modules = [e for e in frozen.values() if e["id"].startswith("module.")]
    components = {Path(p).parent for p in draft["source"] if p.startswith("src/render/components/")}
    if len(components) != 1:
        return None
    sources = {e["id"] for e in modules if Path(e["source"]).parent in components}
    consumers = {e["id"] for e in modules if e.get("current") in draft["implementation"]}
    if len(sources) != 1 or sources != consumers or previous["id"] in sources:
        return None
    owner = frozen[sources.pop()]
    return owner if owner["status"] == "IN_PROGRESS" else None


def check_document_binding(root, owner, entries, draft, item, plans, artifact):
    """Recheck this ID at its proven consumer without crediting the handbook's module."""
    name, bid = owner["id"], draft["id"]
    entry = entries.get(name, {})
    require(entry.get("status") == "VERIFIED" and item.get("acceptanceTarget") == name
            and all(owner.get(k) == entry.get(k) for k in ("source", "current", "entry"))
            and owner["source"] in item["source"] and owner["current"] in item["implementation"],
            "missing verified consumer or explicit binding")
    pre, plan = plans.get(bid, (None, {}))
    require(plan.get("target") == name and plan.get("source") in draft["source"],
            "missing reviewed plan for original source")
    index = acceptance.DIRECTORY / (name + ".json")
    report = json.loads(artifact(root, str(index), acceptance.DIRECTORY, ".json").read_text(),
                        object_pairs_hook=acceptance.read_unique)
    cases = {k: v for k, v in report["checks"].items() if v.get("behavior") == bid}
    expected = {f"{g}.{k}" for g in acceptance.RULES.keys() - report["excluded"].keys()
                for k in acceptance.RULES[g]}
    require(report["target"] == name and cases and cases.keys() <= expected, "missing linked acceptance checks")
    verify(root, item, pre, plan, artifact, entry, report, draft)
    review = (root / item["reviews"]["post"]).read_text()
    acceptance.check_cases(root, name, cases, {bid: acceptance.assertions(item)}, {bid: item},
                           {bid: review}, acceptance.effects.infer(root, entry)[1], artifact)


def evaluate(root, catalog, items, paths, artifact, target=None, planned=None):
    commit.cache_clear()
    case_revision.cache_clear()
    entries = {e["id"]: e for e in catalog["entries"]}
    selected = acceptance.target_entry(catalog, target)["id"] if target is not None else None
    frozen, reports, old, changed = snapshot(root)
    current = {i["id"]: i for i in items}
    plans = read_plans(root)
    delta = set()
    for bid, item in current.items():
        refs = item["implementation"] + item["evidence"] + list(item["reviews"].values())
        if old.get(bid) != (paths[bid], item) or changed.intersection(refs):
            delta.add(bid)
    removed = old.keys() - current.keys()
    if not planned:
        for name, entry in entries.items():
            require(entry.get("status") != "COMPLETE", f"{name}: use VERIFIED and run strict acceptance")
        require(not removed, f"docs/v1/migration: restore removed IDs {sorted(removed)} and document disposition")
        for bid, (pre, row) in plans.items():
            require(row["target"] in entries, f"{pre}/{bid}: correct unknown target")
        for bid, (_, before) in old.items():
            if bid in delta and before["status"] == "VERIFIED":
                require(current[bid]["status"] != "N/A", f"{paths[bid]}/{bid}: cannot erase verified behavior via N/A")
    pending = {bid for bid in delta if current[bid]["status"] == "VERIFIED"} | {
        bid for bid in current if "parity" in current[bid] and current[bid]["status"] == "VERIFIED"}
    if selected:
        names = {selected}
    else:
        names = set(reports) | {e for e in entries if entries[e].get("status") == "VERIFIED"}
        names.update(p.stem for p in (root / acceptance.DIRECTORY).glob("*.json") if not planned)
        names.update(row["target"] for bid, (_, row) in plans.items() if bid in pending and not planned)
    for name in sorted(names):
        entry = entries[name]
        previous = frozen.get(name, {})
        related = acceptance.related_items(entry, items)
        before = acceptance.related_items(previous, [i for _, i in old.values()]) if previous else {}
        indexed = root / acceptance.DIRECTORY / (name + ".json")
        report = json.loads(indexed.read_text(), object_pairs_hook=acceptance.read_unique) if indexed.exists() else {}
        historical = previous.get("status") == "VERIFIED"
        strict = selected == name or entry.get("status") == "VERIFIED" or bool(report)
        full = strict and not historical
        registered = {bid for bid, (_, row) in plans.items() if row["target"] == name}
        needed = (related.keys() & pending) if strict else (registered & pending)
        required = set()
        bindings = {}
        if strict:
            displaced = before.keys() - related.keys()
            for bid in sorted(displaced):
                owner = frozen_document_owner(previous, before[bid], frozen)
                if owner:
                    try:
                        check_document_binding(root, owner, entries, before[bid], current[bid], plans, artifact)
                        bindings[bid] = owner["id"]
                    except (KeyError, ValueError, TypeError, AttributeError, OSError) as error:
                        if not planned:
                            raise ValueError(f"{name}/{bid} via {owner['id']}: {error}") from error
            needed |= registered | (displaced - bindings.keys())
            if full:
                needed |= related.keys() - {b for b, i in before.items() if i["status"] == "N/A" and b not in delta}
                required = categories(acceptance.RULES.keys() - report["excluded"].keys()
                                      if report else acceptance.required_groups(root, entry))
            else:
                needed |= related.keys() & delta
                if name in reports:
                    require(report or planned, f"{indexed}: restore frozen acceptance report")
                    prior = reports[name]
                    for key, case in report.get("checks", {}).items():
                        if case != prior["checks"].get(key):
                            needed.add(case["behavior"])
                            required |= categories([key.split(".")[0]])
                    if report and (prior["excluded"] != report.get("excluded")
                                   or prior.get("probes") != report.get("probes")
                                   or report.get("probes") in changed):
                        needed.update(c["behavior"] for c in report["checks"].values())
                elif report:
                    # A previously grandfathered inventory entry has its first index.
                    needed.update(c["behavior"] for c in report["checks"].values())
                    required |= categories(acceptance.RULES.keys() - report["excluded"].keys())
                if entry.get("current") in changed or any(entry.get(k) != previous.get(k)
                        for k in ("current", "source", "isService", "entry", "page", "entryPoints")):
                    needed.update(b for b, i in related.items() if i["status"] == "VERIFIED")
                    required |= categories(acceptance.required_groups(root, entry))
        if planned:
            planned["parity"] = {
                "legacy": BASELINE, "boundary": BOUNDARY, "mode": "FULL" if full else "DELTA",
                "categories": sorted(categories(planned["required"]) | required),
                "directions": ["forward", "reverse"], "shared": planned["probes"],
                "sharedBindings": bindings,
                "mappings": {b: {key: plans[b][1].get(key) for key in
                                 ("source", "scope", "categories", "forward", "reverse")} for b in sorted(registered)},
                "missingBehavior": sorted(needed - related.keys()),
                "missingIndex": not indexed.exists(),
                "consumer": entry.get("current"), "reviewed": sorted(registered),
                "needed": sorted(needed), "missingPlan": sorted(needed - registered),
                "missingOrigin": sorted(b for b in needed if current.get(b, {}).get("parity", {}).get("origin")
                                        not in APPROVALS | {"ORIGINAL", "EXISTING_RUST", "EQUIVALENT"}),
                "reuseCandidates": {b: i["evidence"] for b, i in related.items() if b not in delta and i["status"] == "VERIFIED"},
                "conditions": ["Freeze start + dirty, review consumer defaults and failure propagation",
                               "Match both assertions, scoped authority, macOS evidence and independent post review"]}
            return
        if needed or required:
            if report:
                acceptance.check_probes(root, entry, acceptance.RULES.keys() - report["excluded"].keys(),
                                        report, artifact, True)
            close(root, entry, items, plans, needed, required, artifact, report, old, paths)
            pending -= needed
    unresolved = pending
    if selected:
        unresolved = pending & acceptance.related_items(entries[selected], items).keys()
    require(not unresolved, f"docs/v1/migration {sorted(unresolved)}: bind VERIFIED behavior to reviewed target plan")
