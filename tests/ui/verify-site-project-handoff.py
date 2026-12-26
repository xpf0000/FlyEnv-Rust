"""Resume a Composer success in the shared Site picker on the Tomcat tab, offline."""
import argparse
import json
import os
from pathlib import Path
import socket
import tempfile

from native_window import live_window
from site_window import prepare, press, wait


def field(key, value):
    return wait(key) + f'await app.clear("id:{key}")\nawait app.paste("id:{key}",{{text:{json.dumps(str(value))}}})\n'


def run(base, out, distribution):
    home = base / "app"
    env = prepare(home, base)
    env.update(PHPRC="/dev/null", PHP_INI_SCAN_DIR="", COMPOSER_DISABLE_NETWORK="1")
    if distribution:
        binary = (distribution / "bin/catalina.sh").resolve(strict=True)
        env["PATH"] = str(binary.parent) + os.pathsep + env["PATH"]
        owner = home / "tomcat"
        owner.mkdir()
        (owner / "initialized").touch()
        (owner / "preferences.json").write_text(json.dumps(dict(selected=str(binary), dirs=[], notes={})))
    project = base / "Fixture Project"
    public = project / "public"
    public.mkdir(parents=True)
    stored = home / "hosts/host.json"
    selected = home / "hosts/site-project.json"
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    def shot(name):
        return f'await app.wait(520)\nawait app.screenshot({json.dumps(str(out / (name + ".png")))})\n'
    receipt = (press("done") + wait("site-new-project") + 'await app.waitFor("text:Create Host")\n'
               + press("php-create-confirm") + 'await app.waitUntil(()=>!app.count("id:site-new-project"))\n')
    editor = (wait("site-root") + wait("site-rewrite")
              + 'expect(app.count("id:site-root")).toBe(1)\n'
              + f'expect(app.value("id:site-root")).toBe({json.dumps(str(public))})\n'
              + 'expect(app.value("id:site-rewrite").includes("$is_args$query_string")).toBe(true)\n')
    returned = ('await app.waitUntil(()=>!app.count("id:site-save")&&app.enabled("id:tc-add"))\n'
                + 'expect(app.count("id:site-add")).toBe(0)\n')
    with live_window("tests/ui/PhpCreateHostProbe.tsx", home, env=env, startup_timeout=900,
                     reject_log=("rebuilt PhpCreateHostProbe.tsx", "Rust code changed")) as step:
        step((press("invalidate") if distribution else "") + field("dir", project) + press("sites") + wait("site-add")
             + press("site-project") + press("site-project-tomcat") + wait("tc-add")
             + 'await app.waitUntil(()=>app.enabled("id:tc-add"))\n')
        initial = stored.read_bytes()
        step(receipt + shot("after-create"))
        step(editor + press("site-cancel") + returned)
        assert stored.read_bytes() == initial and json.loads(selected.read_text()) == "tomcat"
        step(receipt + editor + field("site-name", "from-tomcat.test") + field("site-http-port", port)
             + 'let dialogs=0\napp.onDialog(()=>++dialogs===1?"Confirm":"Cancel")\n'
             + press("site-save") + returned + shot("after-save"))
        row, = json.loads(stored.read_text())
        assert row["name"] == "from-tomcat.test" and row["port"]["nginx"] == port
        assert row["root"] == str(public) and "$is_args$query_string" in row["nginx"]["rewrite"]
        assert json.loads(selected.read_text()) == "tomcat"
        expected = [row]
        if distribution:
            folder = base / "web apps"
            (folder / "ROOT").mkdir(parents=True)
            with socket.socket() as sock:
                sock.bind(("127.0.0.1", 0))
                second = sock.getsockname()[1]
            step(press("tc-add") + field("tc-domain", "immediate.test") + field("tc-root", folder)
                 + field("tc-http", second) + press("tc-save") + shot("after-tomcat")
                 + 'await app.waitUntil(()=>!app.count("id:tc-save") && app.enabled("id:site-project"))\n')
            expected = json.loads(stored.read_text())
            assert row in expected and len(expected) == 2
            added, = [s for s in expected if s["name"] == "immediate.test"]
            assert added["type"] == "tomcat" and added["port"]["tomcat"] == second
            print("PASS immediately following Tomcat save after invalidation during Web handoff")
        step(press("site-project") + press("site-project-php") + wait("site-menu-" + str(row["id"]))
             + 'expect(app.count("text:from-tomcat.test")).toBe(1)\n')
        step(receipt + editor + press("site-cancel") + 'await app.waitUntil(()=>app.enabled("id:site-add"))\n')
        assert json.loads(stored.read_text()) == expected
        assert (home / "app.hosts.txt").read_text() == "\n".join(
            f"{ip}     {s['name']}" for s in expected for ip in ("127.0.0.1", "::1"))
    print("PASS PHP receipt on Tomcat and Web, one editor, root + rewrite, cancel, Rust save, original tab and released toolbar")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--distribution", type=Path, help="Test an immediate Tomcat save against this installation")
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-site-handoff-") as folder:
        run(Path(folder).resolve(), args.screenshots_dir.resolve(), args.distribution)
