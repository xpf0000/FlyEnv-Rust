"""Capture the pinned Temporal and Temporal CLI Vue pages in an isolated macOS Electron session."""
import argparse
import importlib.util
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIXTURE_ROOT = "/private/tmp/flyenv-temporal-preview"


def templates(original, pin):
    def source(name):
        path = f"src/fork/module/{name}/util.ts"
        return subprocess.check_output(["git", "-C", original, "show", f"{pin}:{path}"], text=True)

    def literal(text, name):
        return re.search(rf"function {name}\b.*?return `([\s\S]*?)`", text, re.S)[1]

    server_code = source("Temporal")
    cli_code = source("TemporalCli")
    server = literal(server_code, "buildServerYaml").replace("${dir}", FIXTURE_ROOT + "/server/temporal/data")
    ui = literal(server_code, "buildUiYaml")
    cli = []
    for line in re.search(r"const lines = \[\n([\s\S]+?)\n\s*]", cli_code)[1].splitlines():
        value = line.strip().removesuffix(",")
        if value == '`db-filename=${dbFile}`':
            cli.append(f"db-filename={FIXTURE_ROOT}/server/temporal-cli/data/dev.db")
        else:
            assert value.startswith("'") and value.endswith("'"), value
            cli.append(value[1:-1])
    return {"server": server, "ui": ui, "cli": "\n".join(cli) + "\n"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=Path("../FlyEnv"))
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's Electron dependencies")
    resources = HERE
    spec = importlib.util.spec_from_file_location("composer_probe", resources / "composer-probe.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    original = args.original_checkout.resolve()
    output = args.screenshots_dir.resolve()
    outputs = templates(original, composer.PIN)
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-temporal-capture-") as staging:
        base = Path(staging)
        for name in ("vite.proof.mjs", "host.cjs", "preload.cjs", "service-renderer.mjs", "index.html",
                     "service-adapters.mjs", "fixture-adapters.mjs", "ruby-perl-adapters.mjs"):
            (base / name).symlink_to(resources / name)
        (base / "bun-deno-profiles.mjs").write_text(
            'export default { module: "temporal", rows: [], path: [], brew: [], port: [] }\n'
            f"export const templates = {json.dumps(outputs)}\n"
            f"export const fixtureRoot = {json.dumps(FIXTURE_ROOT)}\n"
        )
        for suffix in ("page.mjs", "adapters.mjs", "captures.cjs", "boundaries.mjs"):
            (base / f"composer-{suffix}").symlink_to(HERE / f"temporal-{suffix}")
        composer.RESOURCES = base
        composer.capture(original, output, capture_module="temporal")
        (output / "composer-renderer.log").rename(output / "temporal-renderer.log")
        log_lines = (output / "temporal-renderer.log").read_text().splitlines(keepends=True)
        for name, prefix in (("layout.jsonl", "TEMPORAL_LAYOUT "), ("requests.jsonl", "TEMPORAL_REQUESTS ")):
            lines = [line.removeprefix(prefix) for line in log_lines if line.startswith(prefix)]
            (output / name).write_text("".join(lines))
        for key, filename in {"server": "temporal-server.yaml", "ui": "temporal-ui.yaml",
                              "cli": "temporal-cli.conf"}.items():
            (output / filename).write_text(outputs[key])


if __name__ == "__main__":
    main()
