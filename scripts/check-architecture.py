"""Check production dependency direction and the FlyEnv module composition roots."""
from pathlib import Path
import json
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
ALLOWED = {
    "flyenv-native": {"flyenv-application"},
    "flyenv-application": {"flyenv-core", "flyenv-shared", "flyenv-platform", "flyenv-terminal", "flyenv-module-api"},
    "flyenv-core": {"flyenv-platform", "flyenv-shared", "flyenv-terminal", "flyenv-module-api"},
    "flyenv-module-api": {"flyenv-shared"},
    "flyenv-platform": {"flyenv-shared"},
    "flyenv-shared": set(),
    "flyenv-terminal": {"flyenv-shared", "flyenv-platform"},
}
FEATURE_DEPS = {"flyenv-core", "flyenv-module-api", "flyenv-shared", "flyenv-platform", "flyenv-terminal"}
IMPORTS = re.compile(r'''(?:\bfrom\s*|\bimport\s*(?:\(\s*)?)([\"'])([^"'\n]+)\1''')

def feature_manifest(path):
    parts = tuple(path.replace(chr(92), "/").split("/"))
    return parts[-4:-2] == ("crates", "modules") or (
        parts[-4:-3] == ("plugins",) and parts[-2:] == ("fork", "Cargo.toml")
    )


def optional_module_pages(root):
    yield from (root / "src/plugins").glob("*/Module.ts*")
    yield from (root / "plugins").glob("*/render/Module.ts*")


def rust_edges(packages):
    errors = []
    names = {p["name"] for p in packages}
    modules = {p["name"] for p in packages if feature_manifest(p["manifest_path"])}
    graph = {}
    for package in packages:
        name = package["name"]
        allowed = ALLOWED.get(name, FEATURE_DEPS if name in modules else set()).copy()
        if name == "flyenv-application":
            allowed.update(modules)
        graph[name] = set()
        for dep in package["dependencies"]:
            if dep.get("kind") == "dev":
                continue
            target = dep["name"]  # Cargo reports the actual package for renamed dependencies.
            if name != "flyenv-native" and target.startswith("nsh-"):
                errors.append(f"{name} depends on host library {target}")
            if target in names:
                graph[name].add(target)
                if target not in allowed:
                    errors.append(f"forbidden Cargo edge {name} -> {target}")
    complete = set()
    def visit(name, path):
        if name in path:
            errors.append("cycle: " + " -> ".join([*path, name]))
            return
        if name in complete:
            return
        for target in graph[name]:
            visit(target, [*path, name])
        complete.add(name)
    for name in graph:
        visit(name, [])
    return errors

def module_of(path):
    parts = path.parts
    return parts[2] if len(parts) >= 3 and parts[:2] == ("src", "modules") else None

def check_import(file, target):
    origin, destination = module_of(file), module_of(target)
    if destination and destination != origin and file != Path("src/app/Composition.ts"):
        return f"forbidden import {file} -> {target}"
    if file.parts[1:2] in {("core",), ("bridge",), ("components",), ("store",)} and target.parts[:2] == ("src", "app"):
        return f"public layer imports application shell {file} -> {target}"
    if origin and target.parts[:2] == ("src", "app"):
        return f"module imports application shell {file} -> {target}"
    return None

def aliases(config):
    if not config.is_file():
        return {}
    data = json.loads(re.sub(r"(?m)^\s*//[^\n]*", "", config.read_text()))
    inherited = aliases(config.parent / data["extends"]) if data.get("extends") else {}
    opts = data.get("compilerOptions", {})
    for key, values in opts.get("paths", {}).items():
        inherited[key] = [config.parent / opts.get("baseUrl", ".") / value for value in values]
    return inherited

def resolve(file, target, paths, root):
    if target.startswith("."):
        return (file.parent / target).resolve()
    for key in sorted(paths, key=lambda k: (k.count("*"), -len(k))):
        pattern = re.escape(key).replace(r"\*", "(.*)")
        match = re.fullmatch(pattern, target)
        if match:
            for option in paths[key]:
                candidate = Path(str(option).replace("*", match.group(1) if match.groups() else "")).resolve()
                if candidate.is_relative_to(root / "src"):
                    return candidate
    return None

