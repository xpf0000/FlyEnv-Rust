"""Open the production llama.cpp adapter in a private macOS AppKit window."""
from hashlib import sha256
import argparse
import json
import os
from pathlib import Path
import secrets
import shlex
import shutil
import socket
import subprocess
import tempfile
import time
from urllib.error import URLError
from urllib.parse import quote
from urllib.request import Request, urlopen

from native_window import live_window
from node_window import application_environment

ROOT = Path(__file__).resolve().parents[2]
ID = "llama-cpp"
VERSION = "0.2.11"
DIGEST = "918c1f29e69bc6a2ef0aabfe82b294796c989ad87d77c916ae70bbf2d74248c3"
MODEL_DIGEST = "270cba1bd5109f42d03350f60406024560464db173c0e387d91f0426d3bd256d"


def write(path, value):
    path.write_text(json.dumps(value), encoding="utf-8")
    path.chmod(0o600)


def profile(base, archive, runtime, model, locale, theme):
    home = base / "data"
    home.mkdir(mode=0o700)
    records = json.loads((ROOT / "docs/v1/INVENTORY.json").read_text())["entries"]
    visible = {r["id"].split(".", 1)[1]: False for r in records if r["id"].startswith("module.")}
    visible[ID] = True
    write(home / "module-visibility.json", {"showItem": visible, "onboardingVersion": 1})
    write(home / "settings.json", {"locale": locale, "theme": theme, "accent": "#409eff"})
    assert sha256(archive.read_bytes()).hexdigest() == DIGEST
    manifest = subprocess.check_output(["/usr/bin/tar", "-xOf", archive, f"{ID}/plugin.json"], env={"LC_ALL": "C"})
    assert json.loads(manifest) == json.loads((ROOT / "plugins/llama-cpp/official.json").read_text())
    install = home / "plugins" / ID / VERSION
    for entry in ("render", "fork"):
        (install / entry).mkdir(parents=True)
        (install / entry / "index.mjs").write_text("throw new Error('No original entry may be evaluated')")
    (install / "plugin.json").write_bytes(manifest)
    secret = secrets.token_hex(32)
    private = home / ".plugin-install-secret"
    private.write_text(secret)
    private.chmod(0o600)
    token = sha256(f"{secret}:{ID}:{VERSION}:".encode() + manifest).hexdigest()
    write(home / "plugins.json", {"version": 2, "sources": [], "plugins": {
        ID: {"activeVersion": VERSION, "installToken": token, "source": "official", "enabled": True}
    }})

    owner = home / ID
    owner.mkdir(mode=0o700)
    (owner / "initialized").touch(mode=0o600)
    bin_path = None
    if runtime:
        folder = owner / "runtimes/b4000-macos-arm64-metal"
        folder.mkdir(parents=True)
        bin_path = folder / "llama-server"
        shutil.copy2(runtime, bin_path)
        write(folder / "flyenv-runtime.json",
              {"release": "b4000", "platform": "macos", "arch": "arm64", "backend": "metal"})
    (owner / "models").mkdir()
    model_path = owner / "models/stories260K.gguf"
    shutil.copyfile(model, model_path)
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    write(owner / "flyenv-llama-cpp-settings-v2.json", {
        "schemaVersion": 2, "revision": 0, "service": {"host": "127.0.0.1", "port": port, "revision": 0},
        "initialBase": {}, "modelProfiles": {},
    })

    default = application_environment(base, base / "fnm", base / "nvm")
    allowed = {"USER", "LOGNAME", "SHELL", "TMPDIR", "PATH", "CARGO_HOME", "RUSTUP_HOME", "NSH_HOME", "NSH_CACHE",
               "FNM_DIR", "NVM_DIR", "FLYENV_DATA_ROOT", "SDKROOT", "DEVELOPER_DIR", "RUSTUP_TOOLCHAIN", "CARGO_TARGET_DIR",
               "CARGO_PROFILE_DEV_DEBUG", "CARGO_INCREMENTAL", "CARGO_BUILD_JOBS"}
    env = {name: value for name, value in default.items() if name in allowed}
    wrapper = base / "bin/nsh"
    wrapper.parent.mkdir()
    executable = shutil.which("nsh")
    assert executable
    policy = ('(version 1)(allow default)(deny network-outbound (remote ip "*:*"))'
              '(allow network-outbound (remote ip "localhost:*"))'
              '(deny file-write* (subpath "/opt/homebrew") (subpath "/usr/local") (subpath "/opt/local"))'
              '(deny process-exec (regex #"/brew$"))(deny process-exec (regex #"/llama-server$"))')
    if runtime:
        policy += f'(allow process-exec (literal {json.dumps(str(bin_path))}))'
    else:
        policy += ('(allow network-outbound (remote ip "*:443"))'
                   f'(allow process-exec (subpath {json.dumps(str(owner))}))')
    wrapper.write_text('#!/bin/sh\nexec /usr/bin/sandbox-exec -p ' + shlex.quote(policy)
                       + ' ' + shlex.quote(executable) + ' "$@"\n')
    wrapper.chmod(0o700)
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base), ZDOTDIR=str(base), LANG="en_US.UTF-8",
               NO_PROXY="127.0.0.1,localhost", FLYENV_PLUGIN_REGISTRY_URL="http://127.0.0.1:1/unused",
               PATH=str(wrapper.parent) + os.pathsep + env["PATH"], CARGO_NET_OFFLINE="true")
    return home, env, bin_path, model_path, port


