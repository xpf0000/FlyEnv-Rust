"""Exercise Gradle's SDKMAN tab and shared PTY with an isolated manager, never a live install."""
import argparse
import json
import os
from pathlib import Path
import tempfile
import time

from native_window import live_window
from node_window import application_environment, show_node_navigation

# list runs in a snapshot. Mutations require a separate marker in the private root
# and an actual terminal. Only this fixture's empty version directory may be removed.
INIT = r'''
export SDKMAN_CANDIDATES_DIR="$SDKMAN_DIR/candidates"
sdk() {
    local dir="$SDKMAN_CANDIDATES_DIR/gradle"
    [ "$2" = gradle ] || return 61
    if [ "$1" = list ]; then
        [ "$#" = 2 ] && [ -d "$dir/9.0.0" ] || return 62
        # read_catalog copies var/version_native into its private snapshot.
        # Each marker must be picked up by a *new* sdk list, not a cached response.
        local phase
        read -r phase < "$SDKMAN_DIR/var/version_native"
        [ "$phase" != fail-refresh ] || return 65
        echo 'Available Gradle Versions'
        echo '========================='
        local mark=''
        [ ! -d "$dir/8.14.3" ] || mark='*'
        printf '  > * 9.0.0    %s8.14.3\n' "$mark"
        case "$phase" in
            after-cancel) echo 8.12.1 ;;
            after-failure) echo 8.12.2 ;;
            retry) echo 8.12.3 ;;
        esac
        return 0
    fi
    [ "$#" = 3 ] && [ "$3" = 8.14.3 ] && [ -f "$SDKMAN_DIR/private-manager" ] &&
        [ -t 0 ] && [ -t 1 ] && [ "$EUID" != 0 ] || return 63
    [ "${https_proxy:-}" = http://127.0.0.1:3999 ] || return 81
    echo "$*" >> "$SDKMAN_DIR/commands"
    if [ -f "$SDKMAN_DIR/hold" ]; then
        # No external child. Ending the PTY must reap this shell while it waits.
        echo "$$" > "$SDKMAN_DIR/waiting-pid"
        read -r -t 45 ignored
        return 66
    fi
    [ ! -f "$SDKMAN_DIR/fail" ] || return 23
    case "$1" in
        install) /bin/mkdir "$dir/$3" ;;
        uninstall) /bin/rmdir "$dir/$3" ;;
        *) return 64 ;;
    esac
}
'''


def prepare(root):
    for name in ("bin", "src", "libexec", "etc", "var", "tmp", "archives", "candidates/gradle/9.0.0/bin"):
        (root / name).mkdir(parents=True, exist_ok=True)
    for name in ("platform", "version", "version_native", "candidates"):
        (root / "var" / name).write_text("isolated SDKMAN fixture\n")
    (root / "bin/sdkman-init.sh").write_text(INIT)
    (root / "private-manager").touch()
    (root / "candidates/gradle/current").symlink_to("9.0.0", target_is_directory=True)


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:25000}})\n'


def press(name):
    return wait(name) + f'await app.press("id:{name}")\n'


def contains(text):
    return (f'await app.waitUntil(()=>app.texts().some(t=>t.includes({json.dumps(text)})),'
            '{timeout:30000})\n')


def waiting_pid(file):
    until = time.monotonic() + 8
    while time.monotonic() < until:
        if file.exists() and (value := file.read_text().strip()).isdigit():
            pid = int(value)
            assert pid > 1
            os.kill(pid, 0)
            return pid
        time.sleep(0.05)
    raise AssertionError("Private SDKMAN command did not start")


def reaped(pid):
    until = time.monotonic() + 5
    while time.monotonic() < until:
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            return
        time.sleep(0.05)
    raise AssertionError(f"SDKMAN PTY shell {pid} still exists")


