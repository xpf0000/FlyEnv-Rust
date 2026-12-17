"""macOS shared Homebrew setup via the single-source OpenSearch Version tab.

No service operations. Use the sealed plugin profile and deny all downloads,
privilege escalation, writes to system prefixes and execution of brew. Only
the source choice 1 and a negative answer are sent to the original scripts.
"""
import argparse
import json
import os
from pathlib import Path
import runpy
import shlex
import shutil
import struct
import subprocess
import sys
import tempfile
import time

from native_window import live_window

ui = runpy.run_path(str(Path(__file__).with_name("verify-opensearch-plugin.py")))
wait, press, enabled, absent, displayed = (ui[k] for k in ("wait", "press", "enabled", "absent", "displayed"))
TERM = "brew-task-terminal"
END = "brew-task-end"


def profile(base, zh):
    # Only --version is allowed, even if the initial page changes in the future.
    fixture = base / "legacy/app/opensearch/2.19.0/bin/opensearch"
    fixture.parent.mkdir(parents=True)
    fixture.write_text('#!/bin/sh\ntest "$1" = --version || exit 64\necho "Version: 2.19.0"\n')
    fixture.chmod(0o700)
    home, env = ui["profile"](base, "opensearch", "zh-CN" if zh else "en", "dark" if zh else "light")
    wrapper = base / "bin/nsh"
    marker = base / "bin/brew"
    # Add only to the temporary sandbox profile used by nsh run and test.
    args = shlex.split(wrapper.read_text().splitlines()[1])
    assert args[:3] == ["exec", "/usr/bin/sandbox-exec", "-p"] and args[-1] == "$@"
    policy = args[3]
    assert "(deny network-outbound" in policy and '(regex #"/brew$")' in policy
    policy += '(deny process-exec (regex #"/(sudo|su|osascript|curl|wget|installer|softwareupdate)$"))'
    policy += f'(allow file-read* (literal {json.dumps(str(marker))}))'
    wrapper.write_text('#!/bin/sh\nexec /usr/bin/sandbox-exec -p ' + shlex.quote(policy)
                       + ' ' + shlex.quote(args[4]) + ' "$@"\n')
    check = subprocess.check_output(["/usr/bin/sandbox-exec", "-p", policy, "/bin/zsh", "-f", "-c",
                                     'print -r -- "$(which brew)"'], env=env, text=True)
    assert check.strip() == "brew not found", check
    return home, env, marker


def shells():
    # Restrict the check to this Python process's descendants. Do not collect
    # shell arguments, terminal output or interactive input.
    lines = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,comm="], text=True).splitlines()
    rows = [(int(pid), int(parent), Path(name).name) for pid, parent, name in
            (s.split(None, 2) for s in lines if len(s.split(None, 2)) == 3)]
    ours = {os.getpid()}
    while True:
        children = {pid for pid, parent, _ in rows if parent in ours}
        if not children - ours:
            return {pid for pid, _, name in rows if pid in ours and name == "zsh"}
        ours.update(children)


def shell_count(baseline, count):
    until = time.monotonic() + 6
    while True:
        current = shells() - baseline
        if len(current) == count:
            return current
        assert time.monotonic() < until, (count, current)
        time.sleep(.1)


def missing(zh):
    guide = "https://flyenv.com/" + ("zh/" if zh else "") + "guide/getting-started.html#macos-1"
    return (wait("brew-missing") + enabled("brew-install") + wait("brew-site") + wait("brew-install-help")
            + absent("brew-unavailable") + absent(TERM) + enabled("catalog-refresh")
            + displayed("如需安装 Homebrew, 可点击安装按钮进行安装" if zh else
                        "To install Homebrew, click the install button to proceed")
            + displayed("也可以点击此链接" if zh else "You can also click on this link") + displayed(guide)
            + displayed("注意不要跳过Homebrew-Core" if zh else "Follow the documentation to install."))


