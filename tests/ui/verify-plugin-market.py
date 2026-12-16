"""Exercise the production Settings > Plugins UI with inert, isolated macOS fixtures."""
import argparse
from contextlib import contextmanager
from hashlib import sha256
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import secrets
import sys
import tempfile
from threading import Thread

ROOT = Path(__file__).resolve().parents[2]
if not (ROOT / "tests/ui/native_window.py").is_file():
    ROOT = Path.cwd()
sys.path.insert(0, str(ROOT / "tests/ui"))
from native_window import live_window
from node_window import application_environment, show_node_navigation

FIXTURES = json.loads((ROOT / "tests/parity/plugin-market/fixtures.json").read_text())
APPEARANCES = (("en", "en", "light", 1200), ("zh", "zh-CN", "dark", 900))


@contextmanager
def registry():
    # No package payloads or files are served. Any artifact request is a failure.
    hits = []
    catalogs = {}

    class Registry(BaseHTTPRequestHandler):
        def do_GET(self):
            hits.append(self.path)
            if self.path not in catalogs:
                self.send_error(404)
                return
            content = json.dumps({"plugins": catalogs[self.path]}).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(content)))
            self.end_headers()
            self.wfile.write(content)

        def log_message(self, *args):
            pass

    with ThreadingHTTPServer(("127.0.0.1", 0), Registry) as server:
        origin = f"http://127.0.0.1:{server.server_port}"
        for name in ("official", "thirdParty"):
            entries = []
            for row in FIXTURES[name]:
                entry = {key: value for key, value in row.items() if key not in ("installed", "enabled", "compatible")}
                entry.update(platforms=["macOS"], artifact={
                    "url": f"{origin}/forbidden/{row['id']}.zip", "sha256": "a" * 64,
                })
                entries.append(entry)
            catalogs[f"/{name}.json"] = entries
        worker = Thread(target=server.serve_forever, daemon=True)
        worker.start()
        try:
            yield origin, hits, catalogs
        finally:
            server.shutdown()
            worker.join()


def setup(base, locale, theme):
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    (home / "settings.json").write_text(json.dumps({
        "locale": locale, "theme": theme, "accent": "#409eff",
        "editorConfig": {"theme": "vs-dark", "fontSize": 16, "lineHeight": 2},
    }))
    secret = secrets.token_hex(32)
    (home / ".plugin-install-secret").write_text(secret)
    (home / ".plugin-install-secret").chmod(0o600)
    installed = {}
    for row in FIXTURES["official"]:
        if not row.get("installed"):
            continue
        key, version = row["id"], row["installed"]
        package = home / "plugins" / key / version
        package.mkdir(parents=True)
        # The entry is an empty regular file, with no executable code.
        (package / "entry.js").touch(mode=0o600)
        raw = json.dumps({
            "apiVersion": row.get("apiVersion", 1), "id": key, "version": version,
            "name": row["name"], "description": row["description"],
            "module": {"typeFlag": key, "platform": ["macOS"]}, "entry": {"fork": "entry.js"},
        }, ensure_ascii=False, separators=(",", ":")).encode()
        (package / "plugin.json").write_bytes(raw)
        token = sha256(f"{secret}:{key}:{version}:".encode() + raw).hexdigest()
        installed[key] = {"activeVersion": version, "installToken": token,
                          "enabled": row["enabled"], "source": "official"}
    assert set(installed) == {"local.clock", "theme.preview"}
    state = home / "plugins.json"
    state.write_text(json.dumps({"version": 2, "plugins": installed, "sources": []}))
    state.chmod(0o600)
    return home


def wait(key):
    return f'await app.waitFor({json.dumps("id:" + key)})\n'


def until(condition):
    return f"await app.waitUntil(() => {condition}, {{timeout:15000}})\n"


def press(key):
    return wait(key) + f'await app.press({json.dumps("id:" + key)})\n'


def text(label):
    return until(f"app.texts().some(s=>s.includes({json.dumps(label)}))")


def checked(key, value):
    return until(f'app.accessibility("id:plugin-toggle-{key}")?.checked === "{str(value).lower()}"')


def ready(key="plugin-market-refresh"):
    return wait(key) + until(f'app.enabled("id:{key}")')


def answer(label, key, title):
    return (f'app.onDialog(()=>{json.dumps(label)})\n' + press(key)
            + until(f"JSON.stringify(app.dialogs()).includes({json.dumps(title)})"))


