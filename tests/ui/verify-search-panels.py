"""Exercise AppKit sheets on isolated official search-engine pages, including real disk effects."""
import argparse
import json
from pathlib import Path
import runpy
import secrets
import subprocess
import tempfile
from urllib.parse import quote
from native_window import foreground_host, live_window

ENGINES = runpy.run_path(str(Path(__file__).with_name("verify-search-engines.py")))
PLUGIN = runpy.run_path(str(Path(__file__).with_name("verify-opensearch-plugin.py")))
press, wait = ENGINES["press"], ENGINES["wait"]
CASES = {
    "elasticsearch": ("config-0", "elasticsearch-config-0", "yml"),
    "meilisearch": ("config", "meilisearch-config-editor", "conf"),
    "typesense": ("config", "typesense-config-editor", "conf"),
    "zincsearch": ("config", "zincsearch-config-editor", "env"),
    "opensearch": ("config", "opensearch-config-0", "yml"),
}


def prepare(module, base, user):
    if module == "opensearch":
        root = PLUGIN["seed"](base)
        home, env = PLUGIN["profile"](base, module, "en", "light")
        return home, env, root / "config/opensearch.yml", [root / "bin/opensearch"]
    home = user / "Library/Application Support/FlyEnv"
    run = base / "legacy"
    env, bins = ENGINES["isolated"](user, home, run, module, "en", "light", False)
    if module == "elasticsearch":
        owned = bins[0].parent.parent / "config/elasticsearch.yml"
    else:
        folder = run / "server" / module
        folder.mkdir(parents=True)
        name, default, _ = ENGINES["CONFIG"][module]
        for item in [name, default]:
            (home / module / item).rename(folder / item)
        owned = folder / name
    return home, env, owned, bins


def without_installation(module, base, home, drive, step, shots, binaries):
    # Keep the isolated profile and its configuration in place. The same
    # window should also recover when the installations reappear.
    parked = []
    try:
        for program in binaries:
            assert program.resolve(strict=True).is_relative_to(base)
            parked.append((program, program.rename(program.with_name("not-installed"))))
        step(press("nav-" + module) + press("tab-service") + wait("service-controls-heading")
             + 'await app.waitFor("text:No Data")\nawait app.waitUntil(()=>app.enabled("id:service-refresh"))\n')
        if module == "meilisearch":
            setting = home / module / "storage.json"
            initial = setting.read_bytes() if setting.is_file() else None
            selected = base / "FlyEnv-Positive-Search Unbound"
            selected.mkdir(mode=0o700)
            (selected / ".runtime-search-directory").mkdir()
            for action in ("cancel-open-panel", "choose-private-folder"):
                step(press("meilisearch-choose"))
                subprocess.run([*drive, action, selected if action.startswith("choose") else base],
                               timeout=90, check=True)
                step('await app.waitUntil(()=>app.enabled("id:meilisearch-choose"))\n')
                assert (setting.read_bytes() if setting.is_file() else None) == initial
            assert [file.name for file in selected.iterdir()] == [".runtime-search-directory"]
        step(press("tab-logs") + PLUGIN["displayed"]("No Logs")
             + "".join(PLUGIN["enabled"]("log-" + key, False) for key in ("reveal", "refresh", "clear"))
             + f'await app.screenshot({json.dumps(str(shots / (module + "-unselected-log.png")))})\n'
             + press("tab-service"))
    finally:
        for program, parked_path in parked:
            parked_path.rename(program)
    step(press("service-refresh") + wait("service-version-" + quote(str(binaries[0]), safe="")))
    print(module, "unselected log and toolbar verified, service recovered after rescan", flush=True)