def verify(base, screenshots):
    home, user = base / "app", base / "user"
    home.mkdir()
    user.mkdir()
    manager = user / ".sdkman"
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update(node=False, gradle=True)
    visibility.write_text(json.dumps(settings))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.pop("https_proxy", None)
    env.update(HOME=str(user), ZDOTDIR=str(user), CFFIXED_USER_HOME=str(user), SDKMAN_DIR=str(manager))
    (home / "settings.json").write_text(json.dumps(dict(proxy=dict(on=True, proxy="export https_proxy=http://127.0.0.1:3999"), locale="en", theme="light", accent="#409eff")))
    enter = (press("nav-gradle") + wait("gradle-tabs") + press("tab-versions")
             + press("tab-sdkman") + wait("catalog-refresh"))
    button = "sdkman-gradle-change-8.14.3"
    check = (wait("sdkman-gradle-catalog") + wait("sdkman-gradle-installed-9.0.0")
             + wait("sdkman-gradle-current-9.0.0") + wait("sdkman-gradle-copy-8.14.3")
             + 'await app.waitFor("text:gradle-9.0.0")\nawait app.waitFor("text:gradle-8.14.3")\n'
             + 'expect(app.texts().includes("Vendor")).toBe(false)\n'
             + 'expect(app.count("id:sdkman-gradle-search")).toBe(0)\n')
    phase = manager / "var/version_native"
    calls = manager / "commands"
    installed = "sdkman-gradle-installed-8.14.3"
    dismiss = 'if(app.count("id:notice-close")) await app.press("id:notice-close")\n'
    install = "install gradle 8.14.3"
    version = manager / "candidates/gradle/8.14.3"

    def shot(state):
        file = screenshots / ("sdkman-gradle-" + state + ".png")
        return 'await app.wait(300)\n' + f'await app.screenshot({json.dumps(str(file))})\n'

    def action(label):
        return (f'await app.waitUntil(()=>app.count("id:{button}") && app.enabled("id:{button}")'
                f' && app.accessibility("id:{button}").label==="{label}",{{timeout:30000}})\n')

    def choose(verb, confirm):
        message = json.dumps("Run this package operation?\nsdk " + verb + " gradle 8.14.3")
        reply = "Confirm" if confirm else "Cancel"
        return ('let shown=null\napp.onDialog(d=>{shown=d.message;'
                + f'return shown==={message} ? "{reply}" : "Cancel"' + '})\n' + press(button)
                + 'await app.waitUntil(()=>shown!==null)\n' + f'expect(shown).toBe({message})\n')

    refreshed = 'expect(app.texts().some(t=>t.includes("Could not refresh SDKMAN"))).toBe(false)\n'

    def changed(verb, label, code):
        return (choose(verb, True) + press("terminal-hide") + action(label)
                + contains(f"Package command exited with code {code}.") + refreshed + dismiss)

    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + wait("sdkman-install-manager") + shot("missing"))
        assert not manager.exists()
        prepare(manager)
        steps(press("catalog-refresh") + check + action("Install") + shot("en"))
        steps(choose("install", False) + action("Install") + 'expect(app.count("id:terminal-hide")).toBe(0)\n')
        assert not calls.exists() and not version.exists()
        # A foreign install appeared after the catalog loaded. The stale Install
        # request must be rejected before a PTY can issue any command.
        version.mkdir()
        sentinel = version / "external"
        sentinel.write_text("unchanged")
        steps(choose("install", True) + wait("terminal-hide")
              + contains("The selected SDKMAN installation changed") + shot("stale")
              + press("terminal-hide") + dismiss + action("Install"))
        assert not calls.exists() and sentinel.read_text() == "unchanged"
        steps(press("catalog-refresh") + action("Uninstall") + wait(installed))
        sentinel.unlink()
        version.rmdir()
        steps(press("catalog-refresh") + action("Install")
              + f'expect(app.count("id:{installed}")).toBe(0)\n')

        # Cancel after the shell has written its PID. terminal-hide alone would
        # merely detach; terminal-end must close, reap and refresh the catalog.
        (manager / "hold").touch()
        steps(choose("install", True) + wait("terminal-end")
              + 'await app.waitUntil(()=>app.enabled("id:terminal-end"))\n')
        pid = waiting_pid(manager / "waiting-pid")
        steps(press("terminal-hide") + press("terminal-open")
              + 'await app.press("label:sdk install gradle 8.14.3")\n' + wait("terminal-end")
              + 'await app.waitUntil(()=>app.enabled("id:terminal-end"))\n')
        assert waiting_pid(manager / "waiting-pid") == pid and calls.read_text().splitlines() == [install]
        phase.write_text("after-cancel\n")
        steps(press("terminal-end") + 'await app.waitUntil(()=>!app.count("id:terminal-hide"))\n'
              + wait("sdkman-gradle-row-8.12.1") + action("Install") + refreshed + shot("canceled") + dismiss)
        reaped(pid)
        assert calls.read_text().splitlines() == [install] and not version.exists()
        (manager / "hold").unlink()

        phase.write_text("after-failure\n")
        (manager / "fail").touch()
        steps(changed("install", "Install", 23) + wait("sdkman-gradle-row-8.12.2"))
        assert calls.read_text().splitlines() == [install] * 2 and not version.exists()
        (manager / "fail").unlink()

        # Installation succeeds, but the automatic catalog read fails. Keep the
        # stale snapshot disabled and retry only the read, never the install.
        phase.write_text("fail-refresh\n")
        steps(choose("install", True) + press("terminal-hide")
              + contains("The SDKMAN catalog command failed")
              + contains("Package command exited with code 0.") + contains("Could not refresh SDKMAN")
              + wait("sdkman-gradle-row-8.12.2")
              + f'expect(app.enabled("id:{button}")).toBe(false)\n'
              + f'expect(app.count("id:{installed}")).toBe(0)\n' + shot("refresh-failed") + dismiss)
        assert version.is_dir() and calls.read_text().splitlines() == [install] * 3
        identity = version.stat().st_ino
        phase.write_text("retry\n")
        steps(press("catalog-refresh") + action("Uninstall") + wait(installed)
              + wait("sdkman-gradle-row-8.12.3") + shot("installed"))
        assert version.stat().st_ino == identity and calls.read_text().splitlines() == [install] * 3
        phase.write_text("normal\n")

    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + check + action("Uninstall") + wait("sdkman-gradle-installed-8.14.3"))
        steps(changed("uninstall", "Install", 0)
              + 'expect(app.count("id:sdkman-gradle-installed-8.14.3")).toBe(0)\n')
        assert not version.exists()
        assert calls.read_text().splitlines() == [install] * 3 + ["uninstall gradle 8.14.3"]
        assert (manager / "candidates/gradle/current").readlink() == Path("9.0.0")
        assert not (manager / "candidates/maven").exists()

    (home / "settings.json").write_text(json.dumps(dict(proxy=dict(on=True, proxy="export https_proxy=http://127.0.0.1:3999"), locale="zh-CN", theme="dark", accent="#409eff")))
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps('await app.setViewport(900,800)\n' + enter + check + action("安装")
              + 'await app.waitFor("text:是否安装")\n' + shot("zh"))
    print("Gradle private SDKMAN stale selection, active cancellation, failed install, partial refresh, retry and reopen passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    output = parser.parse_args().screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-sdkman-gradle-") as tmp:
        verify(Path(tmp).resolve(), output)
