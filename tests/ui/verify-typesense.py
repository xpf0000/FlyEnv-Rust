"""Drive the normal Typesense native module using two already installed engines and private indexes."""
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


def api(port, path, key=None, data=None):
    http = HTTPConnection("127.0.0.1", port, timeout=5)
    try:
        headers = {"Content-Type": "application/json"}
        if key:
            headers["X-TYPESENSE-API-KEY"] = key
        http.request("POST" if data is not None else "GET", path, json.dumps(data) if data is not None else None, headers)
        res = http.getresponse()
        return res.status, json.loads(res.read())
    finally:
        http.close()


def owner(port):
    out = subprocess.run(["/usr/sbin/lsof", "-nP", "-tiTCP:" + str(port), "-sTCP:LISTEN"], capture_output=True, text=True)
    return int(out.stdout.strip()) if out.returncode == 0 else None


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--server", nargs=2, type=Path, required=True)
    cli.add_argument("--screenshots-dir", type=Path)
    args = cli.parse_args()
    bins = [p.resolve(strict=True) for p in args.server]
    if args.screenshots_dir:
        args.screenshots_dir.mkdir(parents=True, exist_ok=True)

    def shot(name):
        return "" if not args.screenshots_dir else "await app.screenshot(" + json.dumps(str((args.screenshots_dir/name).resolve())) + ")\n"

    with tempfile.TemporaryDirectory(prefix="flyenv-typesense-ui-") as tmp:
        base = Path(tmp).resolve()
        home = base / "app"
        home.mkdir()
        show_node_navigation(home)
        visibility = home / "module-visibility.json"
        flags = json.loads(visibility.read_text())
        flags["showItem"].update({"typesense": True, "node": False})
        visibility.write_text(json.dumps(flags))
        env = application_environment(base, base / "fnm", base / "nvm")
        env["PATH"] = os.pathsep.join([*(str(p.parent) for p in bins), env["PATH"]])
        with socket.socket() as a, socket.socket() as b:
            a.bind(("127.0.0.1", 0))
            b.bind(("127.0.0.1", 0))
            port, peer = a.getsockname()[1], b.getsockname()[1]
        settings = home / "typesense/typesense-server.ini"
        search = "/collections/proof/documents/search?q=narwhal&query_by=title"
        records = []
        for index, bin in enumerate(bins):
            row = quote(str(bin), safe="")
            select = f'id:select-{row}'

            def action(name, resulting):
                return (f'await app.waitFor("id:service-{name}-{row}",{{timeout:45000}})\n'
                        f'await app.press("id:service-{name}-{row}")\n'
                        f'await app.waitFor("id:service-{resulting}-{row}",{{timeout:45000}})\n'
                        f'await app.waitUntil(()=>app.enabled("id:service-{resulting}-{row}"),{{timeout:45000}})\n')

            with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
                steps('await app.waitFor("id:nav-typesense")\nawait app.press("id:nav-typesense")\n'
                      'await app.waitFor("id:typesense-tabs")\nawait app.press("id:tab-service")\n'
                      f'await app.waitFor("{select}",{{timeout:45000}})\nawait app.press("{select}")\n'
                      f'await app.waitUntil(()=>app.accessibility("{select}")?.selected===true)\n'
                      'await app.press("id:tab-config")\nawait app.waitFor("id:typesense-config-editor")')
                key = next(l.partition("=")[2].strip() for l in settings.read_text().splitlines() if l.startswith("api-key"))
                config = (f"[server]\napi-key = <stored-api-key>\ndata-dir = index {index}\napi-port = {port}\n"
                          f"peering-port = {peer}\nthread-pool-size = 2\nenable-access-logging = true\n")
                steps('await app.paste("id:typesense-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                      'await app.paste("id:typesense-config-editor",{text:' + json.dumps(config) + '})\n'
                      'await app.keyboard.press("mod+s")\nawait app.waitUntil(()=>app.texts().some(v=>v.startsWith("Saved")))\n'
                      'await app.press("id:notice-close")\n' + (shot("typesense-config.png") if index == 0 else "") +
                      'await app.press("id:tab-service")\n' + action("start", "stop") +
                      (shot("typesense-service.png") if index == 0 else ""))
                assert api(port, "/collections")[0] == 401
                first = owner(port)
                assert first and first == owner(peer)
                version = api(port, "/debug", key)[1]["version"]
                assert api(port, "/collections", key, {"name": "proof", "fields": [{"name": "title", "type": "string"}]})[0] == 201
                assert api(port, "/collections/proof/documents", key, {"id": "one", "title": "narwhal " + version})[0] == 201
                steps('await app.press("id:tab-server")\nawait app.waitFor("id:typesense-server-log")\n'
                      + (shot("typesense-server-log.png") if index == 0 else "") +
                      'await app.press("id:tab-access")\nawait app.waitFor("id:typesense-access-log")\n'
                      'await app.press("id:tab-service")\n' + action("stop", "start") + action("start", "stop"))
                second = owner(port)
                assert second and second != first and second == owner(peer)
                assert api(port, search, key)[1]["hits"][0]["document"]["title"] == "narwhal " + version
                steps(action("stop", "start"))
                records.append((version, first, second))
            assert not owner(port) and not owner(peer)
        assert len({r[0] for r in records}) == 2
        print(f"Typesense private API {port} / peer {peer}; release and owned PIDs {records}; indexed document persisted, both ports released.")


if __name__ == "__main__":
    main()
