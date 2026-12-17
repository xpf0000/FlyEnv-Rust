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
from urllib.error import URLError
from urllib.parse import quote
from urllib.request import urlopen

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
    folder = owner / "runtimes/b4000-macos-arm64-metal"
    folder.mkdir(parents=True)
    (owner / "initialized").touch(mode=0o600)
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
              '(deny process-exec (regex #"/brew$"))(deny process-exec (regex #"/llama-server$"))'
              f'(allow process-exec (literal {json.dumps(str(bin_path))}))')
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
    output.mkdir(parents=True, exist_ok=True)
    for source in base.glob("*.png"):
        shutil.copyfile(source, output / f"{locale}-{width}-{theme}-{source.name}")
    print(f"{locale} {width} {theme} native host, service, models, settings, logs and port reclamation passed", flush=True)


def main():
    cli = argparse.ArgumentParser()
    cli.add_argument("--runtime", type=Path, required=True)
    cli.add_argument("--model", type=Path, required=True)
    cli.add_argument("--screenshots-dir", type=Path, required=True)
    cli.add_argument("--english-only", action="store_true")
    args = cli.parse_args()
    assert sha256(args.model.read_bytes()).hexdigest() == MODEL_DIGEST
    archive = ROOT.parent / "FlyEnv/dist/plugins-release" / f"{ID}-{VERSION}.flyenv-plugin"
    locales = [("en", "light", 1200)] if args.english_only else [("en", "light", 1200), ("zh-CN", "dark", 900)]
    for locale, theme, width in locales:
        with tempfile.TemporaryDirectory(prefix="flyenv-llama-window-") as tmp:
            verify(Path(tmp).resolve(), args.screenshots_dir, archive, args.runtime, args.model, locale, theme, width)


if __name__ == "__main__":
    main()
