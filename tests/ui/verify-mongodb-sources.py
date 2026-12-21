"""Verify MongoDB package sources in normal AppKit windows. System managers are read-only."""
import argparse
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window, root
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", required=True, type=Path)
parser.add_argument("--mode", choices=["controlled", "system", "both"], default="both")
args = parser.parse_args()
screens = args.screenshots_dir.resolve()
screens.mkdir(exist_ok=True, parents=True)


def click(identity):
    return f'await app.press("id:{identity}")\n'


def wait(identity):
    return f'await app.waitFor("id:{identity}",{{timeout:50000}})\n'


def shot(file):
    return f'await app.screenshot({json.dumps(str(screens / file))})\n'


def system(steps, env):
    def read(name, *arguments):
        return subprocess.run([name, *arguments], text=True, capture_output=True,
                              env=env, timeout=45)

    steps(click("tab-brew"))
    taps = read("brew", "tap")
    assert taps.returncode == 0 and "mongodb/brew" in taps.stdout.splitlines()
    names = read("brew", "search", "-q", "--formula", "/(mongodb-community|mongodb-enterprise)(@[0-9.]+)?$/")
    assert names.returncode == 0
    names = [name for name in names.stdout.split() if name.startswith("mongodb/brew/")]
    assert names
    metadata = read("brew", "info", "--json", "--formula", *names)
    if metadata.returncode:
        assert "untrusted tap" in metadata.stderr, metadata.stderr
        steps(wait("brew-trust-help") + "".join(
            f'expect(app.count("id:repair-trust-{key}") + app.count("id:change-brew-{key}")).toBe(1)\n'
            for key in (quote(name, safe="") for name in names))
            + "".join(f'await app.waitFor("text:{name.split("/")[-1]}")\n' for name in names)
            + shot("mongodb-brew-diagnostic.png")
            + 'await app.setViewport(800,600)\nawait app.wait(350)\n' + shot("brew-narrow.png")
            + 'await app.setViewport(1200,800)\n')
    else:
        row = json.loads(metadata.stdout)[0]
        steps(wait("change-brew-" + quote(row["full_name"], safe="")) + shot("mongodb-brew-catalog.png"))
    print("System brew reports", len(names), "server formula names; metadata status", metadata.returncode, flush=True)
    lookup = read("port", "search", "--name", "--line", "--regex", "^mongodb[0-9]*$")
    assert lookup.returncode == 0
    name, version, _, _ = next(line.split("\t") for line in lookup.stdout.splitlines() if line.startswith("mongodb\t"))
    steps(click("tab-port") + wait("copy-catalog-port-" + name + "-" + version) + shot("mongodb-port-catalog.png"))
    if Path(shutil.which("port", path=env["PATH"])) == Path("/opt/local/bin/port"):
        status = read("port", "installed", name)
        assert status.returncode == 0
        verb = "uninstall --follow-dependents" if any(line.strip().startswith(name + " @") for line in status.stdout.splitlines()) else "install"
        prefix = "/usr/bin/sudo /opt/local/bin/port"
        reviewed = prefix + " clean -v " + name + "\n" + prefix + " " + verb + " -v " + name
        steps('app.onDialog(()=>"Cancel")\n' + click("change-port-" + name)
              + 'expect(app.dialogs().some(dialog=>Object.values(dialog).some(value=>typeof value==="string" && value.includes('
              + json.dumps(reviewed) + ')))).toBe(true)\n')
    print("System MacPorts reports", name, version, flush=True)


