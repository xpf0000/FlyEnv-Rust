"""Exercise a verified macOS Numa release on private loopback listeners."""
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
VERSION = "0.25.4"
SHA256 = "d4301bb0787800cef63dc92e370f0894f01a4634bb928ed6974aa9bf16d95160"
HOST = "127.0.0.1"
PACKAGE = "package-" + VERSION
START = "service-start-poc-" + VERSION
STOP = "service-stop-poc-" + VERSION


def fixture(data, port, api):
    return f"""[server]
bind_addr = "{HOST}:{port}"
api_bind_addr = "{HOST}"
api_port = {api}
data_dir = {json.dumps(str(data))}
[upstream]
mode = "forward"
address = ["127.0.0.1"]
port = 9
timeout_ms = 300
fallback = []
[blocking]
enabled = false
lists = []
[lan]
enabled = false
[proxy]
enabled = false
[dot]
enabled = false
[mobile]
enabled = false
[[zones]]
domain = "project.numa.test"
record_type = "A"
value = "192.0.2.14"
ttl = 60
"""


def owned(binary, config, port, api):
    listeners = subprocess.check_output([
        "/usr/sbin/lsof", "-anP", f"-iTCP:{api}", "-sTCP:LISTEN", "-Fp"], text=True, timeout=5)
    pid, = [int(line[1:]) for line in listeners.splitlines() if line.startswith("p")]
    args = subprocess.check_output(["/bin/ps", "-ww", "-p", str(pid), "-o", "command="], text=True).strip()
    assert args == f"{binary} {config}", args
    sockets = subprocess.check_output(["/usr/sbin/lsof", "-anP", "-p", str(pid), "-i", "-Fn"], text=True)
    local = {s[1:] for s in sockets.splitlines() if s.startswith("n")}
    assert {f"{HOST}:{p}" for p in (port, api)} <= local, local
    assert all(s.startswith(HOST + ":") or s.startswith("localhost:") for s in local), local
    return pid


def query(port, api):
    answer = subprocess.check_output(["/usr/bin/dig", "+short", "+tries=1", "+time=2", "@" + HOST, "-p", str(port),
                                      "project.numa.test", "A"], text=True, timeout=5)
    assert answer.strip() == "192.0.2.14", answer
    connection = HTTPConnection(HOST, api, timeout=3)
    try:
        connection.request("GET", "/")
        result = connection.getresponse()
        assert result.status == 200 and b"html" in result.read().lower()
    finally:
        connection.close()


def run(base, output, archive):
    home = base / "app"
    owner = home / "numa"
    cache = owner / "cache"
    cache.mkdir(parents=True)
    (owner / "initialized").touch()
    if archive:
        assert hashlib.sha256(archive.read_bytes()).hexdigest() == SHA256
        shutil.copyfile(archive, cache / f"numa-{VERSION}.tgz")
    show_node_navigation(home)
    prefs = home / "module-visibility.json"
    visibility = json.loads(prefs.read_text())
    for item in ("node nginx flutter mkcert tomcat httpserver bun deno dotnet erlang golang gradle java perl roadrunner "
                 "ruby rust swoole-cli zig clickhouse mongodb neo4j qdrant rabbitmq consul etcd rnacos temporal temporal-cli sdkman").split():
        visibility["showItem"][item] = False
    visibility["showItem"]["numa"] = True
    prefs.write_text(json.dumps(visibility))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base))
    with socket.socket() as listener, socket.socket() as admin:
        listener.bind((HOST, 0))
        admin.bind((HOST, 0))
        port, api = listener.getsockname()[1], admin.getsockname()[1]
        with socket.socket(type=socket.SOCK_DGRAM) as udp:
            udp.bind((HOST, port))
    binary = owner / "packages" / ("numa-" + VERSION) / "numa"
    config = owner / "numa.toml"
    data = owner / "data"
    text = fixture(data, port, api)
    config.write_text(text)
    for language, locale, theme, width in (("en", "en", "light", 1200), ("zh", "zh-CN", "dark", 900)):
        def shot(name):
            return capture(output, language + "-" + name)

        (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff",
            editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))))
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(f"await app.setViewport({width},800)\n" + press("nav-numa") + wait("numa-tabs"))
            if language == "en":
                step(wait("tab-static") + press("tab-static") + wait(PACKAGE) + shot("static") + press(PACKAGE))
                for _ in range(6):
                    step('try {await app.waitUntil(()=>app.accessibility("id:' + PACKAGE +
                         '")?.label.startsWith("Uninstall "), {timeout:15000})} catch {}\n')
                    if binary.exists():
                        break
                receipt = json.loads((binary.parent / ".flyenv-install.json").read_text())
                assert receipt["sha256"] == SHA256
            step(press("tab-versions") + press("tab-static") + wait(PACKAGE) + shot("installed")
                 + press("tab-config") + wait("numa-config-editor") + shot("config")
                 + press("tab-service") + wait(START) + shot("stopped"))
            assert config.read_text() == text
            step(press(START) + wait(STOP) + wait("numa-web") + shot("running"))
            time.sleep(3)
            pid = wait_local("Numa HTTP", lambda: owned(binary, config, port, api))
            assert not list(owner.glob("start-*.sh"))
            query(port, api)
            step(press("tab-logs") + wait("numa-log-editor") + shot("logs"))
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
            wait_stopped([api, port], [pid])
            with socket.socket(type=socket.SOCK_DGRAM) as released:
                released.bind((HOST, port))
        print(language, VERSION, "loopback HTTP and DNS, stop and release verified", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-numa-") as tmp:
        run(Path(tmp).resolve(), args.screenshots_dir.resolve(), args.archive)
