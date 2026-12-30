"""Isolated targets through the same plan -> template -> acceptance audit as the CLI."""
from copy import deepcopy
from hashlib import sha256
import json
from pathlib import Path
import struct
import subprocess
from unittest.mock import patch
import zlib

import migration_acceptance as acceptance


def image(width, height, density, ink):
    def chunk(tag, payload):
        return (struct.pack(">I", len(payload)) + tag + payload
                + struct.pack(">I", zlib.crc32(tag + payload)))

    w, h = width * density, height * density
    rows = []
    for y in range(h):
        row = bytearray([0])
        for x in range(w):
            inside = 6*density <= x < (6+ink)*density and 8*density <= y < 13*density
            row.extend(b"\0\0\0" if inside else b"\xff\xff\xff")
        rows.append(row)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">2I5B", w, h, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(b"".join(rows))) + chunk(b"IEND", b""))


class EffectChecks:
    def screenshot(self, filename, data, box, density=2):
        path = "docs/v1/evidence/macos/" + filename
        (self.root / path).write_bytes(data)
        return dict(path=path, sha256=sha256(data).hexdigest(), box=box, density=density)

    def mount_example(self):
        # No name registration, capability flags, --include, --only or handwritten plan.
        self.write("src/modules/Example/Module.tsx", '''
            import { Editor } from "./Editor"
            const metadata = {typeFlag: "example", asideIndex: 7}
            const table = serviceInstallationTable("example", "Example", client)
            const packages = new CatalogOperations(sessions, sources, options)
            const page = () => <ServiceManager tools={() => <Editor/>}/>
        ''')
        self.write("src/modules/Example/Editor.tsx", '''
            const files = new VersionDocuments(options)
            export const Editor = () => <Sheet><Toggle onChange={() => client.specific("save")}/></Sheet>
        ''')
        self.write("crates/modules/example/src/service.rs",
                   'fn start(cache: &VersionCache) { command.env("JAVA_HOME", home); }')

    def prepare_service(self, entry=None):
        if entry is None:
            self.mount_example()
        else:
            self.target = entry
            self.item["acceptanceTarget"] = entry["id"]
            repo = Path(__file__).resolve().parents[1]
            for name in ("src", "crates", "tests"):
                (self.root/name).symlink_to(repo/name, target_is_directory=True)
        plan = acceptance.plan(self.root, self.target)
        report = acceptance.template(plan)
        self.assertEqual(set(plan["effects"]), {"icon", "init", "install", "labels", "menu", "lifecycle"})
        required = {"files", "panels", "terminal", "cache", "wire", "service", "installations"}
        if entry is None:
            required.update({"interaction", "drawer", "dependency"})
        self.assertTrue(required <= set(plan["required"]))
        self.assertEqual(plan["probePlan"]["missingOrStale"], plan["probes"])
        # Receipt fixtures model the already-passed shared tests. No NSH result is published.
        runs = {}
        for name in plan["probes"]:
            if entry is None:
                self.write(f"tests/ui/{name}.test.tsx", "example")
            runs[name] = dict(command=acceptance.probe_command(name), exitCode=0,
                              sha256=acceptance.probe_digest(self.root, name))
        self.write(report["probes"], json.dumps(dict(target=self.target["id"], platform="macos-arm64", runs=runs)))
        report["excluded"] = dict.fromkeys(report["excluded"], "no such path")
        for key, case in report["checks"].items():
            case.update(behavior=self.item["id"], assertion="E1", artifact=self.proof,
                        result="PASSED", revision="ab123456", quote="observed " + key)
        for key in ("ui.frame", "ui.extras"):
            report["checks"][key]["observed"] = self.report["checks"][key]["observed"]
        for key, values in {
            "static.initial": dict(received=0, fill=0),
            "static.partial": dict(percent=50, fill=50, width=100),
            "packages.partial": dict(usableRetained=True, unknownInstallEnabled=False, failedSeparated=True),
            "messages.error": dict(visible=1, duplicates=0, localized=True, positionChecked=True),
            "installations.first": dict(preselected=False, clickedBeforeCheck=False),
            "dependency.cold": dict(visitedFirst=False, connected=True),
            "files.write": dict(outputReadable=True, protectedUnchanged=True),
        }.items():
            if key in report["checks"]:
                report["checks"][key]["observed"] = values

        owned = dict(process="pid-11", visibleOwner="pid-11", held=["port-1"])
        labels = {"off": ["TLS"], "on": ["TLS", "Certificate"]}
        menu = {"empty": [], "row": ["Start", "Stop"]}
        values = dict(
            icon=dict(reference=self.screenshot("vue.png", image(38, 32, 1, 22), [0, 0, 38, 32], 1),
                      actual=self.screenshot("rust.png", image(40, 32, 2, 22), [0, 0, 80, 64])),
            labels=dict(expected=labels, actual=deepcopy(labels)),
            menu=dict(expected=menu, actual=deepcopy(menu)),
            init=dict(expected="profile-B", readBack="profile-B", newErrors=[], settled=True),
            install=dict(required=["bin", "templates"], found=["bin", "templates", "docs"],
                         selected="B", resolved="B", preparedByTest=False),
            lifecycle=dict(owner="pid-11", resources=["port-1"], started=owned.copy(), afterFailure=owned.copy(),
                           stopped=dict(process=None, visibleOwner=None, held=[])))
        post = [f"{k} E1 reviewed output" for k in report["checks"]]
        post.extend(f"{k} N/A {reason}" for k, reason in report["excluded"].items())
        for name, spec in plan["effects"].items():
            case = report["checks"][spec["case"]]
            self.assertEqual(case["effects"][name].keys(), values[name].keys())
            case["effects"][name] = values[name]
            post.append(f"EFFECT {name} E1 independently compared {name}")
        self.write(self.post, "\n".join(post))
        self.write(self.proof, "ab123456\n" + "\n".join(c["quote"] for c in report["checks"].values()))
        self.report = report
        self.audit(report, target=self.target["id"])
        for group in required:
            omitted = deepcopy(report)
            omitted["excluded"][group] = "missing from capability flags"
            with self.subTest(group=group), self.assertRaisesRegex(ValueError, "mandatory group excluded"):
                self.audit(omitted, target=self.target["id"])
        self.audit(report, target=self.target["id"])
        return values

    def test_unregistered_service_effects(self):
        self.inject_failures(self.prepare_service())

    def test_shared_control_keeps_the_label_check_at_its_use_site(self):
        # Moving the actual Switch to a shared file must not turn a visible
        # per-module setting into an unobserved detail of the shared control.
        path = "src/modules/Example/Module.tsx"
        header = '''import { Setting as Option } from "../../components/SiteForm"
            const metadata = {typeFlag: "example"}
            const view = () => '''
        self.write(path, header + '<Option label="SSL" checked={tls()} change={update} />')
        self.assertIn("labels", acceptance.plan(self.root, self.target)["effects"])
        self.write(path, header + '<Option label="Text" checkedValue={sample} />')
        self.assertNotIn("labels", acceptance.plan(self.root, self.target)["effects"])

    def test_source_consumer_effects(self):
        repo = Path(__file__).resolve().parents[1]
        catalog = json.loads((repo/"docs/v1/INVENTORY.json").read_text())
        self.inject_failures(self.prepare_service(acceptance.target_entry(catalog, "module.tomcat")))

    def test_real_consumer_without_special_probe(self):
        repo = Path(__file__).resolve().parents[1]
        catalog = json.loads((repo/"docs/v1/INVENTORY.json").read_text())
        entry = acceptance.target_entry(catalog, "module.n8n")
        # Real app entry and imports. Only the observations and receipts are synthetic.
        self.inject_failures(self.prepare_service(entry))

    def inject_failures(self, values):
        bad = self.screenshot("clipped.png", image(40, 32, 2, 12), [0, 0, 80, 64])
        for name, field, replacement, reason in [
            ("icon", "actual", bad, "icon painted bounds"),
            ("icon", "actual", dict(bad, sha256="0"*64), "screenshot changed"),
            ("labels", "actual", {"off": [], "on": ["Certificate"]}, "labels differ"),
            ("menu", "actual", {"empty": ["Browse"], "row": ["Start", "Stop", "Details"]}, "menu differ"),
            ("install", "found", ["bin"], "incomplete distribution"),
            ("install", "preparedByTest", True, "resolve independently"),
            ("install", "resolved", "A", "resolve independently"),
            ("init", "newErrors", ["failed"], "initialization failed"),
            ("init", "settled", False, "initialization failed"),
            ("init", "readBack", "", "missing downstream"),
            ("lifecycle", "started", dict(values["lifecycle"]["started"], process="pid-12"), "mismatch at started"),
            ("lifecycle", "afterFailure", dict(values["lifecycle"]["started"], visibleOwner=None), "mismatch at afterFailure"),
            ("lifecycle", "stopped", dict(values["lifecycle"]["stopped"], held=["port-1"]), "mismatch at stopped"),
        ]:
            with self.subTest(name=name, field=field):
                old = values[name][field]
                values[name][field] = replacement
                with self.assertRaisesRegex(ValueError, reason):
                    self.audit(self.report, target=self.target["id"])
                values[name][field] = old
                self.audit(self.report, target=self.target["id"])
        for name in values:
            case = acceptance.effects.GUIDE[name][0]
            bad_report = deepcopy(self.report)
            del bad_report["checks"][case]["effects"]
            with self.assertRaisesRegex(ValueError, "expected effects"):
                self.audit(bad_report)
            post = (self.root/self.post).read_text()
            self.write(self.post, post.replace("EFFECT " + name, "OMITTED " + name))
            with self.assertRaisesRegex(ValueError, "missing independent review"):
                self.audit(self.report)
            self.write(self.post, post)
        self.audit(self.report)

    def test_offline_entry_and_probe_reuse(self):
        self.write("src/modules/Example/Module.tsx",
                   'const m = {typeFlag: "example"}\n// new CatalogOperations()\nconst page = () => <Text/>')
        self.write("src/modules/Example/Unused.tsx", "const old = () => <Sheet><Toggle/></Sheet>")
        self.assertFalse(acceptance.plan(self.root, self.target)["effects"])
        self.audit(self.report, target=self.target["id"])
        self.prepare_service()
        plan = acceptance.plan(self.root, self.target)
        self.assertEqual(plan["probePlan"]["reviewForReuse"], plan["probes"])
        self.assertEqual(plan["probePlan"]["supplementAfterReview"], [])
        self.write("tests/ui/InstalledRows.test.tsx", "modified")
        changed = acceptance.plan(self.root, self.target)["probePlan"]
        self.assertEqual(changed["missingOrStale"], ["InstalledRows"])
        self.assertEqual(changed["supplementAfterReview"][-2:], ["--only", "InstalledRows"])
        with self.assertRaisesRegex(ValueError, "InstalledRows: probe changed"):
            self.audit(self.report, target=self.target["id"])

        # Exercise the unfiltered dispatcher. Only the external NSH exit codes
        # are simulated. The selected suites and the receipt checks are real.
        path = self.root / self.report["probes"]
        path.unlink()
        def invoke(cmd, **kwargs):
            return subprocess.CompletedProcess(cmd, 7 if cmd == acceptance.probe_command("TerminalProviders") else 0)
        with patch("platform.system", return_value="Darwin"), patch("platform.machine", return_value="arm64"), \
             patch("subprocess.run", side_effect=invoke) as run, patch("builtins.print"):
            with self.assertRaisesRegex(ValueError, "failed shared probes.*TerminalProviders"):
                acceptance.run_probes(self.root, self.target, path, [])
            self.assertEqual([call.args[0] for call in run.call_args_list],
                             [acceptance.probe_command(name) for name in plan["probes"]])
        with self.assertRaisesRegex(ValueError, "TerminalProviders: missing or unsuccessful"):
            self.audit(self.report, target=self.target["id"])
        redo = acceptance.plan(self.root, self.target)["probePlan"]
        self.assertEqual(redo["missingOrStale"], ["TerminalProviders"])
        with patch("platform.system", return_value="Darwin"), patch("platform.machine", return_value="arm64"), \
             patch("subprocess.run", return_value=subprocess.CompletedProcess([], 0)) as run, patch("builtins.print"):
            acceptance.run_probes(self.root, self.target, path, redo["missingOrStale"])
            self.assertEqual(run.call_count, 1)
        self.audit(self.report, target=self.target["id"])

    def test_sidebar_history_through_closure(self):
        """Historical full-window pixels, not a second launch of either service."""
        repo = Path(__file__).resolve().parents[1]
        def archived(path, revision="5afe97e21cf0b9ff7bed0af3c65c1449a0a2e4de"):
            return subprocess.check_output(["git", "show", revision + ":docs/v1/evidence/macos/" + path], cwd=repo)
        values = self.prepare_service()
        tomcat = "tomcat/tomcat-nav-running.png"
        # MinIO's old Vue fixture has no sidebar. Use the previously reviewed
        # 30pt-wide wordmark envelope, independently drawn at 1x, as a control.
        for key, reference, box, bad, wrong_box, good, right_box in [
            ("running", archived("tomcat/original-running.png"), [52, 14, 64, 64],
             archived(tomcat, "4fc2309da4214f52dab3f763adda07a8295bd8c0"),
             [60, 877, 64, 64], archived(tomcat), [60, 877, 64, 64]),
            ("stopped", image(42, 32, 1, 30), [0, 0, 42, 32],
             archived("minio/first-empty.png"), [60, 1107, 64, 64],
             archived("minio/sidebar-wordmark.png"), [60, 1261, 64, 64]),
        ]:
            with self.subTest(key=key):
                values["icon"].update(
                    reference=self.screenshot("ref.png", reference, box, 1 if key == "stopped" else 2),
                    actual=self.screenshot("before.png", bad, wrong_box))
                with self.assertRaisesRegex(ValueError, "icon painted bounds"):
                    self.audit(self.report, target=self.target["id"])
                values["icon"]["actual"] = self.screenshot("after.png", good, right_box)
                self.audit(self.report, target=self.target["id"])
