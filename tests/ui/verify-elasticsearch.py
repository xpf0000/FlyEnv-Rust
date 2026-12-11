"""Verify two real Elasticsearch development profiles through the macOS application."""
import argparse
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--elasticsearch", nargs=2, required=True, type=Path)
parser.add_argument("--screenshots-dir", type=Path)
parser.add_argument("--original-fixtures", type=Path)
args = parser.parse_args()
bins = [p.resolve(strict=True) for p in args.elasticsearch]
rows = [quote(str(p), safe="") for p in bins]
if args.screenshots_dir:
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)


def wait(item):
    return f'await app.waitFor("id:{item}",{{timeout:85000}})\n'


def press(item):
    return wait(item) + f'await app.press("id:{item}")\n'


def shot(name):
    if not args.screenshots_dir:
        return ""
    path = args.screenshots_dir.resolve() / f"elasticsearch-{name}.png"
    return f'await app.screenshot({json.dumps(str(path))})\n'


def select(i):
    item = "select-" + rows[i]
    return press(item) + f'await app.waitUntil(()=>app.accessibility("id:{item}")?.selected===true)\n'


def act(i, start=True):
    verb, terminal = ("start", "stop") if start else ("stop", "start")
    return (press(f"service-{verb}-{rows[i]}") + wait(f"service-{terminal}-{rows[i]}")
            + f'await app.waitUntil(()=>app.enabled("id:service-{terminal}-{rows[i]}"),{{timeout:85000}})\n')


def save(text):
    code = "elasticsearch-config-0"
    return (wait(code) + f'await app.paste("id:{code}",{{text:" "}})\nawait app.keyboard.press("mod+a")\n'
            + f'await app.paste("id:{code}",{{text:{json.dumps(text)}}})\nawait app.keyboard.press("mod+s")\n'
            + 'await app.waitUntil(()=>app.texts().some(t=>t.startsWith("Saved")))\n' + press("notice-close"))


def request(port, path, doc=None):
    conn = HTTPConnection("127.0.0.1", port, timeout=12)
    try:
        conn.request("GET" if doc is None else "PUT", path, json.dumps(doc) if doc is not None else None,
                     {"Content-Type": "application/json"})
        resp = conn.getresponse()
        return resp.status, json.loads(resp.read())
    finally:
        conn.close()


def owner(port):
    result = subprocess.check_output(["/usr/sbin/lsof", "-a", f"-tiTCP:{port}", "-sTCP:LISTEN"], text=True)
    return int(result.strip())


with tempfile.TemporaryDirectory(prefix="flyenv-elasticsearch-window-") as fixture:
    base = Path(fixture).resolve()
    home = base / "application"
    home.mkdir()
    show_node_navigation(home)
    settings = home / "module-visibility.json"
    visibility = json.loads(settings.read_text())
    visibility["showItem"].update({"node": False, "elasticsearch": True, "rabbitmq": False, "meilisearch": False})
    settings.write_text(json.dumps(visibility))
    env = application_environment(base, base/"fnm", base/"nvm")
    env["PATH"] = os.pathsep.join([*(str(p.parent) for p in bins), env["PATH"]])
    reserved = [socket.socket() for _ in range(4)]
    for sock in reserved:
        sock.bind(("127.0.0.1", 0))
    ports = [sock.getsockname()[1] for sock in reserved]
    for sock in reserved:
        sock.close()
    enter = press("nav-elasticsearch") + wait("elasticsearch-tabs") + press("tab-service")
    versions, pids = [], []
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter)
        for i in range(2):
            steps(select(i) + wait("elasticsearch-enable") + 'app.onDialog(()=>"Cancel")\n'
                  + press("elasticsearch-enable") + wait("elasticsearch-enable"))
            assert len(list(home.glob("elasticsearch/profiles/*/development.json"))) == i
            steps('app.onDialog(()=>"Confirm")\n' + press("elasticsearch-enable") + wait("elasticsearch-profile")
                  + press("tab-config-0") + wait("elasticsearch-config-0"))
            [profile] = [f.parent for f in home.glob("elasticsearch/profiles/*/development.json")
                         if json.loads(f.read_text())["bin"] == str(bins[i])]
            text = (profile / "config/elasticsearch.yml").read_text()
            text = text.replace("http.port: 9200", f"http.port: {ports[2*i]}").replace(
                "transport.port: 9300", f"transport.port: {ports[2*i+1]}")
            text += ("\ncluster.routing.allocation.disk.watermark.low: 256mb\n"
                     "cluster.routing.allocation.disk.watermark.high: 192mb\n"
                     "cluster.routing.allocation.disk.watermark.flood_stage: 128mb\n")
            steps(save(text) + (shot("config") if i == 0 else "")
                  + press("tab-config-1") + wait("elasticsearch-config-1")
                  + press("tab-config-2") + wait("elasticsearch-config-2") + press("tab-service"))
            steps(act(i) + 'const profileBox = app.layout("id:elasticsearch-profile")\n'
                  'expect(!!profileBox && !profileBox.clipped && profileBox.x + profileBox.width <= 1188).toBe(true)\n'
                  + shot("running-" + str(i + 1)))
            http, transport = ports[2*i:2*i+2]
            status, info = request(http, "/")
            assert status == 200
            version = info["version"]["number"]
            versions.append(version)
            status, info = request(http, "/_nodes/_local/process?filter_path=nodes.*.process.id")
            node_pid = next(iter(info["nodes"].values()))["process"]["id"]
            assert status == 200 and node_pid == owner(http) == owner(transport)
            pids.append(node_pid)
            if args.original_fixtures:
                args.original_fixtures.mkdir(parents=True, exist_ok=True)
                for name in ("elasticsearch.yml", "jvm.options", "log4j2.properties"):
                    (args.original_fixtures / f"{i}-{name}").write_bytes((profile / "config" / name).read_bytes())
                (args.original_fixtures / f"{i}-elasticsearch.log").write_bytes((profile / "logs/elasticsearch.log").read_bytes())
            assert request(http, "/window/_doc/1")[0] == 404
            assert request(http, "/window/_doc/1?refresh=true", {"version": version})[0] == 201
            steps(press("tab-logs") + wait("elasticsearch-log")
                  + 'await app.waitUntil(()=>app.enabled("id:log-tools"))\n' + (shot("log") if i == 1 else "")
                  + press("tab-service"))
        assert versions[0] != versions[1] and pids[0] != pids[1]
        steps(act(1, False))
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + wait("select-" + rows[1])
              + f'await app.waitUntil(()=>app.accessibility("id:select-{rows[1]}")?.selected===true)\n')
        for i in [1, 0]:
            steps(act(i))
            assert request(ports[2*i], "/window/_doc/1")[1]["_source"]["version"] == versions[i]
        steps(act(0, False))
    for port in ports:
        with socket.socket() as sock:
            assert sock.connect_ex(("127.0.0.1",port)) != 0
    if args.original_fixtures:
        records = [{"bin": str(p), "path": str(p.parent.parent), "version": version, "inEnvironment": False,
                    "running": False, "enable": True, "pid": pid} for p, version, pid in zip(bins, versions, pids)]
        (args.original_fixtures / "rows.json").write_text(json.dumps(records))
    print(f"Verified Elasticsearch {versions}, server JVMs {pids}, both persistent indexes, both listeners released.")
