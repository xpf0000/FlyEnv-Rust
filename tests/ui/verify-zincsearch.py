"""Verify the normal macOS ZincSearch UI using private roots and official arm64 archives."""

import argparse
from base64 import b64encode
import hashlib
from http.client import HTTPConnection
import json
from pathlib import Path
import runpy
import socket
import subprocess
import sys
from tempfile import TemporaryDirectory


def app_root():
    for candidate in (Path.cwd(), *Path(__file__).resolve().parents):
        if (candidate / "tests/ui/native_window.py").is_file():
            return candidate
    raise RuntimeError("Run this probe from the FlyEnv-Rust root.")


ROOT = app_root()
sys.path.insert(0, str(ROOT / "tests/ui"))
from native_window import live_window
from node_window import application_environment
from search_window import show_search_navigation

tools = runpy.run_path(str(ROOT / "tests/ui/verify-temporal.py"))
wait, press, label, capture = (tools[name] for name in ("wait", "press", "label", "capture"))
contains, no_sources, selected = (tools[name] for name in ("contains", "no_sources", "selected"))
wait_local, wait_stopped = (tools[name] for name in ("wait_local", "wait_stopped"))

RELEASES = ("1.0.0-beta3", "1.0.0-beta2", "1.0.0-beta1", "0.4.10", "0.4.9")
DIGESTS = {
    "0.4.10": "4458201fc76b01647d04efb948ab6012e60a8687fda79263cb3c594ff9c1b01d",
    "1.0.0-beta3": "44436ad257a5d3f42323a02e2ea5f77e7242022d19b96ce45dea0a58b04865b2",
}
APPEARANCES = (("en", "en", "light", 1200), ("zh", "zh-CN", "dark", 900))
HOST = "127.0.0.1"
USER = "flyenv_fixture"
PASSWORD = "visual-fixture-only"
INDEX = "flyenv-appkit-fixture"
DOCUMENT = {"fixture": "flyenvappkitlantern"}
ENTER = press("nav-zincsearch") + wait("zincsearch-tabs")
EDITOR = "zincsearch-config-editor"
LOG = "zincsearch-log-editor"
WEB = "zincsearch-web"


def write_json(file, value):
    file.write_text(json.dumps(value))


def initialize(home):
    cache = home / "zincsearch/cache"
    cache.mkdir(parents=True)
    (cache.parent / "initialized").touch()
    write_json(cache / "versions-mac-arm64.json", RELEASES)
    show_search_navigation(home, "zincsearch")
    return cache


def appearance(home, locale, theme):
    write_json(home / "settings.json", {
        "locale": locale, "theme": theme, "accent": "#409eff",
        "editorConfig": {"theme": "vs-dark", "fontSize": 16, "lineHeight": 2},
    })


def enabled(widget, value=True):
    selector = json.dumps("id:" + widget)
    return wait(widget) + f"await app.waitUntil(() => app.enabled({selector}) === {json.dumps(value)})\n"


def absent(widget):
    return f'expect(!!app.accessibility("id:{widget}")).toBe(false)\n'


def texts_in_order(values):
    return ("const labels = app.texts()\nlet previous = -1\n"
            f"for (const value of {json.dumps(values)}) {{\n"
            "  previous = labels.indexOf(value, previous + 1)\n"
            "  if (previous < 0) throw new Error('Missing or misplaced label: ' + value)\n}\n")


def table_columns(language):
    columns = (["Version", "Path", "Remark", "Env", "Alias", "Service", "Action"] if language == "en"
               else ["版本", "路径", "备注", "环境变量", "别名", "服务", "操作"])
    return texts_in_order(columns)


def press_configuration():
    return press("tab-config") + wait(EDITOR) + enabled("config-default")


