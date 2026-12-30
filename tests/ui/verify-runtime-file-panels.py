"""Exercise the shared language project editor using real macOS file panels."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile
from unittest.mock import patch
from uuid import uuid4

from native_window import foreground_host, live_window, root
from node_window import application_environment, show_node_navigation


def press(name):
    return f'await app.waitFor("id:{name}")\nawait app.press("id:{name}")\n'


def contains(value):
    return f'await app.waitUntil(()=>app.texts().some(v=>v.includes({json.dumps(value)})))\n'


def check(base, shots, finder, module, user=None, remember=False, overwrite=False):
    npmrc = user is not None
    home = user if npmrc else base
    data = home / "Library/Application Support/FlyEnv" if npmrc else base / "app"
    folder = base / "Runtime-Project"
    exports = base / "Runtime-Export"
    for directory in [data / module, folder, exports]:
        directory.mkdir(parents=True)
    (base / ".runtime-visible.ini").write_text("hidden=1\n")
    source = base / "Runtime-Input.ini"
    source.write_text("imported=1\n")
    original = folder / "project.ini"
    profile = folder / ".flyenv"
    original.write_text("original=1\n")
    if module == "roadrunner":
        (folder / ".rr.yaml").write_text("# RR primary\n")
    profile.write_text("original=2\n")
    (folder / ("FlyEnv-Finder-Witness-" + base.name)).touch()
    show_node_navigation(data)
    visibility = data / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update({"node": False, module: True})
    visibility.write_text(json.dumps(flags))
    env = application_environment(home, home / "fnm", home / "nvm")
    env.update(HOME=str(home), CFFIXED_USER_HOME=str(home), ZDOTDIR=str(home))
    if npmrc:
        config = user / ".npmrc"
        with config.open("x") as initial:
            initial.write("original=3\n")
    key = uuid4().hex
    row = dict(id=key, path=str(folder), comment="Private application", binBin="", binPath="", binVersion="",
               isService=False, commandType="command", runCommand="", runFile="", projectPort=3000,
               additionalProjectPorts=[], configPath=[dict(name="Ini", path=str(original))], logPath=[],
               pidPath="", envVarType="none", envVar="", envFile="", runInTerminal=False, isSudo=False)
    (data / module / "initialized").touch()
    records = data / module / "projects.json"
    records.write_text(json.dumps([row]))
    driver = base / "driver"
    subprocess.run(["/usr/bin/swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", driver],
                   check=True, timeout=120)
    with live_window("App.tsx", data, env=env, startup_timeout=900, background=False, private_profile=npmrc) as step:
        drive = [driver, *foreground_host()]

        def panel(button, action, target):
            step(press("config-" + button))
            subprocess.run([*drive, action, target], timeout=90, check=True)
            step('await app.waitUntil(()=>app.enabled("id:config-import"))')

        step(press("nav-" + module))
        if npmrc:
            step(press("tab-npmrc") + press("tab-code"))
            cases = [("npmrc", config, "conf", 3)]
        else:
            step(press("tab-projects") + contains("Private application"))
            cases = [("configs", original, "ini", 1), ("environment", profile, "ps1", 2)]
        for kind, owned, ext, index in cases:
            editor = "node-npmrc-editor" if npmrc else "project-" + ("config" if kind == "configs" else kind) + "-editor"
            if not npmrc:
                step('await app.scroll("id:project-scroll",940)\n' + press("project-more-" + key)
                     + press(f"project-{kind}-{key}"))
            if module == "roadrunner" and kind == "configs":
                step(contains("RR primary") + 'await app.press("label:Ini")\n')
            step(contains(f"original={index}"))
            old = owned.read_bytes()
            if finder:
                with subprocess.Popen([*drive, "verify-finder-selection", original]) as verify:
                    step(press("config-reveal"))
                    assert verify.wait(timeout=115) == 0
                return
            for button, dialog in [("import", "open"), ("export", "save")]:
                for _ in range(2):
                    panel(button, "cancel-" + dialog + "-panel", base)
                step(contains(f"original={index}"))
            panel("import", "import-private-config", source)
            if remember:
                panel("import", "verify-site-open-folder", source)
            step(contains("imported=1") + press("config-save") + 'await app.wait(450)\n'
                 + f'await app.screenshot({json.dumps(str(shots / (kind + "-loaded.png")))})\n')
            assert owned.read_bytes() == old, "ConfSetup compares with the imported text"
            value = f"updated={index}\n"
            step(f'await app.paste("id:{editor}",{{text:" "}})\nawait app.keyboard.press("mod+a")\n'
                 + f'await app.paste("id:{editor}",{{text:{json.dumps(value)}}})\n' + contains(value.rstrip()))
            for dest in [owned.parent, exports]:
                panel("export", "export-private-config", dest)
                if remember:
                    panel("export", "verify-site-save-folder", dest)
                saved = dest / ("apache-custom." + ext)
                assert saved.is_file() and saved.read_text() == value, list(dest.iterdir())
                assert source.read_text() == "imported=1\n" and owned.read_bytes() == old
            if overwrite:
                existing = "existing=old\n"
                saved.write_text(existing)
                for action in ("Cancel", "Replace"):
                    step(press("config-export"))
                    subprocess.run([*drive, "export-private-config", exports], timeout=90, check=True)
                    subprocess.run([*drive, "runtime-overwrite-" + action, saved], timeout=90, check=True)
                    if action == "Cancel":
                        subprocess.run([*drive, "cancel-save-panel", base], timeout=90, check=True)
                    step('await app.waitUntil(()=>app.enabled("id:config-import"))')
                    assert saved.read_text() == (existing if action == "Cancel" else value)
                    assert source.read_text() == "imported=1\n" and owned.read_bytes() == old
            step(press("config-save") + contains("Success") + 'await app.wait(500)\n')
            assert owned.read_text() == value
            if npmrc:
                print(".npmrc isolated HOME, import comparison, both exports and save passed", flush=True)
                return
            step('await app.keyboard.press("escape")\n'
                 + f'await app.waitUntil(()=>!app.count("id:{editor}"))\n')
            if module == "roadrunner":
                assert (folder / ".rr.yaml").read_text() == "# RR primary\n"
            assert json.loads(records.read_text()) == [row]
            print(kind, "cancel twice, import baseline, same and separate directory exports, explicit save", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
    modules = [row["id"].split(".")[1] for row in entries if row.get("group") == "language"
               and row["id"] not in {"module.php", "module.php-fpm", "module.gradle"}]
    parser.add_argument("--module", choices=modules, default="node")
    parser.add_argument("--npmrc", action="store_true", help="Use a private HOME to verify Node user settings")
    parser.add_argument("--remember", action="store_true", help="Check the next native panel's initial directory")
    parser.add_argument("--overwrite", action="store_true", help="Decline and then confirm replacing a private export")
    parser.add_argument("--finder", action="store_true", help="Verify Finder selection independently")
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-runtime-files-", dir="/private/tmp") as tmp:
        if args.npmrc:
            if args.finder or args.module != "node":
                parser.error("--npmrc requires Node, without --finder")
            with patch.object(tempfile, "tempdir", str(Path(tmp).resolve())), \
                    tempfile.TemporaryDirectory(prefix="flyenv-profile-") as user:
                check(Path(tmp).resolve(), args.screenshots_dir.resolve(), False, "node",
                      user=Path(user).resolve(), remember=args.remember, overwrite=args.overwrite)
        else:
            check(Path(tmp).resolve(), args.screenshots_dir.resolve(), args.finder, args.module, remember=args.remember, overwrite=args.overwrite)