def module_behavior(ids):
    # Match an operation, command, editor identity or branch, not prose mentioning software.
    names = "|".join(re.escape(name) for name in sorted(ids))
    if not names:
        return re.compile(r"(?!)")
    ident = "(?:" + names + ")"
    return re.compile(
        r"\bbrew\s+(?:install|uninstall)\s+" + ident + r"\b"
        + r"|[\"']" + ident + r"(?:-config-editor|\.(?:status|start|scan|configRead|downloadStatus|ext\.[\w-]+))[\"']"
        + r"|(?:===?|!==?|\bcase\s+)\s*[\"']" + ident + r"[\"']"
        + r"|[\"']" + ident + r"[\"']\s*(?:===?|!==?|=>)"
    )


def production_frontend(root, ids=()):
    behavior = module_behavior(ids)
    paths = aliases(root / "tsconfig.json")
    errors = []
    for file in [root / "App.tsx", *(root / "src").rglob("*.ts"), *(root / "src").rglob("*.tsx"),
                 *(root / "plugins").rglob("*.ts"), *(root / "plugins").rglob("*.tsx")]:
        rel = file.relative_to(root)
        source = file.read_text()
        for _, target in IMPORTS.findall(source):
            dest = resolve(file, target, paths, root)
            if dest and dest.is_relative_to(root):
                error = check_import(rel, dest.relative_to(root))
                if error:
                    errors.append(error)
        if rel.parts[1:2] in {("components",), ("core",), ("bridge",), ("store",), ("app",)} and rel.name != "Composition.ts":
            if behavior.search(source):
                errors.append(f"software-specific behavior in {rel}")
    return errors

def manifests(root, packages):
    backend, frontend, errors = {}, {}, []
    for package in packages:
        manifest = Path(package["manifest_path"])
        if not feature_manifest(str(manifest)):
            continue
        text = "\n".join(p.read_text() for p in (manifest.parent / "src").rglob("*.rs"))
        # Preserve the condition on both sides even on hosts where it is false.
        text = re.sub(r'#\[cfg\(target_os = "macos"\)\]\s*"([a-zA-Z]+)",', r'"macos/\1",', text)
        text = re.sub(r'#\[cfg\(unix\)\]\s*"([a-zA-Z]+)",', r'"unix/\1",', text)
        declarations = re.findall(r'pub const MANIFEST\s*:\s*ModuleManifest\s*=\s*ModuleManifest\s*\{\s*type_flag:\s*"([^"]+)",\s*capabilities:\s*&\[([^\]]*)\]', text)
        if not declarations:
            errors.append(f"{package['name']}: missing inspectable capability manifest")
            continue
        for key, caps in declarations:
            if key in backend:
                errors.append("duplicate backend module " + key)
            backend[key] = sorted(re.findall(r'"([^"]+)"', caps))
    for module in [*(root / "src/modules").glob("*/Module.ts*"),
                   *optional_module_pages(root)]:
        text = module.read_text()
        metadata = module.parent / "Navigation.ts"
        if metadata.is_file():
            text += metadata.read_text()
        text = re.sub(r'\.\.\.\(platform\.os === "macos" \? \["([a-zA-Z]+)" as const\] : \[\]\)', r'"macos/\1"', text)
        text = re.sub(r'\.\.\.\(platform\.os !== "windows" \? \["([a-zA-Z]+)" as const\] : \[\]\)', r'"unix/\1"', text)
        keys = list(re.finditer(r'typeFlag:\s*"([^"]+)"', text))
        for index, key in enumerate(keys):
            # One owner may take its name from Navigation.ts. With more than
            # one owner, a capability list must follow its own declaration.
            end = keys[index + 1].start() if index + 1 < len(keys) else len(text)
            definition = text if len(keys) == 1 else text[key.end():end]
            caps = re.search(r'capabilities:\s*\[([^\]]*)\]', definition)
            if caps:
                if key[1] in frontend:
                    errors.append("duplicate frontend module " + key[1])
                frontend[key[1]] = sorted(re.findall(r'"([^"]+)"', caps[1]))
    # buildNavigation concatenates the remaining placeholders with real definitions.
    navigation = root / "src/navigation.ts"
    if navigation.is_file():
        entries = navigation.read_text().partition("export const modules")[2]
        for key in re.findall(r'\bid:\s*"([^"]+)"', entries):
            if key in frontend:
                errors.append("duplicate navigation placeholder for " + key)
    if frontend != backend:
        errors.append(f"module capability mismatch: TSX {frontend}, Rust {backend}")
    def current(capabilities):
        return sorted(name.removeprefix("macos/").removeprefix("unix/") for name in capabilities
                      if (sys.platform == "darwin" or not name.startswith("macos/"))
                      and (sys.platform != "win32" or not name.startswith("unix/")))
    return {key: current(caps) for key, caps in backend.items()}, errors

