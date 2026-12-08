"""Sample the AppKit host and its descendant PTY shells on macOS (RSS and physical footprint in KiB)."""
import ctypes
import argparse
import csv
import subprocess
import sys
import time

class Usage(ctypes.Structure):
    # Darwin sys/resource.h, rusage_info_v0.
    _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [
        (name, ctypes.c_uint64) for name in (
            "user", "system", "pkg_wakeups", "interrupt_wakeups", "pageins",
            "wired", "resident", "footprint", "start", "exit",
        )
    ]

libproc = ctypes.CDLL("/usr/lib/libproc.dylib", use_errno=True)
libproc.proc_pid_rusage.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.POINTER(Usage)]

def footprint(pid):
    usage = Usage()
    if libproc.proc_pid_rusage(pid, 0, ctypes.byref(usage)) != 0:
        raise OSError(ctypes.get_errno(), f"proc_pid_rusage({pid})")
    return usage.footprint // 1024

parser = argparse.ArgumentParser()
parser.add_argument("host", type=int, help="PID of this measurement's AppKit host")
parser.add_argument("sessions", type=int)
args = parser.parse_args()
out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(["sessions", "sample", "host_pid", "host_rss_kib", "child_count", "child_pids", "child_rss_kib", "sum_rss_kib", "host_footprint_kib", "child_footprint_kib", "sum_footprint_kib"])
for sample in range(1, 6):
    table = subprocess.check_output(["ps", "-axo", "pid=,ppid=,rss="], text=True)
    rows = [tuple(map(int, line.split())) for line in table.splitlines() if line.strip()]
    by_pid = {pid: (parent, rss) for pid, parent, rss in rows}
    selected = {args.host}
    while True:
        descendants = {pid for pid, parent, _ in rows if parent in selected}
        if descendants.issubset(selected):
            break
        selected.update(descendants)
    children = selected - {args.host}
    if len(children) != args.sessions:
        raise RuntimeError(f"Expected {args.sessions} idle child shells, found {len(children)}")
    host_rss = by_pid[args.host][1]
    child_rss = sum(by_pid[pid][1] for pid in children)
    host_phys = footprint(args.host)
    child_phys = sum(footprint(pid) for pid in children)
    out.writerow([args.sessions, sample, args.host, host_rss, len(children), ",".join(map(str, sorted(children))), child_rss, host_rss + child_rss, host_phys, child_phys, host_phys + child_phys])
    time.sleep(0.5)
