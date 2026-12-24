"""Exercise isolated real Meilisearch databases in the normal macOS application."""
import argparse
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--meilisearch", nargs=2, type=Path, required=True)
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()
bins = [p.resolve(strict=True) for p in args.meilisearch]
rows = [quote(str(p), safe="") for p in bins]
if args.screenshots_dir:
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)


def shot(filename):
    return "" if not args.screenshots_dir else '\nawait app.screenshot(' + json.dumps(str((args.screenshots_dir/filename).resolve())) + ')'


def pid(port):
    result = subprocess.check_output(["/usr/sbin/lsof", "-a", "-tiTCP:" + str(port), "-sTCP:LISTEN"], text=True)
    return int(result.strip())


def save(contents):
    return ('await app.waitFor("id:meilisearch-config-editor")\n'
            'await app.paste("id:meilisearch-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
            'await app.paste("id:meilisearch-config-editor",{text:' + json.dumps(contents) + '})\n'
            'await app.keyboard.press("mod+s")\nawait app.waitUntil(()=>app.texts().some(v=>v.startsWith("Saved")))\n'
            'await app.press("id:notice-close")\n')


def act(i, start):
    action, terminal = ("start", "stop") if start else ("stop", "start")
    return (f'await app.waitFor("id:service-{action}-{rows[i]}",{{timeout:30000}})\n'
            f'await app.press("id:service-{action}-{rows[i]}")\n'
            f'await app.waitFor("id:service-{terminal}-{rows[i]}",{{timeout:30000}})\n'
            f'await app.waitUntil(()=>app.enabled("id:service-{terminal}-{rows[i]}"),{{timeout:30000}})\n')


enter = ('await app.waitFor("id:nav-meilisearch")\nawait app.press("id:nav-meilisearch")\n'
         'await app.waitFor("id:meilisearch-tabs")\nawait app.press("id:tab-service")\n')

def api(port, path, body=None, key=None):
    client = HTTPConnection("127.0.0.1", port, timeout=4)
    try:
        headers = {"Content-Type": "application/json"}
        if key:
            headers["Authorization"] = "Bearer " + key
        client.request("POST" if body is not None else "GET", path,
                       body=json.dumps(body) if body is not None else None, headers=headers)
        response = client.getresponse()
        return response.status, json.loads(response.read())
    finally:
        client.close()


def index(port, word, key=None):
    status, task = api(port, "/indexes/window/documents?primaryKey=id", [{"id": 1, "name": word}], key)
    assert status == 202
    until = time.monotonic() + 8
    while time.monotonic() < until:
        status, state = api(port, "/tasks/" + str(task["taskUid"]), key=key)
        assert status == 200 and state["status"] != "failed"
        if state["status"] == "succeeded":
            return
        time.sleep(.04)
    raise AssertionError("Indexing did not finish")


def hits(port, word, key=None):
    status, result = api(port, "/indexes/window/search", {"q": word}, key)
    assert status == 200
    return [row["name"] for row in result["hits"]]


with tempfile.TemporaryDirectory(prefix="flyenv-meilisearch-window-") as temp:
    base = Path(temp).resolve()
    home = base/"app"
    home.mkdir()
    show_node_navigation(home)
    visibility = home/"module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update({"meilisearch": True, "node": False})
    visibility.write_text(json.dumps(flags))
    env = application_environment(base, base/"fnm", base/"nvm")
    env["PATH"] = os.pathsep.join([*(str(p.parent) for p in bins), env["PATH"]])
    with socket.socket() as reserved:
        reserved.bind(("127.0.0.1", 0))
        port = reserved.getsockname()[1]
    versions = []
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + f'await app.waitFor("id:select-{rows[0]}")\nawait app.press("id:select-{rows[0]}")\n'
              f'await app.waitUntil(()=>app.accessibility("id:select-{rows[0]}")?.selected===true)\n'
              'await app.press("id:tab-config")\nawait app.waitFor("id:meilisearch-config-editor")')
        config = home/"meilisearch/meilisearch.toml"
        text = config.read_text().replace("localhost:7700", f"127.0.0.1:{port}")
        steps(save(text) + shot("meilisearch-config.png") + '\nawait app.press("id:tab-service")\n' + act(0, True)
              + 'await app.waitFor("id:meilisearch-open-web")\n' + shot("meilisearch-service.png"))
        first_pid = pid(port)
        status, about = api(port, "/version")
        assert status == 200
        versions.append(about["pkgVersion"])
        index(port, "Fjord")
        assert hits(port, "Fjord") == ["Fjord"]
        steps(act(1, True) + 'await app.waitFor("id:meilisearch-open-web")')
        second_pid = pid(port)
        assert first_pid != second_pid
        status, about = api(port, "/version")
        assert status == 200
        versions.append(about["pkgVersion"])
        assert versions[0] != versions[1] and api(port, "/indexes")[1]["results"] == []
        index(port, "Glacier")
        steps('await app.press("id:tab-logs")\nawait app.waitFor("id:meilisearch-log")\n'
              'await app.waitUntil(()=>app.enabled("id:log-find"))\n'
              'await app.press("id:log-find")\nawait app.waitFor("id:log-search")\n'
              + f'await app.paste("id:log-search",{{text:"{port}"}})\n'
              'await app.press("id:log-find-next")\nawait app.press("id:log-tools-close")\n'
              + f'await app.waitUntil(()=>app.texts().join("").includes("{port}"))'
              + shot("meilisearch-log.png"))
        steps('await app.press("id:tab-service")\n' + act(1,False))
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + f'await app.waitFor("id:select-{rows[1]}")\n'
              f'await app.waitUntil(()=>app.accessibility("id:select-{rows[1]}")?.selected===true)\n' + act(1,True))
        assert hits(port, "Glacier") == ["Glacier"]
        steps(act(0,True))
        assert hits(port, "Fjord") == ["Fjord"]
        steps(act(0,False))
    with socket.socket() as check:
        assert check.connect_ex(("127.0.0.1",port)) != 0
    print(f"Meilisearch {versions}, private loopback port {port}, distinct PIDs {first_pid} and {second_pid}, both indexes survived restart.")
