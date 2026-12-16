"""Exercise a verified macOS Ollama release on private loopback listeners."""
import argparse
import hashlib
from http.client import HTTPConnection
import json
from pathlib import Path
import runpy
import shutil
import socket
import subprocess
import tempfile
import time

from native_window import live_window
from node_window import application_environment, show_node_navigation

tools = runpy.run_path(str(Path(__file__).with_name("verify-temporal.py")))
wait, press, label, capture, wait_local, wait_stopped = (
    tools[key] for key in ("wait", "press", "label", "capture", "wait_local", "wait_stopped"))
VERSION = "0.35.1"
SHA256 = "3137dbf28948ee844e0fb3e584d9b5de6879d73d9f0cb7eff3ad64930601d307"
HOST = "127.0.0.1"
PACKAGE = "package-" + VERSION
START = "service-start-poc-" + VERSION
STOP = "service-stop-poc-" + VERSION


MODEL = "all-minilm:22m"


def api_call(port, route):
    conn = HTTPConnection(HOST, port, timeout=4)
    try:
        conn.request("GET", "/api/" + route)
        response = conn.getresponse()
        assert response.status == 200
        return json.loads(response.read())
    finally:
        conn.close()


def owned(binary, port):
    listeners = subprocess.check_output([
        "/usr/sbin/lsof", "-anP", f"-iTCP:{port}", "-sTCP:LISTEN", "-Fp"], text=True, timeout=5)
    pid, = [int(line[1:]) for line in listeners.splitlines() if line.startswith("p")]
    args = subprocess.check_output(["/bin/ps", "-ww", "-p", str(pid), "-o", "command="], text=True).strip()
    assert args == f"{binary} serve", args
    assert api_call(port, "version")["version"] == VERSION
    return pid


def model_present(port):
    return any(item["name"] == MODEL for item in api_call(port, "tags")["models"])


def model_operation(step, shot, port, remove):
    expected = "Uninstall" if remove else "Download"
    step(press("tab-models") + wait("tab-all") + shot("local") + press("tab-all")
         + wait("ollama-search") + wait("ollama-refresh") + 'await app.waitUntil(()=>app.enabled("id:ollama-refresh"),{timeout:18000})\n' + shot("library")
         + 'await app.paste("id:ollama-search",{text:"all-minilm:22m"})\n'
         + wait("ollama-action-" + MODEL) + shot("search"))
    if remove:
        step('await app.waitUntil(()=>app.accessibility("id:ollama-action-all-minilm:22m")?.label.startsWith("卸载"))\n')
    assert model_present(port) == remove
    step(press("ollama-action-" + MODEL) + wait("ollama-task-terminal") + shot("remove-model" if remove else "pull"))
    step('await app.waitUntil(()=>["OK","确定"].includes(app.accessibility("id:ollama-task-end")?.label),{timeout:24000})\n'
         + shot("complete"))
    assert model_present(port) != remove, expected
    step(press("ollama-task-end") + wait("ollama-search") + press("tab-local") + shot("refreshed"))


def preload_blobs(cache, data):
    # A verified cache does not install the model. Only the real pull may add its manifest.
    raw = (cache / "manifest.json").read_bytes()
    assert hashlib.sha256(raw).hexdigest() == "1b226e2802dbb772b5fc32a58f103ca1804ef7501331012de126ab22f67475ef"
    manifest = json.loads(raw)
    blobs = data / "blobs"
    blobs.mkdir()
    for entry in manifest["layers"] + [manifest["config"]]:
        digest = entry["digest"]
        source = cache / digest.replace(":", "-")
        assert hashlib.sha256(source.read_bytes()).hexdigest() == digest.split(":")[1]
        shutil.copyfile(source, blobs / source.name)