def press(key):
    return f'await app.waitFor("id:{key}",{{timeout:16000}})\nawait app.press("id:{key}")\n'


def wait(key):
    return f'await app.waitFor("id:{key}",{{timeout:16000}})\n'


def enabled(key):
    return wait(key) + f'await app.waitUntil(()=>app.enabled("id:{key}"),{{timeout:16000}})\n'


def screenshot(base, phase):
    return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(base / (phase + ".png")))})\n'


def verify(base, output, archive, runtime, model, locale, theme, width):
    home, env, executable, model_path, port = profile(base, archive, runtime, model, locale, theme)
    suffix = quote(str(executable), safe="")
    start, stop = "service-start-" + suffix, "service-stop-" + suffix
    def path(name):
        return screenshot(base, name)

    service_tab = f'await app.press({json.dumps("服务" if locale == "zh-CN" else "Service")})\n'
    with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
        step(f"await app.setViewport({width},800)\n" + press("nav-llama-cpp") + wait("llama-tabs")
             + press("tab-service") + enabled(start) + path("service-stopped")
             + press("llama-selected-model") + wait("llama-service-model-select") + path("service-selector")
             + press("llama-selected-model") + press("tab-models") + wait("llama-models-list")
             + wait("llama-model-row-" + str(model_path)) + path("models-local"))
        step(press("llama-model-configure-" + str(model_path)) + wait("llama-settings-model")
             + path("settings-model") + press("llama-settings-service-model")
             + 'await app.waitUntil(()=>!app.shows("id:llama-settings-service-model"),{timeout:16000})\n'
             + enabled("llama-settings-save") + service_tab + enabled(start) + press(start) + enabled(stop)
             + wait("llama-launch-summary") + path("service-running"))
        with urlopen(f"http://127.0.0.1:{port}/health", timeout=4) as response:
            assert json.load(response)["status"] == "ok"
        step(press("tab-logs") + wait("llama-log-files") + wait("llama-log-editor")
             + path("logs-running") + press("tab-service") + press(stop) + enabled(start))
        try:
            urlopen(f"http://127.0.0.1:{port}/health", timeout=3).close()
        except URLError:
            pass
        else:
            raise AssertionError("owned runtime still answers after stop")
        step(press("tab-settings") + enabled("llama-settings-save") + service_tab + wait(start) + path("service-reopened"))
        uninstall = "Uninstall" if locale == "en" else "卸载"
        retry = "Retry" if locale == "en" else "重试"
        confirm = "Confirm" if locale == "en" else "确定"
        row = "package-b4000"
        step(press("tab-versions") + enabled(row)
             + f'await app.waitUntil(()=>app.texts().includes({json.dumps(retry)}))\n'
             + f'expect(app.texts()).toContain({json.dumps(uninstall)})\n'
             + path("offline-local-catalog")
             + f'app.onDialog(()=>{json.dumps(confirm)})\n' + press(row)
             + 'await app.waitUntil(()=>app.dialogs().length > 0)\n')
        until(lambda: not executable.exists(), 15, "Offline runtime was not removed")
        step(f'await app.waitUntil(()=>!app.shows("id:{row}"),{{timeout:15000}})\n')
        assert model_path.is_file()
    output.mkdir(parents=True, exist_ok=True)
    for source in base.glob("*.png"):
        shutil.copyfile(source, output / f"{locale}-{width}-{theme}-{source.name}")
    print(f"{locale} {width} {theme} native host, service, models, settings, logs and port reclamation passed", flush=True)


