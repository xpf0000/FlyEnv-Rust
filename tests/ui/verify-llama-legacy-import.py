"""Exercise the production macOS llama.cpp import with a copied original Electron profile."""
from hashlib import sha256
import argparse
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile

from native_window import live_window

HERE = Path(__file__).resolve().parent
LLAMA = runpy.run_path(str(HERE / "verify-llama-plugin.py"))
ROOT = LLAMA["ROOT"]
ORIGINAL = ROOT.parent / "FlyEnv"
ID = "llama-legacy-import"
SETTINGS = "flyenv-llama-cpp-settings-v2.json"
HOST = "nsh-app-flyenv-native-macos-host"
press, wait, enabled, screenshot = (LLAMA[name] for name in ("press", "wait", "enabled", "screenshot"))


def digest_tree(root):
    return {p.relative_to(root): sha256(p.read_bytes()).hexdigest()
            for p in root.rglob("*") if p.is_file()}


def original_backup(base, runtime, model):
    backup = base / "FlyEnv-Positive-Llama-Backup"
    staged_runtime = backup / "runtimes/b4000-macos-arm64-metal"
    staged_runtime.mkdir(parents=True)
    (backup / "models").mkdir()
    shutil.copy2(model, backup / "models/a.gguf")
    shutil.copy2(runtime, staged_runtime / "llama-server")
    LLAMA["write"](staged_runtime / "flyenv-runtime.json",
                   {"release": "b4000", "platform": "macos", "arch": "arm64", "backend": "metal"})
    snapshot = base / "FlyEnv-Llama-Backup.json"
    electron = ORIGINAL / "node_modules/.bin/electron"
    probe = ROOT / "tests/parity/llama-legacy/Probe.cjs"
    with tempfile.TemporaryDirectory(prefix="flyenv-original-llama-", dir=base) as temporary:
        old = Path(temporary)
        env = dict(os.environ, HOME=str(old), CFFIXED_USER_HOME=str(old), FLYENV_LLAMA_ORIGINAL=str(ORIGINAL),
                   FLYENV_LLAMA_PROBE=str(old), FLYENV_LLAMA_PHASE="write", FLYENV_LLAMA_FIXTURE="normal")
        subprocess.run([electron, probe], cwd=old, env=env, check=True, timeout=60)
        profile = old / "copied-session"
        shutil.copytree(old / "original-session/IndexedDB", profile / "IndexedDB")
        LLAMA["write"](profile / "user.json", {"server": {"llama-cpp": {"current": {
            "path": "/fixture/runtimes/" + staged_runtime.name, "version": "b4000",
        }}}})
        before = digest_tree(profile)
        subprocess.run([sys.executable, ROOT / "scripts/legacy-llama/export.py", "--electron", electron,
                        "--profile-copy", profile, "--data-copy", backup, "--source-models-root", "/fixture/example",
                        "--source-runtimes-root", "/fixture/runtimes", "--include-runtime-selection", "--output",
                        snapshot], check=True, timeout=65)
        assert digest_tree(profile) == before
    return backup, snapshot


def choose(step, helper, test_id, selected, action):
    processes = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in processes.splitlines() if len(line.split(None, 2)) == 3]
    runners = {pid for pid, parent, cmd in rows if parent == str(os.getpid())
               and Path(cmd.split()[0]).name == "nsh" and cmd.split()[1:3] == ["run", "App.tsx"]}
    [pid] = [pid for pid, parent, cmd in rows if parent in runners
             and "/" + HOST + " --dev-server " in cmd and "--app-id com.flyenv.native.poc" in cmd]
    with subprocess.Popen([helper, pid, HOST, action, selected]) as panel:
        step(press(test_id))
        assert panel.wait(timeout=25) == 0, (action, panel.returncode)
    expected = [str(selected), str(selected).removeprefix("/private")]
    step(f'await app.waitUntil(() => {json.dumps(expected)}.includes(app.value("id:{test_id}-path")))\n')


