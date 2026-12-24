"""Start the installed Memcached from its normal AppKit window and exercise its ASCII protocol."""
import argparse
import json
from pathlib import Path
import socket
import tempfile
import shutil
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--bin", type=Path, required=True)
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()
bin = args.bin.resolve(strict=True)
key = quote(str(bin), safe="")
if args.screenshots_dir:
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)


def query(port, cmd):
    with socket.create_connection(("127.0.0.1", port), timeout=2) as conn:
        conn.sendall(cmd + b"quit\r\n")
        with conn.makefile("rb") as stream:
            return stream.read()


def shot(name):
    if not args.screenshots_dir:
        return ""
    path = (args.screenshots_dir / f"memcached-{name}.png").resolve()
    return f'\nawait app.screenshot({json.dumps(str(path))})\n'


with tempfile.TemporaryDirectory(prefix="flyenv-memcached-window-") as temp:
    root = Path(temp).resolve()
    home = root / "app"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"]["memcached"] = True
    settings["showItem"]["node"] = False
    visibility.write_text(json.dumps(settings))
    env = application_environment(root, root / "fnm", root / "nvm")
    with socket.socket() as reservation:
        reservation.bind(("127.0.0.1", 0))
        port = reservation.getsockname()[1]
    enter = 'await app.waitFor("id:nav-memcached")\nawait app.press("id:nav-memcached")\nawait app.waitFor("id:memcached-tabs")\n'
    config = 'await app.press("id:tab-config")\nawait app.waitFor("id:memcached-config-editor")\n'
    select = f'id:select-{key}'
    start = f'id:service-start-{key}'
    stop = f'id:service-stop-{key}'
    with live_window("App.tsx", home, env=env) as steps:
        steps(enter + f'await app.waitFor("{select}")\nawait app.press("{select}")\n'
              + f'await app.waitUntil(()=>app.accessibility("{select}")?.selected===true)\n' + config)
        doc, = (home / "memcached").glob("options-*.conf")
        contents = doc.read_text().replace("-p 11211", f"-p {port}")
        steps('await app.paste("id:memcached-config-editor",{text:" "})\n'
              'await app.keyboard.press("mod+a")\n'
              f'await app.paste("id:memcached-config-editor",{{text:{json.dumps(contents)}}})\n'
              'await app.keyboard.press("mod+s")\n'
              'await app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")))\n'
              'await app.press("id:notice-close")\n'
              'await app.press("id:config-check")\n'
              'await app.waitUntil(()=>app.texts().some(s=>s.includes("Configuration check passed")))\n'
              'await app.press("id:notice-close")' + shot("options"))
        assert doc.read_text() == contents
        steps(f'await app.press("id:tab-service")\nawait app.press("{start}")\nawait app.waitFor("{stop}",{{timeout:12000}})'
              + shot("service"))
        if args.screenshots_dir:
            version = query(port,b"version\r\n").decode().strip().split()[1]
            executable=shutil.which("memcached",path=env["PATH"])
            in_path=bool(executable and Path(executable).resolve()==bin)
            row = {"inPath":in_path,"version":version,"bin":str(bin),"path":str(bin.parent.parent),"typeFlag":"memcached","enable":True,"run":True,"running":False}
            (args.screenshots_dir / "memcached-row.json").write_text(json.dumps(row)+"\n")
        assert query(port, b"set appkit-proof 0 0 4\r\n2026\r\nget appkit-proof\r\n") == (
            b"STORED\r\nVALUE appkit-proof 0 4\r\n2026\r\nEND\r\n")
        steps('await app.press("id:tab-error-log")\nawait app.waitFor("id:memcached-error-log")\n'
              'await app.press("id:log-find")\nawait app.waitFor("id:log-search")\n'
              'await app.paste("id:log-search",{text:"get appkit-proof"})\n'
              'await app.press("id:log-find-next")\nawait app.press("id:log-tools-close")\n'
              'await app.waitUntil(()=>app.texts().some(s=>s.includes("get appkit-proof")))' + shot("diagnostic") +
              '\nawait app.press("id:tab-output")\nawait app.waitFor("id:memcached-output-log")\n'
              f'await app.press("id:tab-service")\nawait app.press("{stop}")\nawait app.waitFor("{start}")')
    with live_window("App.tsx", home, env=env) as steps:
        steps(enter + f'await app.waitUntil(()=>app.accessibility("{select}")?.selected===true)\n'
              + f'await app.press("{start}")\nawait app.waitFor("{stop}",{{timeout:12000}})')
        assert query(port, b"get appkit-proof\r\n") == b"END\r\n"
        steps(f'await app.press("{stop}")\nawait app.waitFor("{start}")')
    with socket.socket() as conn:
        assert conn.connect_ex(("127.0.0.1", port)) != 0
    print("Memcached normal AppKit selection, options, real set/get, both journals, stop and cold reopen passed")
