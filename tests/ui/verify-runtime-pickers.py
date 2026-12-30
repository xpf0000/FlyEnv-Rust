"""Drive AppKit directory registration, replacement and project environment picking on macOS."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile
from urllib.parse import quote

from native_window import foreground_host, live_window
from node_window import application_environment, show_node_navigation


def ready(name):
    return f'await app.waitUntil(()=>app.count("id:{name}") && app.enabled("id:{name}"),{{timeout:24000}})\n'


def press(name):
    return ready(name) + f'await app.press("id:{name}")\n'


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:24000}})\n'


def field(name, value):
    return f'await app.clear("id:{name}")\nawait app.type("id:{name}",{json.dumps(value)})\n'


def picture(file):
    return 'await app.wait(300)\n' + f'await app.screenshot({json.dumps(str(file))})\n'


def prepare(root, module):
    data = root / "app"
    data.mkdir()
    show_node_navigation(data)
    visibility = data / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update({"node": False, module: True})
    visibility.write_text(json.dumps(flags))
    env = application_environment(root, root / "fnm", root / "nvm")
    env.update(HOME=str(root), CFFIXED_USER_HOME=str(root), ZDOTDIR=str(root), SDKMAN_DIR=str(root / "sdkman"))
    for name in [module, "maven"] if module == "java" else [module]:
        owner = data / name
        owner.mkdir()
        (owner / "initialized").touch()
        (owner / "preferences.json").write_text(json.dumps(dict(dirs=[], selected="", notes={})))
    if module == "java":
        cache = data / "maven/cache"
        cache.mkdir()
        row = {"version": "3.9.16", "url": "https://dlcdn.apache.org/maven/maven-3/3.9.16/binaries/apache-maven-3.9.16-bin.tar.gz"}
        (cache / "versions-mac-arm64.json").write_text(json.dumps([row]))
    (root / "Runtime-Input.ini").write_text("value=1\n")
    (root / ".runtime-visible.ini").write_text("hidden=1\n")
    driver = root / "driver"
    subprocess.run(["/usr/bin/swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", driver],
                   check=True, timeout=120)
    return data, env, driver


def choose(step, drive, control, target=None, file=False):
    step(press(control))
    action = ("import-private-config" if file else "choose-private-folder") if target else "cancel-open-panel"
    subprocess.run([*drive, action, target or drive[0].parent], timeout=90, check=True)
    step(ready(control))


def scan_folders(step, drive, module, shots):
    root = drive[0].parent
    source = root / "app" / module / "preferences.json"
    launcher, prefix = {"java": ("java", "openjdk version "), "maven": ("mvn", "Apache Maven "),
                        "gradle": ("gradle", "Gradle "), "node": ("node", "v")}[module]
    candidates = []
    for version in ["7.10.1", "7.9.2"]:
        folder = root / f"FlyEnv-Positive-{module}-{version}"
        exe = folder / "bin" / launcher
        exe.parent.mkdir(parents=True)
        identity = f'"{version}"' if module == "java" else version
        exe.write_text(f"#!/bin/sh\necho '{prefix}{identity}'\n")
        exe.chmod(0o755)
        candidates.append((folder, "select-" + quote(str(exe), safe="")))
    (first, old), (second, new) = candidates
    close = press("close-scan-directories") + 'await app.waitUntil(()=>!app.count("id:scan-directories"))\n'
    step(ready("service-refresh") + press("service-directories"))
    previous = source.read_bytes()
    for _ in range(2):
        choose(step, drive, "add-scan-directory")
    assert source.read_bytes() == previous
    choose(step, drive, "add-scan-directory", first)
    step(wait("remove-scan-directory-0") + picture(shots / f"{module}-add.png"))
    assert json.loads(source.read_text())["dirs"] == [str(first)]
    step(close + wait(old))
    if module == "maven":
        step(press("tab-static") + wait("catalog-refresh"))
    step(press("service-directories"))
    choose(step, drive, "replace-scan-directory-0", second)
    assert json.loads(source.read_text())["dirs"] == [str(second)]
    step(close)
    if module == "maven":
        step('expect(app.accessibility("id:tab-static")?.selected).toBe(true)\n'
             + picture(shots / "maven-static-retained.png") + press("tab-local"))
    step(wait(new) + f'await app.waitUntil(()=>!app.count("id:{old}"))\n' + picture(shots / f"{module}-changed.png"))
    step(press("service-directories") + press("remove-scan-directory-0")
         + 'await app.waitUntil(()=>!app.count("id:remove-scan-directory-0"))\n' + close
         + f'await app.waitUntil(()=>!app.count("id:{new}"),{{timeout:22000}})\n')
    assert json.loads(source.read_text())["dirs"] == []
    print(module, "AppKit cancel twice, add, replace, remove and rescan confirmed", flush=True)


def project_picker(step, drive, module, shots):
    root = drive[0].parent
    folder = root / "FlyEnv-Positive-project"
    folder.mkdir()
    file = module in {"roadrunner", "swoole-cli"}
    picked = root / "Runtime-Input.ini" if file else folder
    record = root / "app" / module / "projects.json"
    before = record.read_bytes() if record.exists() else None
    step(press("tab-projects") + press("project-add") + wait("project-directory")
         + field("project-directory", str(folder)) + 'await app.scroll("id:project-editor-fields",760)\n'
         + press("project-env-mode-file") + field("project-env-file", "before.env"))
    for _ in range(2):
        choose(step, drive, "project-env-choose")
        step('expect(app.value("id:project-env-file")).toBe("before.env")\n')
    choose(step, drive, "project-env-choose", picked, file=file)
    step(f'expect(app.value("id:project-env-file")).toBe({json.dumps(str(picked))})\n'
         + f'expect(app.value("id:project-directory")).toBe({json.dumps(str(folder))})\n'
         + picture(shots / f"{module}-env.png") + press("project-cancel")
         + 'await app.waitUntil(()=>!app.count("id:project-env-choose"))\n')
    assert (record.read_bytes() if record.exists() else None) == before
    assert not (folder / ".flyenv").exists() and (root / "Runtime-Input.ini").read_text() == "value=1\n"
    print(module, "environment selector returned the expected", "file" if file else "folder", flush=True)


def verify(base, module, shots):
    home, env, driver = prepare(base, module)
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=False) as step:
        drive = [driver, *foreground_host()]
        step(press("nav-" + module))
        if module in ("node", "gradle", "java"):
            step(press("tab-service"))
            scan_folders(step, drive, module, shots)
        if module == "java":
            previous = (home / "java/preferences.json").read_bytes()
            step(press("tab-maven") + wait("tab-local"))
            scan_folders(step, drive, "maven", shots)
            assert (home / "java/preferences.json").read_bytes() == previous
        if module != "gradle":
            project_picker(step, drive, module, shots)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--module", choices=["node", "gradle", "java", "roadrunner", "swoole-cli"], required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-runtime-files-", dir="/private/tmp") as tmp:
        verify(Path(tmp).resolve(), args.module, args.screenshots_dir.resolve())
