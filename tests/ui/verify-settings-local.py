"""Exercise local Licenses and Plugins in an isolated normal macOS window."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()


def shot(name):
    if not args.screenshots_dir:
        return ""
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    path = (args.screenshots_dir / name).resolve()
    return f"await app.screenshot({json.dumps(str(path))})\n"


with tempfile.TemporaryDirectory(prefix="flyenv-settings-local-") as temporary:
    base = Path(temporary).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    env = application_environment(base, base / "fnm", base / "nvm")
    env["FLYENV_PLUGIN_REGISTRY_URL"] = "http://127.0.0.1:0/fixture"
    module_id = "private-fixture"
    version = "1.2.3"
    package = home / "plugins" / module_id / version
    (package / "bin").mkdir(parents=True)
    (package / "bin" / "entry.js").write_text("throw Error('catalog evaluated entry')\n")
    raw = json.dumps({
        "apiVersion": 1, "id": module_id, "name": "Private catalog fixture",
        "version": version, "entry": {"fork": "bin/entry.js"},
        "module": {"typeFlag": module_id, "platform": ["macOS"]},
    })
    (package / "plugin.json").write_text(raw)
    identity = "private-catalog-fixture"
    (home / ".plugin-install-secret").write_text(identity)
    token = sha256(f"{identity}:{module_id}:{version}:{raw}".encode()).hexdigest()
    catalog = home / "plugins.json"
    saved = json.dumps({
        "version": 2, "plugins": {module_id: {
            "activeVersion": version, "installToken": token, "enabled": False,
        }},
    })
    catalog.write_text(saved)
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(
            'await app.waitFor("id:nav-settings")\nawait app.press("id:nav-settings")\n'
            'await app.press("id:tab-plugins")\nawait app.waitFor("id:tab-installed")\nawait app.press("id:tab-installed")\nawait app.waitFor("id:plugin-show-details")\nawait app.press("id:plugin-show-details")\n'
            'await app.waitFor("text:Private catalog fixture")\n'
            'await app.waitFor("text:Install record verified")\n'
            'await app.waitFor("text:Disabled in saved settings")\n'
            'await app.waitFor("text:Execution unavailable")\n' + shot("setup-local-plugins.png")
        )
        catalog.write_text("{incomplete")
        steps(
            'await app.press("id:plugin-market-refresh")\n'
            'await app.waitFor("id:plugin-market-error")\n'
            'expect(app.shows("text:Private catalog fixture")).toBe(true)\n'
        )
        assert catalog.read_text() == "{incomplete"
        catalog.write_text(saved)
        steps(
            'await app.press("id:plugin-market-refresh")\n'
            'await app.waitUntil(() => !app.shows("id:plugin-market-error"))\n'
            'await app.waitFor("text:Install record verified")\n'
            'await app.press("id:tab-licenses")\n'
            'await app.waitFor("text:License not activated")\n'
            'expect(app.enabled("id:license-import")).toBe(true)\n'
            'expect(app.enabled("id:license-activate")).toBe(false)\n'
            'await app.type("id:license-code","never-a-license-code")\n'
            'await app.press("id:license-activate")\nawait app.waitFor("id:license-error")\n'
            'await app.waitFor("text:This license code is invalid for this machine.")\n'
            'expect(app.enabled("id:license-activate")).toBe(false)\n'
            'await app.press("id:license-refresh")\n'
            'await app.waitUntil(() => !app.shows("id:license-error"))\n' + shot("setup-offline-license.png")
        )
        assert not (home / "license").exists()
        (home / "license").mkdir()
        (home / "license" / "unowned").write_text("keep")
        steps(
            'await app.press("id:license-refresh")\n'
            'await app.waitFor("text:Could not read the offline license.")\n'
            'await app.waitFor("text:License status unavailable")\n'
        )
        assert not (home / "license" / "offline.json").exists()
        assert (home / "license" / "unowned").read_text() == "keep"
    print("Normal Settings verified private catalog recovery and offline license refusal.")