def until(check, seconds, message):
    deadline = time.monotonic() + seconds
    while not check():
        if time.monotonic() >= deadline:
            raise AssertionError(message)
        time.sleep(.2)


def healthy(endpoint):
    try:
        with urlopen(endpoint + "/health", timeout=2) as response:
            return json.load(response)["status"] == "ok"
    except (URLError, TimeoutError):
        return False


def verify_installed(owner, version, digest, stable_tag=None):
    runtime = owner / "runtimes" / f"{version}-macos-arm64-metal"
    manifest_path = runtime / "flyenv-runtime.json"
    cache = owner / "cache" / f"{digest}.archive"
    until(manifest_path.is_file, 150, "Official runtime did not publish its manifest")
    installed = json.loads(manifest_path.read_text())
    assert installed["release"] == version and installed["sha256"] == digest
    if stable_tag:
        assert installed["promotedAs"] == stable_tag
    assert installed["arch"] == "arm64" and installed["backend"] == "metal"
    assert installed["assetUrl"] == (
        f"https://github.com/ggml-org/llama.cpp/releases/download/{version}/{installed['assetName']}"
    )
    assert cache.stat().st_size == installed["size"]
    assert sha256(cache.read_bytes()).hexdigest() == digest
    bin_path = runtime / installed["executable"]
    subprocess.run(["/usr/bin/codesign", "--verify", "--strict", bin_path], check=True)
    return bin_path


def running_pid(owner):
    receipts = list((owner / "run").glob("*/llama-server.pid"))
    return int(receipts[0].read_text()) if len(receipts) == 1 else None


