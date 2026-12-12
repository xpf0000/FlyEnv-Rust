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



def measure_legacy_directories(source_file):
    # A8.5 predates DirectoryBatch counters. Instrument the two read_dir sites
    # inside its disposable source copy, preserving its discovery behavior.
    if not source_file.exists():
        return
    source = source_file.read_text()
    count_dir = '    if let Ok(entries) = root.read_dir() {'
    count_alias = '        let Ok(scripts) = fs::read_dir(root.join("alias")) else {'
    if count_dir not in source or count_alias not in source:
        return
    counter = '''
thread_local! {
    static BENCH_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
struct BenchReads;
impl Drop for BenchReads {
    fn drop(&mut self) {
        let count = BENCH_READS.with(|reads| reads.replace(0));
        eprintln!("version-directory reads={count} hits=0 walk_skips=0");
    }
}
'''
    start = '    let name = format!("{binary_name}{}", env::consts::EXE_SUFFIX);'
    if source.count(start) != 1:
        raise ValueError("Inspect legacy discovery instrumentation before measuring")
    count = 'BENCH_READS.with(|reads| reads.set(reads.get() + 1));'
    source = source.replace(count_dir, "    " + count + "\n" + count_dir)
    source = source.replace(count_alias, "        " + count + "\n" + count_alias)
    source_file.write_text(source.replace(start, "    let _measure = BenchReads;\n" + start) + counter)


def build(revision, directory, target_parent):
    src = directory / "src"
    src.mkdir(parents=True)
    sha = subprocess.check_output(["git", "rev-parse", "--verify", revision + "^{commit}"],
                                  cwd=REPO, text=True).strip()
    # Never publish temporary-revision artifacts into the live workspace target.
    target = target_parent / "version-benchmark" / sha
    with tempfile.TemporaryFile() as archive:
        subprocess.run(["git", "archive", sha], cwd=REPO, stdout=archive, check=True)
        archive.seek(0)
        subprocess.run(["tar", "-xf", "-", "-C", src], stdin=archive, check=True)
    # Rebuild this revision after changing its benchmark-only instrumentation.
    for file in (src / "crates").rglob("*.rs"):
        file.touch()
    file = src / "crates/platform/src/command.rs"
    source = file.read_text()
    if source.count(TRACK) != 1:
        raise ValueError("Unix probe supervisor changed; inspect before measuring")
    file.write_text(source.replace(TRACK, OBSERVE))
    measure_legacy_directories(src / "crates/platform/src/discovery.rs")
    driver = (REPO / "scripts/version-measure/session.rs").read_text()
    if "pub fn wait_discovery_environment(" in (src / "crates/application/src/lib.rs").read_text():
        driver = driver.replace("// VERSION_MEASURE_ENVIRONMENT_READY", """
        if std::env::var_os("FLYENV_MEASURE_WAIT_ENVIRONMENT").is_some() {
            context.wait_discovery_environment()?;
        }""")
    (src / "crates/application/examples/version_session.rs").write_text(driver)
    subprocess.run(["cargo", "build", "--locked", "-p", "flyenv-application",
                    "--example", "version_session", "--target-dir", target], cwd=src, check=True)
    exe = directory / "version_session"
    shutil.copy2(target / "debug/examples/version_session", exe)
    return sha, exe


