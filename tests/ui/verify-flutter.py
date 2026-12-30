"""Exercise an unpacked official Flutter SDK in private macOS AppKit windows."""
import argparse
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import foreground_host, live_window
from node_window import application_environment, show_node_navigation

ui = runpy.run_path(str(Path(__file__).with_name("verify-bun-deno.py")))
press, wait, label = (ui[k] for k in ("press", "wait", "label"))


def isolated_environment(base, sdk, android):
    env = application_environment(base, base / "fnm", base / "nvm")
    for key in list(env):
        if key.startswith(("ADB_", "ANDROID_", "JAVA_", "GRADLE_", "FLUTTER_", "FLYENV_FLUTTER_",
                           "DART_", "PUB_", "XDG_")):
            del env[key]
    env["PATH"] = os.pathsep.join(path for path in env["PATH"].split(os.pathsep)
                                  if not any((Path(path) / exe).exists() for exe in ("adb", "flutter")))
    if shutil.which("adb", path=env["PATH"]):
        raise RuntimeError("Refusing to use a host adb")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base), ZDOTDIR=str(base), CI="true",
               LANG="en_US.UTF-8", LC_ALL="en_US.UTF-8",
               XDG_CONFIG_HOME=str(base / ".config"), GRADLE_USER_HOME=str(base / ".gradle"),
               PUB_CACHE=str(base / ".pub-cache"), JAVA_HOME=str(base / "jdk"),
               ANDROID_HOME=str(android), ANDROID_SDK_ROOT=str(android),
               ANDROID_USER_HOME=str(base / ".android"), ADB_SERVER_SOCKET="localfilesystem:" + str(base / "adb"),
               FLUTTER_ROOT=str(sdk), FLUTTER_SUPPRESS_ANALYTICS="true", DART_SUPPRESS_ANALYTICS="true")
    # General starts flutter doctor automatically. Disable mobile device discovery in the private CLI.
    (base / ".flutter_settings").write_text(json.dumps({
        "enable-ios": False, "enable-android": False, "analytics": False,
    }))
    return env


def check_android(step, base, home, android, capture):
    profile = home / "command-env/profiles/.zshrc"
    step(press("tab-android") + wait("flutter-android-missing") + wait("flutter-android-check-sdk")
         + 'expect(app.enabled("id:flutter-android-open-sdk")).toBe(false)\n'
         + check_table_height() + capture("android-missing"))
    android.mkdir(parents=True)
    step(press("flutter-android-refresh")
         + 'await app.waitUntil(()=>app.enabled("id:flutter-android-open-sdk") && '
           '!app.count("id:flutter-android-missing"),{timeout:20000})\n' + capture("android"))
    fix = (press("flutter-android-all") + 'await app.wait(200)\n'
           + 'await app.waitUntil(()=>app.enabled("id:flutter-android-all"),{timeout:20000})\n')
    # Missing platform-tools must preserve the independent SDK profile update.
    step(fix + capture("android-partial"))
    lines = [f'export {name}="{android}"' for name in ("ANDROID_HOME", "ANDROID_SDK_ROOT")]
    assert profile.read_text().strip().splitlines() == lines, profile.read_text()
    (android / "platform-tools").mkdir()
    step(fix + capture("android-fixed"))
    lines.append(f'export PATH="{android}/platform-tools:$PATH"')
    content = profile.read_text()
    assert content.strip().splitlines() == lines, content
    step(fix)
    assert profile.read_text() == content
    assert not profile.with_name(".bashrc").exists()
    assert not (base / ".zshrc").exists()
    for _ in range(5):
        step('for(let i=0;i<40 && !app.enabled("id:flutter-android-doctor-copy");i++) await app.wait(500)\n')
    step('await app.waitUntil(()=>app.enabled("id:flutter-android-doctor-copy"),{timeout:24000})\n')
    step(press("flutter-android-doctor-copy") + 'await app.wait(400)\n')
    report = subprocess.check_output(["/usr/bin/pbpaste"], text=True)
    assert "Flutter" in report and len(report.splitlines()) > 1
    step(wait("flutter-android-doctor-raw")
         + 'expect(app.value("id:flutter-android-doctor-raw")===' + json.dumps(report) + ').toBe(true)\n')
    print("Clipboard matches the full doctor report", len(report), flush=True)
    # Keep the scroll viewport's center above Doctor's nested read-only editor.
    # Otherwise the next wheel event scrolls its log instead of the toolchain.
    step(wait("flutter-android-devices") + label("ADB: -") + """
await app.wait(2500)
const scroll = "id:flutter-android-scroll"
expect(app.layout("id:flutter-android-devices-table").height).toBeGreaterThan(98)
await app.scroll(scroll, app.layout("id:flutter-android-devices").y - 155)
""" + capture("android-adb") + wait("flutter-android-doctor-raw") + """
await app.scroll(scroll, app.layout("id:flutter-android-doctor-raw").y - 535)
""" + capture("android-doctor") + """
await app.scroll(scroll, 820)
await app.waitUntil(() => {
  const output = app.layout("id:flutter-android-output")
  const panel = app.layout(scroll)
  return output && panel && output.y > panel.y && output.y + output.height <= panel.y + panel.height
}, {timeout:5000})
expect(app.enabled("id:flutter-android-open")).toBe(false)
""" + label("Flutter Quick Actions") + capture("android-quick"))


