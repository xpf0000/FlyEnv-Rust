#!/usr/bin/python3
"""Private crontab command. Its sole table is next to this installed fixture copy."""
from pathlib import Path
import os
import sys
import tempfile

root = Path(__file__).resolve().parent
assert root.stat().st_uid == os.geteuid() and root.stat().st_mode & 0o077 == 0
assert (root / ".private-crontab-fixture").read_text() == "private"
table = root / "user.tab"


def fail(message):
    print(message, file=sys.stderr)
    sys.exit(1)


def publish(data):
    with tempfile.NamedTemporaryFile(dir=root, delete=False) as f:
        f.write(data)
    os.replace(f.name, table)


if sys.argv[1:] == ["-l"]:
    if (root / "deny-read").exists():
        fail("crontab: authorization denied")
    count = root / "read-count"
    n = int(count.read_text() if count.exists() else "0") + 1
    count.write_text(str(n))
    if (root / "update-on-read").exists() and n == int((root / "update-on-read").read_text()):
        publish(table.read_bytes() + b"# added by external editor\n")
    if not table.exists():
        fail("crontab: no crontab for fixture")
    sys.stdout.buffer.write(table.read_bytes())
elif len(sys.argv) == 2:
    if (root / "deny-write").exists():
        fail("crontab: rejected private table")
    src = Path(sys.argv[1])
    assert src.is_absolute() and src.is_file()
    with (root / "writes").open("a") as log:
        log.write("write\n")
    publish(src.read_bytes())
    if (root / "fail-after-apply").exists():
        fail("fixture: lost success response")
else:
    fail("invalid command")
