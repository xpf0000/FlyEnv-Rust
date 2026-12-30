"""Run Rustup's normal macOS page with a private manager and installer fixture."""
import argparse
import json
import os
from pathlib import Path
import runpy
import shlex
import subprocess
import time
from tempfile import TemporaryDirectory

from native_window import live_window
from node_window import application_environment, show_node_navigation

helpers = runpy.run_path(str(Path(__file__).with_name("verify-sdkman-gradle.py")))
wait, press, contains = (helpers[name] for name in ("wait", "press", "contains"))

TOOLCHAIN = r'''
create_toolchain() {
  name="$1"; version="$2"
  dir="$RUSTUP_HOME/toolchains/$name/bin"
  /bin/mkdir -p "$dir"
  printf '#!/bin/sh\necho "cargo %s (fixture)"\n' "$version" > "$dir/cargo"
  printf '#!/bin/sh\necho "rustc %s (fixture)"\n' "$version" > "$dir/rustc"
  /bin/chmod 700 "$dir/cargo" "$dir/rustc"
}
'''
LAUNCHER = r'''#!/bin/sh
set -eu
[ -f "$RUSTUP_HOME/.fixture" ] || exit 79
''' + TOOLCHAIN + r'''
case "$1 ${2:-}" in
  "toolchain list")
    echo read >> "$RUSTUP_HOME/reads"
    read -r active < "$RUSTUP_HOME/default"
    for d in "$RUSTUP_HOME/toolchains/"*; do
      [ -d "$d" ] || continue
      name=${d##*/}
      if [ "$name" = "$active" ]; then echo "$name (active, default)"; else echo "$name"; fi
    done ;;
  "show active-toolchain")
    read -r active < "$RUSTUP_HOME/default"
    resolved=${RUSTUP_TOOLCHAIN:-$active}
    [ -d "$RUSTUP_HOME/toolchains/$resolved" ] || exit 72
    echo "$resolved (fixture)" ;;
  "show ") echo 'Default host: aarch64-apple-darwin' ;;
  "target list")
    [ "$3 $4" = "--toolchain 1.84.0-aarch64-apple-darwin" ] || exit 73
    echo 'aarch64-apple-darwin (installed)'
    if [ -f "$RUSTUP_HOME/wasm" ]; then
      echo 'wasm32-unknown-unknown (installed)'
    else echo 'wasm32-unknown-unknown'; fi
    echo 'x86_64-apple-darwin' ;;
  *)
    [ -t 0 ] && [ -t 1 ] || exit 71
    if [ "$1" = default ]; then
      [ "${https_proxy:-}" != http://127.0.0.1:3999 ] || exit 81
    else
      [ "${https_proxy:-}" = http://127.0.0.1:3999 ] || exit 82
    fi
    echo "$*" >> "$RUSTUP_HOME/calls"
    if [ -f "$RUSTUP_HOME/hold" ]; then
      echo "$$" > "$RUSTUP_HOME/pid"
      read -r ignored
    fi
    [ ! -f "$RUSTUP_HOME/fail" ] || exit 23
    case "$*" in
      "install 1.83.0") create_toolchain 1.83.0-aarch64-apple-darwin 1.83.0 ;;
      "uninstall 1.83.0"|"uninstall 1.85.0")
         dir="$RUSTUP_HOME/toolchains/$2-aarch64-apple-darwin"
         [ -d "$dir" ] || exit 0
         /bin/rm "$dir/bin/cargo" "$dir/bin/rustc"
         /bin/rmdir "$dir/bin" "$dir" ;;
      "default 1.84.0-aarch64-apple-darwin") echo "$2" > "$RUSTUP_HOME/default" ;;
      "target add wasm32-unknown-unknown --toolchain 1.84.0-aarch64-apple-darwin") /usr/bin/touch "$RUSTUP_HOME/wasm" ;;
      "target remove wasm32-unknown-unknown --toolchain 1.84.0-aarch64-apple-darwin") /bin/rm "$RUSTUP_HOME/wasm" ;;
      *) exit 64 ;;
    esac ;;
esac
'''
BOOTSTRAP = r'''#!/bin/sh
set -eu
[ -f "$RUSTUP_HOME/.fixture" ] || exit 79
[ "${https_proxy:-}" = http://127.0.0.1:3999 ] || exit 83
case "$*" in *"https://sh.rustup.rs") ;; *) exit 78 ;; esac
/bin/cat <<'SH'
set -eu
[ -f "$RUSTUP_HOME/.fixture" ]
printf 'Press Return to continue\n' > /dev/tty
echo "$$" > "$RUSTUP_HOME/prompt"
read -r answer < /dev/tty
''' + TOOLCHAIN + r'''
/bin/mkdir -p "$CARGO_HOME/bin"
cp "$RUSTUP_HOME/launcher" "$CARGO_HOME/bin/rustup"
chmod 700 "$CARGO_HOME/bin/rustup"
create_toolchain stable-aarch64-apple-darwin 1.85.0
create_toolchain 1.85.0-aarch64-apple-darwin 1.85.0
create_toolchain 1.85.0-x86_64-apple-darwin 1.85.0
create_toolchain 1.84.0-aarch64-apple-darwin 1.84.0
echo stable-aarch64-apple-darwin > "$RUSTUP_HOME/default"
echo bootstrap >> "$RUSTUP_HOME/calls"
SH
'''


