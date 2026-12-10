"""Measure two independent launches through the real application routes on Unix.

Builds an instrumented, disposable git archive per revision. The single observation
in the Unix command supervisor records the actual child command and exit code.
Requires real nginx and redis-server on PATH. No services start.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

REPO = Path(__file__).resolve().parents[1]
TRACK = '"$@" </dev/null 3<&-\nexit $?'
OBSERVE = '''"$@" </dev/null 3<&-
code=$?
printf '%s\\t%s\\t%s\\n' "$1" "$2" "$code" >> "$FLYENV_MEASURE_COMMANDS"
exit "$code"'''


def build(revision, directory, target):
    src = directory / "src"
    src.mkdir(parents=True)
    sha = subprocess.check_output(["git", "rev-parse", "--verify", revision + "^{commit}"],
                                  cwd=REPO, text=True).strip()
    with tempfile.TemporaryFile() as archive:
        subprocess.run(["git", "archive", sha], cwd=REPO, stdout=archive, check=True)
        archive.seek(0)
        subprocess.run(["tar", "-xf", "-", "-C", src], stdin=archive, check=True)
    file = src / "crates/platform/src/command.rs"
    source = file.read_text()
    if source.count(TRACK) != 1:
        raise ValueError("Unix probe supervisor changed; inspect before measuring")
    file.write_text(source.replace(TRACK, OBSERVE))
    shutil.copyfile(REPO / "scripts/version-measure/session.rs",
                    src / "crates/application/examples/version_session.rs")
    subprocess.run(["cargo", "build", "--locked", "-p", "flyenv-application",
                    "--example", "version_session", "--target-dir", target], cwd=src, check=True)
    exe = directory / "version_session"
    shutil.copy2(target / "debug/examples/version_session", exe)
    return sha, exe


def session(exe, root, custom=()):
    root.mkdir(exist_ok=True)
    commands = root.parent / "commands.tsv"
    commands.write_bytes(b"")
    env = dict(os.environ, FLYENV_POC_HOME=str(root), HOME=str(root.parent),
               FLYENV_DATA_ROOT=str(root.parent / "legacy"), FLYENV_ARCH_REDIS="1",
               FLYENV_MEASURE_COMMANDS=str(commands))
    start = time.monotonic_ns()
    with subprocess.Popen([exe, *custom], env=env, stdout=subprocess.PIPE, text=True) as child:
        rows = []
        for line in child.stdout:
            row = json.loads(line)
            row["since_spawn_us"] = (time.monotonic_ns() - start) // 1000
            rows.append(row)
        if child.wait() != 0:
            raise RuntimeError(f"Probe session exited {child.returncode}")
    log = [line.split("\t") for line in commands.read_text().splitlines()]
    for row in rows[:4]:
        if not row["items"]:
            raise AssertionError(f"Missing real {row['module']} installation")
    return dict(pid=child.pid, rows=rows, commands=log)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--revision", action="append", required=True)
    parser.add_argument("--rounds", type=int, default=5)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path)
    args = parser.parse_args()
    if not all(shutil.which(name) for name in ("nginx", "redis-server")):
        parser.error("installations of nginx and redis-server must already be discoverable")
    with tempfile.TemporaryDirectory(prefix="flyenv-version-benchmark-") as scratch:
        lab = Path(scratch).resolve()
        target = (args.target_dir or lab / "target").resolve()
        exes = [build(rev, lab / f"revision-{i}", target) for i, rev in enumerate(args.revision)]
        with args.output.open("w") as out:
            for i in range(args.rounds):
                for sha, exe in (list(reversed(exes)) if i % 2 else exes):
                    with tempfile.TemporaryDirectory(dir=lab) as tmp:
                        for phase in ("cold", "restart"):
                            record = session(exe, Path(tmp) / "data")
                            print(json.dumps(dict(revision=sha, round=i + 1, phase=phase, **record)),
                                  file=out, flush=True)


if __name__ == "__main__":
    main()