def exercise(step, shot, marker, zh):
    def button(label):
        return (enabled(END) + f'await app.waitUntil(()=>app.accessibility("id:{END}")?.label==='
                + json.dumps(label) + ',{timeout:15000})\n')

    active = (wait(TERM) + button("取消" if zh else "Cancel") + absent("brew-install")
              + absent("brew-missing") + enabled("catalog-refresh", False))
    step(f'await app.setViewport({900 if zh else 1200},800)\n'
         + press("nav-opensearch") + wait("opensearch-tabs") + press("tab-versions")
         + wait("tab-brew") + absent("tab-port") + absent("tab-static") + enabled("catalog-homepage")
         + missing(zh) + shot("missing"))
    baseline = shells()
    step(press("brew-install") + active + shot("prompt"))
    original = shell_count(baseline, 1)
    step(press("tab-service") + absent(TERM) + absent(END))
    assert shell_count(baseline, 1) == original
    step(press("tab-versions") + active + shot("reattached"))
    assert shell_count(baseline, 1) == original
    step(press(END) + missing(zh))
    shell_count(baseline, 0)
    step(press("brew-install") + active + ui["SETTLE"])
    shell_count(baseline, 1)
    if zh:
        step('await app.keyboard.press("1")\nawait app.keyboard.press("enter")\n'
             + active + shot("official"))
        shell_count(baseline, 1)
    step('await app.keyboard.press("n")\nawait app.keyboard.press("enter")\n'
         + button("确定" if zh else "OK") + wait(TERM) + absent("brew-install") + shot("declined"))
    shell_count(baseline, 0)
    # Change only the fixture while the terminal is still mounted. A diagnostic
    # after OK proves a fresh lookup, rather than a cached managerMissing answer.
    marker.write_text("not executable\n")
    marker.chmod(0o600)
    step(press(END) + absent(TERM) + wait("brew-unavailable") + absent("brew-install")
         + absent("brew-missing") + displayed(str(marker))
         + displayed("但是FlyEnv 无法调用" if zh else "However, FlyEnv cannot call them.")
         + shot("unavailable"))
    marker.unlink()
    step(enabled("catalog-refresh") + press("catalog-refresh") + missing(zh))
    shell_count(baseline, 0)


def run(base, lang, output):
    zh = lang == "zh"
    width = 900 if zh else 1200
    theme = "dark" if zh else "light"
    home, env, marker = profile(base, zh)
    shots = []

    def shot(name):
        path = base / f"{lang}-{width}-{theme}-brew-setup-{name}.png"
        shots.append(path)
        return ui["SETTLE"] + (f'await app.screenshot({json.dumps(str(path))})\n' if output else "")

    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        exercise(step, shot, marker, zh)
    assert not marker.exists()
    if output:
        output.mkdir(parents=True, exist_ok=True)
        for path in shots:
            if struct.unpack(">II", path.read_bytes()[16:24]) != (width, 800):
                subprocess.run(["/usr/bin/sips", "--resampleWidth", str(width), path], check=True,
                               stdout=subprocess.DEVNULL)
            assert struct.unpack(">II", path.read_bytes()[16:24]) == (width, 800)
            shutil.copyfile(path, output / path.name)
    print(lang, "verified missing, PTY detach/reattach, cancel, decline, confirmation, failure and refresh",
          flush=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--language", choices=("en", "zh"))
    cli.add_argument("--screenshots-dir", type=Path)
    args = cli.parse_args()
    if sys.platform != "darwin" or os.uname().machine != "arm64" or not __debug__:
        cli.error("The arm64 macOS test requires Python assertions")
    os.umask(0o077)
    for lang in ([args.language] if args.language else ["en", "zh"]):
        with tempfile.TemporaryDirectory(prefix="flyenv-brew-setup-") as tmp:
            run(Path(tmp).resolve(), lang, args.screenshots_dir)
