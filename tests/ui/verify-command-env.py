"""Drive the shared installed commands in a real macOS window and disposable HOME."""
import json
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
from urllib.parse import quote

from native_window import live_window

ruby = runpy.run_path(str(Path(__file__).with_name("verify-ruby-perl.py")))
wait, press, field = (ruby[k] for k in ("wait", "press", "field"))
exe = Path("/opt/local/bin/ruby3.3").resolve(strict=True)
key = quote(str(exe), safe="")
other = quote("/usr/bin/ruby", safe="")
shots = Path(sys.argv[1]).resolve(strict=True)
confirm = 'app.onDialog(()=>"Confirm")\n'
cancel = 'app.onDialog(()=>"Cancel")\n'
env_id = "environment-" + key
start = press("nav-ruby") + wait("ruby-tabs") + press("tab-service") + wait(env_id) + f'await app.waitUntil(()=>app.enabled("id:{env_id}"))\n'
managed = ('await app.waitUntil(()=>app.accessibility("id:' + env_id +
           '")?.label==="Environment variables set by FlyEnv",{timeout:20000})\n')
hover = (f'await app.hover("id:details-{key}")\n' + wait("command-alias-" + key)
         + f'expect(app.count("id:command-alias-{other}")).toBe(0)\n')


def shot(name):
    return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(shots / (name+".png")))})\n'


def gone(name):
    return f'await app.waitUntil(()=>!app.count("id:{name}"),{{timeout:20000}})\n'


with tempfile.TemporaryDirectory(prefix="flyenv-profile-") as tmp:
    base = Path(tmp).resolve()
    created, env = ruby["sandbox"](base, ruby["profile"]("ruby"))
    root = base / "Library/Application Support/FlyEnv"
    root.parent.mkdir(parents=True)
    created.rename(root)
    env.update(HOME=str(base), ZDOTDIR=str(base))
    shell = base / ".zshrc"
    bash = base / ".bashrc"
    shell.write_text("# keep\nexport EDITOR=vi\n")
    bash.mkdir()
    owner = root / "command-env"
    slot = owner / "env/ruby"
    alias = owner / "alias/ruby33"
    ledger = owner / "alias.json"

    def window():
        return live_window("App.tsx", root, env=env, private_profile=True, startup_timeout=1200)

    with window() as steps:
        steps(start + shot("inherited") + hover + shot("service-menu") +
              'await app.keyboard.press("escape")\n' + gone("command-alias-" + key))
        calls = base / "managers/calls"
        before = calls.read_bytes()
        steps(cancel + press(env_id) + 'await app.waitUntil(()=>app.enabled("id:' + env_id + '"))\n')
        assert not slot.exists() and shell.read_text() == "# keep\nexport EDITOR=vi\n"
        steps(confirm + press(env_id) + wait("repair-profiles") + managed + shot("partial"))
        assert slot.resolve(strict=True) == exe.parent.parent
        assert shell.read_text().startswith("# keep\nexport EDITOR=vi\n")
        identity = slot.lstat().st_ino
        bash.rmdir()
        steps(confirm + press("repair-profiles") + gone("repair-profiles") + managed)
        assert slot.lstat().st_ino == identity and bash.is_file()
        steps('await app.wait(4200)\n' + hover + shot("path-managed") + press("command-alias-" + key)
              + wait("alias-add") + shot("alias-empty") + press("alias-add") + wait("alias-name")
              + press("alias-save") + shot("alias-invalid") + field("alias-name", "ruby33") + shot("alias-add")
              + cancel + press("alias-save")
              + 'await app.waitUntil(()=>app.enabled("id:alias-save"))\nexpect(app.value("id:alias-name")).toBe("ruby33")\n')
        assert not alias.exists()
        steps(field("alias-name", "../bad") + confirm + press("alias-save") + wait("alias-save-error") + shot("alias-error")
              + 'expect(app.value("id:alias-name")).toBe("../bad")\n' + field("alias-name", "ruby33"))
        assert not (owner / "bad").exists()
        steps(confirm + press("alias-save") + gone("alias-editor") + 'await app.waitFor("text:ruby33")\n'
              + 'await app.wait(4200)\n' + shot("alias-list"))
        assert calls.read_bytes() == before, "Unexpected package detection during profile update"
        item, = json.loads(ledger.read_text())
        assert item["bin"] == str(exe)
        identity = item["id"]
        for executable, profile in [("/bin/bash", bash), ("/bin/zsh", shell)]:
            assert profile.read_text().count("# >>> FlyEnv managed commands >>>") == 1
            output = subprocess.check_output([executable, "-fc", 'source "$1"; ruby33 -e \'puts RUBY_VERSION; p ARGV\' "" "a b" "*"',
                                              "test", str(profile)], env={"HOME":str(base), "PATH":"/usr/bin:/bin"}, text=True)
            assert output.splitlines() == ["3.3.5", '["", "a b", "*"]'], output
        print("Confirmed dual profiles, original wrapper executable and arguments", flush=True)
        steps(press("alias-close") + gone("alias-list") + press("details-" + key)
              + wait("command-path-" + key) + wait("command-alias-" + key)
              + f'expect(app.count("id:command-open-{key}")).toBe(0)\n'
              + 'await app.wait(280)\nawait app.keyboard.press("tab")\nawait app.keyboard.press("space")\n'
              + wait("alias-list") + press("alias-close") + gone("alias-list"))
    with window() as steps:
        steps(start + managed + 'await app.waitFor("text:ruby33")\n' + hover + press("command-alias-" + key)
              + press("alias-edit-" + identity) + field("alias-name","ruby335") + shot("alias-edit")
              + confirm + press("alias-save") + gone("alias-editor") + 'await app.waitFor("text:ruby335")\n'
              + 'await app.wait(4200)\n' + press("alias-delete-" + identity) + wait("alias-no") + shot("alias-delete")
              + press("alias-no"))
        assert not alias.exists() and alias.with_name("ruby335").is_file()
        steps(confirm + press("alias-delete-" + identity) + press("alias-yes") + gone("alias-edit-" + identity)
              + press("alias-close") + gone("alias-list"))
        assert not alias.with_name("ruby335").exists() and json.loads(ledger.read_text()) == []
        steps(confirm + hover + press("command-path-" + key)
              + 'await app.waitUntil(()=>app.accessibility("id:' + env_id + '")?.label.startsWith("Directory in PATH"),{timeout:20000})\n')
        assert not slot.is_symlink()
        for profile in (bash,shell):
            text = profile.read_text()
            assert str(slot) not in text and str(owner / "alias") in text
        print("Reopen, rename, cancel, delete and remove PATH passed.")
