"""Build and verify the pinned official Command Shortcuts plugin on macOS."""
import argparse
from hashlib import file_digest
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
NAME = "command-shortcuts"
PROFILE = '''(version 1)
(allow default)
(deny network*)
(deny file-write*)
(allow file-write* (subpath (param "FIXTURE")) (literal "/dev/null"))'''


def verify(original, root):
    with subprocess.Popen(["git", "-C", original, "archive", PIN], stdout=subprocess.PIPE) as source:
        subprocess.run(["/usr/bin/tar", "-xf", "-", "-C", root], stdin=source.stdout, check=True)
        source.stdout.close()
        assert source.wait() == 0
    (root / "node_modules").symlink_to(original / "node_modules", target_is_directory=True)
    (root / "tmp").mkdir()
    (root / "home").mkdir()
    env = {**os.environ, "LC_ALL": "C", "TMPDIR": str(root / "tmp"), "HOME": str(root / "home"),
           "CFFIXED_USER_HOME": str(root / "home"), "XDG_CONFIG_HOME": str(root / "home/config")}
    sandbox = ["/usr/bin/sandbox-exec", "-D", f"FIXTURE={root}", "-p", PROFILE]
    tests = sorted((root / "plugins" / NAME / "tests").glob("*.test.ts"))
    assert tests
    subprocess.run([*sandbox, "node", "--import", "tsx", "--test", *tests], cwd=root, env=env, check=True)
    for script in ("plugin-test.ts", "plugin-builder.ts"):
        subprocess.run([*sandbox, "node", "--import", "tsx", f"scripts/{script}", NAME],
                       cwd=root, env=env, check=True)

    destination = root / "dist/plugins" / NAME
    output = destination / NAME
    manifest = json.loads((output / "plugin.json").read_bytes())
    assert (manifest["id"], manifest["apiVersion"], manifest["version"]) == (NAME, 1, "0.1.3")
    package = destination / f"{NAME}-{manifest['version']}.flyenv-plugin"
    with package.open("rb") as archive:
        digest = file_digest(archive, "sha256").hexdigest()
    registry = json.loads((destination / "registry.json").read_bytes())
    entry = next(plugin for plugin in registry["plugins"] if plugin["id"] == NAME)
    assert entry["official"] and entry["artifact"] == {"url": "", "sha256": digest}

    command = [*sandbox, "node", "-p", "require('7zip-bin').path7za"]
    seven_zip = subprocess.check_output(command, cwd=root, env=env, text=True).strip()
    unpacked = root / "unpacked"
    subprocess.run([*sandbox, seven_zip, "x", "-bd", f"-o{unpacked}", package], cwd=root, env=env, check=True)
    (unpacked_manifest,) = unpacked.rglob("plugin.json")
    files = [file for file in output.rglob("*") if file.is_file()]
    for file in files:
        assert (unpacked_manifest.parent / file.relative_to(output)).read_bytes() == file.read_bytes()
    entries = manifest["entry"]
    assert all((unpacked_manifest.parent / entries[kind]).is_file() for kind in ("render", "fork"))
    print(f"Verified {len(files)} original plugin files, API {manifest['apiVersion']}, SHA-256 {digest}.", flush=True)
    harness = root / "scripts/command-shortcuts-install.ts"
    shutil.copyfile(Path(__file__).with_name(f"{harness.name}.in"), harness)
    subprocess.run([*sandbox, "node", "--import", "tsx", harness, root / "install-fixture", package],
                   cwd=root, env=env, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("original", nargs="?", type=Path, default=Path("../FlyEnv"))
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="fve-shortcuts-", dir="/private/tmp") as directory:
        verify(args.original.resolve(strict=True), Path(directory))


if __name__ == "__main__":
    main()
