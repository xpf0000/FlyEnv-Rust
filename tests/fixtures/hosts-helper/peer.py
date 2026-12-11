"""Unprivileged, single-temp-directory peer for the native hosts adapter protocol."""
import hashlib
import json
import os
from pathlib import Path
import re
import socket
import struct
import sys
import tempfile
import threading
import time

root = Path(sys.argv[1])
assert root.is_absolute() and root.is_dir() and root == root.resolve()
assert root.stat().st_uid == os.geteuid() and root.stat().st_mode & 0o077 == 0
assert (root / ".flyenv-private-hosts-fixture").read_text() == "temporary test peer"
target = root / "hosts-fixture"
listener = socket.socket(socket.AF_UNIX)
listener.bind(str(root / "helper.sock"))
listener.listen()
lock = threading.Lock()
claimed = set()
marker = re.compile(r"^#X-HOSTS-BEGIN#\n.*?^#X-HOSTS-END#(?:\n|$)", re.M | re.S)


def frame(stream, value):
    data = json.dumps(value).encode()
    stream.write(struct.pack(">I", len(data)) + data)
    stream.flush()


def handle(peer):
    with peer, peer.makefile("rwb") as stream:
        enrolled = False
        while header := stream.read(4):
            size, = struct.unpack(">I", header)
            assert size < 8 * 1024 * 1024
            args = json.loads(stream.read(size))
            op = args["operation"]
            if not enrolled:
                assert op == "enrollHosts"
                enrolled = args == dict(operation=op, protocol=1, helperVersion=50,
                                        dataRoot=str(root), target=str(target))
                frame(stream, dict(protocol=1, helperVersion=50, authorized=enrolled,
                                   dataRoot=str(root), target=str(target)))
                continue
            with lock:
                with (root / "events").open("a") as log:
                    log.write(op + "\n")
                if op == "dnsRefresh":
                    frame(stream, dict(outcome="denied" if (root / "dns-fails").exists() else "refreshed"))
                    continue
                if op == "clear" and (root / "drop-before-clear").exists():
                    return
                if op == "clear" and (root / "clear-unchanged").exists():
                    frame(stream, dict(outcome="unchanged"))
                    continue
                current = target.read_bytes()
                if (root / "lag").exists():
                    (root / "received").touch()
                    while (root / "lag").exists():
                        time.sleep(.01)
                if (root / "external-edit").exists():
                    target.write_text("external\n")
                    current = target.read_bytes()
                if args["expiresAt"] <= time.time_ns() // 1_000_000 or args["requestId"] in claimed:
                    frame(stream, dict(outcome="expired"))
                    continue
                claimed.add(args["requestId"])
                identity = target.stat()
                if (args["device"], args["inode"], args["digest"]) != (
                        identity.st_dev, identity.st_ino, hashlib.sha256(current).hexdigest()):
                    frame(stream, dict(outcome="conflict"))
                    continue
                text = current.decode()
                if op == "replace":
                    result = args["content"]
                else:
                    assert op in ("sync", "clear")
                    entries = args["entries"]
                    result = marker.sub("", text)
                    if entries:
                        if result and not result.endswith("\n"):
                            result += "\n"
                        result += "#X-HOSTS-BEGIN#\n" + entries + "\n#X-HOSTS-END#\n"
                if hashlib.sha256(result.encode()).hexdigest() != args["resultDigest"]:
                    frame(stream, dict(outcome="conflict"))
                    continue
                if result != text:
                    with tempfile.NamedTemporaryFile(dir=root, delete=False) as tmp:
                        tmp.write(result.encode())
                    os.replace(tmp.name, target)
                if (root / "drop-reply").exists():
                    return
                frame(stream, dict(outcome="changed" if result != text else "unchanged"))


while True:
    peer, _ = listener.accept()
    threading.Thread(target=handle, args=(peer,), daemon=True).start()
