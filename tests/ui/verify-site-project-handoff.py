"""Resume a Composer success in the shared Site picker on the Tomcat tab, offline."""
import argparse
import json
from pathlib import Path
import socket
import tempfile

from native_window import live_window
from site_window import prepare, press, wait


def field(key, value):
    return wait(key) + f'await app.clear("id:{key}")\nawait app.paste("id:{key}",{{text:{json.dumps(str(value))}}})\n'


def run(base, out):
    home = base / "app"
    env = prepare(home, base)
    env.update(PHPRC="/dev/null", PHP_INI_SCAN_DIR="", COMPOSER_DISABLE_NETWORK="1")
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
              + 'expect(app.texts().some(s=>s.includes("$is_args$query_string"))).toBe(true)\n')
    returned = ('await app.waitUntil(()=>!app.count("id:site-save")&&app.enabled("id:tc-add"))\n'
                + 'expect(app.count("id:site-add")).toBe(0)\n')
    with live_window("tests/ui/PhpCreateHostProbe.tsx", home, env=env, startup_timeout=900,
                     reject_log=("rebuilt PhpCreateHostProbe.tsx", "Rust code changed")) as step:
        step(field("dir", project) + press("sites") + wait("site-add")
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
        step(press("site-project") + press("site-project-php") + wait("site-menu-" + str(row["id"]))
             + 'expect(app.count("text:from-tomcat.test")).toBe(1)\n')
        step(receipt + editor + press("site-cancel") + 'await app.waitUntil(()=>app.enabled("id:site-add"))\n')
        assert json.loads(stored.read_text()) == [row]
        assert (home / "app.hosts.txt").read_text() == "127.0.0.1     from-tomcat.test\n::1     from-tomcat.test"
    print("PASS PHP receipt on Tomcat and Web, one editor, root + rewrite, cancel, Rust save, original tab and released toolbar")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-site-handoff-") as folder:
        run(Path(folder).resolve(), args.screenshots_dir.resolve())
