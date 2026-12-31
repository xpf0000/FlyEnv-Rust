"""Native file and directory panels for private Service Governance windows."""
import argparse
import json
from pathlib import Path
import runpy
import select
import subprocess
from tempfile import TemporaryDirectory

from governance_window import CONFIG, PROFILES, SIZES, fixture, key, press, put, use_desktop_json, wait
from native_window import foreground_host, live_window

UI = Path(__file__).resolve().parent
streams = runpy.run_path(str(UI / "verify-governance.py"))["streams"]


def directories(step, drive, module, base):
    first = base / "FlyEnv-Positive-Search First"
    other = base / "FlyEnv-Positive-Search Other"
    for directory in (first, other):
        directory.mkdir(mode=0o700)
        (directory / ".runtime-search-directory").mkdir()
    version = "1.0.99"
    _, name, banner = PROFILES[module]
    exe = other / name
    put(exe, "#!/bin/sh\necho '" + banner.format(version) + "'\n")
    exe.chmod(0o700)

    def pick(control, path=None):
        step('await app.waitUntil(()=>app.enabled("id:' + control + '"))\n' + press(control))
        action = "choose-private-folder" if path else "cancel-open-panel"
        subprocess.run([*drive, action, path or base], timeout=90, check=True)
        step('await app.waitUntil(()=>app.enabled("id:add-scan-directory"))\n')

    step(press("service-directories"))
    pick("add-scan-directory")
    step('expect(app.count("id:remove-scan-directory-0")).toBe(0)\n')
    pick("add-scan-directory", first)
    pick("replace-scan-directory-0")
    step('expect(app.texts().join("").includes("Search First")).toBe(true)\n')
    pick("replace-scan-directory-0", other)
    step('expect(app.texts().join("").includes("Search Other")).toBe(true)\n'
         + press("close-scan-directories") + wait("service-version-" + key(exe)) + press("service-directories")
         + press("remove-scan-directory-0") + 'await app.waitUntil(()=>!app.count("id:remove-scan-directory-0"))\n'
         + press("close-scan-directories") + f'await app.waitUntil(()=>!app.count("id:service-version-{key(exe)}"))\n')
    assert exe.is_file()
    print(module, "directory add, replace, cancel, rescan, remove, files retained", flush=True)


def reveal(step, drive, base, path, control):
    witness = path.parent / ("FlyEnv-Finder-Witness-" + base.name)
    witness.touch(exist_ok=True)
    with subprocess.Popen([*drive, "verify-finder-selection", path], stdout=subprocess.PIPE, text=True) as process:
        assert select.select([process.stdout], [], [], 12)[0]
        assert process.stdout.readline().strip() == "Ready to observe Finder"
        step(f'await app.waitUntil(()=>app.enabled("id:{control}"))\n' + press(control))
        output = process.communicate(timeout=75)[0]
        print(output, end="", flush=True)
        assert process.returncode == 0 and ("selected " + path.name + " confirmed") in output


