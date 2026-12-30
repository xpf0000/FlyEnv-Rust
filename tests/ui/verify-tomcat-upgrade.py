"""Real Tomcat version table and PTY against a private offline Homebrew fixture."""
import argparse
import json
from pathlib import Path
import runpy
import os
import shutil
import socket
import subprocess
from urllib.parse import quote
import tempfile

from native_window import live_window, root

ui = runpy.run_path(str(Path(__file__).with_name("verify-ruby-perl.py")))
press, wait = ui["press"], ui["wait"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--failed-search", action="store_true")
    parser.add_argument("--running", type=Path, help="Disposable Tomcat 10.1.63 directory to copy into a private Cellar")
    args = parser.parse_args()
    out = args.screenshots_dir.resolve()
    out.mkdir(parents=True, exist_ok=True)

    def shot(name):
        path = json.dumps(str(out / f"tomcat-upgrade-{name}.png"))
        return f'await app.wait(300)\nawait app.screenshot({path})\n'

    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-tomcat-upgrade-") as tmp:
        base = Path(tmp).resolve()
        home, env = ui["sandbox"](base, dict(module="tomcat", brew=[]))
        env.pop("HOMEBREW_NO_INSTALL_CLEANUP", None)
        managers = base / "managers"
        mode = managers / "upgrade-test"
        mode.write_text("fail")
        if args.failed_search:
            (managers / "search-failed").touch()
        program = managers / "brew"
        fixture = (root / "tests/fixtures/server-catalog/upgrade.py").read_text()
        fixture = fixture.replace("composer", "tomcat@10").replace("2.8.7", "10.1.63_1")
        fixture = fixture.replace('versions=dict(stable="10.1.63_1")', 'versions=dict(stable="10.1.63"), revision=1')
        fixture = fixture.replace("Homebrew operation failed", "Permission denied")
        fixture = fixture.replace('elif args == ["info", "--json", "--formula", "nginx"]:', '''
elif args == ["uninstall", "--formula", "--verbose", name]:
    assert os.isatty(1)
    print("Permission denied", flush=True)
    sys.exit(7)
elif args[:3] == ["search", "-q", "--formula"]:
    assert args[3] == "/^tomcat(@[0-9.]+)?$/"
    if (base / "search-failed").exists():
        sys.exit(1)
    print("tomcat\\ntomcat@10\\ntomcat@9")
elif args[:3] == ["info", "--json", "--formula"] and len(args) > 4:
    sys.exit(1)
elif args == ["info", "--json", "--formula", "tomcat@9"]:
    if (base / "upgrade-test").read_text() == "fail":
        sys.exit(1)
    print(json.dumps([dict(name="tomcat@9", full_name="tomcat@9", versions=dict(stable="9.0.120"), installed=[])]))
elif args == ["info", "--json", "--formula", "tomcat"]:
    print(json.dumps([dict(name="tomcat", full_name="tomcat", versions=dict(stable="11.0.30"), installed=[])]))
elif args == ["info", "--json", "--formula", "nginx"]:''')
        program.write_text(fixture)
        rack = managers / "Cellar/tomcat@10"
        old = rack / "10.1.63"
        old.mkdir(parents=True)
        (old / "INSTALL_RECEIPT.json").write_text(json.dumps(dict(source=dict(tap="homebrew/core"))))
        if args.running:
            distribution = old / "libexec"
            shutil.copytree(args.running.resolve(strict=True), distribution)
            env["PATH"] = os.pathsep.join([str(distribution / "bin"), env["PATH"]])
            assert Path(shutil.which("brew", path=env["PATH"])) == program
        output = managers / "mutations"
        update = "upgrade-brew-tomcat%4010"
        confirm = "brew-upgrade-confirm"
        end = "brew-task-end"
        done = 'await app.waitUntil(()=>app.accessibility("id:brew-task-end")?.label==="OK",{timeout:30000})\n'
        command = "upgrade --formula --verbose homebrew/core/tomcat@10 1"
        try:
            with live_window("App.tsx", home, env=env, startup_timeout=1200,
                             reject_log=("rebuilt App.tsx", "Rust code changed")) as step:
                if args.failed_search:
                    step(press("nav-tomcat") + press("tab-versions") + press("tab-brew")
                         + 'await app.waitFor("text:Could not read the Homebrew catalog.")\n'
                         + shot("search-error")
                         + 'expect(app.count("id:change-brew-tomcat")).toBe(0)\n'
                         + 'expect(app.count("id:change-brew-tomcat%4010")).toBe(0)')
                    calls = (managers / "calls").read_text().splitlines()
                    assert any(c.startswith("search -q --formula") for c in calls)
                    assert not any(c.startswith("info ") for c in calls)
                    assert not output.exists()
                    print("PASS failed search, error shown without metadata queries")
                    return
                if args.running:
                    binary = distribution / "bin/catalina.sh"
                    key = quote(str(binary), safe="")
                    start, stop = "service-start-" + key, "service-stop-" + key
                    step(press("nav-tomcat") + press("tab-service") + wait(start) + wait("tomcat-base-directory"))
                    config = home / "tomcat/profiles/tomcat10/conf/server.xml"
                    with socket.socket() as listener:
                        listener.bind(("127.0.0.1", 0))
                        port = listener.getsockname()[1]
                    text = config.read_text().replace('port="8080"', f'port="{port}"')
                    assert f'port="{port}"' in text
                    config.write_text(text)
                    step(press(start) + wait(stop) + press("tab-versions") + press("tab-brew")
                         + wait("change-brew-tomcat%4010"))
                    def owner():
                        pid = subprocess.check_output(["/usr/sbin/lsof", "-nP", "-t", f"-iTCP:{port}", "-sTCP:LISTEN"], text=True).strip()
                        cmd = subprocess.check_output(["ps", "-p", pid, "-o", "command="], text=True)
                        assert str(distribution) in cmd and str(home) in cmd
                        return int(pid)
                    pid = owner()
                    calls = managers / "calls"
                    assert "info --json --formula tomcat@10" in calls.read_text()
                    confirm_remove = ('app.onDialog(d=>JSON.stringify(d).includes("uninstall --formula --verbose homebrew/core/tomcat@10")?"Confirm":"Cancel")\n'
                                      + press("change-brew-tomcat%4010"))
                    step(confirm_remove +
                         'await app.waitUntil(()=>app.texts().some(t=>t.includes("Stop services using this Homebrew") || t.includes("Stop running services")),{timeout:12000})\n'
                         + shot("running-guard"))
                    assert owner() == pid and binary.is_file() and not output.exists()
                    assert not any(line.startswith("uninstall ") for line in calls.read_text().splitlines())
                    step(press(end) + wait("change-brew-tomcat%4010") + press("switch-tomcat")
                         + 'await app.waitUntil(()=>String(app.accessibility("id:switch-tomcat")?.checked)==="false" && app.enabled("id:switch-tomcat"),{timeout:20000})')
                    with socket.socket() as probe:
                        assert probe.connect_ex(("127.0.0.1", port)) != 0
                    step(confirm_remove + done + 'expect(app.texts().some(t=>t.includes("Permission denied"))).toBe(true)\n' + shot("manual-stop"))
                    assert calls.read_text().splitlines().count("uninstall --formula --verbose homebrew/core/tomcat@10") == 1
                    assert binary.is_file()
                    print("PASS run guard, same PID", pid, "manual stop and private uninstall refusal")
                    return
                step(press("nav-tomcat") + press("tab-versions") + press("tab-brew")
                     + wait("change-brew-tomcat") + wait(update) + shot("mixed")
                     + 'expect(app.count("id:change-brew-tomcat%409")===0 || !app.enabled("id:change-brew-tomcat%409")).toBe(true)')
                calls = (managers / "calls").read_text().splitlines()
                assert "info --json --formula tomcat@9" in calls and "info --json --formula tomcat@10" in calls
                assert any(c.startswith("info --json --formula ") and len(c.split()) > 4 for c in calls)
                step(press(update) + wait(confirm) + shot("preview") + press("brew-upgrade-cancel"))
                assert not output.exists()
                step(press(update) + press(confirm) + done + 'expect(app.texts().some(t=>t.includes("Permission denied"))).toBe(true)\n'
                     + shot("refused") + press(end) + wait(update))
                assert output.read_text().splitlines() == [command]
                assert list(rack.iterdir()) == [old]
                mode.write_text("success")
                step(press(update) + press(confirm) +
                     done
                     + shot("success") + press(end) + wait("change-brew-tomcat%409")
                     + f'await app.waitUntil(()=>!app.count("id:{update}"))\n' + shot("refreshed"))
                assert output.read_text().splitlines() == [command, command]
                assert (rack / "10.1.63_1/INSTALL_RECEIPT.json").is_file() and old.is_dir()
                print("PASS batch fallback, cancel, permission failure, retry and revision-only upgrade")
        finally:
            if (managers / "calls").exists():
                print((managers / "calls").read_text()[-1700:])


if __name__ == "__main__":
    main()
