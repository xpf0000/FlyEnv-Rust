"""Verify the real macOS Git page and its managed terminal in a private profile."""

import argparse
import json
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

from native_window import live_window, root
from node_window import application_environment


def executable(path, source):
    path.write_text("#!/bin/sh\n" + source + "\n")
    path.chmod(0o700)


def setup(base):
    home = base / "home"
    app = base / "app"
    for path in (home, app, base / "brew/bin", base / "brew/Cellar",
                 base / "first/bin", base / "second/bin", base / "missing/bin"):
        path.mkdir(parents=True)

    sources = json.loads((root / "docs/v1/INVENTORY.json").read_text())
    navigation = {item["id"].removeprefix("module."): False
                  for item in sources["entries"] if item["id"].startswith("module.")}
    navigation["git"] = True
    (app / "module-visibility.json").write_text(json.dumps({"onboardingVersion": 1, "showItem": navigation}))
    executable(base / "brew/bin/brew", r'''
case "$1" in
  --prefix) printf '%s\n' "${0%/bin/brew}" ;;
  --cellar) printf '%s/Cellar\n' "${0%/bin/brew}" ;;
  install) printf 'brew %s\n' "$*" >> "$FLYENV_GIT_ACTIONS"; printf 'Private brew finished\n' ;;
  *) exit 91 ;;
esac
''')
    executable(base / "brew/bin/port", r'''
printf 'port %s\n' "$*" >> "$FLYENV_GIT_ACTIONS"
printf 'Private port is waiting\n'
exec /bin/sleep 70
''')
    for folder, version in (("first", "2.91.1"), ("second", "2.91.2")):
        bin_dir = base / folder / "bin"
        executable(bin_dir / "git", f"printf 'git version {version} (Private fixture)\\n'")
        executable(bin_dir / "ssh", "printf 'Private SSH stderr\\n' >&2")
        executable(bin_dir / "git-lfs", "printf 'Private Git LFS missing\\n' >&2; exit 1")
    executable(base / "missing/bin/git", "printf 'No Git in the private fixture\\n' >&2; exit 1")

    actions = base / "actions"
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update({
        "HOME": str(home), "ZDOTDIR": str(home), "CFFIXED_USER_HOME": str(home),
        "SHELL": "/bin/zsh", "FLYENV_GIT_ACTIONS": str(actions),
        "HOMEBREW_PREFIX": str(base / "brew"), "HOMEBREW_CELLAR": str(base / "brew/Cellar"),
        "PATH": str(base / "brew/bin") + os.pathsep + env["PATH"],
    })
    return app, home / ".zprofile", actions, env


def profile(path, directory):
    path.write_text(f'export PATH="$HOME/../{directory}/bin:$PATH"\n')


def photo(output, name):
    return f'await app.wait(250)\nawait app.screenshot({json.dumps(str(output / (name + ".png")))})\n'


def wait_text(value):
    return f'await app.waitFor({json.dumps("text:" + value, ensure_ascii=False)})\n'


ENTER = 'await app.waitFor("id:nav-git")\nawait app.press("id:nav-git")\nawait app.waitFor("id:git-environment")\n'
REFRESH = 'await app.press("id:git-refresh")\n'
FINISH = 'await app.press("id:git-install-finish")\n'
INSTALL_READY = 'await app.waitUntil(() => app.enabled("id:git-install"))\n'


def verify(base, output):
    app, zprofile, actions, env = setup(base)
    profile(zprofile, "first")
    (app / "settings.json").write_text('{"locale":"en","theme":"light","accent":"#409eff"}')
    with live_window("App.tsx", app, env=env, startup_timeout=1200) as step:
        step('''await app.setViewport(1200, 800)
if (app.layout("id:sidebar")?.width === 45) await app.press("id:sidebar-fold")
await app.waitUntil(() => app.layout("id:sidebar")?.width === 280)
''' + ENTER + wait_text("Git Environment") + wait_text("git version 2.91.1 (Private fixture)")
             + wait_text("Private SSH stderr") + wait_text("Private Git LFS missing")
             + photo(output, "en-diagnostics"))
        step('''await app.hover("id:git-result-git-path")
await app.waitFor("id:git-cell-tip")
await app.hover("id:git-refresh")
await app.waitFor("id:git-cell-tip", {state:"gone"})
''')
        profile(zprofile, "second")
        step(REFRESH + wait_text("git version 2.91.2 (Private fixture)"))
        profile(zprofile, "missing")
        step(REFRESH + 'await app.waitFor("id:git-missing")\n' + photo(output, "en-missing"))
        step('''await app.press("id:git-install")
await app.waitFor("id:git-install-terminal")
await app.waitFor("label:OK")
''' + photo(output, "en-completed") + FINISH + INSTALL_READY)
        assert actions.read_text().splitlines() == ["brew install git"]

        step('''await app.press("id:tab-port")
await app.press("id:git-install")
await app.waitFor("id:git-install-terminal")
await app.waitFor("label:Cancel")
''' + photo(output, "en-running") +
             'await app.press("id:nav-settings")\nawait app.waitFor("id:git-environment", {state:"gone"})\n'
             + ENTER + 'await app.waitFor("id:git-install-terminal")\nawait app.waitFor("label:Cancel")\n')
        assert actions.read_text().splitlines() == ["brew install git", "port install git"]
        step(FINISH + INSTALL_READY)
        step('''await app.press("id:tab-brew")
await app.press("id:git-install")
await app.waitFor("id:git-install-terminal")
await app.waitFor("label:OK")
''' + FINISH + 'await app.waitFor("id:git-missing")\n')
        assert actions.read_text().splitlines() == [
            "brew install git", "port install git", "brew install --formula --verbose homebrew/core/git",
        ]

    profile(zprofile, "second")
    (app / "settings.json").write_text('{"locale":"zh-CN","theme":"dark","accent":"#409eff"}')
    with live_window("App.tsx", app, env=env, startup_timeout=1200) as step:
        step('await app.setViewport(900, 800)\n'
             'await app.waitUntil(() => app.layout("id:sidebar")?.width === 45)\n'
             + ENTER + wait_text("git version 2.91.2 (Private fixture)") + photo(output, "zh-diagnostics"))
        profile(zprofile, "missing")
        step(REFRESH + 'await app.waitFor("id:git-missing")\n'
             + wait_text("安装方式") + photo(output, "zh-missing"))
        step('''await app.press("id:git-install")
await app.waitFor("id:git-install-terminal")
await app.waitFor("label:确定")
''' + photo(output, "zh-completed") + FINISH + INSTALL_READY)
        step('''await app.press("id:tab-port")
await app.press("id:git-install")
await app.waitFor("id:git-install-terminal")
await app.waitFor("label:取消")
''' + photo(output, "zh-running") + FINISH + 'await app.waitFor("id:git-missing")\n')
    assert actions.read_text().splitlines()[-1] == "port install git"
    print("PASS Git AppKit diagnostics, fresh login PATH, managed fixture commands, reentry and cancellation", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", required=True, type=Path)
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS")
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-git-appkit-") as scratch:
        verify(Path(scratch).resolve(), args.screenshots_dir.resolve())
