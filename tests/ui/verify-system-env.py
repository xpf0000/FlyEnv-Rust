"""Real macOS Tools window, disposable HOME. Pass individual case names to resume."""
import json
import shutil
import subprocess
import sys
from pathlib import Path
from native_window import live_window, root
from node_window import application_environment

out = root / "docs/v1/evidence/macos/system-env"
out.mkdir(parents=True, exist_ok=True)
base = Path("/tmp/flyenv-system-env-proof")
profile = base / ".zshrc"
original = "export SAMPLE=one\n"
changed = "export SAMPLE='测试 two'\n"
system = Path("/etc/paths")


def press(name):
    return f'await app.press("id:env-{name}")\n'


def wait(name):
    return f'await app.waitFor("id:env-{name}")\n'


def edit(path=profile):
    return press("edit-" + str(path)) + wait("editor") + 'await app.wait(350)\n'


def check(text):
    return f'await app.waitUntil(()=>app.value("id:env-editor")==={json.dumps(text)})\n'


def close():
    return press("close") + 'await app.waitUntil(()=>!app.count("id:env-editor"))\nawait app.wait(300)\n'


def replace():
    return ('await app.paste("id:env-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
            f'await app.paste("id:env-editor",{{text:{json.dumps(changed)}}})\n' + check(changed))


def run(case):
    narrow = case == "narrow"
    width = 800 if narrow else 1200
    home = base / "data"
    home.mkdir()
    entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
    visible = {item["id"][7:]: False for item in entries if item["id"].startswith("module.")}
    visible["tools"] = True
    (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
    (home / "settings.json").write_text(json.dumps({
        "locale": "zh-CN" if narrow else "en", "theme": "dark" if narrow else "light", "accent": "#409eff",
    }))
    profile.write_text(original)
    if case == "scroll":
        for name in (".config/fish/config.fish", ".bashrc", ".profile", ".bash_login", ".zprofile", ".bash_profile"):
            (base / name).parent.mkdir(parents=True, exist_ok=True)
            (base / name).touch()
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base))
    before = (system.stat().st_mtime_ns, system.stat().st_ino, system.read_bytes())
    with live_window("App.tsx", home, env=env, startup_timeout=900,
                     reject_log=("rebuilt App.tsx", "reloading", "connected, build 2", "测试 two")) as step:
        def shot(name):
            step(f'await app.wait(350)\nawait app.screenshot("{base}/app-{width}-{name}.png")')
        step(f'await app.setViewport({width},800)\nawait app.waitFor("id:nav-tools")\nawait app.press("id:nav-tools")\n'
             'await app.waitFor("id:tools-search")\n' +
             ('await app.type("id:tools-search","SystemEnv")\nawait app.press("id:tools-open-SystemEnv")\n' if narrow else
              'await app.press("id:tools-aside-SystemEnv")\n') + wait("edit-" + str(profile)) +
             'expect(app.count("id:tools-favorite")).toBe(0)\n')
        if case in ("wide", "narrow"):
            shot("list")
            step('console.log(app.layout("id:env-edit-/etc/paths"))\n' + edit() + check(original))
            shot("edit")
            step(press("save") + wait("confirm"))
            shot("confirm")
            step(press("cancel") + close() + edit(system) + wait("readonly") +
                 'expect(app.enabled("id:env-save")).toBe(false)\nawait app.keyboard.press("mod+s")\n'
                 'expect(app.count("id:env-confirm")).toBe(0)\n' + check(system.read_text()))
            shot("readonly")
        elif case == "save":
            step(edit() + replace() + 'await app.keyboard.press("mod+s")\n' + wait("confirm") + press("cancel") + check(changed))
            assert profile.read_text() == original
            step(press("save") + press("accept") + wait("feedback") + 'await app.waitFor("text:Success")\n')
            assert profile.read_text() == changed
            step(press("save") + press("accept") + 'await app.waitFor("text:Success")\n' + close() + edit() + check(changed))
        elif case == "conflict":
            step(edit() + replace() + press("save"))
            profile.write_text("external\n")
            step(press("accept") + wait("feedback") + check(changed))
            assert profile.read_text() == "external\n"
            shot("conflict")
            step(close() + edit() + check("external\n") + close())
            profile.unlink()
            step(press("edit-" + str(profile)) + 'await app.waitUntil(()=>app.texts().some(v=>v.includes("The file does not exist")))\n'
                 'expect(app.count("id:env-editor")).toBe(0)\n')
            assert not profile.exists()
        elif case == "scroll":
            step('await app.setViewport(900,600)\nawait app.wait(350)\nawait app.scroll("id:env-scroll",1000)\n'
                 'await app.wait(350)\n' + edit("/etc/profile") + wait("readonly"))
        elif case == "find":
            step(edit() + 'await app.keyboard.press("mod+f")\n' + wait("query") +
                 'await app.type("id:env-query","SAMPLE")\nawait app.type("id:env-replacement","REPLACED")\n' +
                 press("replace-all") + check(original.replace("SAMPLE", "REPLACED")) + press("find-close") + replace() +
                 'await app.keyboard.press("escape")\nawait app.waitUntil(()=>!app.count("id:env-editor"))\n' + edit() + check(original))
        elif case == "favorite":
            step('await app.press("id:tools-home")\nawait app.type("id:tools-search","SystemEnv")\n'
                 'await app.hover("id:tools-open-SystemEnv")\nawait app.press("id:tools-open-favorite-SystemEnv")\n'
                 'await app.waitFor("id:tools-aside-favorite-SystemEnv")\nawait app.press("id:tools-aside-favorite-SystemEnv")\n' +
                 wait("edit-" + str(profile)))
        elif case == "ime":
            step(edit() + 'await app.compose("id:env-editor","fei")\nawait app.compose("id:env-editor","")\n' +
                 check(original) + press("save") + wait("confirm") + 'await app.keyboard.press("escape")\n' +
                 'await app.waitUntil(()=>!app.count("id:env-confirm"))\n' + check(original))
        elif case == "finder":
            step(press("reveal-" + str(profile)) + 'await app.wait(1200)\nexpect(app.count("id:env-editor")).toBe(0)\n')
            subprocess.run(["swift", str(Path(__file__).with_name("verify-system-env-finder.swift"))], check=True)
        else:
            raise ValueError(case)
    for image in base.glob("app-*.png"):
        shutil.copyfile(image, out / image.name)
    assert before == (system.stat().st_mtime_ns, system.stat().st_ino, system.read_bytes())
    print(case, "passed", flush=True)


for case in sys.argv[1:] or ["wide", "narrow", "save", "conflict", "find", "favorite", "scroll", "ime", "finder"]:
    base.mkdir(mode=0o700)
    try:
        run(case)
    finally:
        shutil.rmtree(base)
