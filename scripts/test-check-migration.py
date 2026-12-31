"""Regression examples for migration records, using a temporary native tree."""
import copy
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

from test_migration_effects import EffectChecks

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

    def test_local_helper_requires_production_go_sources(self):
        source = "helper-go/darwin_sites.go"
        self.write(source, "package main")
        self.check(dict(self.item, implementation=[source]))
        for other in ("helper-go/darwin_sites_test.go", "helper-go/testdata/placeholder.go",
                      "src/other.go", "helper-go/contract.json"):
            self.write(other, "placeholder")
            self.reject(self.item, implementation=[other])

    def test_site_embedded_inputs_require_their_actual_consumers(self):
        for behavior, consumers, files in [
            ("ME-UI", ["src/components/Conf/CommonFields.tsx", "src/modules/MeiliSearch/Common.tsx"],
             ["assets/icons/element-plus/Folder.svg"]),
            ("RR6", ["crates/modules/interpreters/src/roadrunner_service.rs"],
             ["crates/modules/interpreters/src/roadrunner.yaml"]),
            ("HLP02", ["crates/platform/build.rs"], ["helper-go/build-darwin.sh"]),
            ("HLP02", ["crates/platform/build.rs", "crates/platform/src/elevation/prompt.rs"],
                ["crates/platform/src/elevation/prompt/build.sh",
                 "crates/platform/src/elevation/prompt/main.applescript",
                 "crates/platform/src/elevation/prompt/Icon.icns"]),
            ("HLP02", ["crates/platform/src/elevation.rs"],
                ["crates/platform/src/install-helper.sh",
                 "crates/platform/src/helper/flyenv-helper-init.sh",
                 "crates/platform/src/helper/com.flyenv.helper.plist"]),
            ("HLP02", ["crates/platform/src/helper/linux.rs"],
                ["crates/platform/src/helper/linux-install.sh"]),
            ("HLP05", ["crates/platform/src/windows_helper.rs"],
                ["crates/platform/src/windows_helper/ActionPipe.cs",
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
                 "crates/platform/src/windows_helper/task.ps1"]),
            ("HLP05", ["crates/platform/src/windows_environment/native.rs"],
                ["crates/platform/src/windows_environment/broadcast.ps1",
                 "crates/platform/src/windows_environment/path-read.ps1",
                 "crates/platform/src/windows_environment/shell-user.ps1",
                 "crates/platform/src/windows_environment/variables.ps1"]),
            ("HLP05", ["crates/core/src/language_projects/shell/bash.rs"],
                ["crates/core/src/language_projects/shell/fly-env.sh"]),
            ("HLP05", ["crates/modules/tools/src/windows_env/native.rs"],
                ["crates/modules/tools/src/windows_env/sysdm.ps1"]),
            ("HLP06", ["crates/modules/tools/src/port/windows.rs"],
                ["crates/modules/tools/src/port/list.ps1",
                 "crates/modules/tools/src/port/tcp.ps1"]),
            ("hosts.split-dns", ["crates/platform/src/elevation.rs"],
             ["crates/platform/src/install-helper.sh", "crates/platform/src/helper/flyenv-helper-init.sh",
              "crates/platform/src/helper/com.flyenv.helper.plist"]),
            ("hosts.nginx-sites", ["crates/modules/hosts/src/nginx.rs", "src/modules/Hosts/SiteRewrite.tsx"],
             ["contracts/site-rewrites.json"]),
            ("hosts.nginx-sites", ["crates/modules/nginx/src/prepare.rs"],
             ["crates/modules/nginx/src/macos/nginx.conf.in", "crates/modules/nginx/src/macos/nginx-legacy.conf.in"]),
        ]:
            for path in consumers + files:
                self.write(path, "embedded fixture")
            for path in (self.pre, self.post):
                self.write(path, f"{behavior} reviewed by agent-a and agent-b")
            item = dict(self.item, id=behavior, implementation=consumers + files)
            self.check(item)
            for missing in consumers:
                self.reject(item, implementation=[p for p in consumers if p != missing] + files)
            self.reject(item, implementation=files)
            for path in files:
                other = str(Path(path).with_name("other" + Path(path).suffix))
                self.write(other, "unrelated fixture")
                self.reject(item, implementation=consumers + [other])
            for path in (self.pre, self.post):
                self.write(path, f"{self.name} reviewed by agent-a and agent-b")
            self.reject(self.item, implementation=consumers + files)

    def test_nginx_profile_and_rewrite_inputs_do_not_authorize_each_other(self):
        behavior = "hosts.nginx-sites"
        profile = "crates/modules/nginx/src/prepare.rs"
        rules = ["crates/modules/hosts/src/nginx.rs", "src/modules/Hosts/SiteRewrite.tsx"]
        catalog = "contracts/site-rewrites.json"
        templates = ["crates/modules/nginx/src/macos/nginx.conf.in",
                     "crates/modules/nginx/src/macos/nginx-legacy.conf.in"]
        for path in [profile, *rules, catalog, *templates]:
            self.write(path, "embedded fixture")
        for path in (self.pre, self.post):
            self.write(path, f"{behavior} reviewed by agent-a and agent-b")
        item = dict(self.item, id=behavior, implementation=[profile, *rules, catalog, *templates])
        self.check(item)
        for missing in [profile, *rules]:
            self.reject(item, implementation=[p for p in item["implementation"] if p != missing])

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


