"""Open General's language folder in a temporary macOS profile. Requires existing Finder automation access."""
import json
from pathlib import Path
import runpy
import subprocess
import tempfile
import zipfile

from native_window import live_window, root
from node_window import application_environment, show_node_navigation

here = Path(__file__).resolve().parent
panel = runpy.run_path(str(here / "verify-tools-json.py"))
visit = '''await app.waitFor("id:nav-settings")
await app.press("id:nav-settings")
await app.waitFor("id:settings-language-folder")
await app.waitUntil(() => app.enabled("id:settings-language-refresh"))
'''
open_folder = 'await app.press("id:settings-language-folder")\n'


def observe_open(steps, helper, directory):
    # host_pid scopes the observer to this Python process's NSH child.
    command = [helper, panel["host_pid"](), directory]
    previous = subprocess.check_output(command, text=True, timeout=10).strip()
    steps(open_folder + 'await app.wait(450)\nexpect(app.shows("id:message-text")).toBe(false)\n')
    subprocess.run([*command, previous], check=True, timeout=20)


def verify(folder, expected):
    assert {p.stem for p in folder.glob("*.json")} == set(expected)
    for name, value in expected.items():
        assert json.loads((folder / (name + ".json")).read_text()) == value, name


with tempfile.TemporaryDirectory(prefix="flyenv-settings-language-", dir="/tmp") as temp:
    home = Path(temp).resolve()
    directory = home / "lang"
    user = home / "private-home"
    user.mkdir()
    env = application_environment(home, home / "fnm", home / "nvm")
    env.update(HOME=str(user), ZDOTDIR=str(user))
    helper = home / "observe-language-folder"
    subprocess.run(["/usr/bin/swiftc", here / "settings-language-finder.swift", "-o", helper], check=True, timeout=120)
    show_node_navigation(home)
    settings = home / "settings.json"
    for locale, code, label in [("zh-CN", "zh", "中文"), ("fr", "en", "English")]:
        profile = {"locale": locale, "theme": "light", "accent": "#409eff"}
        settings.write_text(json.dumps(profile))
        with zipfile.ZipFile(root / "crates/application/src/settings/locales.pack") as archive:
            expected = json.loads(archive.read(code + ".json"))
        expected["index"] = {"lang": code, "label": label}
        folder = directory / code
        with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
            steps(visit)
            assert not folder.exists()
            if code == "zh":
                assert not directory.exists()
                directory.mkdir()
                (directory / ("FlyEnv-Finder-Witness-" + home.name)).touch()
            observe_open(steps, helper, directory)
            verify(folder, expected)
            custom = folder / "base.json"
            edited = b'{"lang": "My preserved text"}\n'
            custom.write_bytes(edited)
            expected["base"] = json.loads(edited)
            (folder / "setup.json").unlink()
            observe_open(steps, helper, directory)
            verify(folder, expected)
            assert custom.read_bytes() == edited
            # Replace the template path with a link to a second disposable
            # location. Refusal must surface in General before any write.
            folder.rename(home / ("saved-" + code))
            outside = home / ("empty-" + code)
            outside.mkdir()
            folder.symlink_to(outside, target_is_directory=True)
            steps(open_folder + 'await app.waitFor("id:message-text")\n')
            assert not any(outside.iterdir())
            folder.unlink()
            assert json.loads(settings.read_text()) == profile
            print(f"PASS {locale} opened {code}, checked {len(expected)} templates, preserved edits and refused linked output.")