def controlled(steps, private):
    name = "mongodb/brew/mongodb-community@7.0"
    brew = "change-brew-" + quote(name, safe="")
    steps(click("tab-brew") + wait("catalog-add-tap") + 'app.onDialog(()=>"Cancel")\n' + click("catalog-add-tap"))
    assert not (private / "tapped").exists()

    terminal = wait("brew-task-terminal") + 'expect(app.count("id:terminal-hide")).toBe(0)\n'
    done = 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:45000})\n'
    end = click("brew-task-end") + 'await app.waitUntil(()=>!app.count("id:brew-task-terminal"))\n'

    def change(identity, completed, command=None):
        inspected = ''
        if command:
            inspected = ('expect(app.dialogs().some(dialog=>Object.values(dialog).some(value=>'
                         'typeof value==="string" && value.includes('+json.dumps(command)+')))).toBe(true)\n')
        if identity == brew:
            installing = " install --formula " in command
            steps('const before=app.dialogs().length\napp.onDialog(()=>"Confirm")\n' + click(identity) + terminal
                  + ('expect(app.dialogs().length).toBe(before)\n' if installing else inspected)
                  + done + 'await app.waitFor("text:Homebrew operation succeeded.")\n'
                  + shot("install.png" if installing else "uninstall.png") + end + completed)
        else:
            steps('app.onDialog(()=>"Confirm")\n' + click(identity) + wait("terminal-hide") + inspected +
                  click("terminal-hide") + completed)

    change("catalog-add-tap", wait(brew))
    for identity, state in [(brew, private / "mongodb-community@7.0"), ("change-port-mongodb", private / "port-installed")]:
        if identity != brew:
            steps(click("tab-port") + wait(identity))
        executable = shlex.quote(str(private / ("brew" if identity == brew else "port")))
        install = executable + (" install --formula --verbose " + name if identity == brew else " clean -v mongodb\n" + executable + " install -v mongodb")
        change(identity, f'await app.waitUntil(()=>app.accessibility("id:{identity}")?.label==="Uninstall",{{timeout:30000}})\n', install.replace("'\"'\"'", "'\\''"))
        assert state.exists()
        if identity == brew:
            steps('if(app.count("id:notice-close")) await app.press("id:notice-close")\nawait app.setViewport(860,640)\n' + shot("mongodb-brew-controlled-narrow.png"))
        uninstall = executable + (" uninstall --formula --verbose " + name if identity == brew else " clean -v mongodb\n" + executable + " uninstall --follow-dependents -v mongodb")
        change(identity, f'await app.waitUntil(()=>app.accessibility("id:{identity}")?.label==="Install",{{timeout:30000}})\n', uninstall.replace("'\"'\"'", "'\\''"))
        assert not state.exists()
    # One rejected formula must not hide the independently readable sibling.
    (private / "restricted").touch()
    repair = "repair-trust-" + quote(name, safe="")
    other = "change-brew-" + quote("mongodb/brew/mongodb-enterprise", safe="")
    steps(click("tab-brew") + click("catalog-refresh") + wait(repair) + wait(other)
          + f'expect(app.count("id:{brew}")).toBe(0)\n'
          + f'await app.waitUntil(()=>app.enabled("id:{other}"))\n' + shot("mixed-trust.png"))
    steps('app.onDialog(()=>"Cancel")\n' + click(repair))
    assert "brew trust" not in (private / "calls").read_text()
    assert (private / "restricted").exists()
    command = shlex.quote(str(private / "brew")).replace("'\"'\"'", "'\\''") + " trust --formula " + name
    start = ('app.onDialog(()=>"Confirm")\n' + click(repair) + terminal
             + 'expect(app.dialogs().some(dialog=>Object.values(dialog).some(value=>'
             + 'typeof value==="string" && value.includes('+json.dumps(command)+')))).toBe(true)\n')
    (private / "deny").touch()
    steps(start + done + 'expect(app.texts().some(t=>t.includes("19"))).toBe(true)\n'
          + 'expect(app.texts().some(t=>t.includes("Could not refresh Homebrew"))).toBe(false)\n'
          + shot("repair-failed.png") + end + wait(repair))
    assert (private / "restricted").exists()
    (private / "deny").unlink()
    (private / "wait-for-repair").touch()
    steps(start + click("tab-service") + wait("service-alias-heading")
          + click("tab-versions") + click("tab-brew") + terminal
          + 'expect(app.accessibility("id:brew-task-end")?.label).toBe("Cancel")\n'
          + 'expect(app.texts().some(t=>t.includes("Exited (19)"))).toBe(false)\n'
          + shot("repair-terminal.png"))
    (private / "wait-for-repair").unlink()
    steps(done + 'await app.waitFor("text:Homebrew operation succeeded.")\n'
          + shot("repair-finished.png") + end + wait(brew) + f'expect(app.count("id:{repair}")).toBe(0)\n'
          + shot("repair-refreshed.png"))
    assert not (private / "restricted").exists()
    calls = (private / "calls").read_text().splitlines()
    assert calls.count("brew tap mongodb/brew") == 1
    assert calls.count("brew install --formula --verbose " + name) == calls.count("brew uninstall --formula --verbose " + name) == 1
    assert calls.count("port clean -v mongodb") == 2
    assert "port uninstall --follow-dependents -v mongodb" in calls
    assert [line for line in calls if line.startswith("brew trust")] == ["brew trust --formula " + name] * 2


for mode in (["system", "controlled"] if args.mode == "both" else [args.mode]):
    with tempfile.TemporaryDirectory(prefix="flyenv-mongo-catalog-") as tmp:
        base = Path(tmp).resolve()
        home = base / "data"
        home.mkdir()
        show_node_navigation(home)
        file = home / "module-visibility.json"
        flags = json.loads(file.read_text())
        flags["showItem"].update({"node": False, "mongodb": True})
        file.write_text(json.dumps(flags))
        env = application_environment(base, base / "fnm", base / "nvm")
        private_home = base / "user"
        private_home.mkdir()
        env.update(HOME=str(private_home), HOMEBREW_CACHE=str(base / "brew-cache"), HOMEBREW_LOGS=str(base / "brew-logs"))
        private = base / "test's managers"
        env.update(HOMEBREW_NO_AUTO_UPDATE="1", HOMEBREW_NO_ANALYTICS="1", HOMEBREW_NO_ENV_HINTS="1", LC_ALL="C")
        if mode == "controlled":
            private.mkdir()
            env.update(ZDOTDIR=str(private_home), FLYENV_TEST_MANAGERS=str(private))
            (private_home / ".zshrc").write_text('export PATH="$FLYENV_TEST_MANAGERS:$PATH"\n')
            (private / "Cellar").mkdir()
            (private / "isolated-test").touch()
            for name in ["brew", "port"]:
                exe = private / name
                shutil.copyfile(root / "tests/fixtures/mongodb-catalog" / name, exe)
                exe.chmod(0o700)
            env["PATH"] = str(private) + os.pathsep + env["PATH"]
        with live_window("App.tsx", home, env=env, startup_timeout=420) as steps:
            steps(wait("nav-mongodb") + click("nav-mongodb") + wait("tab-versions") + click("tab-versions") + wait("version-source") +
                  'expect(app.accessibility("id:tab-versions")?.selected).toBe(true)\n')
            if mode == "system":
                system(steps, env)
            else:
                controlled(steps, private)
        print("Passed MongoDB normal AppKit", mode, flush=True)