def preview(step, helper, backup, snapshot, output):
    step(press(ID) + wait(ID + "-dialog") + screenshot(output, "en-1200-light-import-source"))
    choose(step, helper, ID + "-snapshot", snapshot, "import-private-config")
    choose(step, helper, ID + "-data", backup, "choose-private-folder")
    step(enabled(ID + "-preview") + press(ID + "-preview") + enabled(ID + "-confirm")
         + 'expect(app.texts()).toContain("Items selected for import")\n'
         + 'expect(app.texts()).toContain("Models · 1")\n'
         + 'expect(app.texts()).toContain("Runtime · 1")\n'
         + 'expect(app.texts()).toContain("Model profiles · 1")\n')


def verify(base, archive, runtime, model, output):
    backup, snapshot = original_backup(base, runtime, model)
    source_before = digest_tree(backup), sha256(snapshot.read_bytes()).hexdigest()
    helper = base / "drive-panel"
    subprocess.run(["/usr/bin/swiftc", HERE / "packaged-application.swift", "-o", helper],
                   check=True, timeout=120)
    home, env, binary, _, _ = LLAMA["profile"](base, archive, runtime, model, "en", "light")
    owner = home / "llama-cpp"
    installed_model = owner / "models/a.gguf"
    shutil.rmtree(owner / "models")
    shutil.rmtree(owner / "runtimes")
    (owner / SETTINGS).unlink()
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=False) as step:
        step("await app.setViewport(1200,800)\n" + press("nav-llama-cpp") + press("tab-settings") + enabled(ID)
             + screenshot(output, "en-1200-light-settings-import-entry"))
        preview(step, helper, backup, snapshot, output)
        step(screenshot(output, "en-1200-light-import-preview") + press(ID + "-cancel") + enabled(ID))
        assert not binary.exists() and not installed_model.exists()
        assert not list(owner.glob(".legacy-plan-*"))
        preview(step, helper, backup, snapshot, output)
        step(press(ID + "-confirm") + wait(ID + "-complete")
             + screenshot(output, "en-1200-light-import-complete") + press(ID + "-close")
             + press("tab-models") + wait("llama-model-row-" + str(installed_model)))
        assert (digest_tree(backup), sha256(snapshot.read_bytes()).hexdigest()) == source_before
        assert sha256(binary.read_bytes()).digest() == sha256(runtime.read_bytes()).digest()
        assert sha256(installed_model.read_bytes()).digest() == sha256(model.read_bytes()).digest()
        stored = json.loads((owner / SETTINGS).read_text())
        key = stored["selectedModelKey"]
        assert json.loads(key)[2] == "a.gguf"
        assert stored["modelProfiles"][key]["base"]["contextSize"] == 2468
        assert "apiKeyFile" not in stored["service"]
        assert "excluded-inline-token" not in (owner / SETTINGS).read_text()
        assert json.loads((owner / "preferences.json").read_text())["selected"] == str(binary)
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=False) as step:
        step(press("nav-llama-cpp") + press("tab-models") + wait("llama-model-row-" + str(installed_model)))
        assert json.loads((owner / SETTINGS).read_text()) == stored
    print("Original Electron export, AppKit file and folder pickers, preview, cancel, import and reopening passed")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--runtime", type=Path, required=True)
    cli.add_argument("--model", type=Path, required=True)
    cli.add_argument("--screenshots-dir", type=Path, required=True)
    args = cli.parse_args()
    assert sha256(args.model.read_bytes()).hexdigest() == LLAMA["MODEL_DIGEST"]
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    archive = ORIGINAL / "dist/plugins-release" / f"{LLAMA['ID']}-{LLAMA['VERSION']}.flyenv-plugin"
    with tempfile.TemporaryDirectory(prefix="flyenv-llama-legacy-window-", dir="/tmp") as temporary:
        verify(Path(temporary).resolve(), archive, args.runtime.resolve(), args.model.resolve(), output)