def check_table_height():
    # A nested horizontal Scroll can expose off-screen rows to automation while clipping them visually.
    return """
await app.waitUntil(() => {
  const table = app.layout("id:flutter-android-readiness-table")
  const last = app.layout("id:flutter-android-check-gradle")
  return table && last && table.height >= 8 * 49 && last.y + last.height <= table.y + table.height + 1
}, {timeout:4000})
"""


def choose_directory(step, helper, folder):
    pid, host = foreground_host()
    folder.mkdir()
    with subprocess.Popen([helper, pid, host, "choose-private-folder", folder]) as panel:
        step(press("flutter-project-directory-choose"))
        if panel.wait(timeout=20):
            raise RuntimeError(f"Native directory chooser failed ({panel.returncode})")


def check_projects(step, helper, owner, sdk, version, locale, capture):
    field = ui["field"]
    folder = helper.parent / ("FlyEnv-Positive-Projects-" + locale)
    name = "native_demo"
    project = folder / name
    storage = owner / "projects.json"
    binary = sdk / "bin/flutter"
    option = "Flutter " + version + "  —  " + str(binary)
    step(press("tab-projects") + wait("flutter-project-new") + press("flutter-project-new")
         + wait("flutter-project-create") + label("Create Flutter Project" if locale == "en" else "创建 Flutter 项目")
         + field("flutter-project-name", "Native-Demo")
         + 'expect(app.value("id:flutter-project-name")).toBe("native_demo")\n'
         + 'expect(app.enabled("id:flutter-project-submit")).toBe(false)\n'
         + press("tab-plugin") + capture("create-plugin") + press("tab-app"))
    choose_directory(step, helper, folder)
    step(f'await app.waitUntil(()=>app.value("id:flutter-project-directory")==={json.dumps(str(folder))})\n'
         + capture("create") + 'await app.scroll("id:flutter-project-scroll",420)\n'
         + press("flutter-project-sdk"))
    # The cold SDK can hold its startup lock while the General tab runs
    # doctor. Keep the popup open and assert that the pending scan populates it.
    step(f'await app.waitFor({json.dumps("text:" + option)},{{timeout:27600}})\n')
    step(f'await app.press({json.dumps("text:" + option)})\n'
         + capture("create-sdk") + press("flutter-project-submit"))
    # Real Flutter create and pub commands can exceed the 30s attached-test deadline.
    deadline = time.monotonic() + 180
    while time.monotonic() < deadline:
        if storage.is_file() and json.loads(storage.read_text()):
            break
        time.sleep(1)
    step('await app.waitUntil(()=>!app.count("id:flutter-project-create"),{timeout:5000})\n'
         + label(name) + capture("registered"))
    [row] = json.loads(storage.read_text())
    assert row["path"] == str(project) and row["isService"] is False, row
    assert row["binBin"] == str(binary) and row["binVersion"] == version, row
    pubspec = project / "pubspec.yaml"
    original = pubspec.read_text()
    assert "name: native_demo" in original and (project / "lib/main.dart").is_file()
    auto_label = ("System / PATH flutter (default)" if locale == "en"
                  else "未在版本管理中发现 Flutter，将使用 PATH 中的 flutter。")

    def open_editor():
        step(press("project-more-" + row["id"]) + press("project-flutter-edit-" + row["id"])
             + wait("flutter-project-edit")
             + label("Flutter Project Settings" if locale == "en" else "Flutter 项目设置"))
        step('await app.waitUntil(()=>app.enabled("id:flutter-project-preview"),{timeout:24000})\n'
             + label(auto_label))

    closed = 'await app.waitUntil(()=>!app.count("id:flutter-project-edit"),{timeout:26000})\n'
    open_editor()
    step('expect(app.value("id:flutter-project-name")).toBe("native_demo")\n'
         + capture("edit") + field("flutter-project-name", "discard_changes")
         + press("flutter-project-close") + closed)
    assert pubspec.read_text() == original and json.loads(storage.read_text()) == [row]
    open_editor()
    step(field("flutter-project-name", "native_updated") + press("flutter-project-sdk")
         + label(option) + f'await app.press({json.dumps("text:" + option)})\n'
         + press("flutter-project-preview") + wait("flutter-project-preview-close")
         + label("/native_updated/") + capture("preview"))
    assert pubspec.read_text() == original
    step(press("flutter-project-preview-close") + press("flutter-project-submit"))
    step(closed + capture("saved"))
    assert "name: native_updated" in pubspec.read_text()
    [saved] = json.loads(storage.read_text())
    assert saved["id"] == row["id"] and saved["path"] == str(project)
    assert saved["binBin"] == str(binary) and saved["isService"] is False
    open_editor()
    step(press("flutter-project-submit"))
    step(closed + capture("automatic"))
    [automatic] = json.loads(storage.read_text())
    assert automatic["id"] == row["id"] and automatic["path"] == str(project)
    assert all(automatic[k] == "" for k in ["binBin", "binVersion", "binPath"]), automatic
    assert "name: native_updated" in pubspec.read_text()

    # Exercise an existing package in the edit drawer. A freshly generated
    # project with no selected dependencies only contains the SDK entry.
    manifest = pubspec.read_text()
    assert "\ndependencies:\n" in manifest
    declared = manifest.replace("\ndependencies:\n", "\ndependencies:\n  path: any\n", 1)
    pubspec.write_text(declared)
    open_editor()
    step(wait("flutter-dev-1") + """
const scroller = "id:flutter-project-scroll"
const toggle = "id:flutter-dev-1"
await app.scroll(scroller, app.layout(toggle).y - 350)
await app.waitUntil(() => {
  const area = app.layout(scroller), control = app.layout(toggle)
  return control.y > area.y && control.y + control.height <= area.y + area.height
})
expect(app.accessibility(toggle).label).toBe("path dev")
expect(String(app.accessibility(toggle).checked)).toBe("false")
""" + label("prod") + label("dev") + capture("dependency-prod") + press("flutter-dev-1") + """
await app.waitUntil(() => String(app.accessibility(toggle).checked) === "true")
""" + label("prod") + label("dev") + capture("dependency-dev")
         + press("flutter-project-close") + closed)
    assert pubspec.read_text() == declared and json.loads(storage.read_text()) == [automatic]