def session(exe, root, custom=(), path=None, crash=False, batch=False, wait_environment=False,
            nginx_installed_load=False):
    root.mkdir(exist_ok=True)
    commands = root.parent / "commands.tsv"
    commands.write_bytes(b"")
    env = dict(os.environ, FLYENV_POC_HOME=str(root), HOME=str(root.parent),
               FLYENV_DATA_ROOT=str(root.parent / "legacy"), FLYENV_ARCH_REDIS="1",
               FLYENV_MEASURE_COMMANDS=str(commands))
    if path is not None:
        env["PATH"] = path
    env["FLYENV_VERSION_CACHE_METRICS"] = "1"
    if wait_environment:
        env["FLYENV_MEASURE_WAIT_ENVIRONMENT"] = "1"
    if batch:
        env["FLYENV_MEASURE_BATCH"] = "1"
    if nginx_installed_load:
        env["FLYENV_MEASURE_NGINX_INSTALLED_LOAD"] = "1"
    if crash:
        env["FLYENV_MEASURE_PAUSE_BEFORE_SHUTDOWN"] = "1"
    start = time.monotonic_ns()
    with tempfile.TemporaryFile(mode="w+") as diagnostics, subprocess.Popen(
        [exe, *custom], env=env, stdout=subprocess.PIPE, stderr=diagnostics, text=True
    ) as child:
        rows = []
        for line in child.stdout:
            row = json.loads(line)
            row["since_spawn_us"] = (time.monotonic_ns() - start) // 1000
            rows.append(row)
            if row.get("awaiting_shutdown"):
                assert crash
                child.kill()
        child.wait()
        diagnostics.seek(0)
        messages = diagnostics.read().splitlines()
        expected_status = -9 if crash else 0
        if child.returncode != expected_status:
            raise RuntimeError(f"Probe session exited {child.returncode}: {messages}")
    phase = "before-open"
    by_phase = {}
    log = []
    for line in commands.read_text().splitlines():
        parts = line.split("\t")
        if parts[0] == "@phase":
            phase = parts[1]
            by_phase.setdefault(phase, [])
        else:
            log.append(parts)
            by_phase.setdefault(phase, []).append(parts)
    for row in rows[:4]:
        if not row["items"]:
            raise AssertionError(f"Missing real {row['module']} installation")
    return dict(pid=child.pid, exit_code=child.returncode, rows=rows, commands=log, commands_by_phase=by_phase,
                metrics=[m for m in messages if m.startswith("version-cache ")],
                directory_metrics=[m for m in messages if m.startswith("version-directory ")])


def versions(record):
    return [(path, arg, status) for path, arg, status in record["commands"]
            if arg in ("-v", "--version", "-V")]


def assert_pair(cold, restart, require_full_cold=True):
    assert cold["pid"] != restart["pid"]
    assert all(int(status) == 0 for _, _, status in versions(cold))
    for first, second in zip(cold["rows"][:4], restart["rows"][:4], strict=True):
        assert first["items"] == second["items"], (first, second)
    for row in cold["rows"][:2] if require_full_cold else []:
        actual = {path for path, _, _ in versions(cold)}
        assert all(i["bin"] in actual for i in row["items"]), (actual, row)
    assert not versions(restart), restart["commands"]


