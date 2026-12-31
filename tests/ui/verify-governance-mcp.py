"""Launch the real MCP service adapters as isolated Rust tests, never a network server."""
import argparse
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from governance_window import PROFILES, SIZES, live_fixture, put


def build():
    command = ["cargo", "test", "--locked", "--no-run", "--message-format=json",
               "-p", "flyenv-application", "--lib"]
    messages = subprocess.check_output(command, text=True)
    [executable] = [obj["executable"] for obj in map(json.loads, messages.splitlines())
                    if obj.get("executable") and obj["target"]["name"] == "flyenv_application"]
    return executable


def run_test(test, base, module, releases):
    home, run, env, bins, ports = live_fixture(base, module, SIZES[0], releases, switch=True)
    env.pop("FLYENV_POC_HOME", None)
    if module == "rnacos":
        for name in ["rnacos-manual.log", "other.log"]:
            put(run / "server" / module / name, name)
    put(base / "governance.json", dict(flag=module, requested=bins[1].parent.name,
                                       bin=str(bins[1]), other=str(bins[0]), ports=ports))
    done = subprocess.run([test, "composition::mcp::services::governance::service_governance",
                           "--ignored", "--nocapture"], cwd=base, env=env, text=True,
                          stdout=subprocess.PIPE, check=True, timeout=180)
    assert "1 passed" in done.stdout, done.stdout
    assert json.loads((home / "user.json").read_text())["server"][module]["current"]["bin"] == str(bins[0])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--module", action="append", choices=PROFILES)
    parser.add_argument("--releases", type=Path, required=True)
    args = parser.parse_args()
    binary = build()
    for flag in args.module or PROFILES:
        with TemporaryDirectory(prefix="flyenv-profile-") as temp:
            run_test(binary, Path(temp).resolve(), flag, args.releases.resolve(strict=True))
