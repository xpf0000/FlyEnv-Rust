"""Keep a pre-bin desktop selection and its custom directories, including the plugin route."""
import argparse
import json
import os
from pathlib import Path
import runpy
import tempfile
from urllib.parse import quote

from native_window import live_window

UI = Path(__file__).resolve().parent
PLUGIN = runpy.run_path(str(UI / "verify-opensearch-plugin.py"))
ENGINES = runpy.run_path(str(UI / "verify-search-engines.py"))
MODULES = [*ENGINES["PROFILES"], "opensearch"]
press, wait = ENGINES["press"], ENGINES["wait"]


def private_development(home, env, root, selected):
    # A previous Native installation without config/ is the one exception to
    # opening distribution files. It must never opt in without confirmation.
    profiles = home / "elasticsearch/profiles"
    assert not list(profiles.iterdir())
    original = root / "saved-config"
    (root / "config").rename(original)
    with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1200) as step:
        step(press("nav-elasticsearch") + wait("elasticsearch-enable")
             + 'const before=app.dialogs().length\napp.onDialog(()=>"Cancel")\n'
             + press("elasticsearch-enable")
             + 'await app.waitUntil(()=>app.dialogs().length===before+1 && app.enabled("id:elasticsearch-enable"))\n')
        assert not list(profiles.iterdir())
        step('app.onDialog(()=>"Confirm")\n' + press("elasticsearch-enable")
             + 'await app.waitUntil(()=>!app.shows("id:elasticsearch-enable"))\n'
             + press("tab-config-0") + wait("elasticsearch-config-0"))
    [profile] = profiles.iterdir()
    assert json.loads((profile / "development.json").read_text())["bin"] == str(selected)
    assert (profile / "config/elasticsearch.yml").is_file() and not (root / "config").exists()
    assert (original / "elasticsearch.yml").read_text() == "# elasticsearch.yml\n"
    print("Missing distribution configuration, cancel and explicit private development confirmed")


def verify(base, module):
    home = base / "Library/Application Support/FlyEnv"
    if module == "opensearch":
        latest = PLUGIN["seed"](base)
        other = PLUGIN["seed"](base, "2.18.0")
        old, env = PLUGIN["profile"](base, module, "en", "light", alternate=True)
        home.parent.mkdir(parents=True)
        old.rename(home)
        versions, bins = ("2.19.0", "2.18.0"), [p / "bin/opensearch" for p in (latest, other)]
    else:
        env, bins = ENGINES["isolated"](base, home, base / "legacy", module, "en", "light", False)
        versions = ENGINES["PROFILES"][module][0]
        (home / module / "preferences.json").unlink()
    show = json.loads((home / "module-visibility.json").read_text())["showItem"]
    (home / "module-visibility.json").unlink()
    (home / "settings.json").unlink()
    selected = bins[1]
    root = selected.parent.parent if selected.parent.name == "bin" else selected.parent
    extra = base / "Extra scan directory"
    extra.mkdir()
    dirs = [str(root), str(extra)]
    current = dict(path=str(root), version=versions[1])
    original = dict(server={module: dict(current=current, extra="retain")},
                    setup=dict(lang="en", theme="light", accent="#409eff", common=dict(showItem=show),
                               **{module: dict(dirs=dirs, other=True)}, untouched=17))
    user = home / "user.json"
    user.write_text(json.dumps(original))
    keys = [quote(str(item), safe="") for item in bins]
    with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1200) as step:
        step(press("nav-" + module) + wait("tab-service") + wait("service-controls-heading")
             + wait("service-version-" + keys[0]) + wait("service-version-" + keys[1])
             + f'await app.waitUntil(()=>app.accessibility("id:select-{keys[1]}")?.selected===true)\n'
             + press("service-directories") + wait("scan-directories")
             + f'await app.waitUntil(()=>app.texts().some(t=>t.includes({json.dumps(str(root))})))\n'
             + wait("remove-scan-directory-1"))
        before = json.loads(user.read_text())
        assert before["setup"][module] == original["setup"][module]
        assert before["server"][module] == original["server"][module]
        step(press("remove-scan-directory-1")
             + 'await app.waitUntil(()=>!app.shows("id:remove-scan-directory-1"))\n'
             + press("close-scan-directories") + wait("service-version-" + keys[1])
             + f'await app.waitUntil(()=>app.accessibility("id:select-{keys[1]}")?.selected===true)\n')
    data = json.loads(user.read_text())
    assert data["setup"]["untouched"] == 17 and data["setup"][module] == dict(dirs=[str(root)], other=True)
    assert data["server"][module] == original["server"][module]
    assert extra.is_dir()
    print(module, versions[1], "path-only selection retained after changing scan dirs, unrelated settings intact")
    if module == "elasticsearch":
        private_development(home, env, root, selected)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--module", action="append", choices=MODULES)
    args = parser.parse_args()
    os.umask(0o077)
    for name in args.module or MODULES:
        with tempfile.TemporaryDirectory(prefix="flyenv-profile-") as temp:
            verify(Path(temp).resolve(), name)
