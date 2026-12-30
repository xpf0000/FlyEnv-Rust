"""Produce fresh Electron databases and open them through the normal macOS routes."""
import csv
import fcntl
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[3]
ELECTRON = ROOT.parent / "FlyEnv/node_modules/electron/dist/Electron.app/Contents/MacOS/Electron"
CARGO = ["cargo", "test", "--offline", "--locked", "-p", "flyenv-application", "--test",
         "desktop_data", "opens_electron_projects_and_notes", "--", "--ignored", "--exact", "--nocapture"]
CASES = ("log", "table", "inventory", "corrupt", "redirect", "redirect-root", "locked", "fallback", "fallback-db", "fallback-locked",
         "empty", "existing", "partial", "directories", "defaults", "partial-note", "llama", "llama-invalid",
         "llama-expired", "llama-v1", "llama-unknown", "bad-shapes", "manifest-cut", "missing-wal", "oversize")


def snapshot(profile):
    # Include both stores, blobs, inactive files and symlink targets. Do not open
    # the LOCK file while holding a POSIX record lock in this process.
    files = {}
    for name in ["IndexedDB", "Local Storage", "held"]:
        for path in (profile / name).rglob("*"):
            if path.is_symlink():
                value = os.readlink(path)
            elif path.is_file():
                value = hashlib.sha256(path.read_bytes()).hexdigest()
            else:
                continue
            st = path.lstat()
            files[str(path.relative_to(profile))] = (value, st.st_ino, st.st_mtime_ns)
    return files


def verify_inventory(profile):
    """Every registered source key has a real call site and a first-run outcome."""
    docs = ROOT / "docs/v1"
    pin = json.loads((docs / "INVENTORY.json").read_text())["baseline"]["legacy"]
    private = profile / "desktop-storage"
    items = json.loads((private / "state.json").read_text())["items"]
    sources = {}
    checked = set()
    with (docs / "evidence/macos/desktop-storage/keys.tsv").open() as table:
        for row in csv.DictReader(table, delimiter="\t"):
            key = row["old_key"]
            assert key not in checked, key
            checked.add(key)
            for ref in row["original_source_lines"].split(" | "):
                path, lines = ref.rsplit(":", 1)
                if path not in sources:
                    sources[path] = subprocess.check_output(
                        ["git", "-C", ROOT.parent / "FlyEnv", "show", f"{pin}:{path}"],
                        text=True).splitlines()
                for line in lines.split(","):
                    assert key in sources[path][int(line) - 1], (key, path, line)
            name = key.replace("${this.flagType}", "bun")
            assert name in items and items[name] != "failed", key
    assert len(checked) == 54
    # Check the actual stored shapes, including a string that looks like JSON.
    for key, value in {
        "FlyEnv-Checked-Proxy": "true",
        "App-Feedback": {"country": "CN", "email": "", "sendTime": 1700000000},
        "flyenv-mssql-settings": {"port": 1433, "saPassword": ""},
        "flyenv-ai-start-try-time": 1700000000,
    }.items():
        output = private / (key + ".json")
        assert json.loads(output.read_text()) == value, key
        assert output.stat().st_mode & 0o077 == 0, key
    print(f"PASS {len(checked)} keys traced to {pin[:8]} and checkpointed", flush=True)


def run(case, home):
    assert case in CASES
    profile = home / "Library/Application Support/PhpWebStudy"
    profile.mkdir(parents=True)
    fixture = dict(os.environ, FLYENV_IDB_FIXTURE=str(home), FLYENV_IDB_CASE=case)
    fixture.pop("FLYENV_IDB_FLUSH", None)
    if case in ("table", "missing-wal"):
        fixture["FLYENV_IDB_FLUSH"] = "1"
    subprocess.run([ELECTRON, Path(__file__).with_name("Fixture.cjs")],
                   env=dict(fixture, HOME=str(home), CFFIXED_USER_HOME=str(home)), check=True)
    db = profile / "IndexedDB/file__0.indexeddb.leveldb"
    if case == "table":
        assert list(db.glob("*.ldb"))
        (db / "974121.ldb").write_bytes(b"not a live table")
        (db / "000001.log").write_bytes(b"already compacted")
    elif case == "manifest-cut":
        # A valid first VersionEdit can still be missing the required
        # log_number, next_file_number and last_sequence from the next edit.
        manifest = db / (db / "CURRENT").read_text().strip()
        record = b"\x01\x01\x08idb_cmp1"
        crc = 0xffffffff
        for byte in record:
            crc ^= byte
            for _ in range(8):
                crc = (crc >> 1) ^ (0x82f63b78 if crc & 1 else 0)
        crc ^= 0xffffffff
        masked = (((crc >> 15) | (crc << 17)) + 0xa282ead8) & 0xffffffff
        manifest.write_bytes(masked.to_bytes(4, "little") + b"\x0a\x00" + record)
    elif case == "missing-wal":
        logs = list(db.glob("*.log"))
        assert len(logs) == 1
        logs[0].unlink()
        (db / f"{int(logs[0].stem)+1:06d}.log").touch()
    elif case == "corrupt":
        log = next(db.glob("*.log"))
        content = bytearray(log.read_bytes())
        content[22] ^= 1
        log.write_bytes(content)
    elif case == "redirect":
        log = next(db.glob("*.log"))
        log.rename(home / "outside")
        log.symlink_to(home / "outside")
    elif case in ("redirect-root", "fallback"):
        db.rename(profile / "held")
        if case == "redirect-root":
            db.symlink_to(profile / "held", target_is_directory=True)
    elif case == "partial-note":
        (profile / "node").mkdir()
        (profile / "node/unknown").write_text("do not replace")
    elif case == "existing":
        for name in ("tools", "bun"):
            (profile / name).mkdir()
            (profile / name / "initialized").touch()
        (profile / "tools/app.tools.json").write_text('{"color":"red"}')
        (profile / "bun/projects.json").write_text("[]")
        (profile / "node-common-config.json").write_text("false")
    before = snapshot(profile)
    if case in ("locked", "fallback-locked"):
        with (db / "LOCK").open("r+b") as lock:
            fcntl.lockf(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            subprocess.run(CARGO, cwd=ROOT, env=fixture, check=True)
        (home / "checked").unlink()
        fixture["FLYENV_IDB_CASE"] = "retry" if case == "locked" else "fallback-db"
    subprocess.run(CARGO, cwd=ROOT, env=fixture, check=True)
    assert snapshot(profile) == before
    assert (home / "checked").exists()
    if case == "inventory":
        verify_inventory(profile)
    print(f"PASS {case}, original stores unchanged", flush=True)


if __name__ == "__main__":
    for name in sys.argv[1:] or CASES:
        with tempfile.TemporaryDirectory(prefix="flyenv-idb-test-") as tmp:
            run(name, Path(tmp).resolve())
