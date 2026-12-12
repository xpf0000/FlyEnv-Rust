"""Drive the macOS Qdrant pages with two isolated prebuilt servers and an official dashboard ZIP."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--releases", type=Path, required=True, help="Contains 1.17.1/qdrant and 1.18.3/qdrant")
parser.add_argument("--dashboard", type=Path, required=True)
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--service-only", action="store_true")
parser.add_argument("--archive", type=Path, help="Official Qdrant 1.18.3 arm64 tarball")
args = parser.parse_args()
shots = args.screenshots_dir.resolve()
fixtures = shots / "fixtures"
fixtures.mkdir(parents=True, exist_ok=True)


def shot(name):
    return f'await app.screenshot({json.dumps(str(shots / ("qdrant-" + name + ".png")))})\n'


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:35000}})\n'


def press(name):
    return wait(name) + f'await app.press("id:{name}")\n'


def action(label):
    return ('await app.waitUntil(()=>app.count("id:package-1.18.3")>0 && app.enabled("id:package-1.18.3") && '
            f'app.accessibility("id:package-1.18.3")?.label==="{label} Qdrant-1.18.3",{{timeout:80000}})\n')


def fetch(path, method="GET", data=None):
    cmd = ["/usr/bin/curl", "-q", "-fsS", "--noproxy", "*", "--max-time", "5", "-X", method]
    if data is not None:
        cmd.extend(["-H", "Content-Type: application/json", "-d", json.dumps(data)])
    return subprocess.check_output([*cmd, f"http://127.0.0.1:{http}{path}"])


def vector(version, create):
    route = "/collections/private"
    number = int(version.split(".")[1])
    if create:
        assert json.loads(fetch(route, "PUT", {"vectors": {"size": 2, "distance": "Dot"}}))["result"]
        result = fetch(route + "/points?wait=true", "PUT", {"points": [{"id": number, "vector": [0.1, 0.2]}]})
        assert json.loads(result)["result"]["status"] == "completed"
    result = fetch(route + "/points/query", "POST", {"query": [0.1, 0.2]})
    assert [p["id"] for p in json.loads(result)["result"]["points"]] == [number]


with tempfile.TemporaryDirectory(prefix="qdrant-window-", dir="/tmp") as tmp:
    base = Path(tmp).resolve()
    home = base / "app"
    home.mkdir()
    env = application_environment(base, base / "fnm", base / "nvm")
    show_node_navigation(home)
    visible = home / "module-visibility.json"
    prefs = json.loads(visible.read_text())
    prefs["showItem"].update(qdrant=True, node=False, rnacos=False, etcd=False, consul=False)
    visible.write_text(json.dumps(prefs))
    owner = home / "qdrant"
    (owner / "cache").mkdir(parents=True)
    (owner / "initialized").touch()
    shutil.copyfile(args.dashboard, owner / "cache/qdrant-web-ui-v0.2.13.zip")
    versions = ["1.18.3", "1.17.1"]
    dirs = [base / "versions" / v for v in versions]
    preference = owner / "preferences.json"
    preference.write_text(json.dumps({"dirs": list(map(str, dirs)), "selected": "", "notes": {}}))
    with socket.socket() as a, socket.socket() as b:
        a.bind(("127.0.0.1", 0))
        b.bind(("127.0.0.1", 0))
        http, grpc = a.getsockname()[1], b.getsockname()[1]
    template = (root / "crates/modules/qdrant/src/template.yaml").read_text()
    config = (template.replace("host: 0.0.0.0", "host: 127.0.0.1")
              .replace("http_port: 6333", f"http_port: {http}")
              .replace("grpc_port: 6334", f"grpc_port: {grpc}")
              .replace("telemetry_disabled: false", "telemetry_disabled: true"))
    assert "host: 127.0.0.1" in config and "telemetry_disabled: true" in config
    rows = []
    for version, directory in zip(versions, dirs):
        directory.mkdir(parents=True)
        binary = directory / "qdrant"
        shutil.copy2(args.releases / version / "qdrant", binary)
        rows.append({"version": version, "path": str(directory), "bin": str(binary), "enable": True})
    (fixtures / "qdrant-profiles.json").write_text(json.dumps({"rows": rows, "baseDir": str(home), "path": [],
                                                              "selected": 0, "staticInstalled": []}))
    first = dirs[0] / "config/config.yaml"
    pid_file = owner / "qdrant.pid"
    for reopen in (False, True):
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
            order = [1, 0] if reopen else [0, 1]
            steps(press("nav-qdrant") + press("tab-service") + wait("select-" + quote(rows[order[0]]["bin"], safe="")))
            assert json.loads(preference.read_text())["selected"] == rows[order[0]]["bin"]
            if not reopen:
                steps(shot("stopped") + press("tab-config") + wait("qdrant-config-editor")
                      + 'await app.waitUntil(()=>app.texts().join("").includes("No config file found"))\n'
                      + 'expect(app.enabled("id:config-save")).toBe(false)\n'
                      + 'expect(app.enabled("id:config-documentation")).toBe(true)\n' + shot("missing"))
                assert not first.parent.exists()
                for directory in dirs:
                    (directory / "config").mkdir()
                    (directory / "config/config.yaml").write_text(config)
                steps(press("tab-service") + press("tab-config") + wait("qdrant-config-editor")
                      + 'await app.waitUntil(()=>app.enabled("id:config-save"))\n'
                      + 'await app.paste("id:qdrant-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                      + 'await app.paste("id:qdrant-config-editor",{text:' + json.dumps("# saved in the native window\n" + config)
                      + '})\nawait app.keyboard.press("mod+s")\nawait app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")))\n'
                      + press("notice-close") + press("tab-service"))
                assert first.read_text() == "# saved in the native window\n" + config
            for i in order:
                suffix = quote(rows[i]["bin"], safe="")
                start, stop = "service-start-" + suffix, "service-stop-" + suffix
                steps(press(start) + wait(stop) + wait("qdrant-web"))
                assert json.loads(preference.read_text())["selected"] == rows[i]["bin"]
                assert fetch("/readyz").strip() == b"all shards are ready"
                assert fetch("/dashboard/") == (dirs[i] / "static/index.html").read_bytes()
                with socket.create_connection(("127.0.0.1", grpc), timeout=2):
                    pass
                default = dirs[i] / "config/config.default.yaml"
                assert default.read_text() == template
                vector(versions[i], not reopen)
                print("Qdrant", versions[i], "PID", pid_file.read_text().strip(), "ports", http, grpc,
                      "reopen", reopen, "dashboard and vector verified", flush=True)
                if not reopen and i == 0:
                    steps(shot("running") + press("tab-config") + wait("qdrant-config-editor") + shot("config")
                          + press("tab-out") + wait("qdrant-out-log") + shot("out")
                          + press("tab-error") + wait("qdrant-error-log") + shot("error") + press("tab-service"))
                    for file in [first, default, *(owner / f"qdrant-{versions[i]}-start-{stream}.log"
                                                    for stream in ("out", "error"))]:
                        shutil.copyfile(file, fixtures / file.name)
                    if not args.service_only:
                        steps(press("tab-versions") + wait("package-1.18.3")
                              + 'expect(app.count("id:tab-brew")).toBe(0)\nexpect(app.count("id:tab-port")).toBe(0)\n'
                              + shot("static") + press("tab-service"))
            steps(press(stop) + wait(start) + 'await app.waitUntil(()=>app.count("id:qdrant-web")===0)\n')
            assert not pid_file.exists()
            for port in [http, grpc]:
                with socket.socket() as probe:
                    assert probe.connect_ex(("127.0.0.1", port)) != 0
            assert (dirs[1] / "config/config.yaml").read_text() == config
            if reopen and args.archive:
                cache = owner / "cache/qdrant-1.18.3.tar.gz"
                installed = owner / "packages/qdrant-1.18.3"
                steps(press("tab-versions") + action("Install") + press("copy-package-1.18.3"))
                url = subprocess.check_output(["/usr/bin/pbpaste"], text=True)
                assert url == "https://github.com/qdrant/qdrant/releases/download/v1.18.3/qdrant-aarch64-apple-darwin.tar.gz"
                shutil.copyfile(args.archive, cache)
                steps(press("package-1.18.3") + action("Uninstall") + shot("installed"))
                assert (installed / "static/index.html").read_bytes() == (dirs[0] / "static/index.html").read_bytes()
                assert not (installed / "config").exists()
                assert "1.18.3" in subprocess.check_output([installed / "qdrant", "--version"], cwd=base, text=True)
                steps(press("tab-service") + wait("select-poc-1.18.3") + wait("select-" + suffix)
                      + press("tab-versions") + action("Uninstall") + press("package-1.18.3")
                      + press("version-delete-force") + wait("version-delete-input")
                      + 'await app.paste("id:version-delete-input",{text:"Force Delete "})\n'
                      + 'expect(app.enabled("id:version-delete-confirm")).toBe(false)\n'
                      + press("version-delete-back") + press("version-delete-cancel"))
                assert installed.is_dir()
                steps(press("package-1.18.3") + press("version-delete-force") + wait("version-delete-input")
                      + 'expect(app.value("id:version-delete-input")).toBe("")\n'
                      + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
                      + shot("confirmed") + press("version-delete-confirm") + action("Install"))
                assert not installed.exists()
                assert json.loads(preference.read_text())["selected"] == rows[0]["bin"]
                assert hashlib.sha256(cache.read_bytes()).digest() == hashlib.sha256(args.archive.read_bytes()).digest()
                assert all((d / "storage/raft_state.json").is_file() for d in dirs)
                print("Qdrant official cached server and Web UI installed, both external stores retained after removal")
    print("Qdrant native saved YAML, two independent vector stores, switch and reopen passed")
