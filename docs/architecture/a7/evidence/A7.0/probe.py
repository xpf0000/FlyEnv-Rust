"""Run the A6 probe against a child that waits for an explicit release."""
import json

from pathlib import Path
import subprocess
import tempfile
import time

with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    old = subprocess.check_output(["git", "show", "6c97109:crates/platform/src/process.rs"])
    (root / "process.rs").write_bytes(old)
    (root / "main.rs").write_text('mod process; fn main() { let (ok,_) = process::version_output(std::path::Path::new("./candidate"), "-v").unwrap(); assert!(ok); }')
    candidate = root / "candidate"
    candidate.write_text("#!/bin/sh\necho ready > ready\nwhile test ! -f release; do sleep 0.05; done\n")
    candidate.chmod(0o700)
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition", "2024", "-A", "dead_code", "main.rs"], cwd=root, check=True)
    with subprocess.Popen(["./main"], cwd=root) as caller:
        try:
            until = time.monotonic() + 2
            while not (root / "ready").exists() and time.monotonic() < until:
                time.sleep(0.02)
            assert (root / "ready").exists()
            try:
                caller.wait(0.75)
                raise AssertionError("version probe returned before fixture release")
            except subprocess.TimeoutExpired:
                print(json.dumps({"ready": True, "caller_waiting_at_ms": 750}))
        finally:
            (root / "release").touch()
        assert caller.wait(2) == 0
