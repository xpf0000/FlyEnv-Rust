"""Exercise a verified macOS CLIProxyAPI release on private loopback listeners."""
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
VERSION = "7.2.113"
SHA256 = "b0b4c56d4c6fd95766f00df875f35539f38e4d9898b02989cfe41efa10989f93"
HOST = "127.0.0.1"
PACKAGE = "package-" + VERSION
START = "service-start-poc-" + VERSION
STOP = "service-stop-poc-" + VERSION


def owned(binary,config,port):
    pid, ports = tools["owned_listeners"](binary,port)
    assert ports == {port}
    args = subprocess.check_output(["/bin/ps","-ww","-p",str(pid),"-o","command="],text=True).strip()
    assert args == f"{binary} -config {config}", args
    http = HTTPConnection(HOST,port,timeout=3)
    try:
        http.request("GET","/")
        reply=http.getresponse()
        assert reply.status == 200, reply.status
        assert b"CLI Proxy API" in reply.read()
    finally:
        http.close()
    return pid


def run(base, output, archive):
    home = base / "app"
    owner = home / "cliproxyapi"
    cache = owner / "cache"
    cache.mkdir(parents=True)
    (owner / "initialized").touch()
    if archive:
        assert hashlib.sha256(archive.read_bytes()).hexdigest() == SHA256
        shutil.copyfile(archive, cache / f"cliproxyapi-{VERSION}.tgz")
    show_node_navigation(home)
    prefs = home / "module-visibility.json"
    visibility = json.loads(prefs.read_text())
    for item in ("node nginx flutter mkcert tomcat httpserver bun deno dotnet erlang golang gradle java perl roadrunner "
                 "ruby rust swoole-cli zig clickhouse mongodb neo4j qdrant rabbitmq consul etcd rnacos temporal temporal-cli sdkman").split():
        visibility["showItem"][item] = False
    visibility["showItem"]["cliproxyapi"] = True
    prefs.write_text(json.dumps(visibility))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base))
    env = {k:v for k,v in env.items() if not k.upper().startswith(("GITSTORE_", "PGSTORE_", "OBJECTSTORE_", "MANAGEMENT_PASSWORD"))}
    env["ZDOTDIR"] = str(base)
    with socket.socket() as listener:
        listener.bind((HOST,0))
        port=listener.getsockname()[1]
    binary=owner / "packages" / ("cliproxyapi-"+VERSION) / "cli-proxy-api"
    config=owner / "config.yaml"
    data=owner / "auth"
    data.mkdir()
    (cache / "versions-mac-arm64.json").write_text(json.dumps([VERSION]))
    text=f"""host: "{HOST}"
port: {port}
auth-dir: {json.dumps(str(data))}
proxy-url: "http://127.0.0.1:9"
remote-management:
  allow-remote: false
  disable-control-panel: true
api-keys: []
"""
    for language, locale, theme, width in (("en", "en", "light", 1200), ("zh", "zh-CN", "dark", 900)):
        def shot(name):
            print(language,name,flush=True)
            return capture(output, language + "-" + name)

        (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff",
            editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))))
        config.unlink(missing_ok=True)
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(f"await app.setViewport({width},800)\n" + press("nav-cliproxyapi") + wait("cliproxyapi-tabs"))
            if language == "en":
                step(wait("tab-static") + press("tab-static") + wait(PACKAGE) + shot("missing") + press("tab-service") + shot("empty")
                     + press("tab-logs") + shot("logs-empty") + press("tab-versions") + press("tab-static") + wait(PACKAGE) + press(PACKAGE))
                for _ in range(6):
                    step('try {await app.waitUntil(()=>app.accessibility("id:' + PACKAGE +
                         '")?.label.startsWith("Uninstall "), {timeout:15000})} catch {}\n')
                    if binary.exists():
                        break
                receipt = json.loads((binary.parent / ".flyenv-install.json").read_text())
                assert receipt["sha256"] == SHA256
            step(press("tab-versions") + press("tab-static") + wait(PACKAGE) + shot("static")
                 + press("tab-brew") + wait("change-brew-cliproxyapi") + shot("brew") + press("tab-config") + wait("cliproxyapi-config-editor") + 'await app.wait(1100)\n' + shot("config")
                 + press("tab-env") + wait("cliproxyapi-env-editor") + shot("env")
                 + press("tab-service") + wait(START) + shot("service"))
            source=Path(__file__).resolve().parents[2]/"crates/modules/cliproxyapi/src"
            expected=source/("cliproxyapi.zh.yaml" if language=="zh" else "cliproxyapi.yaml")
            assert config.read_bytes()==expected.read_bytes()==(owner/"config.default.yaml").read_bytes()
            assert (owner/"cliproxyapi.env").read_bytes()==(source/"cliproxyapi.env").read_bytes()
            config.write_text(text)
            step(press(START) + wait(STOP) + wait("cliproxyapi-web") + shot("running"))
            time.sleep(3)
            pid=wait_local("CLIProxyAPI HTTP",lambda:owned(binary,config,port))
            print("HTTP 200",pid,port,flush=True)
            assert not list(owner.glob("start-*.sh"))
            step(press("tab-logs") + wait("cliproxyapi-log-editor") + shot("out")
                 + press("tab-start-error") + shot("error"))
            if language == "en":
                step(press("tab-service") + press(STOP) + wait(START))
            else:
                marker = data / "retained.txt"
                marker.write_text("retained")
                step(press("tab-versions") + press("tab-static") + press(PACKAGE)
                     + press("version-delete-force") + wait("version-delete-input")
                     + 'await app.paste("id:version-delete-input", {text:"Force Delete"})\n'
                     + shot("remove") + press("version-delete-confirm")
                     + f'await app.waitUntil(()=>app.accessibility("id:{PACKAGE}")?.label.startsWith("安装 "))\n')
                assert not binary.parent.exists() and config.read_text() == text and marker.read_text() == "retained"
            wait_stopped([port], [pid])
        if language == "zh":
            with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
                step(f"await app.setViewport({width},800)\n" + press("nav-cliproxyapi")
                     + wait(PACKAGE) + shot("missing") + press("tab-service") + shot("empty")
                     + press("tab-logs") + shot("logs-empty"))
        print(language, VERSION, "loopback HTTP, stop and release verified", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-cliproxyapi-") as tmp:
        run(Path(tmp).resolve(), args.screenshots_dir.resolve(), args.archive)