class AcceptanceTests(EffectChecks, unittest.TestCase):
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
            self.write(gate.acceptance.DIRECTORY / (self.target["id"] + ".json"), json.dumps(report))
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

    def test_unapproved_new_consumer(self):
        # All legacy scenarios pass even with an unreviewed new business step.
        self.item["assertions"]["extra-request"] = "PASSED"
        self.audit(self.report)
        with self.assertRaisesRegex(ValueError, "missing reviewed plan"):
            gate.parity.close(self.root, self.target, [self.item], {}, {"example.main"}, {"UI"}, gate.artifact)

    def test_plan_inherits_earlier_lessons(self):
        catalog = json.loads((gate.RECORDS / "INVENTORY.json").read_text())
        for name, groups in [
            ("apache", {"config", "files", "panels", "terminal", "cache", "wire", "interaction"}),
            ("mailpit", {"files", "panels", "terminal", "interaction", "cache", "wire"}),
            ("tomcat", {"interaction", "files", "panels", "terminal", "cache", "wire", "drawer", "dependency"}),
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
                if name == "tomcat":
                    self.assertIn("TerminalProviders", plan["probes"])
                    self.assertIn("files.collision", plan["checks"])
                    self.assertTrue({"database", "sql", "project"}.isdisjoint(plan["required"]))
                if name == "apache":
                    self.assertTrue({"drawer", "dependency"}.isdisjoint(plan["required"]))
                    self.assertIn("TerminalProviders", plan["probes"])
                    self.assertNotIn("static", plan["required"])
                if name == "mailpit":
                    self.assertIn("TerminalProviders", plan["probes"])
                    self.assertNotIn("database", plan["required"])
                if name == "Qdrant":  # VersionDocuments -> configToolsFor -> native import/export
                    self.assertIn("panels", plan["required"])
                if name == "tool.EncryptDecryptText":
                    self.assertNotIn("panels", plan["required"])
                if name.startswith("tool."):
                    self.assertNotIn("service.direct", plan["checks"])
                    self.assertNotIn("ServiceTable", plan["probes"])
        with self.assertRaisesRegex(ValueError, "duplicate"):
            json.loads('{"failure":1,"failure":2}', object_pairs_hook=gate.acceptance.read_unique)

    def test_managed_search_pages_retain_service_and_file_checks(self):
        catalog = json.loads((gate.RECORDS / "INVENTORY.json").read_text())
        for name in ("elasticsearch", "meilisearch", "typesense", "zincsearch"):
            with self.subTest(name=name):
                entry = gate.acceptance.target_entry(catalog, "module." + name)
                plan = gate.acceptance.plan(gate.ROOT, entry)
                self.assertIn("files.collision", plan["checks"])
                self.assertIn("panels", plan["required"])
                self.assertTrue({"init", "install", "lifecycle", "menu"} <= set(plan["effects"]))

    def test_tomcat_cannot_exclude_indirect_consumers(self):
        catalog = json.loads((gate.RECORDS / "INVENTORY.json").read_text())
        entry = gate.acceptance.target_entry(catalog, "module.tomcat")
        # Mount real production sources in the isolated report root.
        for path in ("src", "crates"):
            (self.root / path).symlink_to(gate.ROOT / path, target_is_directory=True)
        # Reject false N/A before consulting probe receipts or signed evidence.
        for group in ("interaction", "files", "panels", "terminal", "cache", "wire", "drawer", "dependency"):
            self.write(gate.acceptance.DIRECTORY / "module.tomcat.json", json.dumps({
                "target": entry["id"], "excluded": {group: "absent from the module manifest"}
            }))
            with self.subTest(group=group), self.assertRaisesRegex(ValueError, "mandatory group excluded"):
                gate.acceptance.check_target(self.root, entry, [], gate.artifact)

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

    def test_nginx_requires_offline_upgrade_without_catalog_or_service(self):
        self.check_visual_probe("module.nginx", "NginxUpgrade")
        self.assertEqual(gate.acceptance.probe_command("NginxUpgrade"),
                         ["python3", "-E", "-B", "tests/ui/verify-nginx-legacy.py", "--upgrade"])

    def test_frankenphp_requires_files_only_for_its_own_entry(self):
        self.check_visual_probe("module.frankenphp", "FrankenPHPFiles")
        self.assertNotIn("FrankenPHPFiles", gate.acceptance.probe_names({"config", "logs"}, "module.caddy"))

    def test_frankenphp_template_rejects_legacy_thread_override(self):
        import runpy
        files = runpy.run_path(str(gate.ROOT / "tests/ui/verify-franken-files.py"))
        for name in files["TEMPLATES"]:
            self.write(name, (gate.ROOT / "crates/modules/caddy/src" / name).read_text())
        files["verify_templates"](self.root)
        name = "frankenphp.Caddyfile"
        self.write(name, (self.root / name).read_text().replace("# num_threads <num_threads>", "num_threads 2"))
        with self.assertRaisesRegex(ValueError, "differs from FlyEnv"):
            files["verify_templates"](self.root)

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
        for target in ("module.frankenphp", "module.apache", "module.nginx", "module.mailpit", "module.neo4j", "module.minio", "module.rustfs", "module.clickhouse", "plugin.kafka", "tool.ImageCompress"):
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
        for file in (*engine.VISUAL_PROBES["ConfigScrollbar"], "tests/ui/native_window.py",
                     *engine.FILE_SEARCH_INPUTS, "src/components/Log/index.tsx"):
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
            for source in engine.FILE_SEARCH_INPUTS:
                self.write(source, "changed search behavior")
                for name in ("ConfigActionsReview", "LogReader"):
                    with self.assertRaisesRegex(ValueError, name + ": probe changed"):
                        engine.check_probes(self.root, self.target, {"config" if name == "ConfigActionsReview" else "logs"},
                                            receipt, gate.artifact, fresh=True)
                self.write(source, "fixture")
            control = "src/components/Conf/index.tsx"
            self.write(control, "changed styling")
            with self.assertRaisesRegex(ValueError, "ConfigActionsReview: probe changed"):
                verify()
            self.write(control, "fixture")
            self.write("src/components/Conf/Overview.tsx", "changed scrollbar")
            with self.assertRaisesRegex(ValueError, "ConfigScrollbar: probe changed"):
                verify()
            self.write("src/components/Conf/Overview.tsx", "fixture")
            self.write("tests/ui/LogReader.test.tsx", 'open("./Entry.tsx")')
            self.write("tests/ui/Entry.tsx", "first")
            digest = engine.probe_digest(self.root, "LogReader")
            self.write("tests/ui/Entry.tsx", "second")
            self.assertNotEqual(digest, engine.probe_digest(self.root, "LogReader"))
            with self.assertRaisesRegex(ValueError, "probe changed"):
                verify()



class TargetScopeRegressionTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.catalog = {"entries": [
            {"id": "module.example", "status": "IN_PROGRESS"},
            {"id": "module.other", "status": "VERIFIED"},
        ]}
        self.reports = {
            "module.example": {"target": "module.example", "checks": {}, "excluded": {}},
            "module.other": {"target": "module.other", "checks": {}, "excluded": {}},
        }
        for name, report in self.reports.items():
            path = self.root / gate.acceptance.DIRECTORY / f"{name}.json"
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps(report))

    def test_acceptance_target_does_not_visit_sibling_indexes(self):
        checked = []

        def check_target(root, entry, items, artifact, fresh=False):
            checked.append(entry["id"])
            if entry["id"] == "module.other":
                raise ValueError("stale sibling acceptance")

        with mock.patch.object(gate.acceptance, "check_target", side_effect=check_target):
            gate.acceptance.audit(self.root, self.catalog, [], gate.artifact, "module.example")
        self.assertEqual(checked, ["module.example"])

        def reject_selected(root, entry, items, artifact, fresh=False):
            if entry["id"] == "module.example":
                raise ValueError("selected acceptance failure")

        with mock.patch.object(gate.acceptance, "check_target", side_effect=reject_selected):
            with self.assertRaisesRegex(ValueError, "selected acceptance failure"):
                gate.acceptance.audit(self.root, self.catalog, [], gate.artifact, "module.example")
        with mock.patch.object(gate.acceptance, "check_target"):
            gate.acceptance.audit(self.root, self.catalog, [], gate.artifact, "module.example")

        with mock.patch.object(gate.acceptance, "check_target", side_effect=check_target):
            with self.assertRaisesRegex(ValueError, "stale sibling acceptance"):
                gate.acceptance.audit(self.root, self.catalog, [], gate.artifact)
        self.assertEqual(checked, ["module.example", "module.example", "module.other"])

    def test_parity_target_does_not_close_sibling_behaviors(self):
        items = [
            {"id": "example.behavior", "status": "VERIFIED", "parity": {},
             "implementation": [], "evidence": [], "reviews": {}},
            {"id": "other.behavior", "status": "VERIFIED", "parity": {},
             "implementation": [], "evidence": [], "reviews": {}},
        ]
        by_target = {"module.example": items[0], "module.other": items[1]}
        frozen = ({}, self.reports, {}, set())
        closed = []

        def related_items(entry, _items):
            item = by_target[entry["id"]]
            return {item["id"]: item}

        def close_target(_root, entry, _items, _plans, _needed, _required, _artifact,
                         *_context, **_options):
            closed.append(entry["id"])
            if entry["id"] == "module.other":
                raise ValueError("stale sibling parity")

        locations = {item["id"]: "docs/v1/migration/example.json" for item in items}
        with (mock.patch.object(gate.parity, "snapshot", return_value=frozen),
              mock.patch.object(gate.parity, "read_plans", return_value={}),
              mock.patch.object(gate.acceptance, "related_items", side_effect=related_items),
              mock.patch.object(gate.acceptance, "check_probes"),
              mock.patch.object(gate.parity, "close", side_effect=close_target)):
            gate.parity.evaluate(self.root, self.catalog, items, locations, gate.artifact, "module.example")
            self.assertEqual(closed, ["module.example"])

            def reject_selected(_root, entry, *_args, **_kwargs):
                if entry["id"] == "module.example":
                    raise ValueError("selected parity failure")

            with mock.patch.object(gate.parity, "close", side_effect=reject_selected):
                with self.assertRaisesRegex(ValueError, "selected parity failure"):
                    gate.parity.evaluate(self.root, self.catalog, items, locations, gate.artifact,
                                         "module.example")
            with mock.patch.object(gate.parity, "close"):
                gate.parity.evaluate(self.root, self.catalog, items, locations, gate.artifact,
                                     "module.example")

            with self.assertRaisesRegex(ValueError, "stale sibling parity"):
                gate.parity.evaluate(self.root, self.catalog, items, locations, gate.artifact)
        self.assertEqual(closed, ["module.example", "module.example", "module.other"])