def verify_empty(home, env, output):
    initialize(home)
    for language, locale, theme, width in APPEARANCES:
        appearance(home, locale, theme)
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            shot = lambda name: capture(output, f"{language}-zincsearch-no-installation-{name}")
            step(f"await app.setViewport({width}, 800)\n" + ENTER
                 + selected("versions") + wait("tab-static") + wait("copy-package-" + RELEASES[0])
                 + no_sources() + 'await app.hover("id:tab-versions")\n' + shot("default"))
            step(press("tab-service") + label("No Data" if language == "en" else "暂无数据")
                 + table_columns(language) + absent(WEB) + shot("service"))
            step(press_configuration() + shot("config"))
            step(press("tab-logs") + wait(LOG) + enabled("log-clear", False)
                 + press("tab-error-log") + wait(LOG) + enabled("log-clear", False)
                 + shot("error-log"))
        owner = home / "zincsearch"
        assert (owner / "zincsearch.env").is_file() and (owner / "zincsearch.env.default").is_file()
        print(f"{language} no-installation pages, independent Env, and two missing log views", flush=True)


def private_port():
    with socket.socket() as listener:
        listener.bind((HOST, 0))
        return listener.getsockname()[1]


def request(port, method, path, payload=None, password=None):
    headers = {"Content-Type": "application/json"} if payload is not None else {}
    if password is not None:
        headers["Authorization"] = "Basic " + b64encode(f"{USER}:{password}".encode()).decode()
    connection = HTTPConnection(HOST, port, timeout=3)
    try:
        connection.request(method, path, body=json.dumps(payload) if payload is not None else None, headers=headers)
        with connection.getresponse() as reply:
            return reply.status, reply.getheader("Location"), reply.read(1024**2)
    finally:
        connection.close()


def owned_listener(binary, port):
    owners = subprocess.run(
        ["/usr/sbin/lsof", "-anP", f"-iTCP:{port}", "-sTCP:LISTEN", "-Fp"],
        capture_output=True, text=True, timeout=3,
    )
    pids = {int(line[1:]) for line in owners.stdout.splitlines() if line.startswith("p")}
    if len(pids) != 1:
        raise OSError(f"Expected one listener on {port}; got {sorted(pids)}")
    pid = next(iter(pids))
    command = subprocess.check_output(
        ["/bin/ps", "-ww", "-p", str(pid), "-o", "command="], text=True, timeout=3,
    ).strip()
    assert command == str(binary), (command, binary)
    network = subprocess.check_output(
        ["/usr/sbin/lsof", "-anP", "-p", str(pid), "-iTCP", "-sTCP:LISTEN", "-Fn"], text=True, timeout=3,
    )
    assert {line[1:] for line in network.splitlines() if line.startswith("n")} == {f"{HOST}:{port}"}
    return pid


def authenticate(port):
    assert request(port, "GET", "/healthz")[0] == 200
    assert request(port, "GET", "/api/index")[0] == 401
    assert request(port, "GET", "/api/index", password="incorrect")[0] == 401
    assert request(port, "GET", "/api/index", password=PASSWORD)[0] == 200


def search(port):
    payload = {"search_type": "match", "query": {"term": DOCUMENT["fixture"], "field": "fixture"},
               "from": 0, "max_results": 5, "_source": []}
    code, _, response = request(port, "POST", f"/api/{INDEX}/_search", payload, PASSWORD)
    if code == 200:
        hits = json.loads(response)["hits"]["hits"]
        matches = [hit["_id"] for hit in hits if hit.get("_source", {}).get("fixture") == DOCUMENT["fixture"]]
        if len(matches) == 1:
            return matches[0]
    raise ValueError(f"ZincSearch fixture document is not yet searchable. HTTP {code}.")