def run(base, output, archive, model_cache):
    home = base / "app"
    owner = home / "ollama"
    cache = owner / "cache"
    cache.mkdir(parents=True)
    (owner / "initialized").touch()
    if archive:
        assert hashlib.sha256(archive.read_bytes()).hexdigest() == SHA256
        shutil.copyfile(archive, cache / f"ollama-{VERSION}.tgz")
    show_node_navigation(home)
    prefs = home / "module-visibility.json"
    visibility = json.loads(prefs.read_text())
    for item in ("node nginx flutter mkcert tomcat httpserver bun deno dotnet erlang golang gradle java perl roadrunner "
                 "ruby rust swoole-cli zig clickhouse mongodb neo4j qdrant rabbitmq consul etcd rnacos temporal temporal-cli sdkman").split():
        visibility["showItem"][item] = False
    visibility["showItem"]["ollama"] = True
    prefs.write_text(json.dumps(visibility))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base))
    for key in list(env):
        if key.startswith("OLLAMA_"):
            del env[key]
    with socket.socket() as listener:
        listener.bind((HOST, 0))
        port = listener.getsockname()[1]
    binary = owner / "packages" / ("ollama-" + VERSION) / "ollama"
    config = owner / "ollama.conf"
    data = owner / "data"
    data.mkdir()
    if model_cache:
        preload_blobs(model_cache, data)
    text = f"OLLAMA_HOST={HOST}:{port}\nOLLAMA_MODELS={data}\nOLLAMA_NO_CLOUD=1\n"
    config.write_text(text)
    for language, locale, theme, width in (("en", "en", "light", 1200), ("zh", "zh-CN", "dark", 900)):
        def shot(name):
            return capture(output, language + "-" + name)

        (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff",
            editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))))
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(f"await app.setViewport({width},800)\n" + press("nav-ollama") + wait("ollama-tabs"))
            if language == "en":
                step(press("tab-versions") + wait("tab-static") + press("tab-static") + wait(PACKAGE) + shot("static") + press(PACKAGE))
                for _ in range(14):
                    step('try {await app.waitUntil(()=>app.accessibility("id:' + PACKAGE +
                         '")?.label.startsWith("Uninstall "), {timeout:15000})} catch {}\n')
                    if binary.exists():
                        break
                receipt = json.loads((binary.parent / ".flyenv-install.json").read_text())
                assert receipt["sha256"] == SHA256
            step(press("tab-versions") + press("tab-static") + wait(PACKAGE) + shot("installed")
                 + press("tab-config") + press("tab-code") + wait("ollama-config-editor") + shot("config")
                 + press("tab-common") + wait("common-OLLAMA_DEBUG") + shot("common")
                 + press("tab-service") + wait(START) + press("select-poc-" + VERSION)
                 + 'await app.waitUntil(()=>app.accessibility("id:select-poc-0.35.1")?.selected === true)\n' + shot("stopped"))
            assert config.read_text() == text
            step(press(START) + wait(STOP) + shot("running"))
            time.sleep(3)
            pid = wait_local("Ollama HTTP", lambda: owned(binary, port))
            assert not list(owner.glob("start-*.sh"))
            model_operation(step, shot, port, language == "zh")
            step(press("tab-logs") + wait("ollama-log-editor") + shot("logs"))
            if language == "en":
                step(press("tab-service") + press(STOP) + wait(START))
            else:
                marker = data / "retained.txt"
                marker.write_text("retained")
                step(press("tab-versions") + press("tab-static") + press(PACKAGE)
                     + press("version-delete-force") + wait("version-delete-input")
                     + 'await app.paste("id:version-delete-input", {text:"Force Delete"})\n'
                     + shot("uninstall") + press("version-delete-confirm")
                     + f'await app.waitUntil(()=>app.accessibility("id:{PACKAGE}")?.label.startsWith("安装 "))\n')
                assert not binary.parent.exists() and config.read_text() == text and marker.read_text() == "retained"
            wait_stopped([port], [pid])
        print(language, VERSION, "loopback API and model operation, stop and release verified", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--model-cache", type=Path)
    parser.add_argument("--archive", type=Path)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-ollama-") as tmp:
        run(Path(tmp).resolve(), args.screenshots_dir.resolve(), args.archive, args.model_cache)