class ParityTests(unittest.TestCase):
    write = BehaviorGateTests.write

    def setUp(self):
        BehaviorGateTests.setUp(self)
        self.entry = dict(id="module.example", source=self.source, status="VERIFIED", current=self.native)
        self.catalog = {"entries": [self.entry]}
        self.path = "docs/v1/migration/example.json"
        self.write("docs/v1/INVENTORY.json", json.dumps(self.catalog))
        self.write("AGENTS.md", "Keep the original file")
        self.write(self.path, json.dumps([self.item]))
        def git(*args):
            return gate.parity.git(self.root, *args)
        self.git = git
        # Repeated mutations in this fixture share immutable Git objects.
        # Never cache worktree diffs. Invalidate ancestry when committing.
        original_git = gate.parity.git
        self.objects = {}
        def cached(root, command, *args, data=None):
            if command not in {"show", "cat-file", "ls-tree", "merge-base", "rev-parse"}:
                return original_git(root, command, *args, data=data)
            key = (root, command, args, data)
            if key not in self.objects:
                self.objects[key] = original_git(root, command, *args, data=data)
            return self.objects[key]
        patch = mock.patch.object(gate.parity, "git", cached)
        patch.start()
        self.addCleanup(patch.stop)
        git("init", "-q")
        self.save()
        self.sha = git("rev-parse", "HEAD").decode().strip()
        patch = mock.patch.object(gate.parity, "BOUNDARY", self.sha)
        patch.start()
        self.addCleanup(patch.stop)
        self.row = dict(target=self.entry["id"], behavior=self.name, reviewer="agent-a", platform="macos",
                        categories=["UI", "WORKFLOW", "FAILURE"], legacy=gate.BASELINE, source=self.source,
                        start=self.sha, dirty={}, scope="example menu", expected="Open", forward="F", reverse="R")
        self.effect = dict(origin="ORIGINAL", change="SAME", actual="Open", open=[],
                           proof={key: dict(artifact=self.log, revision=self.sha, quote=quote)
                                  for key, quote in [("F", "opened default"), ("R", "no duplicate entries")]})
        self.item.update(parity=self.effect, assertions={"F": "PASSED", "R": "PASSED"})
        self.write(self.log, "\n".join(f"PARITY module.example example.local {aid} {self.sha} {case['quote']}"
                                      for aid, case in self.effect["proof"].items()))
        self.prepare()

    def save(self):
        self.objects.clear()
        self.git("add", ".")
        self.git("-c", "user.name=fixture", "-c", "user.email=test@example.invalid",
                 "-c", "commit.gpgsign=false", "commit", "-qm", "fixture")

    def prepare(self):
        self.write(self.pre, "PARITY " + json.dumps(self.row))
        self.write(self.post, "agent-b example.local")
        try:
            self.audit()
        except ValueError as error:
            if "then record PARITY " not in str(error):
                raise
            self.write(self.post, str(error).split("then record ")[1].split(";")[0])
        self.audit()

    def audit(self, items=None):
        items = [self.item] if items is None else items
        if items:
            gate.check_behaviors(items, {self.source}, self.root)
        gate.parity.evaluate(self.root, self.catalog, items, {i["id"]: self.path for i in items}, gate.artifact)

    def test_shared_document_requires_frozen_consumer_and_current_proof(self):
        # One unclosed row was linked to a second module only by a common handbook.
        self.source = "src/render/components/Example/Module.ts"
        self.entry["source"] = self.row["source"] = self.source
        self.item.update(source=[self.source], acceptanceTarget=self.entry["id"],
                         acceptance="docs/v1/modules/suite.md")
        self.write(self.item["acceptance"], "Shared instructions")
        other = dict(id="module.suite", source="src/render/components/Suite/Module.ts",
                     current="src/modules/Suite/Module.tsx", status="VERIFIED")
        self.write(other["current"], "export const name = 'suite'")
        old_entry = dict(self.entry, status="IN_PROGRESS")
        frozen = {other["id"]: dict(other, status="IN_PROGRESS"), self.entry["id"]: old_entry}
        draft = dict(self.item, status="IN_PROGRESS")
        del draft["acceptanceTarget"], draft["parity"]
        historical = {self.name: (self.path, draft)}
        index = gate.acceptance.DIRECTORY / "module.example.json"
        case = dict(behavior=self.name, assertion="F", revision=self.sha, quote="opened default",
                    artifact=self.log, result="PASSED")
        report = dict(target=self.entry["id"], checks={"core.entry": case},
                      excluded={g: "fixture" for g in gate.acceptance.RULES if g not in {"core", "ui"}})
        self.write(index, json.dumps(report))
        self.catalog["entries"].append(other)
        required = set()
        def check(plan=None):
            gate.parity.evaluate(self.root, self.catalog, [self.item], {self.name: self.path},
                                 gate.artifact, other["id"], plan)

        with (mock.patch.object(gate.parity, "snapshot", return_value=(frozen, {}, historical, set())),
              mock.patch.object(gate.acceptance, "check_probes"),
              mock.patch.object(gate.acceptance, "required_groups", return_value=required)):
            # Sign only the actual consumer. The sibling cannot inherit its categories.
            with mock.patch.object(gate.parity, "snapshot", return_value=(frozen, {}, {}, set())):
                self.prepare()
            self.write(self.post, (self.root/self.post).read_text() + "\ncore.entry F opened")
            approved = (self.root/self.post).read_text()
            check()
            plan = {"required": [], "probes": []}
            check(plan)
            self.assertEqual(plan["parity"]["sharedBindings"], {self.name: self.entry["id"]})
            self.assertEqual(plan["parity"]["missingBehavior"], [])
            required.add("core")
            with self.assertRaisesRegex(ValueError, "add reviewed behavior"):
                check()
            required.clear()
            for record, edit in (
                (draft, dict(status="VERIFIED")), (draft, dict(acceptanceTarget=other["id"])),
                (draft, dict(source=[other["source"], self.source])),
                (draft, dict(source=["src/render/components/Unknown/Module.ts", self.source])),
                (draft, dict(source=["src/render/components/Other/Index.vue"])),
                (draft, dict(implementation=[other["current"], self.native])),
                (draft, dict(implementation=[])),
                (old_entry, dict(status="VERIFIED")), (frozen[other["id"]], dict(status="VERIFIED")),
                (self.entry, dict(status="IN_PROGRESS")), (self.entry, dict(current=other["current"])),
                (self.entry, dict(entry="/different")),
                (self.entry, dict(source=other["source"])), (self.item, dict(status="IN_PROGRESS")),
                (self.item, dict(acceptanceTarget="module.unknown")),
            ):
                with self.subTest(edit=edit), mock.patch.dict(record, edit), self.assertRaises(ValueError):
                    check()
            with mock.patch.object(gate.parity, "read_plans", return_value={}), self.assertRaises(ValueError):
                check()
            with self.assertRaisesRegex(ValueError, "restore removed IDs"):
                gate.parity.evaluate(self.root, self.catalog, [], {}, gate.artifact, other["id"])
            for wrong in [dict(report, target=other["id"]), dict(report, checks={}),
                          dict(report, checks={"unknown.key": case}),
                          dict(report, checks={"core.entry": dict(case, result="FAILED")})]:
                self.write(index, json.dumps(wrong))
                with self.assertRaises(ValueError):
                    check()
            (self.root/index).unlink()
            with self.assertRaisesRegex(ValueError, "missing or empty reference"):
                check()
            self.write(index, json.dumps(dict(report, checks={**report["checks"],
                                                             "core.scope": {"behavior": "unrelated"}})))
            check()
            self.write(index, json.dumps(report))
            self.write(self.post, approved.replace("APPROVED", "REJECTED"))
            with self.assertRaisesRegex(ValueError, "stale independent post review"):
                check()
            check(plan)
            self.assertEqual(plan["parity"]["missingBehavior"], [self.name])
            self.write(self.post, approved)
            check()

    def test_full_closure(self):
        # A fresh target consuming the shared UI, with all original cases passing.
        fixture = AcceptanceTests()
        fixture.setUp()
        self.addCleanup(fixture.doCleanups)
        # An indirect control added to an otherwise plain new entry triggers
        # evidence before parity, even though its manifest is unchanged.
        module = "src/modules/Example/Module.tsx"
        self.write(module, 'const metadata = {typeFlag: "example"}; const page = () => <Toggle/>')
        report = fixture.report
        labels = dict(expected={"default": ["Visible"]}, actual={"default": ["Visible"]})
        report["checks"]["ui.controls"]["effects"] = {"labels": labels}
        fixture.write(fixture.post, (fixture.root/fixture.post).read_text() + "\nEFFECT labels E1 compared visible caption")
        self.item["assertions"]["E1"] = "PASSED"
        self.item["evidence"].append(fixture.proof)
        self.write(fixture.proof, (fixture.root/fixture.proof).read_text().replace("ab123456", self.sha[:10]))
        for case in report["checks"].values():
            case.update(behavior=self.name, revision=self.sha[:10])
        self.write(gate.acceptance.DIRECTORY/"module.example.json", json.dumps(report))
        with mock.patch.object(gate.parity, "snapshot", return_value=({}, {}, {}, set())):
            self.prepare()
            self.write(self.post, (self.root/self.post).read_text() + "\n" + (fixture.root/fixture.post).read_text())
            self.write(self.path, json.dumps([self.item]))
            def check():
                locations = {}
                items = gate.load_behaviors(self.root, locations)
                gate.check_behaviors(items, {self.source}, self.root)
                gate.acceptance.audit(self.root, self.catalog, items, gate.artifact, self.entry["id"])
                gate.parity.evaluate(self.root, self.catalog, items, locations, gate.artifact, self.entry["id"])
            check()
            labels["actual"]["default"] = []
            self.write(gate.acceptance.DIRECTORY/"module.example.json", json.dumps(report))
            with self.assertRaisesRegex(ValueError, "labels differ"):
                check()
            labels["actual"]["default"] = ["Visible"]
            self.write(gate.acceptance.DIRECTORY/"module.example.json", json.dumps(report))
            check()
            self.effect.update(change="ADD", actual="extra request", approved=True)
            self.write(self.path, json.dumps([self.item]))
            with self.assertRaisesRegex(ValueError, "difference lacks authorization"):
                check()
            del self.effect["approved"]
            self.effect.update(change="SAME", actual="Open")
            self.write(self.path, json.dumps([self.item]))
            self.write(self.pre, (self.root/self.pre).read_text() + "\nPARITY " +
                       json.dumps(dict(self.row, behavior="example.omitted")))
            with self.assertRaisesRegex(ValueError, "example.omitted.*missing behavior"):
                check()

    def test_origins(self):
        self.effect.update(change="INTERNAL", origin="EQUIVALENT", equivalence="same visible menu")
        self.prepare()
        self.effect.update(origin="PROJECT_REQUIRED", change="ADD", actual="Open and keep file",
                           authority=dict(path="AGENTS.md", quote="Keep the original file"))
        self.prepare()
        self.write("AGENTS.md", "New rule by implementer")
        self.effect["authority"]["quote"] = "New rule by implementer"
        with self.assertRaisesRegex(ValueError, "rule missing"):
            self.audit()
        for origin, folder in [("USER_APPROVED", "approvals"), ("PLATFORM_REQUIRED", "evidence/macos")]:
            ref = f"docs/v1/{folder}/decision.json"
            decision = dict(target=self.entry["id"], behavior=self.name, statement="Keep existing file",
                            source=self.log if origin == "PLATFORM_REQUIRED" else "user request #42",
                            scope=self.row["scope"], decision="ADD", approvedBy="user", platform="macos")
            self.effect.update(origin=origin, authority=dict(path=ref, quote=decision["statement"]))
            with self.assertRaisesRegex(ValueError, "missing or empty"):
                self.audit()
            if origin == "PLATFORM_REQUIRED":
                self.write(ref, json.dumps(decision))
                with self.assertRaisesRegex(ValueError, "necessity"):
                    self.audit()
                decision["necessity"] = "sandbox requires grant"
            self.write(ref, json.dumps(decision))
            self.prepare()

    def test_reject(self):
        frozen = gate.parity.snapshot(self.root)
        patch = mock.patch.object(gate.parity, "snapshot", return_value=frozen)
        patch.start()
        self.addCleanup(patch.stop)
        for obj, key, value, reason in [
            (self.row, "legacy", "0"*40, "fixed original"),
            (self.row, "source", "absent", "fixed original"),
            (self.row, "platform", "linux", "wrong pre"),
            (self.row, "forward", "", "forward/reverse"),
            (self.row, "reverse", "F", "forward/reverse"),
            (self.row, "target", "module.fake", "unknown target"),
            (self.row, "start", "0"*40, "Git evidence unavailable"),
            (self.effect, "open", ["conflict"], "open parity"),
            (self.effect, "change", "BLOCK", "lacks authorization"),
            (self.effect, "actual", "extra request", "lacks authorization"),
            (self.effect, "origin", "UNRESOLVED", "unauthorized"),
            (self.effect, "origin", True, "unauthorized"),
            (self.effect, "origin", "SHARED_DEFAULT", "unauthorized"),
            (self.effect, "proof", {}, "directional evidence"),
            (self.effect["proof"]["F"], "artifact", self.pre, "unlinked"),
            (self.effect["proof"]["R"], "quote", "not present", "missing observation"),
            (self.item, "strategy", "NOT_APPLICABLE", "expected verified"),
            (self.item, "status", "N/A", "cannot erase"),
            *[(self.item["assertions"], "F", s, "unpassed") for s in ("FAILED", "BLOCKED", "NOT_RUN")]
        ]:
            with self.subTest(key=key, value=value):
                old = obj[key]
                obj[key] = value
                self.write(self.pre, "PARITY " + json.dumps(self.row))
                with self.assertRaisesRegex(ValueError, reason):
                    self.audit()
                obj[key] = old
        self.write(self.pre, ("PARITY " + json.dumps(self.row) + "\n") * 2)
        with self.assertRaisesRegex(ValueError, "duplicate parity"):
            self.audit()

    def test_delta(self):
        self.audit()
        self.write(self.native, "new default request")
        with self.assertRaisesRegex(ValueError, "stale independent"):
            self.audit()
        self.effect.update(origin="EXISTING_RUST", consumer=self.native)
        with self.assertRaisesRegex(ValueError, "changed consumer"):
            self.audit()
        self.save()
        with self.assertRaisesRegex(ValueError, "changed consumer"):
            self.audit()
        with self.assertRaisesRegex(ValueError, "restore removed"):
            self.audit([])
        self.effect.update(origin="ORIGINAL")
        self.prepare()
        copied = dict(self.item, id="example.copy", legacy=True, schemaVersion=1)
        self.write(self.pre, (self.root/self.pre).read_text() + "\nexample.copy")
        self.write(self.post, (self.root/self.post).read_text() + "\nexample.copy")
        with self.assertRaisesRegex(ValueError, "example.copy.*missing reviewed plan"):
            self.audit([self.item, copied])

    def test_legacy_and_wip(self):
        original = json.loads((self.root/self.path).read_text())[0]
        self.git("restore", self.pre, self.post, self.log)
        self.audit([original])
        self.write(self.native, "extra request")
        with self.assertRaisesRegex(ValueError, "missing reviewed plan"):
            self.audit([original])
        self.entry["status"] = "IN_PROGRESS"
        self.audit([dict(original, status="IN_PROGRESS")])

    def test_first_historical_index(self):
        original = json.loads((self.root/self.path).read_text())[0]
        self.git("restore", self.pre, self.post, self.log)
        self.audit([original])
        report = dict(checks={"core.entry": dict(behavior=self.name)}, excluded=gate.acceptance.RULES)
        self.write(gate.acceptance.DIRECTORY/"module.example.json", json.dumps(report))
        with self.assertRaisesRegex(ValueError, "missing reviewed plan"):
            self.audit([original])

    def test_append_review_without_reopening_sibling(self):
        original = json.loads((self.root/self.path).read_text())[0]
        self.git("restore", self.pre, self.post, self.log)
        self.write(self.pre, (self.root/self.pre).read_text() + "\nPARITY " +
                   json.dumps(dict(self.row, behavior="another.main", target="module.another")))
        self.catalog["entries"].append(dict(id="module.another", source="another.ts", status="IN_PROGRESS"))
        self.audit([original])

    def test_reuse(self):
        old = json.loads((self.root/self.path).read_text())[0]
        old["assertions"] = {"F": "PASSED"}
        self.write(self.path, json.dumps([old]))
        case = self.effect["proof"]["F"]
        historical = dict(case, assertion="F", behavior=self.name, revision=self.sha[:10])
        self.write(gate.acceptance.DIRECTORY/"module.example.json",
                   json.dumps(dict(checks={"core.entry": historical}, excluded=gate.acceptance.RULES)))
        self.git("restore", self.pre, self.post)
        self.save()
        case.update(result="CLOSED", impact="No change to initial menu")
        with mock.patch.object(gate.parity, "BOUNDARY", self.git("rev-parse", "HEAD").decode().strip()):
            self.prepare()
            case["quote"] = "no duplicate entries"
            with self.assertRaisesRegex(ValueError, "invalid historical reuse"):
                self.audit()
            case["quote"] = "opened default"
            self.write(self.log, (self.root/self.log).read_text() + "\nreplacement")
            with self.assertRaisesRegex(ValueError, "invalid historical reuse"):
                self.audit()

    def test_cross_behavior(self):
        self.write(self.log, (self.root/self.log).read_text().replace("example.local R", "other.local R"))
        with self.assertRaisesRegex(ValueError, "R observation not bound"):
            self.audit()

    def test_category_and_evidence(self):
        self.write(self.native, "changed")
        self.row["categories"] = ["UI"]
        with self.assertRaisesRegex(ValueError, "add reviewed behavior.*FAILURE"):
            self.prepare()
        self.row["categories"] += ["WORKFLOW", "FAILURE"]
        self.prepare()
        self.write(self.log, (self.root/self.log).read_text() + "\ncontradictory run")
        with self.assertRaisesRegex(ValueError, "stale independent"):
            self.audit()