def verify(module, driver, shots, base, user, finder, paths):
    tab, editor, extension = CASES[module]
    home, env, owned, binaries = prepare(module, base, user)
    key = secrets.token_hex(24)
    if module == "typesense":
        # A valid private INI is required to commit. Exports should retain
        # the display placeholder, while saves must restore the stored key.
        with owned.open("a") as settings:
            settings.write(f"api-key = {key}\n")
    before = owned.read_bytes()
    (owned.parent / ("FlyEnv-Finder-Witness-" + base.name)).touch()
    exports = base / "Runtime-Export"
    exports.mkdir()
    (base / ".runtime-visible.ini").write_text("hidden=1\n")
    source = base / "Runtime-Input.ini"
    source.write_text("# imported=1\n")
    with live_window("App.tsx", home, env=env, startup_timeout=1200,
                     background=False, private_profile=module != "opensearch") as step:
        drive = [driver, *foreground_host()]

        def panel(button, action, target):
            step(press("config-" + button))
            subprocess.run([*drive, action, target], timeout=90, check=True)
            step('await app.waitUntil(()=>app.enabled("id:config-import"))\n')

        if paths and module in ("meilisearch", "opensearch"):
            without_installation(module, base, home, drive, step, shots, binaries)
            assert owned.read_bytes() == before
        else:
            step(press("nav-" + module))
        step(press("tab-" + tab) + wait(editor)
             + 'await app.waitUntil(()=>app.enabled("id:config-import"))\n')
        if paths:
            def pick(button, action, path):
                step('await app.waitUntil(()=>app.enabled("id:' + button + '"))\n' + press(button))
                subprocess.run([*drive, action, path], timeout=90, check=True)

            selected = base / "FlyEnv-Positive-Search Folder"
            selected.mkdir(mode=0o700)
            (selected / ".runtime-search-directory").mkdir()
            step(press("tab-service") + wait("service-controls-heading") + press("service-directories"))
            pick("add-scan-directory", "cancel-open-panel", base)
            pick("add-scan-directory", "choose-private-folder", selected)
            step('await app.waitUntil(()=>app.texts().join("").includes(' + json.dumps(selected.name) + '))\n'
                 + press("close-scan-directories"))
            if module == "meilisearch":
                step(press("tab-config") + wait(editor) + press("tab-common") + wait("common-group-General"))
                for key, action, path in [("db_path", "choose-private-folder", selected),
                                          ("ssl_cert_path", "import-private-config", source)]:
                    step('if (!app.enabled("id:common-' + key + '")) await app.press("text:' + key + '")\n')
                    pick("common-browse-" + key, action, path)
                    step('await app.waitUntil(()=>app.value("id:common-' + key + '")==='
                         + json.dumps(str(path)) + ')\n')
                step(press("tab-code") + 'await app.waitUntil(()=>app.texts().join("").includes("Runtime-Input.ini"))\n')
            if module == "opensearch":
                # The plugin's original picker accepts extensionless files.
                # Both previous extension filters would have allowed .pem.
                certificate = base / "Runtime-CA"
                certificate.write_text("file picker only")
                step(press("tab-config") + wait(editor) + press("tab-common") + wait("opensearch-caCert"))
                for key in ("caCert", "caKey"):
                    pick("opensearch-choose-" + key, "choose-search-ca", certificate)
                    step('await app.waitUntil(()=>app.value("id:opensearch-' + key + '")==='
                         + json.dumps(str(certificate)) + ')\n')
                def check_ca(cert, private_key):
                    return "".join('await app.waitUntil(()=>app.value("id:opensearch-' + key + '")==='
                                   + json.dumps(str(value)) + ')\n'
                                   for key, value in [("caCert", cert), ("caKey", private_key)])

                # ConfSetup remembers Common per module. Reopening the YAML must
                # restore it without a second click, even after a code-only file.
                step(press("tab-jvm.options") + wait("opensearch-config-1") + press("tab-opensearch.yml")
                     + wait("opensearch-caCert") + check_ca(certificate, certificate))
                step(press("tab-service") + wait("service-controls-heading") + press("tab-config")
                     + wait("opensearch-caCert")
                     + check_ca(home / "CA/FlyEnv-Root-CA.crt", home / "CA/FlyEnv-Root-CA.key"))
            step('await app.screenshot(' + json.dumps(str(shots / (module + "-paths.png"))) + ')\n')
            assert owned.read_bytes() == before
            print(module, "AppKit directory and config path selection left files unchanged", flush=True)
            return
        if finder:
            with subprocess.Popen([*drive, "verify-finder-selection", owned]) as witness:
                step(press("config-reveal"))
                assert witness.wait(timeout=115) == 0
            return
        for button, dialog in [("import", "open"), ("export", "save")]:
            for _ in range(2):
                panel(button, "cancel-" + dialog + "-panel", base)
            assert owned.read_bytes() == before
        panel("import", "import-private-config", source)
        panel("import", "verify-site-open-folder", source)
        step('await app.waitUntil(()=>app.texts().join("").includes("imported=1"))\n'
             + press("config-save") + "await app.wait(500)\n"
             + f'await app.screenshot({json.dumps(str(shots / (module + "-import.png")))})\n')
        assert owned.read_bytes() == before
        committed = before.decode().rstrip() + "\n# updated=2\n"
        value = committed.replace(key, "<stored-api-key>")
        step(f'await app.paste("id:{editor}",{{text:" "}})\nawait app.keyboard.press("mod+a")\n'
             + f'await app.paste("id:{editor}",{{text:{json.dumps(value)}}})\n'
             + 'await app.waitUntil(()=>app.texts().join("").includes("updated=2"))\n')
        for folder in (owned.parent, exports):
            panel("export", "export-private-config", folder)
            panel("export", "verify-site-save-folder", folder)
            saved = folder / ("apache-custom." + extension)
            assert saved.is_file() and saved.read_text() == value, list(folder.iterdir())
            assert source.read_text() == "# imported=1\n" and owned.read_bytes() == before
        saved.write_text("existing=old\n")
        for action in ("Cancel", "Replace"):
            step(press("config-export"))
            subprocess.run([*drive, "export-private-config", exports], timeout=90, check=True)
            subprocess.run([*drive, "runtime-overwrite-" + action, saved], timeout=90, check=True)
            if action == "Cancel":
                subprocess.run([*drive, "cancel-save-panel", base], timeout=90, check=True)
                assert saved.read_text() == "existing=old\n"
            step('await app.waitUntil(()=>app.enabled("id:config-import"))\n')
        assert saved.read_text() == value and owned.read_bytes() == before
        step(press("config-save") + "await app.wait(600)\n")
        assert owned.read_text() == committed
        print(module, "hidden input, cancel twice, retained folders, two exports, Cancel / Replace and save",
              saved.name, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--module", action="append", choices=list(CASES))
    parser.add_argument("--finder", action="store_true")
    parser.add_argument("--paths", action="store_true")
    args = parser.parse_args()
    screenshots = args.screenshots_dir.resolve()
    screenshots.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as out:
        binary = Path(out) / "panels"
        subprocess.run(["/usr/bin/swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", binary],
                       check=True, timeout=120)
        for name in args.module or CASES:
            with tempfile.TemporaryDirectory(prefix="flyenv-runtime-files-", dir="/tmp") as work, \
                    tempfile.TemporaryDirectory(prefix="flyenv-profile-") as private:
                verify(name, binary, screenshots, Path(work).resolve(), Path(private).resolve(), args.finder, args.paths)