def install(step, binary, version, output):
    action = "package-" + version
    identifier = json.dumps("id:" + action)
    step(ENTER + press("tab-versions") + no_sources() + press(action))
    for _ in range(7):
        step(f'const text = () => app.accessibility({identifier})?.label ?? ""\n'
             'const retry = () => text().startsWith("Retry ")\n'
             'try { await app.waitUntil(() => text().startsWith("Uninstall ") || retry(), {timeout:18000}) } catch {}\n'
             'if (retry()) {\n'
             '  try { await app.hover("text:Error"); await app.wait(800) } catch {}\n'
             + capture(output, "en-zincsearch-install-error", settle=False)
             + f'  throw new Error("ZincSearch install failed for {version}: " + app.texts().join(" | "))\n'
             '}\n')
        receipt = binary.parent / ".flyenv-install.json"
        if binary.is_file() and receipt.is_file():
            step(f'await app.waitUntil(() => app.accessibility({identifier})?.label.startsWith("Uninstall "))\n')
            verified = json.loads(receipt.read_text())
            cached = binary.parents[2] / "cache" / f"zincsearch-{version}.tar.gz"
            with cached.open("rb") as archive:
                assert hashlib.file_digest(archive, "sha256").hexdigest() == DIGESTS[version]
            assert verified["executable"]["size"] == binary.stat().st_size
            assert verified["directory"] == [binary.parent.stat().st_dev, binary.parent.stat().st_ino]
            assert verified["url"] == (
                f"https://github.com/zincsearch/zincsearch/releases/download/v{version}/"
                f"zincsearch_{version}_darwin_arm64.tar.gz"
            )
            print(f"Verified published ZincSearch {version} receipt and official SHA-256", flush=True)
            return
    raise TimeoutError(f"ZincSearch {version} package was not installed.")


def save_config(step, config, data, port):
    expected = "\n".join((
        "# ZincSearch AppKit fixture",
        f"ZINC_FIRST_ADMIN_USER={USER}", f"ZINC_FIRST_ADMIN_PASSWORD={PASSWORD}",
        f"ZINC_DATA_PATH={data}", f"ZINC_SERVER_ADDRESS={HOST}", f"ZINC_SERVER_PORT={port}",
        "ZINC_LOG_LEVEL=info", "ZINC_TELEMETRY=false", "ZINC_SENTRY=false", "ZINC_PROFILER=false", "",
    ))
    step(press_configuration() + f'await app.paste("id:{EDITOR}", {{text:" "}})\n'
         'await app.keyboard.press("mod+a")\n'
         f'await app.paste("id:{EDITOR}", {{text:{json.dumps(expected)}}})\n'
         'await app.keyboard.press("mod+s")\n' + contains("Success") + press("message-close"))
    assert config.read_text() == expected
    return expected