def executable(path, script):
    path.write_text(script)
    path.chmod(0o700)


def verify(base, output):
    app = base / "app"
    owner = app / "rust"
    (owner / "cache").mkdir(parents=True)
    (owner / "initialized").touch()
    (owner / "cache/versions-mac-arm64.json").write_text(json.dumps(["1.85.0","1.84.0","1.83.0"]))
    show_node_navigation(app)
    visibility = app / "module-visibility.json"
    setup = json.loads(visibility.read_text())
    setup["showItem"].update(rust=True, node=False)
    visibility.write_text(json.dumps(setup))
    manager, cargo, tools = base/"rustup", base/"cargo", base/"tools"
    for p in (manager,cargo,tools):
        p.mkdir()
    (manager/".fixture").touch()
    executable(manager/"launcher", LAUNCHER)
    executable(tools/"curl", BOOTSTRAP)

    env = application_environment(base, base/"fnm", base/"nvm")
    env.pop("https_proxy", None)
    actual_cargo = Path(subprocess.check_output(["rustup","which","cargo"],text=True).strip())
    assert actual_cargo.is_file() and actual_cargo.name == "cargo"
    build_cache = Path(os.environ.get("CARGO_HOME", str(Path.home()/".cargo")))
    build_toolchains = Path(os.environ.get("RUSTUP_HOME", str(Path.home()/".rustup")))
    # Cargo compiles the project's NSH host with its usual registry and compiler.
    # Only the launched app needs to see the private Rustup fixture.
    executable(tools/"cargo", "#!/bin/sh\n" +
               f"export CARGO_HOME={shlex.quote(str(build_cache))}\n" +
               f"export RUSTUP_HOME={shlex.quote(str(build_toolchains))}\n" +
               "unset RUSTUP_TOOLCHAIN RUSTC\n" +
               f"exec {shlex.quote(str(actual_cargo))} \"$@\"\n")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base),
               CARGO_HOME=str(cargo), RUSTUP_HOME=str(manager), CARGO_NET_OFFLINE="true",
               RUSTUP_TOOLCHAIN="1.84.0-aarch64-apple-darwin")
    env["PATH"] = os.pathsep.join((str(tools), str(actual_cargo.parent),env["PATH"]))
    calls = manager/"calls"
    enter = press("nav-rust") + wait("rust-tabs") + press("tab-rustup")
    terminal = wait("rustup-task-terminal")
    end = "rustup-task-end"
    ok = f'await app.waitUntil(()=>app.accessibility("id:{end}")?.label==="OK")\n'
    enable = f'await app.waitUntil(()=>app.enabled("id:{end}"))\n'
    current = wait("rustup-current-1.85.0")
    active = manager/"toolchains/1.83.0-aarch64-apple-darwin"
    target = "rustup-target-action-wasm32-unknown-unknown"

    def shot(state):
        return 'await app.wait(250)\n' + f'await app.screenshot({json.dumps(str(output / (state + ".png")))})\n'

    def execute(button):
        return press(button) + terminal + ok

    def search(prefix, query, match, hidden):
        input_id = json.dumps("id:" + prefix + "-search")
        absent = json.dumps("id:" + hidden)
        return (f'await app.type({input_id},{json.dumps(query)})\n' + wait(match)
                + f'await app.waitUntil(()=>!app.accessibility({absent}))\n'
                + shot("en-" + prefix + "-search")
                + 'await app.keyboard.press("mod+a")\nawait app.keyboard.press("backspace")\n'
                + wait(hidden))

    (app/"settings.json").write_text(json.dumps(dict(proxy=dict(on=True, proxy="export https_proxy=http://127.0.0.1:3999"), locale="en",theme="light",accent="#409eff")))
    with live_window("App.tsx", app, env=env, startup_timeout=1200) as step:
        step(enter + wait("rustup-missing") + shot("en-rustup-missing"))
        assert not calls.exists()
        step(press("rustup-install-manager") + terminal + enable)
        helpers["waiting_pid"](manager/"prompt")
        step('await app.keyboard.press("enter")\n' + ok + shot("en-rustup-bootstrap"))
        # Rust/rustup.vue refreshes at exit and again on explicit confirmation.
        reads = manager / "reads"
        assert reads.is_file()
        before_confirm = reads.stat().st_size
        step(press(end) + current)
        for _ in range(100):
            if reads.stat().st_size > before_confirm:
                break
            time.sleep(0.03)
        assert reads.stat().st_size > before_confirm, "confirmation must re-read Rustup"
        assert calls.read_text().splitlines() == ["bootstrap"]
        step(current + wait("rustup-version-row-1.84.0") + shot("en-rustup-versions"))
        step(search("rustup-version", " 1.84 ", "rustup-version-row-1.84.0", "rustup-version-row-1.85.0"))
        for _ in range(2):
            step(execute("rustup-version-action-1.85.0") + press(end) + current)
            assert not (manager/"toolchains/1.85.0-aarch64-apple-darwin").exists()
            assert (manager/"toolchains/stable-aarch64-apple-darwin").is_dir()
            assert (manager/"toolchains/1.85.0-x86_64-apple-darwin").is_dir()
        # Changing the on-disk feed after selection must not issue another lookup
        # or invalidate the version selected from the admitted Rust catalog.
        cache = owner / "cache/versions-mac-arm64.json"
        before = cache.read_bytes()
        cache.write_text(json.dumps(["1.85.0","1.84.0"]))
        (manager/"hold").touch()
        step(press("rustup-version-action-1.83.0") + terminal + enable)
        pid = helpers["waiting_pid"](manager/"pid")
        cache.write_bytes(before)
        step(press("tab-service") + press("tab-rustup") + terminal
             + 'expect(app.enabled("id:rustup-refresh")).toBe(false)\n' + shot("en-rustup-running")
             + press(end) + wait("rustup-versions"))
        helpers["reaped"](pid)
        assert not active.exists()
        (manager/"hold").unlink()
        (manager/"fail").touch()
        step(execute("rustup-version-action-1.83.0") + contains("23") + press(end) + wait("rustup-versions"))
        assert not active.exists()
        (manager/"fail").unlink()
        step(execute("rustup-version-action-1.83.0") + press(end) + wait("rustup-reveal-1.83.0"))
        assert active.is_dir()
        step(execute("rustup-version-action-1.83.0") + press(end) + wait("rustup-version-action-1.83.0"))
        assert not active.exists()
        step('await app.hover("id:rustup-version-row-1.84.0")\n'
             + execute("rustup-default-1.84.0") + press(end) + wait("rustup-current-1.84.0"))
        assert (manager/"default").read_text().strip() == "1.84.0-aarch64-apple-darwin"
        step(press("tab-target") + wait("rustup-targets") + shot("en-rustup-targets")
             + search("rustup-target", " wasm ", "rustup-target-row-wasm32-unknown-unknown",
                      "rustup-target-row-aarch64-apple-darwin")
             + execute(target) + press(end) + wait(target))
        assert (manager/"wasm").is_file()
        step(execute(target) + press(end) + wait(target))
        assert not (manager/"wasm").exists()
    (app/"settings.json").write_text(json.dumps(dict(proxy=dict(on=True, proxy="export https_proxy=http://127.0.0.1:3999"), locale="zh-CN",theme="dark",accent="#409eff")))
    with live_window("App.tsx", app, env=env, startup_timeout=1200) as step:
        step('await app.setViewport(900,800)\n' + enter + wait("rustup-current-1.84.0")
             + shot("zh-rustup-versions") + press("tab-target") + wait("rustup-targets") + shot("zh-rustup-targets"))
    assert calls.read_text().splitlines() == ["bootstrap", "uninstall 1.85.0", "uninstall 1.85.0",
        "install 1.83.0", "install 1.83.0", "install 1.83.0", "uninstall 1.83.0",
        "default 1.84.0-aarch64-apple-darwin",
        "target add wasm32-unknown-unknown --toolchain 1.84.0-aarch64-apple-darwin",
        "target remove wasm32-unknown-unknown --toolchain 1.84.0-aarch64-apple-darwin"]
    print("Rustup private bootstrap, cancel, failed change, release/default/target, bilingual reopen passed",flush=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--screenshots-dir", type=Path, required=True)
    output = cli.parse_args().screenshots_dir.resolve()
    output.mkdir(parents=True,exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-rustup-") as temp:
        verify(Path(temp).resolve(), output)