def hardcoding(root, ids):
    errors = []
    forbidden = module_behavior(ids)
    for layer in ("core", "shared", "platform", "terminal", "module-api"):
        for file in (root / "crates" / layer / "src").rglob("*"):
            if file.suffix not in {".rs", ".sh"}:
                continue
            source = re.split(r'#\[cfg\(test\)\]\s*mod tests', file.read_text())[0]
            if forbidden.search(source):
                errors.append(f"software-specific operation in {file.relative_to(root)}")
    return errors

def negative_tests():
    a = {"name": "flyenv-core", "manifest_path": "/repo/crates/core/Cargo.toml",
         "dependencies": [{"name": "flyenv-demo", "rename": "alias", "kind": None}]}
    b = {"name": "flyenv-demo", "manifest_path": "/repo/crates/modules/demo/Cargo.toml",
         "dependencies": [{"name": "flyenv-core", "kind": None}]}
    failures = rust_edges([a, b])
    assert any("forbidden" in v for v in failures) and any("cycle" in v for v in failures)
    assert check_import(Path("src/components/UI/Action.tsx"), Path("src/modules/Demo/Private"))
    assert check_import(Path("src/modules/One/Module.ts"), Path("src/modules/Two/Private"))
    assert not check_import(Path("src/app/Composition.ts"), Path("src/modules/Demo/Module"))
    import tempfile
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve()
        source = root / "src/components/Demo.ts"
        source.parent.mkdir(parents=True)
        (root / "App.tsx").write_text("")
        (root / "tsconfig.json").write_text(json.dumps({"compilerOptions":{"paths":{"@/*":["src/*"]}}}))
        source.write_text('import type { Private } from "@/modules/Target/Private"')
        assert production_frontend(root)
    print("Negative fixtures rejected a renamed Cargo edge, a cycle, a private import and an aliased import.")

def registered_modules(root, ids):
    """Compare discovered production manifests with actual lazy application registration."""
    import os
    import tempfile
    with tempfile.TemporaryDirectory() as home:
        env = dict(os.environ, FLYENV_POC_HOME=home)
        env.pop("FLYENV_ARCH_REDIS", None)
        result = subprocess.check_output(["cargo", "run", "--quiet", "--locked", "-p",
            "flyenv-application", "--example", "list_modules"], cwd=root, env=env)
        registered = json.loads(result)
        if any(Path(home).iterdir()):
            return ["listing metadata initialized a module on disk"]
    actual = {item["typeFlag"]: sorted(item["capabilities"]) for item in registered}
    return [] if actual == ids and len(actual) == len(registered) else [
        f"registered runtime modules {actual} differ from declarations {ids}"]