def invalidation(exe, lab, out):
    """Exercise real private copies of Redis while never modifying the installed software."""
    directory = lab / "invalidation"
    directory.mkdir()
    root = directory / "data"
    custom = directory / "custom"
    custom.mkdir()
    source = Path(shutil.which("redis-server")).resolve()
    item = custom / "redis-server"
    shutil.copy2(source, item)

    def run(label, *, data=root, dirs=(custom,), path=None, crash=False, batch=False):
        r = session(exe, data, custom=dirs, path=path, crash=crash, batch=batch)
        print(json.dumps(dict(scenario=label, **r)), file=out, flush=True)
        return r

    def row_paths(record):
        return {Path(i["bin"]) for i in record["rows"][1]["items"]}

    def probes(record):
        return {Path(p) for p, _, _ in versions(record)}

    cold = run("private-copy-cold")
    warm = run("private-copy-restart")
    assert_pair(cold, warm)
    assert item in row_paths(warm)
    old = item.stat()
    replacement = custom / "replacement"
    shutil.copy2(item, replacement)
    os.utime(replacement, ns=(old.st_atime_ns, old.st_mtime_ns))
    replacement.replace(item)
    new = item.stat()
    assert (new.st_size, new.st_mtime_ns) == (old.st_size, old.st_mtime_ns)
    assert old.st_ino != new.st_ino
    changed = run("same-size-same-mtime-new-inode")
    assert probes(changed) == {item}
    assert item in row_paths(changed)
    print(json.dumps(dict(scenario="fingerprints", size=new.st_size, mtime_ns=new.st_mtime_ns,
                          previous_inode=old.st_ino, current_inode=new.st_ino)), file=out)

    removed_dir = run("removed-custom-scan-directory", dirs=())
    assert item not in row_paths(removed_dir)
    assert not probes(removed_dir)
    changed_path = os.pathsep.join([str(custom), os.environ["PATH"]])
    from_path = run("added-PATH-entry", dirs=(), path=changed_path)
    assert item in row_paths(from_path)
    assert not probes(from_path)
    item.unlink()
    alias_target = directory / "target" / "redis-server"
    alias_target.parent.mkdir()
    shutil.copy2(source, alias_target)
    item.symlink_to(alias_target)
    linked = run("symlink-first-target")
    assert probes(linked) == {alias_target}
    item.unlink()
    item.symlink_to(source)
    relinked = run("symlink-changed-to-known-target")
    assert alias_target not in row_paths(relinked) and source in row_paths(relinked)
    assert not probes(relinked)
    item.unlink()
    vanished = run("deleted-candidate")
    assert alias_target not in row_paths(vanished) and item not in row_paths(vanished)

    separate = run("other-data-root", data=directory / "separate")
    assert source in probes(separate)
    cache = root / "version-cache/probes.json"
    document = json.loads(cache.read_text())
    entry = next(e for e in document["entries"] if e["key"]["path"] == str(source))
    entry["key"]["rule"] += "-prior-revision"
    cache.write_text(json.dumps(document))
    different_rule = run("stored-rule-from-previous-parser")
    assert probes(different_rule) == {source}
    assert_pair(different_rule, run("restored-rule-restart"), require_full_cold=False)
    document = json.loads(cache.read_text())
    entry = next(e for e in document["entries"] if e["key"]["path"] == str(source)
                 and not e["key"]["rule"].endswith("-prior-revision"))
    entry["value"] = "invalid-version"
    cache.write_text(json.dumps(document))
    bad_value = run("stored-value-invalid-for-parser")
    assert source in probes(bad_value)
    assert all(i["version"] != "invalid-version" for i in bad_value["rows"][1]["items"])
    assert_pair(bad_value, run("revalidated-value-restart"), require_full_cold=False)
    for label, broken in [("corrupt-cache", "{unfinished"),
                          ("unknown-schema", '{"schemaVersion":9898,"entries":[]}')]:
        cache.write_text(broken)
        recovered = run(label)
        assert source in probes(recovered)
        assert_pair(recovered, run(label + "-next-launch"))

    codec = directory / "dual-probe"
    codec.write_text("#!/bin/sh\necho 'Redis server v=7.1.3 nginx/1.22.4'\n")
    codec.chmod(0o700)
    for name in ("nginx", "redis-server"):
        (custom / name).symlink_to(codec)
    batch_root = directory / "concurrent-modules"
    concurrent = run("two-modules-one-file-different-parsers", data=batch_root, batch=True)
    for row, expected in zip(concurrent["rows"][:2], ["1.22.4", "7.1.3"], strict=True):
        assert [r["version"] for r in row["items"] if r["bin"] == str(codec)] == [expected]
    assert sum(path == str(codec) for path, _, _ in versions(concurrent)) == 2
    assert_pair(concurrent, run("two-modules-one-file-restart", data=batch_root, batch=True))
    for name in ("nginx", "redis-server"):
        (custom / name).unlink()

    broken_root = directory / "obstructed"
    broken_root.mkdir()
    obstruction = broken_root / "version-cache"
    obstruction.write_text("existing unrelated file")
    obstructed = run("storage-path-is-an-existing-file", data=broken_root)
    assert source in probes(obstructed)
    assert obstruction.read_text() == "existing unrelated file"
    obstruction.unlink()
    retry = run("storage-restored", data=broken_root)
    assert_pair(retry, run("storage-retry-restart", data=broken_root))

    crash_root = directory / "crash"
    killed = run("SIGKILL-before-shutdown", data=crash_root, crash=True)
    assert source in probes(killed)
    survived_cache = crash_root / "version-cache/probes.json"
    if survived_cache.exists():
        json.loads(survived_cache.read_text())
    after_crash = run("post-crash-recovery", data=crash_root)
    assert source in row_paths(after_crash)
    assert_pair(after_crash, run("post-crash-next-restart", data=crash_root),
                require_full_cold=False)


