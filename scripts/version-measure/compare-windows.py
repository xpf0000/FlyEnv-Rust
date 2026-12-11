"""macOS release startup through the first selectable, installed Nginx row."""
import argparse
import csv
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from urllib.parse import quote

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--before", type=Path, required=True)
parser.add_argument("--after", type=Path, required=True)
parser.add_argument("--before-label", default="A7")
parser.add_argument("--after-label", default="A8")
parser.add_argument("--output", type=Path, required=True)
parser.add_argument("--rounds", type=int, default=5)
parser.add_argument("--after-onboarding", action="store_true",
                    help="Seed the onboarding acknowledgement in both releases before measuring")
args = parser.parse_args()
nginx = shutil.which("nginx")
if not nginx:
    parser.error("requires installed Nginx on PATH")
row_ids = ["select-" + quote(p, safe="") for p in (nginx, os.path.realpath(nginx))]
with tempfile.TemporaryDirectory(prefix="flyenv-version-windows-") as temp:
    lab = Path(temp).resolve()
    sampler = lab / "window"
    subprocess.run(["swiftc", Path(__file__).with_name("window.swift"), "-o", sampler], check=True)
    with args.output.open("w", newline="") as out:
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(["release", "round", "phase", "pid", "window_ms", "row_ms"])
        order = [(args.before_label, args.before.resolve()), (args.after_label, args.after.resolve())]
        for i in range(args.rounds):
            for label, bundle in (list(reversed(order)) if i % 2 else order):
                with tempfile.TemporaryDirectory(dir=lab) as home:
                    data = Path(home) / "data"
                    if args.after_onboarding:
                        data.mkdir()
                        (data / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
                    for phase in ("cold", "restart"):
                        result = subprocess.check_output([
                            sampler, bundle / "Contents/MacOS/FlyEnvNativePoC",
                            data, *row_ids
                        ], text=True)
                        writer.writerow([label, i+1, phase, *result.strip().split(",")])
                        out.flush()
