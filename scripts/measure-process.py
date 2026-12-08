"""Sample RSS (KiB) and CPU (%) for a supplied process and its app-owned helpers."""
import argparse
import csv
import subprocess
import sys
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("pid", type=int)
parser.add_argument("--samples", type=int, default=5)
args = parser.parse_args()
writer = csv.writer(sys.stdout, lineterminator="\n")
writer.writerow(["sample", "processes", "rss_kib", "cpu_pct"])
for sample in range(args.samples):
    data = subprocess.check_output(["ps", "-axo", "pid=,ppid=,rss=,%cpu=,comm="], text=True)
    rows = {}
    for line in data.splitlines():
        pid, parent, rss, cpu, name = line.split(None, 4)
        rows[int(pid)] = (int(parent), int(rss), float(cpu), name)
    if args.pid not in rows:
        sys.exit("Application exited")
    tree = {args.pid}
    while True:
        children = {pid for pid, (ppid, _, _, _) in rows.items() if ppid in tree}
        if children.issubset(tree):
            break
        tree.update(children)
    owned = [rows[pid] for pid in tree if pid == args.pid or ".app/Contents/" in rows[pid][3]]
    writer.writerow([sample + 1, len(owned), sum(p[1] for p in owned), round(sum(p[2] for p in owned), 1)])
    if sample + 1 < args.samples:
        time.sleep(1)
