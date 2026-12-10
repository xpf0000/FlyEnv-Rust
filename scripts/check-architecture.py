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
IMPORTS = re.compile(r'''(?:\bfrom\s*|\bimport\s*(?:\(\s*)?)(["'])([^"'\n]+)\1''')

def rust_edges(packages):
    errors = []
    names = {p["name"] for p in packages}
    modules = {p["name"] for p in packages if "/crates/modules/" in p["manifest_path"].replace(chr(92), "/")}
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

def production_frontend(root):
    paths = aliases(root / "tsconfig.json")
    errors = []
    for file in [root / "App.tsx", *(root / "src").rglob("*.ts"), *(root / "src").rglob("*.tsx")]:
        rel = file.relative_to(root)
        source = file.read_text()
        for _, target in IMPORTS.findall(source):
            dest = resolve(file, target, paths, root)
            if dest and dest.is_relative_to(root):
                error = check_import(rel, dest.relative_to(root))
                if error:
                    errors.append(error)
        if rel.parts[1:2] in {("components",), ("core",), ("bridge",), ("store",), ("app",)} and rel.name != "Composition.ts":
            if re.search(r'''\b(?:brew (?:install|uninstall) nginx|nginx-config-editor)\b|(?:===|==)\s*["'](?:nginx|redis)["']''', source, re.I):
                errors.append(f"software-specific behavior in {rel}")
    return errors

def manifest_errors(root, packages):
    backend, frontend, errors = {}, {}, []
    for package in packages:
        manifest = Path(package["manifest_path"])
        if not manifest.is_relative_to(root / "crates/modules"):
            continue
        text = "\n".join(p.read_text() for p in (manifest.parent / "src").rglob("*.rs"))
        match = re.search(r'pub const MANIFEST\s*:\s*ModuleManifest\s*=\s*ModuleManifest\s*\{\s*type_flag:\s*"([^"]+)",\s*capabilities:\s*&\[([^\]]*)\]', text)
        if not match:
            errors.append(f"{package['name']}: missing inspectable capability manifest")
            continue
        key, caps = match.groups()
        if key in backend:
            errors.append("duplicate backend module " + key)
        backend[key] = sorted(re.findall(r'"([^"]+)"', caps))
    for module in (root / "src/modules").glob("*/Module.ts*"):
        text = module.read_text()
        metadata = module.parent / "Navigation.ts"
        if metadata.is_file():
            text += metadata.read_text()
        key = re.search(r'typeFlag:\s*"([^"]+)"', text)
        caps = re.search(r'capabilities:\s*\[([^\]]*)\]', text)
        if key and caps:
            if key[1] in frontend:
                errors.append("duplicate frontend module " + key[1])
            frontend[key[1]] = sorted(re.findall(r'"([^"]+)"', caps[1]))
    if frontend != backend:
        errors.append(f"module capability mismatch: TSX {frontend}, Rust {backend}")
    return errors

def hardcoding(root):
    errors = []
    forbidden = re.compile(r'brew\s+(?:install|uninstall)\s+(?:nginx|redis)|"(?:nginx|redis)\.(?:status|start|configRead|downloadStatus)"|(?:==|=>)\s*"(?:nginx|redis)"')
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

def main():
    if "--self-test" in sys.argv:
        negative_tests()
        return 0
    metadata = subprocess.check_output(["cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"], cwd=ROOT)
    packages = json.loads(metadata)["packages"]
    errors = rust_edges(packages) + production_frontend(ROOT) + manifest_errors(ROOT, packages) + hardcoding(ROOT)
    for error in errors:
        print(error, file=sys.stderr)
    if not errors:
        print("Cargo and frontend production boundaries passed.")
    return int(bool(errors))

if __name__ == "__main__":
    sys.exit(main())