def cache_control(revision, exe, root, rounds, out):
    # Both arms restart the same initialized app. Only its disposable L2 file differs.
    session(exe, root)
    cache_file = root / "version-cache/probes.json"
    seed = cache_file.read_bytes()
    for index in range(rounds):
        cases = ("empty", "primed") if index % 2 == 0 else ("primed", "empty")
        results = {}
        for case in cases:
            if case == "primed":
                cache_file.write_bytes(seed)
            else:
                cache_file.unlink(missing_ok=True)
            record = session(exe, root)
            print(json.dumps(dict(revision=revision, round=index + 1, phase=case, **record)),
                  file=out, flush=True)
            results[case] = record
        empty, primed = results["empty"], results["primed"]
        assert_pair(empty, primed)
        probes = versions(empty)
        assert [c for c in empty["commands"] if tuple(c) not in probes] == primed["commands"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--revision", action="append", required=True)
    parser.add_argument("--rounds", type=int, default=5)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path, help="Parent for isolated per-revision build targets")
    parser.add_argument("--verify-revision", help="Require persistent cache behavior for this revision")
    parser.add_argument("--invalidation-output", type=Path,
                        help="Record independent process tests for the verified revision")
    parser.add_argument("--cache-control-output", type=Path,
                        help="Compare initialized restarts with and without the saved probe file")
    parser.add_argument("--settled-output", type=Path,
                        help="Wait for initial environment detection, then measure each module")
    parser.add_argument("--batch-output", type=Path,
                        help="Measure both modules in one batch after initial detection")
    parser.add_argument("--nginx-installed-load-output", type=Path,
                        help="Measure the preference and installation requests used by Nginx Service")
    parser.add_argument("--compare-items", action="store_true",
                        help="Require equal binary paths, versions and discovery annotations across builds")
    args = parser.parse_args()
    if args.cache_control_output and not args.verify_revision:
        parser.error("--cache-control-output requires --verify-revision")
    if args.invalidation_output and not args.verify_revision:
        parser.error("--invalidation-output requires --verify-revision")
    if not all(shutil.which(name) for name in ("nginx", "redis-server")):
        parser.error("installations of nginx and redis-server must already be discoverable")
    with tempfile.TemporaryDirectory(prefix="flyenv-version-benchmark-") as scratch:
        lab = Path(scratch).resolve()
        target = (args.target_dir or lab / "target").resolve()
        exes = [build(rev, lab / f"revision-{i}", target) for i, rev in enumerate(args.revision)]
        verify = None
        if args.verify_revision:
            verify = subprocess.check_output(["git", "rev-parse", args.verify_revision + "^{commit}"],
                                             cwd=REPO, text=True).strip()
            if verify not in dict(exes):
                parser.error("--verify-revision must also be included in --revision")
        def measure_pairs(out, *, wait_environment=False, batch=False, nginx_installed_load=False):
            for i in range(args.rounds):
                items_by_phase = {}
                for sha, exe in (list(reversed(exes)) if i % 2 else exes):
                    with tempfile.TemporaryDirectory(dir=lab) as tmp:
                        cold = None
                        for phase in ("cold", "restart"):
                            record = session(exe, Path(tmp) / "data", wait_environment=wait_environment,
                                             batch=batch, nginx_installed_load=nginx_installed_load)
                            print(json.dumps(dict(revision=sha, round=i + 1, phase=phase, **record)),
                                  file=out, flush=True)
                            if args.compare_items:
                                keys = ("bin", "version", "source", "inPath", "aliases", "installDir")
                                rows = [[{key: item[key] for key in keys} for item in row["items"]]
                                        for row in record["rows"][:4]]
                                expected = items_by_phase.setdefault(phase, rows)
                                assert rows == expected, (sha, phase, rows, expected)
                            if phase == "cold":
                                cold = record
                            elif sha == verify:
                                assert_pair(cold, record)
        with args.output.open("w") as out:
            measure_pairs(out)
        if args.settled_output:
            with args.settled_output.open("w") as out:
                measure_pairs(out, wait_environment=True)
        if args.batch_output:
            with args.batch_output.open("w") as out:
                measure_pairs(out, wait_environment=True, batch=True)
        if args.nginx_installed_load_output:
            with args.nginx_installed_load_output.open("w") as out:
                measure_pairs(out, nginx_installed_load=True)
        if args.cache_control_output:
            with args.cache_control_output.open("w") as out:
                cache_control(verify, dict(exes)[verify], lab / "paired", args.rounds, out)
        if args.invalidation_output:
            with args.invalidation_output.open("w") as out:
                invalidation(dict(exes)[verify], lab, out)


if __name__ == "__main__":
    main()
