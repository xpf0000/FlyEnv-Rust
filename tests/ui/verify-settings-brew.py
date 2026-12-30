"""Exercise General's missing package managers and isolated Homebrew source changes on macOS."""
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile

from native_window import live_window, root
from node_window import application_environment


def isolated_env(base):
    """Only a temporary Brew can be discovered. Protect profiles and Git outside the fixture."""
    env = application_environment(base, base / "fnm", base / "nvm")
    env = {key: value for key, value in env.items() if not key.startswith("GIT_")}
    env.update(HOME=str(base), ZDOTDIR=str(base), HOMEBREW_PREFIX=str(base),
               GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_NOSYSTEM="1", CARGO_NET_OFFLINE="true")
    allowed = json.dumps(str(base))
    policy = f'''(version 1)(allow default)
      (deny network-outbound (remote ip "*:*"))(allow network-outbound (remote ip "localhost:*"))
      (deny file-read* (require-all (regex #"/(brew|port)$") (require-not (subpath {allowed}))))
      (deny file-read* (subpath "/opt/local/etc/macports"))
      (deny file-write* (require-all (regex #"/([.]zshrc|[.]bash_profile|[.]git/config[^/]*)$")
        (require-not (subpath {allowed}))))'''
    sandbox = ["/usr/bin/sandbox-exec", "-p", policy]
    # Prove the restrictions against a disposable sibling, before launching NSH.
    with tempfile.TemporaryDirectory(prefix="flyenv-brew-guard-") as other:
        outside = Path(other).resolve()
        (outside / ".git").mkdir()
        for name in [".zshrc", ".bash_profile", ".git/config"]:
            probe = outside / name
            probe.touch()
            denied = subprocess.run([*sandbox, "/bin/sh", "-c", 'echo test >> "$1"', "guard", probe],
                                    stderr=subprocess.DEVNULL)
            if not denied.returncode or probe.read_bytes():
                raise RuntimeError("The fixture must protect external writes")
        for name in ["brew", "port"]:
            (outside / name).touch()
            if not subprocess.run([*sandbox, "/usr/bin/stat", outside / name], capture_output=True).returncode:
                raise RuntimeError(f"The fixture must hide other {name} installations")
    wrapper = base / "bin/nsh"
    wrapper.write_text('#!/bin/sh\nexec ' + shlex.join([*sandbox, shutil.which("nsh")]) + ' "$@"\n')
    wrapper.chmod(0o700)
    env["PATH"] = str(wrapper.parent) + os.pathsep + env["PATH"]
    return env


def git(repo, *args):
    return subprocess.check_output(["/usr/bin/git", "-C", repo, *args], env=env, text=True).strip()


def select(index):
    return f'''await app.press("id:settings-brew")
await app.waitFor("id:settings-brew-option-{index}")
await app.press("id:settings-brew-option-{index}")
await app.waitUntil(() => app.enabled("id:settings-brew-switch"))
await app.press("id:settings-brew-switch")
await app.waitFor("text:Success", {{timeout:15000}})
await app.waitUntil(() => !app.enabled("id:settings-brew-switch"))
'''


def check(name):
    mirrors = json.loads((root / "crates/application/src/settings/sources/brew.json").read_text())
    source = mirrors[name]
    for directory, expected in zip(repos, source["remotes"], strict=True):
        assert git(directory, "remote", "get-url", "origin") == expected
    for file in profiles:
        lines = file.read_text().splitlines()
        assert lines[0] == original.strip()
        assert sorted(lines[1:]) == sorted(f"export {k}={v}" for k, v in source["exports"].items())
    assert json.loads((home / "settings.json").read_text()) == profile
    print(f"Verified {name} in both private profiles, main repository, core and cask.", flush=True)


with tempfile.TemporaryDirectory(prefix="flyenv-settings-brew-") as folder:
    base = Path(folder).resolve()
    home = base / "app"
    home.mkdir()
    profile = {"locale": "en", "accent": "#409eff", "theme": "light"}
    (home / "settings.json").write_text(json.dumps(profile))
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    (base / "bin").mkdir()
    (base / "Cellar").mkdir()
    original = 'export PATH="$HOME/bin:$PATH"\n'
    profiles = [base / ".zshrc", base / ".bash_profile"]
    for file in profiles:
        file.write_text(original)
    brew = base / "bin/brew"
    brew.write_text('''#!/bin/sh
case "$1" in
  --repo|--repository) echo "$HOME/main repo" ;;
  --prefix) echo "$HOME" ;;
  --cellar) echo "$HOME/Cellar" ;;
  *) exit 1 ;;
esac
''')
    brew.chmod(0o700)
    env = isolated_env(base)
    main = base / "main repo"
    repos = [main, main / "Library/Taps/homebrew/homebrew-core", main / "Library/Taps/homebrew/homebrew-cask"]
    open_page = '''await app.waitFor("id:nav-settings")
await app.press("id:nav-settings")
await app.waitFor("id:settings-brew")
await app.scroll("id:setup-base-scroll", 432)
'''
    installed = open_page + '''await app.waitUntil(() => app.enabled("role:combobox[Brew Source Switch]"))
await app.wait(600)
expect(app.enabled("id:settings-brew-switch")).toBe(false)
'''
    # The cellar is available before there is a readable repository.
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(installed + '''await app.press("id:settings-brew")
await app.waitFor("id:settings-brew-menu-arrow")
for (const name of app.texts().slice(-6)) expect(app.accessibility("role:option["+name+"]").selected).toBe(false)
await app.keyboard.press("escape")
''')
        assert all(file.read_text() == original for file in profiles)
    for repo in repos:
        repo.mkdir(parents=True)
        git(repo, "init", "-q")
        git(repo, "remote", "add", "origin", "https://example.invalid/private")
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(installed + select(1))
        check("tsinghua")
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(installed + 'await app.waitFor("text:Tsinghua University download source")\n' + select(0))
        check("default")
    brew.rename(base / "bin/offline-brew")
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(open_page + '''await app.wait(3000)
for (const selector of ["role:combobox[Brew Source Switch]", "id:settings-brew-switch",
                        "role:combobox[MacPorts Mirror Switch]", "id:settings-macports-switch"]) {
  await app.waitFor(selector)
  expect(app.enabled(selector)).toBe(false)
}
''')
        check("default")
        print("Both unavailable package managers have disabled menus and buttons.", flush=True)
