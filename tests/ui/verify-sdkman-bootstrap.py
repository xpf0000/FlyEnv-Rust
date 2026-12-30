"""Drive the original SDKMAN setup flow through private Homebrew and publisher fixtures."""
import argparse
import json
import os
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory

from native_window import live_window
from node_window import application_environment, show_node_navigation


fixture = runpy.run_path(str(Path(__file__).with_name("verify-sdkman-gradle.py")))
wait, press, contains = (fixture[name] for name in ("wait", "press", "contains"))


def program(file, body):
    file.write_text("#!/bin/bash\nset -eu\n" + body)
    file.chmod(0o700)


def verify(base, output, locale):
    home = base / "app"
    home.mkdir()
    tools = base / "tools"
    tools.mkdir()
    prefix = base / "brew"
    (prefix / "bin").mkdir(parents=True)
    (prefix / "bin/bash").symlink_to("/bin/bash")
    manager = base / ".sdkman"
    seed = base / "seed"
    fixture["prepare"](seed)
    (base / "fixture-authorized").touch()
    program(tools / "brew", r'''
[ -f "$FLYENV_SETUP_FIXTURE/fixture-authorized" ] || exit 79
case "$*" in
    "install bash")
        echo brew >> "$FLYENV_SETUP_FIXTURE/calls"
        echo 'Preparing Bash'
        [ ! -f "$FLYENV_SETUP_FIXTURE/fail-brew" ] || exit 23
        if [ -f "$FLYENV_SETUP_FIXTURE/hold" ]; then
            echo "$$" > "$FLYENV_SETUP_FIXTURE/pid"
            read -r -t 45 ignored
        fi ;;
    "--prefix") echo "$FLYENV_SETUP_FIXTURE/brew" ;;
    "--cellar") echo "$FLYENV_SETUP_FIXTURE/brew/Cellar" ;;
    *) exit 1 ;;
esac
''')
    program(tools / "curl", r'''
[ -f "$FLYENV_SETUP_FIXTURE/fixture-authorized" ] || exit 79
[ "${!#}" = https://get.sdkman.io ] || exit 78
[ "${https_proxy:-}" != http://127.0.0.1:3999 ] || exit 81
echo curl >> "$FLYENV_SETUP_FIXTURE/calls"
[ ! -f "$FLYENV_SETUP_FIXTURE/fail-fetch" ] || exit 22
/bin/cat <<'SH'
set -eu
[ "$SDKMAN_DIR" = "$FLYENV_SETUP_FIXTURE/.sdkman" ]
echo 'Installing SDKMAN'
/bin/cp -R "$FLYENV_SETUP_FIXTURE/seed" "$SDKMAN_DIR"
SH
''')
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update(node=False, gradle=True, java=True)
    visibility.write_text(json.dumps(settings))
    zh = locale == "zh"
    (home / "settings.json").write_text(json.dumps(dict(proxy=dict(on=True, proxy="export https_proxy=http://127.0.0.1:3999"), locale="zh-CN" if zh else "en",
        accent="#409eff", theme="dark" if zh else "light")))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.pop("https_proxy", None)
    env.update(HOME=str(base), SDKMAN_DIR=str(manager), ZDOTDIR=str(base),
               CFFIXED_USER_HOME=str(base), FLYENV_SETUP_FIXTURE=str(base))
    env["PATH"] = str(tools) + os.pathsep + env["PATH"]
    calls = base / "calls"

    def shot(state):
        path = output / f"{locale}-sdkman-setup-{state}.png"
        return 'await app.wait(300)\n' + f'await app.screenshot({json.dumps(str(path))})\n'

    def assert_calls(*names):
        assert (calls.read_text().splitlines() if calls.exists() else []) == list(names)

    def start(reply):
        button = {"Confirm": "确定", "Cancel": "取消"}[reply] if zh else reply
        return (f'app.onDialog(()=>"{button}")\n' + press("sdkman-install-manager")
                + (wait("sdkman-setup-terminal") if reply == "Confirm" else ""))

    end = "sdkman-setup-end"
    enter = press("nav-gradle") + press("tab-versions") + press("tab-sdkman")
    missing = wait("sdkman-website") + wait("sdkman-install-manager")
    viewport = f'await app.setViewport({900 if zh else 1200},800)\n'
    active = f'await app.waitUntil(()=>app.enabled("id:{end}"))\n'
    complete = (f'await app.waitUntil(()=>app.accessibility("id:{end}")?.label==='
                + json.dumps("确定" if zh else "Confirm") + ")\n")

    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(viewport + enter + missing + shot("missing"))
        steps(start("Cancel") + missing)
        assert_calls()
        assert not manager.exists()
        if not zh:
            (base / "fail-brew").touch()
            steps(start("Confirm") + complete + contains("23") + shot("brew-failed"))
            assert_calls("brew")
            assert not manager.exists()
            steps(press(end) + missing)
            (base / "fail-brew").unlink()
            (base / "fail-fetch").touch()
            steps(start("Confirm") + complete + contains("22") + press(end) + missing)
            assert_calls("brew", "brew", "curl")
            assert not manager.exists()
            (base / "fail-fetch").unlink()

        (base / "hold").touch()
        steps(start("Confirm") + active)
        pid = fixture["waiting_pid"](base / "pid")
        steps(press("tab-service") + press("tab-versions") + wait("sdkman-setup-terminal")
              + 'expect(app.enabled("id:catalog-refresh")).toBe(false)\n' + shot("running"))
        steps(press("nav-java") + press("tab-versions") + press("tab-sdkman") + wait("sdkman-setup-terminal")
              + press("nav-gradle") + press("tab-versions") + wait("sdkman-setup-terminal"))
        assert fixture["waiting_pid"](base / "pid") == pid
        steps(press(end) + missing)
        fixture["reaped"](pid)
        assert not manager.exists()
        (base / "hold").unlink()
        steps(start("Confirm") + complete + shot("complete")
              + 'expect(app.count("id:sdkman-gradle-catalog")).toBe(0)\n')
        assert (manager / "bin/sdkman-init.sh").read_text() == fixture["INIT"]
        expected = ["brew"] if zh else ["brew", "brew", "curl", "brew"]
        assert_calls(*expected, "brew", "curl")
        steps(press(end) + wait("sdkman-gradle-installed-9.0.0") + shot("detected"))
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(viewport + enter + wait("sdkman-gradle-installed-9.0.0")
              + 'expect(app.count("id:sdkman-install-manager")).toBe(0)\n')
    assert_calls(*expected, "brew", "curl")
    print(locale, "SDKMAN setup confirmation, switch and resume, cancel and re-detection passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", required=True, type=Path)
    output = parser.parse_args().screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    for locale in ("en", "zh"):
        with TemporaryDirectory(prefix="flyenv-sdkman-setup-") as temporary:
            verify(Path(temporary).resolve(), output, locale)
