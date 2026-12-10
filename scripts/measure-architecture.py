"""Compare macOS FlyEnv release bundles using private data roots and the same AX actions."""
import argparse
import csv
import os
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile
import time

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--before", type=Path, required=True)
parser.add_argument("--after", type=Path, required=True)
parser.add_argument("--output", type=Path, required=True)
parser.add_argument("--reverse", action="store_true", help="measure the new bundle first on a repeat run")
parser.add_argument("--service-only", action="store_true",
                    help="measure launch and idle service without interacting with the desktop")
args = parser.parse_args()
args.output.mkdir(parents=True, exist_ok=True)


def capture(command, destination):
    with destination.open("w") as output:
        subprocess.run(command, cwd=root, stdout=output, check=True)


def sample(bundle, label, tools):
    directory = args.output / label
    directory.mkdir(exist_ok=True)
    binary = bundle.resolve() / "Contents/MacOS/FlyEnvNativePoC"
    capture(["du", "-sk", bundle], directory / "release-size.txt")
    capture([tools / "launch", binary], directory / "launch.csv")
    with tempfile.TemporaryDirectory(prefix="flyenv-release-profile-") as data:
        process = subprocess.Popen([binary, "-ApplePersistenceIgnoreState", "YES"], env={**os.environ, "FLYENV_POC_HOME": data},
                                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        pid = str(process.pid)
        measure = [sys.executable, root / "scripts/measure-process.py", pid]
        try:
            time.sleep(2)
            capture(measure, directory / "service.csv")
            if args.service_only:
                return directory
            capture([tools / "navigation", pid], directory / "navigation.csv")
            subprocess.run([tools / "navigation", pid, "tab-config"], check=True)
            time.sleep(1)
            capture(measure, directory / "editor.csv")
            subprocess.run([tools / "navigation", pid, "tab-errorLog"], check=True)
            capture(measure, directory / "idle-log.csv")
            # Include widget and cursor retention while tailing a real large log.
            log = Path(data) / "nginx/common/logs/error.log"
            line = b"2026/12/08 sample log line from the release measurement\n"
            block = (line * (1024 * 1024 // len(line) + 1))[:1024 * 1024]
            with log.open("ab") as handle:
                for _ in range(128):
                    handle.write(block)
                handle.flush()
                os.fsync(handle.fileno())
            time.sleep(2)
            capture(measure + ["--samples", "12"], directory / "large-log.csv")
        finally:
            process.terminate()
            process.wait(timeout=10)
    return directory


def median(path, field):
    with path.open(newline="") as source:
        return statistics.median(float(r[field]) for r in csv.DictReader(source))


with tempfile.TemporaryDirectory(prefix="flyenv-architecture-tools-") as temp:
    tools = Path(temp)
    for name in (("launch",) if args.service_only else ("launch", "navigation")):
        subprocess.run(["swiftc", root / f"scripts/measure-{name}.swift", "-o", tools / name], check=True)
    order = [(args.before, "before"), (args.after, "after")]
    for bundle, label in (reversed(order) if args.reverse else order):
        sample(bundle, label, tools)
    before, after = args.output / "before", args.output / "after"

with (args.output / "paired.tsv").open("w") as output:
    print("metric", "before", "after", sep="\t", file=output)
    metrics = [("launch", ["window_ms"]), ("service", ["rss_kib", "cpu_pct"])]
    if not args.service_only:
        metrics.extend([("editor", ["rss_kib", "cpu_pct"]), ("idle-log", ["rss_kib", "cpu_pct"]),
                        ("large-log", ["rss_kib", "cpu_pct"]), ("navigation", ["editor_ms", "service_ms"])])
    for name, fields in metrics:
        for field in fields:
            file = name + ".csv"
            print(name + "/" + field, median(before / file, field), median(after / file, field),
                  sep="\t", file=output)