class ReverseObservations(unittest.TestCase):
    def test_menu(self):
        def render(extra):
            menu = {name: lambda n=name: n for name in ("Open", "Edit", "Save")}
            if extra:
                menu["Copy"] = lambda: "Copy"
            return menu
        expected = ["Open", "Edit", "Save"]
        for extra in (False, True):
            menu = render(extra)
            self.assertEqual([menu[k]() for k in expected], expected)
            data = dict(expected=expected, actual=list(menu), extraEntrances=[])
            if extra:
                with self.assertRaisesRegex(ValueError, "ui.extras: observations contradict"):
                    gate.acceptance.check_observations("ui.extras", data)
            else:
                gate.acceptance.check_observations("ui.extras", data)

    def test_download(self):
        def run(variant):
            calls, writes, transport = [], [], []
            def request(phase, purpose, cached=False):
                if cached:
                    return ["v1"]
                calls.append((phase, purpose))
                transport.extend(["redirect", "retry", "ok"])
                return ["v1"]
            def write(name):
                writes.append(name)
                (root/name).write_bytes(b"valid")
            def optional():
                raise ConnectionError("telemetry unavailable")
            with tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                versions = request("load", "list")
                self.assertEqual(versions, ["v1"])
                request("load", "list", cached=True)
                request("install", "archive")
                if variant == "extra request":
                    request("install", "list")
                try:
                    optional()
                except ConnectionError:
                    if variant == "blocked":
                        return False, calls, writes
                # Stage only in this private directory. A failed precondition
                # or cancellation must never publish over the installed version.
                installed = root/"v1"
                installed.write_bytes(b"previous")
                staging = root/"partial"
                try:
                    if variant == "required failed":
                        raise ConnectionError("archive server unavailable")
                    staging.write_bytes(b"broken" if variant == "invalid" else b"valid")
                    if variant == "cancel" or staging.read_bytes() != b"valid":
                        raise ValueError("cancelled or invalid")
                    writes.append("v1")
                    staging.replace(installed)
                except (ConnectionError, ValueError):
                    staging.unlink(missing_ok=True)
                    self.assertEqual(installed.read_bytes(), b"previous")
                    self.assertEqual(list(root.iterdir()), [installed])
                    return False, calls, writes
                if variant == "extra write":
                    write("unrelated")
                request("refresh", "list")
                self.assertEqual((root/"v1").read_bytes(), b"valid")
                self.assertEqual(len(transport), 3 * len(calls))
                return True, calls, writes
        def check(result):
            ok, calls, writes = result
            self.assertTrue(ok, "optional outage blocked install")
            self.assertEqual(calls, [("load", "list"), ("install", "archive"), ("refresh", "list")], "extra request")
            self.assertEqual(writes, ["v1"], "extra write")
        check(run("normal"))
        for variant in ("extra request", "extra write", "blocked"):
            with self.assertRaisesRegex(AssertionError, variant):
                check(run(variant))
        for failure in ("cancel", "invalid", "required failed"):
            ok, _, writes = run(failure)
            self.assertEqual((ok, writes), (False, []))


if __name__ == "__main__":
    unittest.main()
