"""Verify Nginx PATH and alias actions inside a disposable macOS user profile."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment


def press(name):
    return f'await app.press("id:{name}")\n'


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:20000}})\n'


def gone(name):
    return f'await app.waitUntil(()=>!app.count("id:{name}"),{{timeout:20000}})\n'


confirm = 'app.onDialog(()=>"Confirm")\n'
cancel = 'app.onDialog(()=>"Cancel")\n'
with tempfile.TemporaryDirectory(prefix="flyenv-profile-") as tmp:
    home = Path(tmp).resolve()
    env = application_environment(home, home/"fnm", home/"nvm")
    env.update(HOME=str(home), ZDOTDIR=str(home), LC_ALL="en_US.UTF-8")
    root = home / "Library/Application Support/FlyEnv-Native-PoC"
    root.mkdir(parents=True)
    (root/"module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    binary = home / "custom nginx/sbin/nginx"
    binary.parent.mkdir(parents=True)
    shutil.copy2(shutil.which("nginx"), binary)
    (root/"nginx-preferences.json").write_text(json.dumps({
        "dirs": [str(binary.parent)], "notes": {}, "selected": str(binary),
    }))
    key = quote(str(binary), safe="")
    target = "environment-" + key
    start = press("tab-service") + wait(target) + f'await app.waitUntil(()=>app.enabled("id:{target}"))\n'
    hover = f'await app.hover("id:details-{key}")\n' + wait("command-alias-" + key)
    managed = f'await app.waitUntil(()=>app.accessibility("id:{target}")?.label==="Environment variables set by FlyEnv",{{timeout:20000}})\n'
    owner = root / "command-env"
    slot = owner / "env/nginx"
    wrapper = owner / "alias/webtest"
    profiles = [("/bin/bash", home/".bashrc"), ("/bin/zsh", home/".zshrc")]
    for _, profile in profiles:
        profile.write_text("# preserve\n")

    def window():
        return live_window("App.tsx", root, env=env, private_profile=True)

    with window() as steps:
        steps(start + cancel + press(target) + f'await app.waitUntil(()=>app.enabled("id:{target}"))')
        assert not slot.is_symlink() and all(p.read_text() == "# preserve\n" for _, p in profiles)
        steps(confirm + press(target) + managed)
        assert (slot/"sbin/nginx").resolve(strict=True) == binary
        steps(hover + press("command-alias-" + key) + wait("alias-add") + press("alias-add")
              + wait("alias-name") + 'await app.type("id:alias-name","webtest")\n'
              + cancel + press("alias-save")
              + 'await app.waitUntil(()=>app.enabled("id:alias-save"))\nexpect(app.value("id:alias-name")).toBe("webtest")')
        assert not wrapper.exists()
        steps(confirm + press("alias-save") + gone("alias-editor") + 'await app.waitFor("text:webtest")')
        [item] = json.loads((owner/"alias.json").read_text())
        assert item["bin"] == str(binary)
        for shell, profile in profiles:
            assert profile.read_text().startswith("# preserve\n")
            assert profile.read_text().count("# >>> FlyEnv managed commands >>>") == 1
            output = subprocess.check_output([shell, "-fc", 'source "$1"; command -v nginx; command -v webtest; webtest -v 2>&1', "test", profile],
                                             env=dict(HOME=str(home), ZDOTDIR=str(home), PATH="/usr/bin:/bin"), text=True)
            found, alias, banner = output.strip().splitlines()
            assert Path(found).resolve() == binary and Path(alias) == wrapper and "nginx version:" in banner
        print("Nginx private bash and zsh reached the chosen binary and independent alias", flush=True)
    with window() as steps:
        delete = "alias-delete-" + item["id"]
        steps(start + managed + hover + press("command-alias-" + key) + wait(delete)
              + press(delete) + wait("alias-no") + press("alias-no"))
        assert wrapper.is_file()
        steps(confirm + press(delete) + press("alias-yes") + gone(delete)
              + press("alias-close") + gone("alias-list"))
        assert not wrapper.exists()
        steps(confirm + hover + press("command-path-" + key)
              + f'await app.waitUntil(()=>app.enabled("id:{target}") && app.accessibility("id:{target}")?.label!=="Environment variables set by FlyEnv",{{timeout:20000}})')
        assert not slot.is_symlink() and binary.exists()
        assert all(str(slot) not in p.read_text() for _, p in profiles)
        print("Reopen, cancel alias deletion, confirm deletion and remove private PATH passed")