def run(base, output, appearance, origin, hits, catalogs):
    language, locale, theme, width = appearance
    english = language == "en"
    home = setup(base, locale, theme)
    env = application_environment(base, base / "fnm", base / "nvm")
    for key in list(env):
        if key.lower() in ("http_proxy", "https_proxy", "all_proxy") or key.startswith("FLYENV_PLUGIN_"):
            del env[key]
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base), ZDOTDIR=str(base),
               NO_PROXY="127.0.0.1,localhost", no_proxy="127.0.0.1,localhost",
               FLYENV_PLUGIN_REGISTRY_URL=origin + "/official.json")
    source = origin + "/thirdParty.json"
    accept, cancel = ("Confirm", "Cancel") if english else ("确定", "取消")
    license_title = "License Required" if english else "需要许可证"
    state = home / "plugins.json"
    snapshot = lambda: json.loads(state.read_text())
    before = snapshot()
    clock = home / "plugins/local.clock/2.0.0"
    preview = home / "plugins/theme.preview/1.2.3"
    keep = (preview / "plugin.json").read_bytes()

    def shot(name):
        if not output:
            return ""
        target = output / f"{language}-{width}-{theme}-plugin-market-{name}.png"
        return 'await app.hover("id:setup-tabs")\nawait app.wait(300)\n' + f'await app.screenshot({json.dumps(str(target))})\n'

    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        entries = catalogs["/official.json"]
        catalogs["/official.json"] = []
        step(f"await app.setViewport({width},800)\n" + press("nav-settings") + press("tab-plugins")
             + ready() + wait("plugin-market-again") + shot("official-empty"))
        assert "/official.json" in hits
        catalogs["/official.json"] = entries
        step(press("plugin-market-again") + ready() + wait("plugin-install-example.notes")
             + text(FIXTURES["official"][0]["description"][language])
             + text("Update" if english else "更新") + text("Reinstall" if english else "重新安装")
             + text("Update FlyEnv" if english else "请升级 FlyEnv")
             + 'expect(app.enabled("id:plugin-install-future.panel")).toBe(false)\n' + shot("locked"))
        # Only an unlicensed attempt is allowed. Confirm navigates to Licenses.
        step(answer(cancel, "plugin-install-example.notes", license_title) + wait("plugin-official-catalog"))
        step(answer("OK" if english else accept, "plugin-install-example.notes", license_title)
             + text("License not activated" if english else "许可证未激活") + shot("license")
             + press("tab-plugins") + ready() + wait("plugin-install-example.notes"))
        assert snapshot() == before and not (home / "plugins/example.notes").exists()
        count = hits.count("/official.json")
        step(press("plugin-market-refresh") + ready() + wait("plugin-install-local.clock"))
        assert hits.count("/official.json") > count
        step(press("tab-installed") + ready("plugin-toggle-local.clock") + checked("local.clock", True)
             + checked("theme.preview", False) + text("v2.0.0") + shot("installed"))
        for enabled in (False, True):
            step(press("plugin-toggle-local.clock") + checked("local.clock", enabled)
                 + ready("plugin-toggle-local.clock") + checked("theme.preview", False)
                 + shot("enabled" if enabled else "disabled"))
            assert snapshot()["plugins"]["local.clock"]["enabled"] is enabled
            assert snapshot()["plugins"]["theme.preview"] == before["plugins"]["theme.preview"]
        prior = state.read_bytes()
        step(answer(cancel, "plugin-uninstall-local.clock", "Local Clock") + ready("plugin-toggle-local.clock"))
        assert state.read_bytes() == prior and (clock / "plugin.json").is_file()
        step(answer(accept, "plugin-uninstall-local.clock", "Local Clock")
             + until('!app.shows("id:plugin-uninstall-local.clock")') + ready("plugin-toggle-theme.preview")
             + shot("removed"))
        assert not clock.exists() and "local.clock" not in snapshot()["plugins"]
        assert (preview / "plugin.json").read_bytes() == keep
        step(press("tab-sources") + ready("plugin-source-add") + shot("sources-empty"))
        for method in ("submit", "button"):
            added = ('await app.submit("id:plugin-source-input")\n' if method == "submit" else press("plugin-source-add"))
            step(f'await app.type("id:plugin-source-input", {json.dumps("  " + source + "  ")})\n'
                 + added + ready("plugin-source-add") + until('app.value("id:plugin-source-input")===""')
                 + wait("plugin-source-remove-" + source) + text("Sample Board") + shot("sources-" + method))
            assert snapshot()["sources"] == [source] and "/thirdParty.json" in hits
            step(press("plugin-source-remove-" + source) + ready("plugin-source-add")
                 + until('!app.shows("id:plugin-source-remove-' + source + '")')
                 + text("No third-party sources added" if english else "尚未添加第三方源"))
            assert snapshot()["sources"] == []
        assert snapshot()["plugins"] == {"theme.preview": before["plugins"]["theme.preview"]}
        assert not (home / "license/offline.json").exists()
    assert set(hits) == {"/official.json", "/thirdParty.json"}, hits
    print(f"{language} {width}x800 {theme}: {len(hits)} loopback registry reads, no package request", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path)
    args = parser.parse_args()
    output = args.screenshots_dir.resolve() if args.screenshots_dir else None
    if output:
        output.mkdir(parents=True, exist_ok=True)
    for appearance in APPEARANCES:
        with tempfile.TemporaryDirectory(prefix="flyenv-market-") as tmp, registry() as mock:
            run(Path(tmp).resolve(), output, appearance, *mock)


if __name__ == "__main__":
    main()
