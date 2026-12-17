"""Replay original FlyEnv storage and legacy export against synthetic Electron backups."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[3]
ORIGINAL = ROOT.parent / "FlyEnv"
PROBE = Path(__file__).with_name("Probe.cjs")
EXPORTER = ROOT / "scripts/legacy-llama/export.py"


def snapshot(root):
    return {
        path.relative_to(root): hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None
        for path in root.rglob("*")
    }


def probe_export(private, target, electron, variant):
    data = private / "data-copy"
    (data / "models").mkdir(parents=True)
    (data / "runtimes").mkdir()
    (data / "secrets").mkdir()
    (data / "secrets/key.txt").write_text("excluded-key-bytes")
    runtime = {"path": "/fixture/runtimes/build/bin/llama-server", "version": "b13368"}
    (target / "user.json").write_text(json.dumps({
        "password": "excluded-user-password",
        "server": {"llama-cpp": {"current": {**runtime, "pid": "excluded-pid"}}},
    }))
    before_profile = snapshot(target)
    before_data = snapshot(data)
    output = private / "settings.json"
    command = [sys.executable, EXPORTER, "--electron", electron, "--profile-copy", target,
               "--data-copy", data, "--source-models-root", "/fixture/example",
               "--source-runtimes-root", "/fixture/runtimes", "--output", output]
    if variant == "normal":
        command.append("--include-runtime-selection")
    result = subprocess.run(command, cwd=private, capture_output=True, text=True, timeout=65)
    assert snapshot(target) == before_profile
    assert snapshot(data) == before_data
    if variant in ("invalid", "malformed"):
        assert result.returncode != 0
        assert "Invalid flyenv-llama-cpp-settings-v2" in result.stderr, result.stderr
        assert not output.exists()
    else:
        assert result.returncode == 0, result.stderr
        raw = output.read_text()
        assert "excluded-" not in raw
        assert output.stat().st_mode & 0o777 == 0o600
        document = json.loads(raw)
        assert set(document) == {"format", "version", "sourceModelsRoot", "sourceRuntimesRoot",
                                 "models", "settingsV2", "legacySettings", "selectedRuntime"}
        assert document["format"] == "flyenv-llama-cpp-legacy"
        assert document["version"] == 1
        assert document["sourceModelsRoot"] == "/fixture/example"
        assert document["sourceRuntimesRoot"] == "/fixture/runtimes"
        assert document["models"][0]["localPath"] == "/fixture/example/a.gguf"
        if variant == "normal":
            assert document["settingsV2"]["initialBase"]["contextSize"] == 2468
            assert document["settingsV2"]["service"]["apiKeyFile"] == "/fixture/secrets/key.txt"
            assert document["legacySettings"] is None
            assert document["selectedRuntime"] == runtime
            repeated = subprocess.run(command, cwd=private, capture_output=True, text=True, timeout=65)
            assert repeated.returncode != 0
            assert "output already exists" in repeated.stderr
            assert output.read_text() == raw
        else:
            assert document["settingsV2"] is None
            assert document["legacySettings"]["profile"]["contextSize"] == 2468
            assert document["selectedRuntime"] is None
    print(f"export fixture={variant} profile and data copies intact", flush=True)


def main():
    electron = ORIGINAL / "node_modules/.bin/electron"
    for variant in ("normal", "missing", "expired", "invalid", "malformed"):
        with tempfile.TemporaryDirectory(prefix="flyenv-original-llama-") as directory:
            private = Path(directory).resolve()
            env = dict(os.environ, HOME=str(private), CFFIXED_USER_HOME=str(private),
                       FLYENV_LLAMA_ORIGINAL=str(ORIGINAL), FLYENV_LLAMA_PROBE=str(private),
                       FLYENV_LLAMA_FIXTURE=variant)
            subprocess.run([electron, PROBE], cwd=private,
                           env=dict(env, FLYENV_LLAMA_PHASE="write"), check=True, timeout=60)
            target = private / "copied-session"
            target.mkdir(mode=0o700)
            shutil.copytree(private / "original-session/IndexedDB", target / "IndexedDB")
            probe_export(private, target, electron, variant)
            if variant == "normal":
                subprocess.run([electron, PROBE], cwd=private,
                               env=dict(env, FLYENV_LLAMA_PHASE="read"), check=True, timeout=60)


if __name__ == "__main__":
    main()
