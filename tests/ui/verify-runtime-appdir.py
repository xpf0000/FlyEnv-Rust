"""Check AppDir discovery, Node probe errors and the global npmrc in a fresh desktop HOME."""
import argparse
import json
import os
import runpy
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path)
parser.add_argument("--desktop-storage", action="store_true",
                    help="Create original Electron data, open it in NSH and check a second launch")
parser.add_argument("--locked-storage", action="store_true",
                    help="Hold the old IndexedDB lock before checking first import and restart")
args = parser.parse_args()
if args.locked_storage:
    args.desktop_storage = True
shots = args.screenshots_dir
if shots:
    shots = shots.resolve()
    shots.mkdir(parents=True, exist_ok=True)


def shot(name):
    return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(shots / (name + ".png")))})\n' if shots else ""


def program(file, body):
    file.parent.mkdir(parents=True)
    file.write_text("#!/bin/sh\n" + body + "\n")
    file.chmod(0o700)
    return quote(str(file), safe="")


def enter(module):
    return f'''await app.waitFor("id:nav-{module}")
await app.press("id:nav-{module}")
await app.waitFor("id:{module}-tabs")
await app.wait(450)
await app.press("id:tab-service")
await app.waitFor("id:service-actions-heading")
'''


with TemporaryDirectory(prefix="flyenv-profile-") as tmp:
    home = Path(tmp).resolve()
    profile = home / "Library/Application Support/PhpWebStudy"
    profile.mkdir(parents=True)
    if args.desktop_storage:
        db = root / "tests/parity/desktop-storage"
        helpers = runpy.run_path(str(db / "run.py"))
        (home / "demo").mkdir()
        fixture = dict(os.environ, FLYENV_IDB_FIXTURE=str(home), FLYENV_IDB_CASE="window",
                       HOME=str(home), CFFIXED_USER_HOME=str(home))
        subprocess.run([helpers["ELECTRON"], db / "Fixture.cjs"], env=fixture, check=True)
        sources = helpers["snapshot"](profile)
        assert sources
    entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
    visible = {e["id"][7:]: e["id"] in ("module.node", "module.bun")
               for e in entries if e["id"].startswith("module.")}
    if args.locked_storage:
        visible["startup-group"] = True
    saved = profile / "user.json"
    # A pre-bin selection is resolved only after the first successful scan.
    previous = {"path":str(home / "Library/PhpWebStudy/app/bun/1.2.23"),"version":"1.2.23"}
    server = {"bun":{"current":previous}} if args.desktop_storage else {}
    saved.write_text(json.dumps({"server":server,"setup":{"lang":"zh","theme":"light","accent":"#409eff",
        "common":{"showItem":visible},"redis":{"dirs":[]},"hosts":{"write":False},"custom":42}}))
    alternate = profile.parent / "FlyEnv/user.json"
    alternate.parent.mkdir()
    alternate.write_text("not the selected configuration")
    app = home / "Library/PhpWebStudy/app"
    releases = ["1.3.14", "1.2.23", "1.1.45"]
    bun = [program(app / "bun" / version / "bun", "echo " + version) for version in releases]
    skipped = program(home / "Library/FlyEnv/app/bun/5.0.0/bun", 'echo x > "$0.probed"; echo 5.0.0')
    good = program(app / "nodejs/v24.14.0/bin/node", "echo v24.14.0")
    bad = app / "node@22/bin/node"
    failed = program(bad, """if [ -f restored ]; then echo v22.23.3; exit 0; fi
echo 'dyld: Library not loaded: /fixture/libsimdjson.34.dylib' >&2
exit 134""")
    npmrc = home / ".npmrc"
    contents = "registry=https://registry.npmjs.org/\naudit=false\n"
    npmrc.write_text(contents)
    (app / ".npmrc").write_text("# wrong location\n")
    env = application_environment(home, home / "fnm", home / "nvm")
    env.update(HOME=str(home), ZDOTDIR=str(home), CFFIXED_USER_HOME=str(home))
    env.pop("FLYENV_DATA_ROOT")
    if args.desktop_storage:
        # The app's original choice, the PATH and the selected row are independent.
        links = app.parent / "env"
        links.mkdir()
        (links / "bun").symlink_to(app / "bun" / releases[0])
        (links / "dangling").symlink_to(home / "removed")
        (links / "file").write_text("not an installation")
        other = home / "Library/FlyEnv/env"
        other.mkdir()
        (other / "bun").symlink_to(app / "bun" / releases[1])
        source_link = (links / "bun").lstat()
        env["PATH"] += os.pathsep + str(links / "bun") + os.pathsep + str(app / "bun" / releases[2])
    if args.locked_storage:
        import fcntl

        # A second process owns the same byte-range lock as Chromium on macOS.
        with (profile / "IndexedDB/file__0.indexeddb.leveldb/LOCK").open("r+b") as lock:
            fcntl.lockf(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            with live_window("App.tsx", profile, env=env, private_profile=True, startup_timeout=1200) as steps:
                # Startup groups are the initial page. Its load may finish alongside preferences.
                steps('''await app.setViewport(1200,800)
await app.waitFor("id:group-add")
await app.waitFor("text:旧版 FlyEnv 数据正在使用中。请先退出占用数据的 FlyEnv，再重新打开新版。")
expect(app.enabled("id:group-add")).toBe(false)
''' + shot("startup-locked") + '''await app.waitFor("id:nav-bun")
await app.press("id:nav-bun")
await app.waitFor("id:bun-tabs")
await app.wait(400)
await app.press("id:tab-projects")
await app.waitFor("id:project-refresh")
await app.waitFor("text:旧版 FlyEnv 数据正在使用中。请先退出占用数据的 FlyEnv，再重新打开新版。")
expect(app.count("id:project-row-bun-legacy")).toBe(0)
''' + shot("bun-locked"))
            assert not (profile / "bun/projects.json").exists()
            assert not (profile / "startup-group/flyenv-startup-groups.json").exists()
            assert json.loads((profile / "desktop-storage/state.json").read_text())["indexedDb"] == "busy"
            assert json.loads(saved.read_text())["server"]["bun"]["current"] == previous
        assert helpers["snapshot"](profile) == sources
        print("PASS locked IndexedDB, deferred project creation and retained selection", flush=True)
    with live_window("App.tsx", profile, env=env, private_profile=True, startup_timeout=1200) as steps:
        if args.locked_storage:
            steps('''await app.waitFor("id:group-add")
await app.waitUntil(() => app.enabled("id:group-add"))
expect(app.texts().some(t => t.includes("旧版 FlyEnv 数据正在使用中"))).toBe(false)
''')
        steps('await app.setViewport(1200,800)\n' + enter("bun") +
              "".join(f'await app.waitFor("id:select-{key}",{{timeout:20000}})\n' for key in bun) +
              f'''expect(app.count("id:select-{skipped}")).toBe(0)
const rows = {json.dumps(bun)}.map(k => app.layout("id:select-"+k).y)
expect(rows[0]<rows[1] && rows[1]<rows[2]).toBe(true)
''' + shot("bun-service"))
        if args.desktop_storage:
            steps(f'''await app.waitFor("text:旧版备注")
expect(app.accessibility("id:select-{bun[1]}")?.selected).toBe(true)
expect(app.accessibility("id:select-{bun[0]}")?.selected).toBe(false)
await app.waitUntil(()=>app.enabled("id:environment-{bun[0]}"))
''' + shot("bun-note") + f'''await app.waitUntil(()=>app.accessibility("id:environment-{bun[0]}")?.label==="FlyEnv 设置的环境变量",{{timeout:5000}})
expect(app.accessibility("id:environment-{bun[1]}")?.label).toBe("添加到环境变量")
expect(app.accessibility("id:environment-{bun[2]}")?.label?.includes("目录已在 PATH 中")).toBe(true)
expect(app.count("id:repair-profiles")).toBe(0)
''' + '''await app.press("id:tab-projects")
await app.waitFor("id:project-row-bun-legacy")
await app.waitFor("text:旧版项目")
''' + shot("bun-projects"))
            assert json.loads(saved.read_text())["server"]["bun"]["current"] == previous
            assert json.loads((profile / "hosts/site-project.json").read_text()) == "tomcat"
        steps(enter("node") + f'''await app.waitFor("id:select-{good}",{{timeout:20000}})
const issue = "id:open-invalid-{failed}"
await app.waitFor(issue,{{timeout:20000}})
expect(app.count("id:select-{failed}")).toBe(0)
expect(app.enabled("id:environment-{failed}")).toBe(false)
await app.hover(issue)
await app.wait(850)
''' + shot("node-failed") + '''
const diagnostic = app.accessibility(issue)?.description ?? ""
expect(diagnostic.includes("./node -v")).toBe(true)
expect(diagnostic.includes("Library not loaded: /fixture/libsimdjson.34.dylib")).toBe(true)
expect(diagnostic.includes("exit status: 134")).toBe(true)
''' + f'''
await app.hover("id:details-{failed}")
await app.waitFor("id:command-alias-{failed}")
expect(app.enabled("id:command-path-{failed}")).toBe(false)
expect(app.enabled("id:command-alias-{failed}")).toBe(false)
await app.keyboard.press("escape")
''')
        selection = json.loads(saved.read_text())["server"]["node"]["current"]["bin"]
        assert selection and selection != str(bad)
        steps(f'''await app.press("id:tab-npmrc")
await app.waitFor("id:node-npmrc-editor")
await app.waitUntil(()=>{json.dumps(contents.splitlines())}.every(v=>app.texts().includes(v)),{{timeout:12000}})
expect(app.texts().includes("# wrong location")).toBe(false)
expect(app.enabled("id:config-save")).toBe(true)
''' + shot("node-npmrc"))
        bad.with_name("restored").touch()
        steps(f'''await app.press("id:tab-service")
await app.waitFor("id:service-refresh")
await app.press("id:service-refresh")
await app.waitFor("id:select-{failed}",{{timeout:20000}})
expect(app.count("id:open-invalid-{failed}")).toBe(0)
expect(app.count("id:select-{good}")).toBe(1)
expect(app.accessibility("id:select-{failed}")?.selected).toBe(false)
''' + shot("node-restored"))
        assert json.loads(saved.read_text())["server"]["node"]["current"]["bin"] == selection
    if args.desktop_storage:
        state = profile / "desktop-storage/state.json"
        projects = profile / "bun/projects.json"
        report = json.loads(state.read_text())
        assert report["indexedDb"] == report["localStorage"] == "complete"
        assert report["items"]["flyenv-bun-projects"] == "imported"
        assert report["items"]["PWS-HOST-TAB"] == "imported"
        before = state.stat().st_mtime_ns
        values = json.loads(projects.read_text())
        assert [p["id"] for p in values] == ["bun-legacy"]
        values[0]["comment"] = "新版备注已保留"
        projects.write_text(json.dumps(values, ensure_ascii=False))
        # Some releases recorded an obsolete wrapper as bin. The stored
        # installation and version still identify exactly one scanned row.
        previous["bin"] = str(home / "removed-wrapper/bun")
        user = json.loads(saved.read_text())
        user["server"]["bun"]["current"] = previous
        saved.write_text(json.dumps(user))
        with live_window("App.tsx", profile, env=env, private_profile=True, startup_timeout=1200) as steps:
            steps(enter("bun") + f'''await app.waitFor("text:旧版备注")
expect(app.accessibility("id:select-{bun[1]}")?.selected).toBe(true)
expect(app.accessibility("id:select-{bun[0]}")?.selected).toBe(false)
await app.press("id:tab-projects")
await app.waitFor("id:project-row-bun-legacy")
await app.waitFor("text:新版备注已保留")
expect(app.count("text:旧版项目")).toBe(0)
''')
        assert json.loads(saved.read_text())["server"]["bun"]["current"] == previous
        assert state.stat().st_mtime_ns == before
        assert (links / "bun").lstat().st_ino == source_link.st_ino
        assert (links / "bun").readlink() == app / "bun" / releases[0]
        assert not any((home / name).exists() for name in (".zshrc", ".bashrc"))
        assert not (profile / "command-env/env/bun").exists()
        assert helpers["snapshot"](profile) == sources
        print("PASS first window and restart, Electron sources unchanged", flush=True)
    assert json.loads(saved.read_text())["setup"]["custom"] == 42
    assert alternate.read_text() == "not the selected configuration"
    assert not (profile.parent / "FlyEnv-Native-PoC").exists()
    assert npmrc.read_text() == contents
    assert not (home / "Library/FlyEnv/app/bun/5.0.0/bun.probed").exists()