def official_runtime(base, output, archive, model, version, digest, stable_tag, second):
    home, env, _, model_path, port = profile(base, archive, None, model, "en", "light")
    owner = home / ID
    runtime = owner / "runtimes" / f"{version}-macos-arm64-metal"
    manifest_path = runtime / "flyenv-runtime.json"
    row = "package-" + version
    endpoint = f"http://127.0.0.1:{port}"
    assert not (owner / "runtimes").exists() and not (owner / "cache").exists()
    with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
        promotion = ('await app.waitUntil(()=>app.texts().includes('
                     + json.dumps(f"{stable_tag} · {version}") + '))\n') if stable_tag else ""
        step(press("nav-llama-cpp") + wait("llama-runtime-channel")
             + f'await app.waitFor("id:{row}",{{timeout:55000}})\n'
             + promotion + screenshot(base, "stable-catalog") + press(row))
        bin_path = verify_installed(owner, version, digest, stable_tag)
        executable = quote(str(bin_path), safe="")
        start, stop = "service-start-" + executable, "service-stop-" + executable
        step('await app.waitUntil(()=>app.texts().includes("Uninstall"),{timeout:16000})\n'
             + screenshot(base, "installed-catalog")
             + press("tab-models") + wait("llama-model-row-" + str(model_path))
             + press("llama-model-configure-" + str(model_path))
             + press("llama-settings-service-model")
             + 'await app.waitUntil(()=>!app.shows("id:llama-settings-service-model"),{timeout:16000})\n'
             + enabled("llama-settings-save") + 'await app.press("Service")\n'
             + enabled(start) + press(start))
        try:
            until(lambda: healthy(endpoint), 92, "Official runtime failed to become healthy")
            step(enabled(stop) + wait("llama-launch-summary") + screenshot(base, "installed-service"))
        except (AssertionError, subprocess.CalledProcessError):
            output.mkdir(parents=True, exist_ok=True)
            for log in owner.glob("llama-cpp-*.log"):
                shutil.copyfile(log, output / log.name)
            raise
        body = json.dumps({"prompt": "Once upon a time", "n_predict": 4}).encode()
        with urlopen(Request(endpoint + "/completion", body, {"Content-Type": "application/json"}), timeout=12) as response:
            reply = json.load(response)
            assert reply["content"].strip() and reply["tokens_predicted"] > 0
        first = runtime
        if second:
            second_version, second_digest = second
            first_pid = running_pid(owner)
            second_row = "package-" + second_version
            step(press("tab-versions") + enabled("tab-prerelease") + press("tab-prerelease")
                 + enabled(second_row) + press(second_row))
            second_bin = verify_installed(owner, second_version, second_digest)
            assert first_pid and healthy(endpoint) and running_pid(owner) == first_pid
            second_suffix = quote(str(second_bin), safe="")
            step(press("tab-service") + enabled("service-start-" + second_suffix)
                 + press("service-start-" + second_suffix))
            until(lambda: running_pid(owner) not in {None, first_pid} and healthy(endpoint), 92,
                  "Service did not switch to the second official runtime")
            step(enabled("service-stop-" + second_suffix) + screenshot(base, "switched-service"))
            assert first.exists()
            runtime, row = owner / "runtimes" / f"{second_version}-macos-arm64-metal", second_row
            manifest_path = runtime / "flyenv-runtime.json"
        channel = enabled("tab-prerelease") + press("tab-prerelease") if second else ""
        step(press("tab-versions") + channel + enabled(row)
             + 'app.onDialog(()=>"Cancel")\n' + press(row)
             + 'await app.waitUntil(()=>app.dialogs().length > 0)\n')
        assert manifest_path.is_file()
        with urlopen(endpoint + "/health", timeout=4) as response:
            assert json.load(response)["status"] == "ok"
        step('app.onDialog(()=>"Confirm")\n' + press(row)
             + 'await app.waitUntil(()=>app.dialogs().length > 0)\n')
        until(lambda: not runtime.exists(), 35, "Confirmed runtime was not removed")
        try:
            socket.create_connection(("127.0.0.1", port), timeout=3).close()
        except ConnectionRefusedError:
            pass
        else:
            raise AssertionError("Removed runtime still accepts HTTP")
        if second:
            assert first.is_dir()
        assert model_path.is_file()
        assert (owner / "flyenv-llama-cpp-settings-v2.json").is_file()
        step(enabled(row) + screenshot(base, "removed-catalog"))
    output.mkdir(parents=True, exist_ok=True)
    for source in base.glob("*.png"):
        shutil.copyfile(source, output / f"{version}-{source.name}")
    if second:
        print(f"{version} and {second[0]} installed from an empty cache, generated text, "
              "switched service and removed the second runtime while running", flush=True)
    else:
        print(f"{version} installed from an empty cache, generated text, and uninstalled while running", flush=True)


def main():
    cli = argparse.ArgumentParser()
    install = cli.add_mutually_exclusive_group(required=True)
    install.add_argument("--runtime", type=Path)
    install.add_argument("--official-runtime", metavar="BUILD")
    cli.add_argument("--publisher-sha256")
    cli.add_argument("--stable-release")
    cli.add_argument("--second-runtime", nargs=2, metavar=("BUILD", "SHA256"))
    cli.add_argument("--model", type=Path, required=True)
    cli.add_argument("--screenshots-dir", type=Path, required=True)
    cli.add_argument("--english-only", action="store_true")
    args = cli.parse_args()
    assert sha256(args.model.read_bytes()).hexdigest() == MODEL_DIGEST
    archive = ROOT.parent / "FlyEnv/dist/plugins-release" / f"{ID}-{VERSION}.flyenv-plugin"
    if args.official_runtime:
        if not args.publisher_sha256:
            cli.error("Specify the publisher SHA-256 for the official build")
        with tempfile.TemporaryDirectory(prefix="flyenv-llama-cold-") as tmp:
            official_runtime(Path(tmp).resolve(), args.screenshots_dir, archive, args.model,
                             args.official_runtime, args.publisher_sha256, args.stable_release, args.second_runtime)
        return
    locales = [("en", "light", 1200)] if args.english_only else [("en", "light", 1200), ("zh-CN", "dark", 900)]
    for locale, theme, width in locales:
        with tempfile.TemporaryDirectory(prefix="flyenv-llama-window-") as tmp:
            verify(Path(tmp).resolve(), args.screenshots_dir, archive, args.runtime, args.model, locale, theme, width)


if __name__ == "__main__":
    main()
