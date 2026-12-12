"""macOS release startup through the first selectable, installed Nginx row."""
import argparse
import csv
import json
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
entry = parser.add_mutually_exclusive_group()
entry.add_argument("--open-nginx-service", dest="nginx_entry", action="store_const", const="--open-nginx-service",
                   help="Open Nginx and click Service before timing the installed row")
entry.add_argument("--saved-nginx-selection", dest="nginx_entry", action="store_const", const="--saved-nginx-selection",
                   help="Save a real Nginx path in each fixture and observe its default Service tab")
entry.add_argument("--roundtrip-nginx-tabs", dest="nginx_entry", action="store_const", const="--roundtrip-nginx-tabs",
                   help="With a saved Nginx path, open Versions and return to Service before timing the row")
args = parser.parse_args()
nginx = shutil.which("nginx")
if not nginx:
    parser.error("requires installed Nginx on PATH")
row_ids = ["select-" + quote(p, safe="") for p in (nginx, os.path.realpath(nginx))]
window_args = row_ids.copy()
columns = ["release", "round", "phase", "pid", "window_ms", "row_ms"]
if args.nginx_entry:
    window_args.append(args.nginx_entry)
    columns.extend(["nav_nginx_ms", "tab_service_ms", "row_probes", "matching_probe_ms",
                    "first_probe_start_ms", "first_probe_duration_ms"])
saved_selection = args.nginx_entry in {"--saved-nginx-selection", "--roundtrip-nginx-tabs"}
with tempfile.TemporaryDirectory(prefix="flyenv-version-windows-") as temp:
    lab = Path(temp).resolve()
    sampler = lab / "window"
    subprocess.run(["swiftc", Path(__file__).with_name("window.swift"), "-o", sampler], check=True)
    with args.output.open("w", newline="") as out:
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(columns)
        order = [(args.before_label, args.before.resolve()), (args.after_label, args.after.resolve())]
        for i in range(args.rounds):
            for label, bundle in (list(reversed(order)) if i % 2 else order):
                with tempfile.TemporaryDirectory(dir=lab) as home:
                    data = Path(home) / "data"
                    if args.after_onboarding or saved_selection:
                        data.mkdir()
                        (data / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
                    if saved_selection:
                        (data / "nginx-preferences.json").write_text(json.dumps({
                            "dirs": [], "notes": {}, "selected": os.path.realpath(nginx),
                        }))
                    for phase in ("cold", "restart"):
                        result = subprocess.check_output([
                            sampler, bundle / "Contents/MacOS/FlyEnvNativePoC",
                            data, *window_args
                        ], text=True)
                        writer.writerow([label, i+1, phase, *result.strip().split(",")])
                        out.flush()
