"""Replay the pinned AI Memory plugin with disposable data on macOS."""
import argparse
import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile


PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
PROFILE = '''(version 1)
(allow default)
(deny network*)
(deny file-write*)
(allow file-write* (subpath (param "FIXTURE")) (literal "/dev/null"))'''


def wait_for_acceptance(command, root, env):
    with subprocess.Popen(command, cwd=root, env=env, start_new_session=True) as probe:
        try:
            return probe.wait(timeout=160)
        except subprocess.TimeoutExpired:
            os.killpg(probe.pid, signal.SIGTERM)
            try:
                probe.wait(timeout=10)
            except subprocess.TimeoutExpired:
                os.killpg(probe.pid, signal.SIGKILL)
                probe.wait()
            raise


def verify(original, root):
    env = {name: os.environ[name] for name in ("PATH", "USER", "LOGNAME", "__CF_USER_TEXT_ENCODING")
           if name in os.environ}
    env.update(LC_ALL="C", TMPDIR=str(root / "tmp"), HOME=str(root / "home"),
               CFFIXED_USER_HOME=str(root / "home"), XDG_CONFIG_HOME=str(root / "home/config"),
               HTTP_PROXY="http://127.0.0.1:9", HTTPS_PROXY="http://127.0.0.1:9",
               NO_PROXY="localhost,127.0.0.1,::1")
    with subprocess.Popen(["git", "-C", original, "archive", PIN], stdout=subprocess.PIPE, env=env) as source:
        subprocess.run(["/usr/bin/tar", "-xf", "-", "-C", root], stdin=source.stdout, env=env, check=True)
        source.stdout.close()
        assert source.wait() == 0
    (root / "node_modules").symlink_to(original / "node_modules", target_is_directory=True)
    for name in ("tmp", "home"):
        (root / name).mkdir()
    sandbox = ["/usr/bin/sandbox-exec", "-D", f"FIXTURE={root}", "-p", PROFILE]
    tests = sorted((root / "plugins/ai-memory/tests").glob("*.test.ts"))
    assert len(tests) == 35
    node = ["node", "--import", "tsx"]
    subprocess.run([*sandbox, *node, "--test", "--test-concurrency=2", *tests], cwd=root, env=env, check=True)
    subprocess.run([*sandbox, *node, "scripts/plugin-test.ts", "ai-memory"], cwd=root, env=env, check=True)

    # Electron starts sandboxed renderer and utility processes itself. Run the
    # original loopback-only acceptance driver against the same private checkout.
    command = [*node, "scripts/ai-memory-acceptance.ts", "--skip-agents"]
    code = wait_for_acceptance(command, root, env)
    output = root / ".superpowers/sdd/2026-11-03-flyenv-ai-memory/acceptance/result.json"
    result = json.loads(output.read_bytes())
    assert code == 0 and result["ok"] and result["phases"] == 2
    assert result["agentsRun"] is False
    assert len(result["checkpoints"]) == 6
    print("Original AI Memory passed six real loopback MCP/renderer IPC checks through two host processes.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("original", nargs="?", type=Path, default=Path("../FlyEnv"))
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="fve-ai-memory-", dir="/private/tmp") as directory:
        verify(args.original.resolve(strict=True), Path(directory))


if __name__ == "__main__":
    main()
