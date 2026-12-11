"""Read fixed local plugin manifests and visit the Rust catalog using an isolated installation."""
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import platform
import subprocess
import sys
import tempfile

pin = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
original = Path(sys.argv[1] if len(sys.argv) > 1 else "../FlyEnv").resolve()
repository = Path(__file__).resolve().parents[2]


def git(*args):
    return subprocess.check_output(["git", "-C", str(original), *args])


with tempfile.TemporaryDirectory(prefix="flyenv-pinned-plugin-catalog-") as temp:
    root = Path(temp)
    (root / ".pinned-test-root").touch()
    secret = "fixture-only"
    (root / ".plugin-install-secret").write_text(secret)
    host = {"Darwin": "macOS", "Windows": "Windows", "Linux": "Linux"}[platform.system()]
    machine = {"arm64": "arm64", "aarch64": "arm64", "x86_64": "x64", "i386": "ia32"}.get(platform.machine())
    records, expected = {}, {}
    sources = git("ls-tree", "-r", "--name-only", pin, "plugins").decode().splitlines()
    for source in sources:
        parts = PurePosixPath(source).parts
        if len(parts) != 3 or parts[-1] != "plugin.json":
            continue
        raw = git("show", pin + ":" + source)
        m = json.loads(raw)
        ident, version = m["id"], m["version"]
        package = root / "plugins" / ident / version
        package.mkdir(parents=True)
        (package / "plugin.json").write_bytes(raw)
        for entry in m["entry"].values():
            path = PurePosixPath(entry)
            assert not path.is_absolute() and ".." not in path.parts
            assert str(PurePosixPath(source).parent / path) in sources
            dest = package / path
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_text("throw Error('Plugin execution is outside this fixture')")
        token = hashlib.sha256(f"{secret}:{ident}:{version}:".encode() + raw).hexdigest()
        records[ident] = {"activeVersion": version, "installToken": token, "enabled": True}
        status = "metadataVerified"
        if m["module"].get("platform") and host not in m["module"]["platform"]:
            status = "unsupportedPlatform"
        elif m.get("architecture") and machine not in m["architecture"]:
            status = "unsupportedArchitecture"
        elif m.get("runtime") or m.get("mcp"):
            status = "capabilitiesUnverified"
        expected[ident] = status
    assert len(expected) == 13
    (root / "plugins.json").write_text(json.dumps({"version": 2, "plugins": records}))
    (root / "expected.json").write_text(json.dumps(expected))
    subprocess.run(["cargo", "test", "--locked", "-p", "flyenv-application", "--test", "plugin_catalog",
                    "pinned_source_manifests_are_discovered_without_loading_their_entries", "--", "--ignored", "--exact"],
                   check=True, cwd=repository, env={**os.environ, "FLYENV_PRIVATE_PLUGIN_FIXTURE": str(root)})
    print(f"Verified {len(expected)} pinned manifests on {host}/{machine}.")