def actions(step, drive, base, shots, module, owned, extension, name):
    editor = module + "-config-editor"
    before = owned.read_bytes()
    exports = base / "Runtime-Export"
    exports.mkdir(exist_ok=True)
    (base / ".runtime-visible.ini").write_text("hidden=1\n")
    source = base / "Runtime-Input.ini"
    imported = "# imported=1=a\n"
    source.write_text(imported)
    filename = "apache-custom." + extension
    # Each target starts empty even when two Temporal documents share a directory.
    for folder in (owned.parent, exports):
        (folder / filename).unlink(missing_ok=True)

    def panel(button, action, target):
        step(press("config-" + button))
        subprocess.run([*drive, action, target], timeout=90, check=True)
        step('await app.waitUntil(()=>app.enabled("id:config-import"))\n')

    for button, dialog in [("import", "open"), ("export", "save")]:
        for _ in range(2):
            panel(button, "cancel-" + dialog + "-panel", base)
        assert owned.read_bytes() == before
    panel("import", "import-private-config", source)
    panel("import", "verify-site-open-folder", source)
    # Original Conf/setup compares the unedited import with its own baseline.
    step(f'await app.waitUntil(()=>app.value("id:{editor}").includes("imported=1=a"))\n'
         + press("config-save") + 'await app.wait(550)\n'
         + f'await app.screenshot({json.dumps(str(shots / (name + "-import.png")))})\n'
         + press("config-default") + f'await app.waitUntil(()=>!app.value("id:{editor}").includes("imported=1=a"))\n'
         + press("config-save") + 'await app.wait(500)\n')
    assert owned.read_bytes() == before
    value = before.decode().rstrip() + "\n# edited=中文=2\n"
    step(f'await app.paste("id:{editor}",{{text:" "}})\nawait app.keyboard.press("mod+a")\n'
         + f'await app.paste("id:{editor}",{{text:{json.dumps(value)}}})\n'
         + f'await app.waitUntil(()=>app.value("id:{editor}").includes("edited=中文=2"))\n')
    for folder in (owned.parent, exports):
        panel("export", "export-private-config", folder)
        panel("export", "verify-site-save-folder", folder)
        saved = folder / filename
        assert saved.is_file() and saved.read_text() == value, list(folder.iterdir())
        assert source.read_text() == imported and owned.read_bytes() == before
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
    step(press("config-save") + 'await app.waitUntil(()=>app.texts().includes("Success"))\n'
         + 'await app.waitUntil(()=>!app.texts().includes("Success"),{timeout:12000})\n')
    assert owned.read_text() == value
    print(name, "two cancels, hidden files, retained folders, import, default, two exports, overwrite cancel and replace, save",
          filename, flush=True)


def verify(module, driver, base, user, shots, options):
    home, run, env, _ = fixture(user, module, SIZES[0], data_root=base / "legacy")
    use_desktop_json(home)
    root = run / "server" / module
    with live_window("App.tsx", home, env=env, startup_timeout=1800, background=False, private_profile=True) as step:
        drive = [driver, *foreground_host()]
        step(press("nav-" + module) + press("tab-service") + wait("service-controls-heading"))
        if options.paths:
            directories(step, drive, module, base)
        if not options.finder and not options.documents:
            return
        targets = [("config", root / CONFIG[module][0], module)]
        if module == "temporal":
            targets.append(("ui", root / "config/temporal-ui.yaml", "temporal-ui"))
        for tab, target, name in targets:
            step(press("tab-" + tab) + wait(module + "-config-editor") + wait("config-default")
                 + 'await app.waitUntil(()=>app.enabled("id:config-import") && app.enabled("id:config-default"))\n')
            if options.finder:
                reveal(step, drive, base, target, "config-reveal")
            if options.documents:
                ext = {"rnacos": "env", "temporal": "yaml"}.get(module, "conf")
                actions(step, drive, base, shots, module, target, ext, name)
        if options.finder:
            for tab, editor, log, _ in streams(module, PROFILES[module][0][0]):
                step(press("tab-" + tab) + wait(editor)
                     + f'await app.waitUntil(()=>app.texts().join("").includes("{log} ready"))\n')
                reveal(step, drive, base, root / log, "log-reveal")
            print(module, "all configuration and log Finder selections checked", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--module", action="append", choices=PROFILES)
    parser.add_argument("--paths", action="store_true")
    parser.add_argument("--finder", action="store_true")
    parser.add_argument("--documents", action="store_true")
    args = parser.parse_args()
    if not args.paths and not args.finder:
        args.documents = True
    out = args.screenshots_dir.resolve()
    out.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory() as temp:
        binary = Path(temp) / "panels"
        subprocess.run(["/usr/bin/swiftc", UI / "packaged-application.swift", "-o", binary], check=True, timeout=120)
        for flag in args.module or PROFILES:
            with TemporaryDirectory(prefix="flyenv-runtime-files-", dir="/tmp") as files, \
                    TemporaryDirectory(prefix="flyenv-profile-") as profile:
                verify(flag, binary, Path(files).resolve(), Path(profile).resolve(), out, args)
