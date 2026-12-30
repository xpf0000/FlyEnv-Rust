"""Verify the production preference import through the macOS AppKit file chooser."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window

HERE = Path(__file__).resolve().parent
HOST = "nsh-app-flyenv-native-macos-host"
IMPORT = "legacy-preferences"


def wait(test_id):
    return f'await app.waitFor("id:{test_id}", {{timeout: 16000}})\n'


def press(test_id):
    return wait(test_id) + f'await app.press("id:{test_id}")\n'


def until_text(text):
    return f'await app.waitUntil(() => app.texts().includes({json.dumps(text)}), {{timeout: 16000}})\n'


def screenshot(output, name):
    return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(output / (name + ".png")))})\n'


def viewport(width, height):
    return (f'await app.setViewport({width}, {height})\n'
            'const size = app.window("main").state()?.contentBounds.size\n'
            f'expect(size?.width).toBe({width})\nexpect(size?.height).toBe({height})\n')


def choose(step, helper, source, *, control=IMPORT + "-choose", action="import-private-legacy-preferences"):
    command = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in command.splitlines() if len(line.split(None, 2)) == 3]
    entries = (["run", "App.tsx"], ["run", "tests/ui/LegacyImportCapture.tsx"])
    runners = {pid for pid, parent, args in rows if parent == str(os.getpid())
               and Path(args.split()[0]).name == "nsh" and args.split()[1:3] in entries}
    [pid] = [pid for pid, parent, args in rows if parent in runners
             and f"/{HOST} --dev-server " in args and "--app-id com.flyenv.native.poc" in args]
    with subprocess.Popen([helper, pid, HOST, action, source]) as panel:
        step(press(control))
        assert panel.wait(timeout=25) == 0, f"Native Open panel helper returned {panel.returncode}"
    paths = [str(source), str(source).removeprefix("/private")]
    step(f'await app.waitUntil(() => {json.dumps(paths)}.some(path => app.texts().includes(path)), '
         '{timeout: 16000})\n')


def preview(step, helper, source, entry, onboarding):
    step(press(entry) + wait(IMPORT + "-dialog"))
    choose(step, helper, source)
    step(wait(IMPORT + "-preview") + wait(IMPORT + "-apply")
         + until_text("Language · en → zh-CN") + until_text("Theme · light → dark")
         + until_text("Nginx · Hide")
         + until_text("The previous module setup is complete." if onboarding
                      else "Your existing module visibility choices take precedence."))


def verify(base, output, original):
    source = base / "original-profile/user.json"
    source.parent.mkdir()
    if original:
        writer = HERE.parent / "parity/legacy-preferences/WriteCopy.cjs"
        env = dict(os.environ, HOME=str(base), CFFIXED_USER_HOME=str(base))
        subprocess.run([original / "node_modules/.bin/electron", writer, original, source.parent],
                       check=True, env=env, timeout=45)
        print("Pinned original Electron ConfigManager wrote the disposable profile", flush=True)
    else:
        source.write_text(json.dumps({"moduleOnboardingVersion": 1, "setup": {
            "lang": "zh", "theme": "dark", "common": {"showItem": {"nginx": False, "hosts": True}},
        }}, indent=2) + "\n")
    before = source.read_bytes()
    helper = base / "drive-panel"
    subprocess.run(["/usr/bin/swiftc", HERE / "packaged-application.swift", "-o", helper],
                   check=True, timeout=120)
    private_user = base / "user"
    private_user.mkdir()
    user = str(private_user)
    env = dict(os.environ, HOME=user, CFFIXED_USER_HOME=user, ZDOTDIR=user,
               NSH_HOME=os.environ.get("NSH_HOME", str(Path.home() / ".nsh")),
               NSH_CACHE=os.environ.get("NSH_CACHE", str(Path.home() / "Library/Caches/nsh")),
               CARGO_HOME=os.environ.get("CARGO_HOME", str(Path.home() / ".cargo")),
               RUSTUP_HOME=os.environ.get("RUSTUP_HOME", str(Path.home() / ".rustup")),
               FLYENV_DATA_ROOT=str(base / "empty-legacy-root"), LANG="en_US.UTF-8")

    for entry, onboarding in (("onboarding-legacy-preferences", True), ("settings-legacy-preferences", False)):
        owner = "onboarding" if onboarding else "settings"
        home = base / owner
        home.mkdir()
        appearance = home / "settings.json"
        visibility = home / "module-visibility.json"
        appearance.write_text('{"locale":"en","theme":"light","accent":"#409eff"}\n')
        visibility.write_text(json.dumps({"onboardingVersion": int(not onboarding),
                                          "showItem": {} if onboarding else {"hosts": False}}))
        initial = appearance.read_bytes(), visibility.read_bytes()
        with live_window("App.tsx" if onboarding else "tests/ui/LegacyImportCapture.tsx", home, env=env, startup_timeout=900, background=False) as step:
            if not onboarding:
                step(press("nav-settings") + press("tab-base"))
            step(wait(entry) + viewport(1200, 800) + screenshot(output, f"{owner}-en-1200-light-entry"))
            preview(step, helper, source, entry, onboarding)
            step(screenshot(output, f"{owner}-en-1200-light-preview") + press(IMPORT + "-cancel")
                 + f'await app.waitUntil(() => !app.shows("id:{IMPORT}-dialog"))\n' + wait(entry))
            assert (appearance.read_bytes(), visibility.read_bytes()) == initial
            assert source.read_bytes() == before
            print(f"{owner}: AppKit picker, preview and cancellation preserved all preference bytes", flush=True)
            preview(step, helper, source, entry, onboarding)
            step(press(IMPORT + "-apply"))
            if onboarding:
                step(wait("sidebar") + 'expect(app.count("id:onboarding")).toBe(0)\n' + press("nav-settings"))
            else:
                step(wait(IMPORT + "-complete") + until_text("偏好已导入")
                     + screenshot(output, "settings-zh-1200-dark-complete") + press(IMPORT + "-cancel"))
            step(wait("settings-language") + until_text("zh - 中文-简体") + until_text("暗色")
                 + 'expect(app.count("id:nav-nginx")).toBe(0)\n'
                 + f'expect(app.count("id:nav-hosts")).toBe({int(onboarding)})\n'
                 + screenshot(output, f"{owner}-zh-1200-dark-applied"))
            applied = (json.loads(appearance.read_text()), json.loads(visibility.read_text()))
            assert (applied[0]["locale"], applied[0]["theme"]) == ("zh-CN", "dark")
            assert applied[1]["onboardingVersion"] == 1
            assert applied[1]["showItem"] == {"nginx": False, "hosts": onboarding}
        with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
            step(press("nav-settings") + wait("settings-language") + until_text("zh - 中文-简体") + until_text("暗色")
                 + 'expect(app.count("id:onboarding")).toBe(0)\nexpect(app.count("id:nav-nginx")).toBe(0)\n'
                 + f'expect(app.count("id:nav-hosts")).toBe({int(onboarding)})\n')
            if not onboarding:
                step(viewport(800, 640) + screenshot(output, "settings-zh-800-dark-reopened"))
            assert (json.loads(appearance.read_text()), json.loads(visibility.read_text())) == applied
            assert source.read_bytes() == before
        print(f"{owner}: Chinese dark appearance, module visibility and onboarding state survived relaunch", flush=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--screenshots-dir", type=Path, required=True)
    cli.add_argument("--original", type=Path, help="Original FlyEnv checkout with Electron dependencies")
    args = cli.parse_args()
    screenshots = args.screenshots_dir.resolve()
    screenshots.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-legacy-preferences-", dir="/tmp") as scratch:
        verify(Path(scratch).resolve(), screenshots, args.original.resolve() if args.original else None)