def third_module_tests():
    import tempfile
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp).resolve()
        common = root / "src/components/Browser.ts"
        common.parent.mkdir(parents=True)
        (root / "App.tsx").write_text("")
        (root / "tsconfig.json").write_text(json.dumps({"compilerOptions":{"paths":{"@/*":["src/*"]}}}))
        manifest = root / "crates/modules/draw-tool/Cargo.toml"
        rust = manifest.parent / "src/lib.rs"
        rust.parent.mkdir(parents=True)
        rust.write_text('pub const MANIFEST: ModuleManifest = ModuleManifest { type_flag: "draw-tool", capabilities: &[], };')
        packages = [{"name":"flyenv-draw-tool","manifest_path":str(manifest)}]
        definition = root / "src/modules/Sketch/Module.ts"
        definition.parent.mkdir(parents=True)
        definition.write_text('const definition = {typeFlag: "draw-tool", capabilities: []}')
        ids, errors = manifests(root, packages)
        assert ids == {"draw-tool": []} and not errors
        baseline = rust.read_text(), definition.read_text()
        rust.write_text(baseline[0].replace('&[]','&[#[cfg(unix)] "versions", "service",]'))
        definition.write_text(baseline[1].replace('[]','[...(platform.os !== "windows" ? ["versions" as const] : []), "service"]'))
        entries, drift = manifests(root, packages)
        assert not drift and entries["draw-tool"] == (["service"] if sys.platform=="win32" else ["service","versions"])
        definition.write_text(baseline[1].replace('[]','["versions", "service"]'))
        assert any("capability mismatch" in error for error in manifests(root, packages)[1])
        rust.write_text(baseline[0])
        definition.write_text(baseline[1])
        navigation = root / "src/navigation.ts"
        navigation.write_text('export const modules: ModuleEntry[] = [{ id: "draw-tool" }]')
        assert "duplicate navigation placeholder for draw-tool" in manifests(root, packages)[1]
        navigation.write_text('export const modules: ModuleEntry[] = [{ id: "pending" }]')
        assert not manifests(root, packages)[1]
        original = rust.read_text()
        extra = original.replace("draw-tool", "second-tool")
        rust.write_text(original + "\nmod second { " + extra + " }")
        assert manifests(root, packages)[0] == {"draw-tool": [], "second-tool": []}
        assert any("capability mismatch" in e for e in manifests(root, packages)[1])
        first_ui = definition.read_text()
        definition.write_text(first_ui + '\nconst second = {typeFlag: "second-tool", capabilities: []}')
        assert not manifests(root, packages)[1]
        definition.write_text(first_ui)
        rust.write_text(original + "\nmod second { " + original + " }")
        assert any("duplicate backend" in e for e in manifests(root, packages)[1])
        rust.write_text(original.replace('&[]', '&[#[cfg(target_os = "macos")] "versions", "service"]'))
        definition.write_text(first_ui.replace('[]', '["versions", "service"]'))
        assert any("capability mismatch" in e for e in manifests(root, packages)[1])
        definition.write_text(first_ui.replace('[]', '[...(platform.os === "macos" ? ["versions" as const] : []), "service"]'))
        actual, errors = manifests(root, packages)
        assert not errors and actual["draw-tool"] == (["service", "versions"] if sys.platform == "darwin" else ["service"])
        definition.write_text(first_ui)
        rust.write_text(original)
        def frontend(source):
            common.write_text(source)
            return production_frontend(root, ids)
        assert frontend('if (selected === "draw-tool") show()')
        assert frontend('const load = () => import("@/modules/Sketch/Private")')
        assert frontend('import { start } from "../app/Composition"')
        assert not frontend('const name = "draw-tool" // searchable display name')
        shared = root / "crates/shared/src/lib.rs"
        shared.parent.mkdir(parents=True)
        shared.write_text('match id { "draw-tool" => select(), _ => other() }')
        assert hardcoding(root, ids)
        second = definition.parent.parent / "Other/Module.ts"
        second.parent.mkdir()
        second.write_text(definition.read_text())
        assert any("duplicate frontend" in e for e in manifests(root, packages)[1])
        second.unlink()
        definition.unlink()
        assert any("mismatch" in e for e in manifests(root, packages)[1])
    print("Discovered third module: accepted tool metadata, rejected branching, private dynamic import, missing and duplicate declarations.")


def main():
    if "--self-test" in sys.argv:
        negative_tests()
        third_module_tests()
        return 0
    metadata = subprocess.check_output(["cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"], cwd=ROOT)
    packages = json.loads(metadata)["packages"]
    declared, errors = manifests(ROOT, packages)
    errors += rust_edges(packages) + production_frontend(ROOT, declared) + hardcoding(ROOT, declared)
    if "--runtime" in sys.argv:
        # Optional service modules require an approved package. An empty home
        # must expose none of them in the built-in registry.
        optional = {key for p in optional_module_pages(ROOT)
                    for key in re.findall(r'typeFlag:\s*"([^"]+)"', p.read_text())}
        errors += registered_modules(ROOT, {k:v for k,v in declared.items() if k not in optional})
    for error in errors:
        print(error, file=sys.stderr)
    if not errors:
        print("Cargo and frontend production boundaries passed.")
    return int(bool(errors))

if __name__ == "__main__":
    sys.exit(main())
