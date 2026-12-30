"""Open a production desktop profile, install from the Static row and exercise both delete dialogs."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window
from search_window import verify_system_copy

ENGINES = runpy.run_path(str(Path(__file__).with_name("verify-search-engines.py")))
press, wait = ENGINES["press"], ENGINES["wait"]
ASSETS = {
    "elasticsearch": ("8.19.27", "elasticsearch-8.19.27-darwin-aarch64.tar.gz", "static-elasticsearch-8.19.27.tar.gz",
                      "elasticsearch/v8.19.27", "https://artifacts.elastic.co/downloads/elasticsearch/"),
    "meilisearch": ("1.24.0", "meilisearch-1.24.0", "meilisearch-1.24.0", "meilisearch-1.24.0",
                    "https://github.com/meilisearch/meilisearch/releases/download/v1.24.0/"),
    "typesense": ("30.2", "typesense-server-30.2-darwin-arm64.tar.gz", "typesense-30.2.tar.gz",
                  "typesense/30.2", "https://dl.typesense.org/releases/30.2/"),
    "zincsearch": ("0.4.10", "zincsearch_0.4.10_darwin_arm64.tar.gz", "zincsearch_0.4.10_darwin_arm64.tar.gz",
                   "zincsearch/0.4.10", "https://github.com/zincsearch/zincsearch/releases/download/v0.4.10/"),
}


def checksum(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def initial_selection(step, module, home, run, install, executable, version, shot):
    # Consult both sides of the desktop binding before any explicit selection,
    # start, refresh or write through the editor.
    data = json.loads((home / "user.json").read_text())
    assert data["setup"]["untouched"] == 17
    current = data["server"][module]["current"]
    assert (current["bin"], current["version"]) == (str(executable), version)
    row = quote(str(executable), safe="")
    step(f'await app.waitUntil(()=>app.accessibility("id:select-{row}")?.selected===true)\n'
         + 'expect(app.count("id:message-error")+app.count("id:notice-error")).toBe(0)\n')
    if module == "elasticsearch":
        required = ["bin/elasticsearch", "bin/elasticsearch-env", "jdk.app/Contents/Home/bin/java",
                    f"lib/elasticsearch-{version}.jar", "config/elasticsearch.yml",
                    "config/jvm.options", "config/log4j2.properties"]
        file = install / "config/elasticsearch.yml"
        assert all((install / name).is_file() and (install / name).stat().st_size for name in required)
    else:
        required = [executable.name]
        file = run / "server" / module / ENGINES["CONFIG"][module][0]
    marker = {"elasticsearch": "Elasticsearch Configuration", "meilisearch": "localhost:7700",
              "typesense": "api-port = 8108", "zincsearch": "ZINC_SERVER_PORT=4080"}[module]
    tab, editor = ENGINES["TABS"][module][0]
    step(press("tab-" + tab) + wait(editor)
         + f'await app.waitUntil(()=>app.value("id:{editor}").includes({json.dumps(marker)}))\n'
         + 'expect(app.count("id:message-error")+app.count("id:notice-error")).toBe(0)\n'
         + shot("first-config") + press("tab-service") + wait("service-start-" + row))
    assert marker in file.read_text()
    print(module, "first selection", executable.relative_to(run), "members", required,
          "configuration", file.relative_to(run), marker, flush=True)


def verify(module, base, run, shots, packages):
    home = base / "Library/Application Support/FlyEnv"
    env, _ = ENGINES["isolated"](base, home, run, module, "en", "light", True, seed_config=False)
    version, package, cached, relative, url = ASSETS[module]
    url += "meilisearch-macos-apple-silicon" if module == "meilisearch" else package
    cache = run / "server/cache" / cached
    cache.parent.mkdir(parents=True)
    if packages is not None:
        subprocess.run(["/bin/cp", "-c", packages / package, cache], check=True)
    catalog = home / module / "cache/versions-mac-arm64.json"
    catalog.write_text(json.dumps([version]))
    protected = run / "server" / module / "keep.txt"
    ENGINES["put"](protected, "keep this file")
    install = run / "app" / relative
    executable = install / ENGINES["PROFILES"][module][1]
    button = "package-" + version
    row = quote(str(executable), safe="")
    assert not install.exists()
    # Seed only the original profile's language, theme and visible modules.
    # Native-only settings intentionally opt out of the user.json writer.
    visibility = home / "module-visibility.json"
    show = json.loads(visibility.read_text())["showItem"]
    visibility.unlink()
    (home / "settings.json").unlink()
    (home / module / "preferences.json").unlink()
    setup = dict(lang="en", theme="light", accent="#409eff", common=dict(showItem=show), untouched=17)
    (home / "user.json").write_text(json.dumps(dict(setup=setup)))
    if module in ENGINES["CONFIG"]:
        for path in (home / module, run / "server" / module):
            assert all(not (path / f).exists() for f in ENGINES["CONFIG"][module][:2])
    selector = json.dumps("id:" + button)
    label = f'app.accessibility({selector})?.label ?? ""'

    def shot(name):
        return 'await app.screenshot(' + json.dumps(str(shots / (module + "-" + name + ".png"))) + ')\n'

    def state(action):
        return (f'await app.waitUntil(()=>({label}).startsWith("{action} ") && app.enabled({selector}),'
                '{timeout:16000})\n')

    print(module, "cached" if packages else "online", version, flush=True)
    with live_window("App.tsx", home, env=env, startup_timeout=1800, private_profile=True) as step:
        step(press("nav-" + module) + wait("tab-static") + wait(button) + state("Install"))
        verify_system_copy(step, press("copy-" + button) + wait("message-success"), url)
        step(press("message-close") + press(button) + 'await app.wait(100)\n' + shot("started"))
        step(press("tab-service") + wait("service-controls-heading") + press("tab-versions") + wait(button)
             + shot("returned"))
        # NSH caps each attached batch. Keep observing the same transfer, even
        # when the bundled JDK takes several minutes over a slow connection.
        until = time.monotonic() + (1800 if module == "elasticsearch" and not packages else 360)
        while time.monotonic() < until:
            step(f'const ready = () => ({label}).startsWith("Uninstall ")\n'
                 'try { await app.waitUntil(()=>ready() || app.shows("id:message-error"), {timeout:10000}) } catch {}\n'
                 'if (app.shows("id:message-error")) throw new Error(app.texts().join(" | "))\n')
            if executable.is_file():
                break
        assert executable.is_file(), f"{module} {version} was not published before the UI test deadline"
        step(state("Uninstall") + shot("installed") + press("tab-service") + wait("service-version-" + row)
             + wait("service-start-" + row) + shot("scanned"))
        initial_selection(step, module, home, run, install, executable, version, shot)
        receipt = json.loads((install / ".flyenv-install.json").read_text())
        assert receipt["url"] == url
        assert receipt["executable"]["size"] == executable.stat().st_size
        if packages is not None:
            assert checksum(cache) == checksum(packages / package)
        inode = executable.stat().st_ino
        if packages is not None:
            # Move only our isolated installation. A second feed read would
            # replace the current table with this sentinel version instead.
            previous = catalog.read_bytes()
            sentinel = json.dumps(["0.0.1"]).encode()
            catalog.write_bytes(sentinel)
            parked = base / "outside-catalog"
            refresh = press("service-refresh") + 'await app.waitUntil(()=>app.enabled("id:service-refresh"),{timeout:20000})\n'
            try:
                install.rename(parked)
                step(refresh + f'await app.waitUntil(()=>!app.count("id:service-version-{row}"))\n'
                     + press("tab-versions") + state("Install") + shot("moved"))
                parked.rename(install)
                step(press("tab-service") + refresh + wait("service-version-" + row))
                step(press("tab-versions") + state("Uninstall") + shot("restored") + press("tab-service"))
                assert catalog.read_bytes() == sentinel and executable.stat().st_ino == inode
                print(module, "cached Static table reconciled after external move and restoration", flush=True)
            finally:
                catalog.write_bytes(previous)
        step(press("tab-versions") + press(button) + wait("version-delete-reveal") + shot("removal")
             + press("version-delete-cancel") + state("Uninstall"))
        assert executable.stat().st_ino == inode
        step(press(button) + press("version-delete-force") + wait("version-delete-input")
             + 'await app.paste("id:version-delete-input",{text:"force delete"})\n'
             + 'expect(app.enabled("id:version-delete-confirm")).toBe(false)\n'
             + shot("mismatch") + press("version-delete-back"))
        assert executable.stat().st_ino == inode
        step('if(app.shows("id:version-delete-cancel"))await app.press("id:version-delete-cancel")\n'
             + state("Uninstall") + press(button) + press("version-delete-force") + wait("version-delete-input")
             + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
             + 'await app.waitUntil(()=>app.enabled("id:version-delete-confirm"))\n'
             + shot("confirmed") + press("version-delete-confirm") + state("Install")
             + press("tab-service") + 'await app.waitFor("text:No Data")\n' + shot("removed"))
    assert not install.exists() and protected.read_text() == "keep this file"
    assert cache.exists()
    print(module, "verified", version, "URL, install, rescan, two cancellations, identity, removal and retained data",
          flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--module", choices=list(ASSETS), action="append")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--packages", type=Path, help="Directory containing the original macOS arm64 packages.")
    source.add_argument("--online", action="store_true", help="Download the release through the registered provider.")
    args = parser.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(exist_ok=True, parents=True)
    for name in args.module or ASSETS:
        with tempfile.TemporaryDirectory(prefix="flyenv-profile-") as temp, \
             tempfile.TemporaryDirectory(prefix="flyenv-search-", dir="/tmp") as data:
            verify(name, Path(temp).resolve(), Path(data).resolve(), output, args.packages)
