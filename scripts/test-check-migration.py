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


class AcceptanceTests(unittest.TestCase):
    """A synthetic target is closed through the same audit used by CI."""

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.target = dict(id="module.example", source="src/render/components/Example/Module.ts", status="VERIFIED")
        self.proof = "docs/v1/evidence/macos/observations.md"
        self.post = "docs/v1/reviews/example-post.md"
        self.item = dict(id="example.main", acceptance="docs/v1/modules/example.md",
                         source=[self.target["source"]], status="VERIFIED", platforms={"macos": "OS_VERIFIED"},
                         evidence=[self.proof], reviews={"post": self.post}, assertions={"E1": "PASSED"})
        plan = gate.acceptance.plan(self.root, self.target)
        excluded = {k: "absent from original source" for k in plan["conditional"]}
        checks = {key: dict(behavior=self.item["id"], assertion="E1", result="PASSED",
                            artifact=self.proof, revision="ab123456", quote="observed " + key)
                  for key in plan["checks"]}
        checks["ui.frame"]["observed"] = dict(widths=[800, 1200, 1600], fullWindow=True, sameState=True)
        checks["ui.extras"]["observed"] = dict(expected=["Start"], actual=["Start"], extraEntrances=[])
        self.report = dict(target=self.target["id"], checks=checks, excluded=excluded)
        self.write(self.proof, "ab123456\n" + "\n".join(c["quote"] for c in checks.values()))
        self.write(self.post, "\n".join([k + " E1 reviewed actual output" for k in checks]
                                        + [k + " N/A " + v for k, v in excluded.items()]))

    def write(self, path, contents):
        p = self.root / path
        p.parent.mkdir(exist_ok=True, parents=True)
        p.write_text(contents)

    def audit(self, report, items=None, target=None):
        if report is not None:
            self.write(gate.acceptance.DIRECTORY / "module.example.json", json.dumps(report))
        gate.acceptance.audit(self.root, {"entries": [self.target]},
                              items if items is not None else [self.item], gate.artifact, target)

    def test_automatic_gate_and_explicit_check(self):
        with self.assertRaisesRegex(ValueError, "missing or empty"):
            self.audit(None)
        self.target["status"] = "IN_PROGRESS"
        self.audit(None)
        with self.assertRaisesRegex(ValueError, "missing or empty"):
            self.audit(None, target="Example")
        self.audit(self.report)
        with self.assertRaisesRegex(ValueError, "ambiguous"):
            self.audit(self.report, target="")

    def test_plan_inherits_earlier_lessons(self):
        catalog = json.loads((gate.RECORDS / "INVENTORY.json").read_text())
        for name, groups in [
            ("apache", {"config", "files", "panels", "terminal", "cache", "wire", "interaction"}),
            ("mailpit", {"files", "panels", "terminal", "interaction", "cache", "wire"}),
            ("zig", {"static", "project"}),
            ("golang", {"static", "project"}),
            ("nginx", {"static", "terminal", "packages"}),
            ("mysql", {"sql", "drawer", "packages", "installations"}),
            ("mariadb", {"upgrade", "database", "sql"}),
            ("PostgreSQL", {"messages", "dependency", "config", "logs"}),
            ("MongoDB", {"dependency", "packages", "tasks"}),
            ("Qdrant", {"static", "database", "service", "messages"}),
            ("tool.ImageCompress", {"dynamic", "batch", "panels", "interaction"}),
            ("tool.base64-file-converter", {"files", "dynamic"}),
            ("tool.EncryptDecryptText", {"tool", "ui"}),
        ]:
            entry = gate.acceptance.target_entry(catalog, name)
            plan = gate.acceptance.plan(gate.ROOT, entry)
            with self.subTest(name=name):
                self.assertTrue(groups <= set(plan["required"]))
                if name == "apache":
                    self.assertIn("TerminalProviders", plan["probes"])
                    self.assertNotIn("static", plan["required"])
                if name == "mailpit":
                    self.assertIn("TerminalProviders", plan["probes"])
                    self.assertNotIn("database", plan["required"])
                if name == "Qdrant":
                    self.assertNotIn("panels", plan["required"])
                if name.startswith("tool."):
                    self.assertNotIn("service.direct", plan["checks"])
                    self.assertNotIn("ServiceTable", plan["probes"])
        with self.assertRaisesRegex(ValueError, "duplicate"):
            json.loads('{"failure":1,"failure":2}', object_pairs_hook=gate.acceptance.read_unique)

    def test_omitted_unreviewed_or_unrelated(self):
        self.audit(self.report)
        for edits in [dict(result="FAILED"), dict(result="CLOSED", impact="unreviewed"),
                      dict(artifact="../README.md"), dict(behavior="foreign"), dict(assertion="unknown"),
                      dict(quote="observed ui.extras"), dict(quote="fabricated"), dict(revision="deadbeef")]:
            report = copy.deepcopy(self.report)
            report["checks"]["core.entry"].update(edits)
            with self.subTest(edits=edits), self.assertRaises(ValueError):
                self.audit(report)
        with self.assertRaisesRegex(ValueError, "mandatory"):
            self.audit(dict(self.report, excluded={"ui": "not applicable"}))
        with self.assertRaisesRegex(ValueError, "reviewed reason"):
            self.audit(dict(self.report, excluded=dict(self.report["excluded"], static="unknown")))
        del self.report["checks"]["core.entry"]
        with self.assertRaisesRegex(ValueError, "core.entry"):
            self.audit(self.report)

    def test_no_implicit_family_expansion_or_misspelled_binding(self):
        sibling = dict(self.item, id="example-family.other", status="IN_PROGRESS",
                       acceptance="docs/v1/modules/example-family.md", source=["src/render/components/Example/Config.vue"])
        self.audit(self.report, [self.item, sibling])
        sibling["acceptanceTarget"] = "module.exampel"
        with self.assertRaisesRegex(ValueError, "unknown acceptanceTarget"):
            self.audit(self.report, [self.item, sibling])
        sibling["acceptanceTarget"] = self.target["id"]
        with self.assertRaisesRegex(ValueError, "expected VERIFIED"):
            self.audit(self.report, [self.item, sibling])

    def test_behavior_scope_and_assertion_formats(self):
        for field in ("result", "status"):
            self.item["assertions"] = [{"id": "E1", field: "PASSED"}]
            self.audit(self.report)
        for bad in [None, [], {"E1": "FAILED"}, [{"id": "E1", "result": "PASSED", "status": "FAILED"}]]:
            with self.assertRaises(ValueError):
                self.audit(self.report, [dict(self.item, assertions=bad)])
        with self.assertRaisesRegex(ValueError, "no behavior"):
            self.audit(self.report, [])
        with self.assertRaisesRegex(ValueError, "macOS"):
            self.audit(self.report, [self.item, dict(self.item, id="extra", platforms={"macos":"FIXTURE_VERIFIED"})])
        with self.assertRaisesRegex(ValueError, "macOS"):
            self.audit(self.report, [self.item, dict(self.item, id="extra", status="IN_PROGRESS")])

    def test_false_positive_observations(self):
        check = gate.acceptance.check_observations
        samples = [
            ("ui.frame", dict(widths=[800, 1200, 1600], fullWindow=True, sameState=True),
             [dict(widths=[800, 800, 1200]), dict(fullWindow=False)]),
            ("ui.extras", dict(expected=["A", "B"], actual=["A", "B"], extraEntrances=[]),
             [dict(actual=["B", "A"]), dict(extraEntrances=["footer"])]),
            ("files.write", dict(outputReadable=True, protectedUnchanged=True), [dict(outputReadable=False)]),
            ("dynamic.reflow", dict(overflowTriggered=True, nextAction=True, staleSpace=False),
             [dict(overflowTriggered=False), dict(staleSpace=True)]),
            ("packages.partial", dict(usableRetained=True, unknownInstallEnabled=False, failedSeparated=True),
             [dict(usableRetained=False), dict(unknownInstallEnabled=True)]),
            ("dependency.cold", dict(visitedFirst=False, connected=True), [dict(visitedFirst=True)]),
            ("static.initial", dict(received=0, fill=0), [dict(fill=100)]),
            ("static.partial", dict(percent=8, width=200, fill=16),
             [dict(percent=0), dict(percent=100), dict(fill=200), dict(fill=90), dict(fill=0)]),
            ("database.existing", dict(preparedByApp=False, marker="42", readBack="42"),
             [dict(preparedByApp=True), dict(readBack="empty")]),
            ("messages.error", dict(visible=1, duplicates=0, localized=True, positionChecked=True),
             [dict(visible=2), dict(duplicates=1), dict(localized=False), dict(positionChecked=False)]),
            ("installations.first", dict(preselected=False, clickedBeforeCheck=False),
             [dict(preselected=True), dict(clickedBeforeCheck=True)]),
            ("batch.mixed", dict(successes=2, failures=1, outputsChecked=True, protectedUnchanged=True),
             [dict(successes=0), dict(failures=0), dict(protectedUnchanged=False)]),
        ]
        for key, data, failures in samples:
            check(key, data)
            for changes in failures:
                with self.subTest(key=key, changes=changes), self.assertRaises(ValueError):
                    check(key, dict(data, **changes))

    def test_plan_template_cannot_be_used_as_proof(self):
        engine = gate.acceptance
        plan = engine.plan(self.root, self.target, ["dynamic"])
        draft = engine.template(plan)
        self.assertIn("dynamic.reflow", draft["checks"])
        self.assertNotIn("dynamic", draft["excluded"])
        self.assertEqual(draft["checks"]["dynamic.reflow"]["result"], "NOT_RUN")
        with self.assertRaises(ValueError):
            self.audit(draft)
        self.write(self.post, "")
        with self.assertRaises(ValueError):
            self.audit(self.report)

    def test_mailpit_form_is_checked_against_original_not_itself(self):
        # Keep the same counts while changing defaults, order or picker identity.
        names = [f"MP_KEY_{i}" for i in range(44)]
        vue = "\n".join(f"name: '{name}',\n      value: 'false',\n      {option}\n    }}"
                        for name, option in zip(names, ["options: []", "isFile: true"] + [""] * 42))

        def fields(keys=names, value="false", file=1, boolean=0):
            return (f"export const defaults = {json.dumps(dict.fromkeys(keys, value))}\n"
                    f"export const files = new Set({json.dumps([names[file]])})\n"
                    f"export const booleans = {json.dumps([names[boolean]])}\n")

        gate.check_mailpit_fields(vue, fields())
        for altered in (fields(value="true"), fields(names[::-1]), fields(file=2), fields(boolean=1)):
            with self.assertRaisesRegex(ValueError, "differ from pinned"):
                gate.check_mailpit_fields(vue, altered)

    def test_mailpit_handoff_requires_the_child_and_a_new_external_peer(self):
        spec = importlib.util.spec_from_file_location("mailpit", gate.ROOT / "tests/ui/mailpit_window.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)

        def clients(output):
            return module.paired_clients(output, "13439", 63506, "987")

        server = "mailpit 13439 x TCP 127.0.0.1:63506->127.0.0.1:63534 (ESTABLISHED)\n"
        peer = "Google 83394 x TCP 127.0.0.1:63534->127.0.0.1:63506 (ESTABLISHED)\n"
        self.assertEqual(clients(peer + server), {("83394", "Google", "127.0.0.1:63534")})
        self.assertFalse(module.paired_clients(peer + server, "13439", 63506, "987", before=clients(peer + server)))
        for sample in (server, peer, server.replace("13439", "113439") + peer,
                       server + peer.replace("83394", "987"), server + peer.replace("63534", "63535"),
                       (server + peer).replace("63506", "635060")):
            with self.subTest(sample=sample):
                self.assertFalse(clients(sample))

    def test_actual_file_and_cancellation_checks(self):
        spec = importlib.util.spec_from_file_location("probes", gate.ROOT / "tests/ui/migration_probes.py")
        probes = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(probes)
        saved = {"input": b"original"}
        output = {"output": b"converted"}
        probes.check_batch(output, output, saved, saved)
        probes.unchanged_on_cancel(saved, saved, created=[False])
        for actual, protected in [({}, saved), ({"output": b""}, saved), (output, {})]:
            with self.assertRaises(AssertionError):
                probes.check_batch(output, actual, saved, protected)
        for after, created in [({}, [False]), (saved, [True])]:
            with self.assertRaises(AssertionError):
                probes.unchanged_on_cancel(saved, after, created=created)

    def test_reuse_requires_reviewed_impact_on_that_case(self):
        case = self.report["checks"]["core.entry"]
        case.update(result="CLOSED", impact="unchanged entry and fixture")
        with self.assertRaises(ValueError):
            self.audit(self.report)
        with (self.root / self.post).open("a") as stream:
            stream.write("\ncore.entry E1 unchanged entry and fixture\n")
        self.audit(self.report)

    def test_visual_probe_selection_and_receipts(self):
        engine = gate.acceptance
        catalog = json.loads((gate.RECORDS / "INVENTORY.json").read_text())
        for name in ("module.clickhouse", "module.nginx", "tool.ImageCompress"):
            probes = engine.plan(gate.ROOT, engine.target_entry(catalog, name))["probes"]
            for key in ("ConfigScrollbar", "SegmentCorners"):
                self.assertEqual(key in probes, name.startswith("module."), (name, key))
        self.assertNotIn("ConfigScrollbar", engine.probe_names({"versions"}))
        self.assertNotIn("SegmentCorners", engine.probe_names({"config"}))
        path = self.proof.replace(".md", ".json")
        for name, group in (("ConfigScrollbar", "config"), ("SegmentCorners", "versions")):
            runs = {}
            for key in engine.probe_names({group}):
                runs[key] = dict(command=engine.probe_command(key), exitCode=0,
                                 sha256=engine.probe_digest(gate.ROOT, key))
            def verify():
                self.write(path, json.dumps(dict(target=self.target["id"], platform="macos-arm64", runs=runs)))
                engine.check_probes(self.root, self.target, {group}, {"probes": path}, gate.artifact, fresh=False)
            verify()
            saved = runs.pop(name)
            with self.assertRaisesRegex(ValueError, "missing probe"):
                verify()
            for invalid in (dict(exitCode=1), dict(command=engine.probe_command("StaticVersions"))):
                runs[name] = {**saved, **invalid}
                with self.assertRaisesRegex(ValueError, "unsuccessful"):
                    verify()

    def test_apache_defaults_require_an_independent_startup_probe(self):
        self.check_visual_probe("module.apache", "ApacheDefaults")
        self.assertEqual(gate.acceptance.probe_command("ApacheDefaults"),
                         ["python3", "-E", "-B", "tests/ui/verify-apache-delta.py", "defaults"])

    def test_rustfs_controls_are_required_only_for_rustfs(self):
        self.check_visual_probe("module.rustfs", "RustFSControls")
        self.assertEqual(gate.acceptance.probe_command("RustFSControls"),
                         ["python3", "-E", "-B", "tests/ui/verify-rustfs-delta.py", "controls"])

    def test_neo4j_controls_are_required_only_for_neo4j(self):
        self.check_visual_probe("module.neo4j", "Neo4jControls")

    def test_minio_wordmark_is_required_only_for_minio(self):
        self.check_visual_probe("module.minio", "MinioWordmark")

    def check_visual_probe(self, owner, name):
        from unittest.mock import patch
        engine = gate.acceptance
        catalog = json.loads((gate.RECORDS / "INVENTORY.json").read_text())
        for target in ("module.apache", "module.nginx", "module.mailpit", "module.neo4j", "module.minio", "module.rustfs", "module.clickhouse", "plugin.kafka", "tool.ImageCompress"):
            plan = engine.plan(gate.ROOT, engine.target_entry(catalog, target))
            self.assertEqual(name in plan["probes"], target == owner, target)

        path = self.proof.replace(".md", ".json")
        entry = {"id": owner}
        run = dict(command=engine.probe_command(name), exitCode=0, sha256=engine.probe_digest(gate.ROOT, name))

        def verify(runs, fresh=False):
            self.write(path, json.dumps(dict(target=entry["id"], platform="macos-arm64", runs=runs)))
            engine.check_probes(self.root, entry, {"ui"}, {"probes": path}, gate.artifact, fresh=fresh)

        verify({name: run})
        with patch.object(engine, "probe_digest", return_value="0" * 64):
            with self.assertRaisesRegex(ValueError, "probe changed"):
                verify({name: run}, fresh=True)
        with self.assertRaisesRegex(ValueError, "missing probe"):
            verify({})
        for bad in (dict(exitCode=1), dict(command=run["command"][:-1] + ["arrow"])):
            with self.assertRaisesRegex(ValueError, "unsuccessful"):
                verify({name: {**run, **bad}})

    def test_probe_failure_isolated_and_retryable(self):
        from unittest.mock import patch
        engine = gate.acceptance
        output = self.root / self.proof.replace(".md", ".json")
        suite = {"config", "logs"}
        for file in (*engine.VISUAL_PROBES["ConfigScrollbar"], "tests/ui/native_window.py"):
            self.write(file, "fixture")
        for name in engine.probe_names(suite):
            self.write(f"tests/ui/{name}.test.tsx", "test")
        receipt = {"probes": str(output.relative_to(self.root))}
        def verify():
            engine.check_probes(self.root, self.target, suite, receipt, gate.artifact, fresh=True)
        with patch("platform.system", return_value="Darwin"), patch("platform.machine", return_value="arm64"), \
             patch.object(engine, "required_groups", return_value=suite), patch("subprocess.run") as run, \
             patch("builtins.print"):
            run.side_effect = [type("Exit", (), {"returncode": code}) for code in (1, 0, 0, 0)]
            with self.assertRaisesRegex(ValueError, "ConfigActionsReview"):
                engine.run_probes(self.root, self.target, output, [])
            self.assertEqual(run.call_count, 3)
            with self.assertRaisesRegex(ValueError, "unsuccessful"):
                verify()
            engine.run_probes(self.root, self.target, output, ["ConfigActionsReview"])
            verify()
            control = "src/components/Conf/index.tsx"
            self.write(control, "changed styling")
            with self.assertRaisesRegex(ValueError, "ConfigScrollbar: probe changed"):
                verify()
            self.write(control, "fixture")
            self.write("tests/ui/LogReader.test.tsx", 'open("./Entry.tsx")')
            self.write("tests/ui/Entry.tsx", "first")
            digest = engine.probe_digest(self.root, "LogReader")
            self.write("tests/ui/Entry.tsx", "second")
            self.assertNotEqual(digest, engine.probe_digest(self.root, "LogReader"))
            with self.assertRaisesRegex(ValueError, "probe changed"):
                verify()


if __name__ == "__main__":
    unittest.main()
