"""Verify the first-run chooser on normal macOS AppKit windows and the committed private data."""
import argparse
import fcntl
import json
from pathlib import Path
import shutil
import tempfile

from native_window import live_window

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
screens = parser.parse_args().screenshots_dir.resolve()
screens.mkdir(parents=True, exist_ok=True)
prefs = "module-visibility.json"
base = {"startup-group", "hosts", "tools"}
php = {"php", "php-fpm", "apache", "nginx", "node", "mysql", "mariadb", "redis"}
node = {"node", "nginx", "mysql", "postgresql", "mongodb", "redis"}
wait = 'await app.waitFor("id:preset-php",{timeout:15000})\n'


def saved(home):
    return json.loads((home / prefs).read_text())


def capture(path):
    return "await app.screenshot(" + json.dumps(str(path)) + ")"


with tempfile.TemporaryDirectory(prefix="flyenv-first-run-") as tmp:
    home = Path(tmp)
    with live_window("App.tsx", home) as steps:
        steps(wait + '''await app.setViewport(1200,800)
expect(app.accessibility("id:preset-php").pressed).toBe("true")
expect(app.accessibility("id:preset-node").pressed).toBe("false")
expect(app.texts()).toContain("11 modules will be shown")
expect(app.count("id:nav-nginx")).toBe(0)
expect(app.count("id:terminal-open")).toBe(0)
await app.keyboard.press("escape")
await app.press("id:onboarding-backdrop", {position:{x:6,y:6}})
await app.waitFor("id:onboarding-apply")
''' + capture(home / "onboarding-wide.png"))
        assert saved(home)["onboardingVersion"] == 0 and not (home / "nginx").exists()
    # An unfinished choice must survive process exit while the gate remains required.
    with live_window("App.tsx", home) as steps:
        steps(wait + '''await app.press("id:preset-php")
await app.waitFor("text:3 modules will be shown")
await app.press("id:preset-node")
await app.waitFor("text:9 modules will be shown")
''')
        with (home / "module-visibility.lock").open("a+") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            steps('''await app.press("id:onboarding-apply")
await app.waitUntil(()=>app.texts().some(v=>v.includes("Could not save your module selection")))
expect(app.accessibility("id:preset-node").pressed).toBe("true")
expect(app.enabled("id:onboarding-apply")).toBe(true)
expect(app.count("id:sidebar")).toBe(0)
''')
            assert saved(home)["onboardingVersion"] == 0 and not (home / "nginx").exists()
        steps('await app.press("id:onboarding-apply")\nawait app.waitFor("id:sidebar")\n'
              'expect(app.count("id:nav-java")).toBe(0)\nawait app.waitFor("id:nginx-tabs")')
        profile = saved(home)
        assert profile["onboardingVersion"] == 1 and {k for k, v in profile["showItem"].items() if v} == base | node
    with live_window("App.tsx", home) as steps:
        steps('await app.waitFor("id:nginx-tabs")\nexpect(app.count("id:onboarding")).toBe(0)')
    shutil.copyfile(home / "onboarding-wide.png", screens / "onboarding-wide.png")
    print("Fresh gate, unfinished relaunch, base count, external locked write, same-choice retry and persisted relaunch passed", flush=True)

with tempfile.TemporaryDirectory(prefix="flyenv-custom-first-run-") as tmp:
    home = Path(tmp)
    initial = {"showItem": {"nginx": False, "future-plugin": False}, "onboardingVersion": 0}
    (home / prefs).write_text(json.dumps(initial))
    (home / "settings.json").write_text(json.dumps({"locale":"zh-CN","theme":"dark","accent":"#409eff"}))
    with live_window("App.tsx", home) as steps:
        steps(wait + 'await app.setViewport(860,640)\nawait app.waitFor("text:选择你常用的技术栈")\n' + capture(home / "onboarding-narrow.png"))
        steps('await app.press("id:onboarding-customize")\nawait app.waitFor("id:visible-hosts")\n'
              'expect(app.accessibility("id:tab-module").selected).toBe(true)\nexpect(app.count("id:nav-nginx")).toBe(0)')
    assert saved(home) == {**initial, "onboardingVersion": 1}
    assert not (home / "nginx").exists()
    shutil.copyfile(home / "onboarding-narrow.png", screens / "onboarding-narrow.png")
    print("Chinese dark appearance, customize destination and preservation of hidden and unknown keys passed",flush=True)

with tempfile.TemporaryDirectory(prefix="flyenv-all-first-run-") as tmp:
    home = Path(tmp)
    with live_window("App.tsx", home) as steps:
        steps(wait + 'await app.press("id:onboarding-all")\nawait app.waitFor("id:nginx-tabs")')
    profile = saved(home)
    assert profile["onboardingVersion"] == 1 and len(profile["showItem"]) > 30 and all(profile["showItem"].values())
    assert base | node | php <= profile["showItem"].keys()

with tempfile.TemporaryDirectory(prefix="flyenv-existing-first-run-") as tmp:
    home = Path(tmp)
    appearance = '{"locale":"en","theme":"light","accent":"#409eff"}'
    (home / "settings.json").write_text(appearance)
    with live_window("App.tsx", home) as steps:
        steps('await app.waitFor("id:nginx-tabs")\nexpect(app.count("id:onboarding")).toBe(0)')
    assert saved(home) == {"showItem": {}, "onboardingVersion": 1} and (home / "settings.json").read_text() == appearance
    print("Show all and existing installation without prior onboarding marker passed", flush=True)

for action, destination in (("apply", "nginx-tabs"), ("all", "nginx-tabs"), ("customize", "visible-hosts")):
    with tempfile.TemporaryDirectory(prefix="flyenv-repaired-onboarding-") as tmp:
        home = Path(tmp)
        (home / prefs).write_text("{")
        with live_window("App.tsx", home) as steps:
            steps('await app.waitFor("id:visibility-reload")\nexpect(app.count("id:nav-nginx")).toBe(0)')
            assert (home / prefs).read_text() == "{"
            (home / prefs).write_text('{"showItem":{},"onboardingVersion":0}')
            steps('await app.press("id:visibility-reload")\n' + wait
                  + 'expect(app.count("id:sidebar")).toBe(0)')
            assert not (home / "nginx").exists()
            steps(f'await app.press("id:onboarding-{action}")\nawait app.waitFor("id:{destination}")')
        assert saved(home)["onboardingVersion"] == 1
        if action == "customize":
            assert not (home / "nginx").exists()
        print("Repaired first-run read and", action, "reached", destination, flush=True)