def release_workflow(home, env, output, version, archive):
    owner = home / "zincsearch"
    cache = initialize(home)
    if archive:
        subprocess.run(["/bin/cp", "-c", archive, cache / f"zincsearch-{version}.tar.gz"], check=True)
    binary = owner / "packages" / f"zincsearch-{version}" / "zincsearch"
    config = owner / "zincsearch.env"
    data = owner / "data"
    row = "poc-" + version
    control_start, control_stop = "service-start-" + row, "service-stop-" + row
    port = private_port()
    print(f"ZincSearch {version}, {'verified archive cache' if archive else 'cold official archive'}, private HTTP {port}",
          flush=True)
    original_id = None

    for language, locale, theme, width in APPEARANCES:
        appearance(home, locale, theme)
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            shot = lambda name: capture(output, f"{language}-zincsearch-{name}")
            step(f"await app.setViewport({width}, 800)\n")
            if language == "en":
                install(step, binary, version, output)
                step(press_configuration() + shot("config"))
                saved = save_config(step, config, data, port)

            step(ENTER + press("tab-versions") + wait("tab-static") + no_sources() + shot("version-static")
                 + press("tab-service") + enabled(control_start) + table_columns(language)
                 + absent(WEB) + shot("service-stopped"))
            if language == "en":
                step(press("tab-error-log") + wait(LOG) + enabled("log-clear", False)
                     + shot("error-log-missing") + press("tab-service"))
                with socket.socket() as occupant:
                    occupant.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
                    occupant.bind((HOST, port))
                    occupant.listen()
                    step(press(control_start) + contains(f"ZincSearch cannot listen on {HOST}:{port}", 12000)
                         + absent(WEB) + shot("port-error")
                         + press("message-close") + enabled(control_start))
            else:
                assert config.read_text() == saved
                step(press_configuration() + shot("config") + press("tab-service"))

            step(enabled(control_start) + press(control_start)
                 + f'await app.waitUntil(()=>app.shows("id:{WEB}") || app.shows("id:message-error"),{{timeout:22000}})\n'
                 + 'if (app.shows("id:message-error")) throw new Error(app.accessibility("id:message-error").label)\n')
            step(enabled(WEB) + enabled(control_stop)
                 + 'await app.hover("id:tab-service")\n' + shot("service-running")
                 + f'const globe = app.layout("id:{WEB}")\n'
                 + 'const directory = app.layout("id:service-directories")\n'
                 + 'if (Math.abs(globe.width - 36) > 1 || Math.abs(globe.height - 26) > 1 || '
                   'Math.abs(globe.x - directory.x - directory.width - 12) > 2) {\n'
                   '  throw new Error(JSON.stringify({globe, directory}))\n}\n')
            step(f'await app.hover("id:{WEB}")\n'
                 + 'await app.waitUntil(() => app.texts().includes("ZincSearch UI"))\n'
                 + shot("web-tooltip"))
            pid = wait_local("ZincSearch owned listener", lambda: owned_listener(binary, port))
            authenticate(port)
            step(press(WEB))
            assert request(port, "GET", "/")[:2] == (302, "./ui/")
            status, _, page = request(port, "GET", "/ui/")
            assert status == 200 and b"<html" in page.lower()
            print(f"{language} {version}: owned PID {pid}; clicked http://{HOST}:{port}/; HTTP redirected to ./ui/", flush=True)
            if original_id is None:
                assert request(port, "POST", f"/api/{INDEX}/_doc", DOCUMENT, PASSWORD)[0] in (200, 201)
                assert request(port, "POST", f"/api/index/{INDEX}/refresh", password=PASSWORD)[0] == 200
                original_id = wait_local("first ZincSearch search", lambda: search(port))
            else:
                assert wait_local("ZincSearch search after reopening", lambda: search(port)) == original_id

            step(press("tab-logs") + wait(LOG) + enabled("log-clear") + shot("log")
                 + press("tab-error-log") + wait(LOG) + enabled("log-clear") + shot("error-log"))
            if language == "zh":
                package = "package-" + version
                step(press("tab-versions") + press(package) + press("version-delete-force")
                     + wait("version-delete-input")
                     + 'await app.paste("id:version-delete-input", {text:"Force Delete"})\n'
                     + shot("uninstall-running") + press("version-delete-confirm")
                     + f'await app.waitUntil(() => app.accessibility("id:{package}")?.label.startsWith("安装 "))\n'
                     + press("tab-service") + label("暂无数据") + absent(WEB))
                assert not binary.parent.exists() and config.read_text() == saved and any(data.iterdir())
            else:
                step(press("tab-service") + press(control_stop) + enabled(control_start) + absent(WEB))
            wait_stopped([port], [pid])
            for stream in ("out", "error"):
                assert (owner / f"zincsearch-{version}-start-{stream}.log").stat().st_size > 0
        print(f"{language} {version} real managed installation, local auth, search and both log views passed", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--stable-archive", type=Path)
    parser.add_argument("--beta-archive", type=Path)
    parser.add_argument("--online", choices=tuple(DIGESTS),
                        help="Install this one version from the official network in normal Static.")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--empty-only", action="store_true")
    modes.add_argument("--skip-empty", action="store_true")
    args = parser.parse_args()
    if sys.platform != "darwin" or subprocess.check_output(["/usr/bin/uname", "-m"], text=True).strip() != "arm64":
        parser.error("The AppKit probe requires macOS arm64.")
    archives = {"0.4.10": args.stable_archive, "1.0.0-beta3": args.beta_archive}
    if not args.empty_only:
        for version, archive in archives.items():
            if (version == args.online) == bool(archive):
                parser.error(f"Choose one input for {version}: its verified archive or --online {version}.")
            if archive:
                archive = archive.resolve(strict=True)
                with archive.open("rb") as source:
                    assert hashlib.file_digest(source, "sha256").hexdigest() == DIGESTS[version], archive
                archives[version] = archive
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-zincsearch-appkit-") as temp:
        base = Path(temp).resolve()
        env = application_environment(base, base / "fnm", base / "nvm")
        if not args.skip_empty:
            verify_empty(base / "empty", env, output)
        if not args.empty_only:
            for version, archive in archives.items():
                release_shots = output / version
                release_shots.mkdir(exist_ok=True)
                release_workflow(base / version, env, release_shots, version, archive)


if __name__ == "__main__":
    main()
