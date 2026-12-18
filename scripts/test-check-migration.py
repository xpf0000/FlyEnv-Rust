"""Regression examples for migration records, using a temporary native tree."""
import copy
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("migration_gate", Path(__file__).with_name("check-migration.py"))
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)


class BehaviorGateTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.name = "example.local"
        self.native = "src/modules/Example/Index.tsx"
        self.acceptance = "docs/v1/modules/example.md"
        self.pre = "docs/v1/reviews/example-pre.md"
        self.post = "docs/v1/reviews/example-post.md"
        self.log = "docs/v1/evidence/macos/workflow.log"
        for path, data in {
            self.native: "export const name = 'example'",
            self.acceptance: "Open the default page and verify the file contents.",
            self.pre: "example.local reviewed by agent-a: input, failure and ownership reviewed.",
            self.post: "example.local reviewed by agent-b: implementation and run inspected.",
            self.log: "darwin arm64: default page opened and file read correctly",
            "README.md": "Repository overview",
        }.items():
            self.write(path, data)
        self.source = "src/render/example.ts"
        self.item = dict(id=self.name, owner="implementer", depends=[], source=[self.source],
                         implementation=[self.native], acceptance=self.acceptance, status="VERIFIED",
                         strategy="ADAPT", platforms={"macos": "OS_VERIFIED", "windows": "NOT_RUN", "linux": "NOT_RUN"},
                         evidence=[self.log], reviews={"pre": self.pre, "post": self.post}, findings=[],
                         reviewDecisions={"pre": {"reviewer": "agent-a", "result": "APPROVED"},
                                          "post": {"reviewer": "agent-b", "result": "APPROVED"}},
                         platformRuns={"macos": {"artifact": self.log, "exitCode": 0, "command": "run-example --verify"}})

    def write(self, path, content):
        target = self.root / path
        target.parent.mkdir(exist_ok=True, parents=True)
        target.write_text(content)

    def check(self, item):
        gate.check_behaviors([item], {self.source}, self.root)

    def reject(self, item, **changes):
        with self.assertRaises(ValueError):
            self.check(dict(item, **changes))

    def test_valid_execution_and_existing_in_progress_shape(self):
        self.check(self.item)
        draft = copy.deepcopy(self.item)
        for field in ["findings", "platformRuns", "reviewDecisions"]:
            del draft[field]
        draft.update(status="IN_PROGRESS", platforms=dict.fromkeys(draft["platforms"], "NOT_RUN"),
                     reviews={"pre": self.pre}, evidence=[])
        self.check(draft)

    def test_fixed_original(self):
        gate.check_baseline(gate.BASELINE)
        for candidate in ["HEAD", gate.BASELINE[:8], "1" * 40, "", None]:
            with self.subTest(candidate=candidate), self.assertRaises(ValueError):
                gate.check_baseline(candidate)

    def test_loads_package_and_topic_files_with_global_ids(self):
        package = "docs/v1/migration/example.json"
        topic = "docs/v1/migration/example/storage.json"
        self.write(package, json.dumps([self.item]))
        other = dict(self.item, id="example.storage", status="IN_PROGRESS")
        self.write(topic, json.dumps([other]))
        entries = gate.load_behaviors(self.root)
        self.assertCountEqual([entry["id"] for entry in entries], [self.name, other["id"]])
        gate.check_behaviors(entries, {self.source}, self.root)
        self.write(topic, json.dumps([self.item]))
        with self.assertRaisesRegex(ValueError, "duplicate behavior ID"):
            gate.check_behaviors(gate.load_behaviors(self.root), {self.source}, self.root)

    def test_rejects_misfiled_and_oversized_records(self):
        path = "docs/v1/migration/example.json"
        self.write(path, json.dumps([dict(self.item, acceptance="docs/v1/modules/other.md")]))
        with self.assertRaisesRegex(ValueError, "record must refer to"):
            gate.load_behaviors(self.root)
        boundary = json.dumps([self.item]).ljust(32 * 1024)
        self.write(path, boundary)
        self.assertEqual(gate.load_behaviors(self.root), [self.item])
        self.write(path, boundary + " ")
        with self.assertRaisesRegex(ValueError, "exceeds 32 KiB"):
            gate.load_behaviors(self.root)

    def test_rejects_recreated_aggregate_even_with_valid_package(self):
        self.write("docs/v1/migration/example.json", json.dumps([self.item]))
        self.write("docs/v1/MIGRATION-TRACKER.json", "[]")
        with self.assertRaisesRegex(ValueError, r"MIGRATION-TRACKER\.json: put behavior records"):
            gate.load_behaviors(self.root)

    def test_reference_roles_and_files(self):
        for changes in [
            dict(implementation=["README.md"], reviews={"pre":"README.md", "post":"README.md"}, evidence=["README.md"]),
            dict(implementation=["README.md"]), dict(acceptance="README.md"),
            dict(reviews={"pre": self.post, "post": self.pre}), dict(evidence=["README.md"]),
            dict(implementation=["../outside"]), dict(implementation=["src/missing.rs"]),
            dict(implementation=["tests/fake.rs"]), dict(source=["missing"]),
        ]:
            with self.subTest(changes=changes):
                self.reject(self.item, **changes)
        self.write(self.pre, "Unrelated review by agent-a")
        self.reject(self.item)
        self.write(self.pre, "")
        self.reject(self.item)
        outside = self.root.parent / (self.root.name + "-outside")
        outside.write_text("example.local reviewed by agent-a")
        self.addCleanup(outside.unlink)
        (self.root / self.pre).unlink()
        (self.root / self.pre).symlink_to(outside)
        self.reject(self.item)

    def test_execution_evidence(self):
        for run in [{}, {"windows": self.item["platformRuns"]["macos"]},
                    {"macos": {"command":"run", "exitCode": 1, "artifact":self.log}},
                    {"macos": {"command":" ", "exitCode": 0, "artifact":self.log}},
                    {"macos": {"command":"run", "exitCode": False, "artifact":self.log}}]:
            self.reject(self.item, platformRuns=run)
        self.reject(self.item, platforms=dict.fromkeys(self.item["platforms"], "NOT_RUN"))
        self.reject(self.item, platforms=dict(macos="NOT_RUN", linux="OS_VERIFIED", windows="NOT_RUN"),
                    platformRuns={"linux": self.item["platformRuns"]["macos"]})
        self.reject(self.item, platforms=dict.fromkeys(self.item["platforms"], "OS_VERIFIED"),
                    platformRuns=dict.fromkeys(self.item["platforms"], self.item["platformRuns"]["macos"]))
        self.write(self.log, " ")
        self.reject(self.item)

    def test_deferral_is_specific(self):
        path = "docs/v1/approvals/defer.json"
        draft = dict(self.item, strategy="DEFERRED", status="BLOCKED", approval=path)
        receipt = dict(behavior=self.name, decision="DEFERRED", approvedBy="user", source="user request", statement="Defer example.local.")
        self.write(path, json.dumps(receipt))
        self.check(draft)
        self.reject(draft, approval="README.md")
        for changes in [dict(behavior="different"), dict(approvedBy="implementer"), dict(statement="")]:
            self.write(path, json.dumps(dict(receipt, **changes)))
            self.reject(draft)

    def test_review_decisions_and_open_findings(self):
        self.reject(self.item, status="IMPLEMENTED", findings=[{"stage":"pre","resolution":""}])
        self.reject(self.item, findings=[{"stage":"post","resolution":""}])
        self.reject(self.item, findings=[{"stage":"pre","status":"OPEN","resolution":"still reviewing"}])
        self.reject(self.item, status="IMPLEMENTED", findings=[{"stage":"pre","resolution":"OPEN"}])
        self.reject(self.item, reviewDecisions={})
        self.reject(self.item, reviewDecisions={"pre":{"reviewer":"implementer","result":"APPROVED"}})

    def test_inventory_references(self):
        pinned = {"module": "src/render/components/X/Module.ts", "tool": "src/render/components/Tools/T/Module.ts"}
        entries = [dict(id=f"{kind}.x", source=path) for kind,path in pinned.items()]
        catalog = dict(baseline={"legacy":gate.BASELINE}, entries=entries, counts={"module":1,"tool":1})
        gate.check_inventory(catalog,set(pinned.values()))
        for changed in [entries + [entries[0]], entries[1:], [dict(entries[0], source="unknown"), entries[1]]]:
            with self.assertRaises(ValueError):
                gate.check_inventory(dict(catalog, entries=changed),set(pinned.values()))

        native = dict(entries[0], current=self.native, v1Evidence=[self.log])
        gate.check_inventory(dict(catalog, entries=[native, entries[1]]), set(pinned.values()), self.root)
        for changes in [{"current": "src/missing.rs"}, {"v1Evidence": ["README.md"]},
                        {"v1Evidence": ["docs/v1/evidence/missing.log"]}]:
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                changed = [dict(native, **changes), entries[1]]
                gate.check_inventory(dict(catalog, entries=changed), set(pinned.values()), self.root)


if __name__ == "__main__":
    unittest.main()
