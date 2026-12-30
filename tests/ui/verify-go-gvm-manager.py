"""Run the GVM bootstrap, cancellation, reattachment and list refresh in an isolated app."""
import argparse
import json
import os
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory

from native_window import live_window
from node_window import application_environment, show_node_navigation

helpers = runpy.run_path(str(Path(__file__).with_name("verify-sdkman-gradle.py")))
wait, press, running, reaped = (helpers[k] for k in ("wait", "press", "waiting_pid", "reaped"))

CURL = r'''#!/bin/bash
set -eu
[ -f "$HOME/fixture" ] || exit 73
[ "${https_proxy:-}" = http://127.0.0.1:3999 ] || exit 81
[ "$*" = '-q -fsSL https://raw.githubusercontent.com/moovweb/gvm/master/binscripts/gvm-installer' ] || exit 74
echo "$$" >> "$HOME/attempts"
if [ -f "$HOME/hold" ]; then
  echo "$$" > "$HOME/pid"
  exec /bin/sleep 60
fi
if [ -f "$HOME/deny" ]; then echo denied >&2; exit 22; fi
/bin/cat <<'INSTALLER'
set -eu
[ -f "$HOME/fixture" ] || exit 75
[ -t 1 ] || exit 76
printf 'source private gvm\n' >> "$HOME/.zshrc"
mkdir -p "$FIXTURE_ROOT/scripts"
cat > "$FIXTURE_ROOT/scripts/gvm" <<'MANAGER'
gvm() {
  case "$1" in
    install|uninstall) [ "${https_proxy:-}" = http://127.0.0.1:3999 ] || return 82 ;;
  esac
  echo "$*" >> "$HOME/actions"
  case "$1" in
    listall) printf '%s\n' 'go1.9.0' 'go1.10.0' 'go1.28rc1' 'go1.10.0' 'go1.27' ;;
    list) [ -d "$GVM_ROOT/gos/go1.9.0" ] && echo '=> go1.9.0'; echo system ;;
    install)
      [ "$2 $3" = "go1.9.0 -B" ] || return 4
      mkdir -p "$GVM_ROOT/gos/go1.9.0/bin" "$GVM_ROOT/environments"
      echo 'export gvm_go_name=go1.9.0' > "$GVM_ROOT/environments/default"
      ;;
    uninstall)
      echo 'failed uninstall' >&2
      return 13 ;;
    *) return 21 ;;
  esac
}
MANAGER
INSTALLER
'''


def verify(base, output):
    user, app, tools = base / "user", base / "app", base / "private-tools"
    for folder in (user, app, tools):
        folder.mkdir()
    manager = user / "O'Neil GVM"
    (user / "fixture").touch()
    (user / ".zshrc").write_text("# retained\n")
    (tools / "curl").write_text(CURL)
    (tools / "curl").chmod(0o700)
    show_node_navigation(app)
    visibility = app / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update(golang=True, node=False)
    visibility.write_text(json.dumps(settings))
    (app / "settings.json").write_text(json.dumps(dict(proxy=dict(on=True, proxy="export https_proxy=http://127.0.0.1:3999"), locale="en", theme="light", accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.pop("https_proxy", None)
    env.update(HOME=str(user), ZDOTDIR=str(user), PATH=str(tools) + os.pathsep + env["PATH"],
               GVM_ROOT="  " + str(manager) + "  ", FIXTURE_ROOT=str(manager), GOTELEMETRY="off",
               GOENV="off", GOTOOLCHAIN="local", GOPROXY="off")

    def shot(name):
        if not output:
            return ""
        return 'await app.wait(250)\n' + f'await app.screenshot({json.dumps(str(output / (name + ".png")))})\n'

    enter = press("nav-golang") + press("tab-gvm")
    setup = press("gvm-install-manager") + wait("gvm-terminal")
    finish = wait("gvm-confirm") + press("gvm-confirm")
    listing = wait("gvm-search") + wait("gvm-row-go1.10.0") + wait("gvm-row-go1.9.0")
    with live_window("App.tsx", app, env=env, startup_timeout=1200) as steps:
        steps(enter + wait("gvm-missing") + shot("gvm-missing"))
        assert not (user / "attempts").exists()
        (user / "hold").touch()
        steps(setup)
        pid = running(user / "pid")
        steps(press("tab-projects") + press("tab-gvm") + wait("gvm-terminal") + shot("gvm-running"))
        assert running(user / "pid") == pid
        steps(press("gvm-cancel") + wait("gvm-missing"))
        reaped(pid)
        (user / "hold").unlink()
        (user / "deny").touch()
        steps(setup + wait("gvm-confirm") + shot("gvm-failed") + press("gvm-confirm") + wait("gvm-missing"))
        assert not manager.exists()
        assert (user / ".zshrc").read_text() == "# retained\n"
        (user / "deny").unlink()
        steps(setup + finish + listing + shot("gvm-ready"))
        assert len((user / "attempts").read_text().splitlines()) == 3
        assert (user / ".zshrc").read_text() == "# retained\nsource private gvm\n"
        calls = user / "actions"
        assert sorted(calls.read_text().splitlines()) == ["list", "listall"]
        steps(press("tab-projects") + press("tab-gvm") + listing +
              'expect(app.count("id:gvm-row-go1.28rc1")).toBe(0)\n')
        assert len(calls.read_text().splitlines()) == 2
        steps(press("gvm-change-go1.9.0") + finish + wait("gvm-default-go1.9.0"))
        default = manager / "environments/default"
        assert default.is_file()
        steps(press("gvm-change-go1.9.0") + finish + wait("gvm-default-go1.9.0"))
        assert default.is_file()
        commands = calls.read_text().splitlines()
        assert len(commands) == 8 and commands[2] == "install go1.9.0 -B" and commands[5].startswith("uninstall "), commands
    with live_window("App.tsx", app, env=env, startup_timeout=1200) as steps:
        steps(enter + listing + wait("gvm-default-go1.9.0"))
        assert len(calls.read_text().splitlines()) == 10
        assert len((user / "attempts").read_text().splitlines()) == 3
    print("GVM manager cancel, failed attempt, bootstrap, quoted root, version refresh and reopen passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path)
    output = parser.parse_args().screenshots_dir
    if output:
        output = output.resolve()
        output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-gvm-bootstrap-") as temp:
        verify(Path(temp).resolve(), output)