def verify(base, sdk, shots, locale, width, theme, helper):
    home = base / "app"
    owner = home / "flutter"
    owner.mkdir(parents=True)
    binary = sdk / "bin/flutter"
    version = json.loads((sdk / "bin/cache/flutter.version.json").read_text())
    (owner / "initialized").touch()
    (owner / "preferences.json").write_text(json.dumps({
        "dirs": [str(sdk)], "notes": {}, "selected": str(binary),
    }))
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    prefs = json.loads(visibility.read_text())
    prefs["showItem"].update({"node": False, "flutter": True})
    visibility.write_text(json.dumps(prefs))
    (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff")))
    android = base / "Library/Android/sdk"
    env = isolated_environment(base, sdk, android)

    def capture(state):
        def screenshot(name):
            path = shots / f"{locale}-{name}.png"
            return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(path))})\n'
        shot = screenshot(state)
        if width == 1200 and state in ("general", "android-missing"):
            shot += """
await app.setViewport(960,800)
await app.waitUntil(()=>app.layout("id:sidebar")?.width===280)
"""
            if state == "general":
                shot += """
const commands = app.layout("id:flutter-commands")
const doctor = app.layout("id:flutter-cmd-doctor-cmd")
expect(doctor.width).toBeGreaterThan(32)
expect(doctor.x + doctor.width).toBeLessThan(Math.min(960, commands.x + commands.width) + 1)
"""
            else:
                shot += """
const detected = app.layout("id:flutter-android-detected")
expect(detected.width).toBeGreaterThan(64)
expect(detected.x + detected.width).toBeLessThan(960)
""" + check_table_height()
            shot += screenshot(state + "-960") + 'await app.setViewport(1200,800)\n'
        return shot

    with live_window("App.tsx", home, env=env, startup_timeout=1200, background=helper is None) as step:
        step(f'await app.setViewport({width},800)\n' + press("nav-flutter") + wait("flutter-general"))
        if helper:
            check_projects(step, helper, owner, sdk, version["frameworkVersion"], locale, capture)
            return
        # A cold SDK may hold the startup lock while doctor is fetching its
        # dependencies. Keep each NSH attachment below its 30-second timeout.
        wanted = json.dumps(version["frameworkVersion"])
        for _ in range(3):
            step(f'for(let i=0;i<40 && !app.texts().includes({wanted});i++) await app.wait(500)\n')
        step(label(version["frameworkVersion"]) + label(version["channel"]) + label("/flutter.*bin.*flutter$/"))
        # Doctor may fetch Flutter's own pub dependencies while holding the SDK lock.
        # The native runner gives each attached test 30 seconds, doctor gets 120.
        for _ in range(5):
            step('for(let i=0;i<40 && !app.enabled("id:flutter-doctor-refresh");i++) await app.wait(500)\n')
        step('await app.waitUntil(()=>app.enabled("id:flutter-doctor-refresh"),{timeout:23000})\n'
             + capture("general") + press("flutter-search-toggle") + wait("flutter-search-list")
             + capture("search") + press("flutter-search-toggle"))
        step(press("flutter-run-channel-list")
             + 'await app.waitFor("text:/Flutter channels/",{timeout:23000})\n' + capture("channels"))
        step(press("flutter-clear") + 'expect(app.enabled("id:flutter-clear")).toBe(false)\n')
        for tab, command in (("pub", "pub-get"), ("build", "build-apk"), ("quality", "analyze")):
            button = "flutter-run-" + command
            step(press("flutter-cmd-" + tab) + wait(button)
                 + f'expect(app.enabled("id:{button}")).toBe(false)\n' + capture(tab))
        step(press("flutter-cmd-doctor-cmd") + wait("flutter-run-doctor") + press("tab-projects")
             + wait("project-add") + label("Flutter Projects" if locale == "en" else "Flutter 项目")
             + capture("projects") + press("tab-service") + wait("select-" + quote(str(binary), safe=""))
             + capture("service"))
        check_android(step, base, home, android, capture)
        step(press("tab-versions") + wait("tab-stable") + wait("static-catalog")
             + 'expect(app.count("id:tab-brew")).toBe(0)\nexpect(app.count("id:tab-port")).toBe(0)\n')
        stable = label("/^Flutter-[0-9]+[.][0-9]+[.][0-9]+$/")
        step(stable + capture("stable") + press("tab-beta") + label("/^Flutter-.*pre$/")
             + capture("beta") + press("tab-stable") + stable)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sdk", type=Path, required=True, help="Root of an unpacked official SDK")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--projects-only", action="store_true",
                        help="Exercise native folder selection and project drawers (requires macOS Accessibility)")
    args = parser.parse_args()
    source = args.sdk.resolve(strict=True)
    if not os.access(source / "bin/flutter", os.X_OK) or not (source / "bin/cache/flutter.version.json").is_file():
        parser.error("--sdk must contain bin/flutter and bin/cache/flutter.version.json")
    shots = args.screenshots_dir.resolve()
    shots.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-flutter-", dir="/private/tmp") as tmp:
        root = Path(tmp).resolve()
        helper = None
        if args.projects_only:
            helper = root / "choose-folder"
            source_file = Path(__file__).with_name("packaged-application.swift")
            subprocess.run(["/usr/bin/swiftc", source_file, "-o", helper], check=True, timeout=120)
        sdk = root / "flutter"
        # APFS clone protects the original SDK's cache and git state without a second download.
        subprocess.run(["/bin/cp", "-cR", str(source), str(sdk)], check=True)
        for locale, width, theme in [("en", 1200, "light"), ("zh-CN", 900, "dark")]:
            verify(root / locale, sdk, shots, locale, width, theme, helper)
