"""Use the actual macOS toolbox to stop only a dedicated loopback test listener."""
import argparse
import json
from pathlib import Path
import signal
import subprocess
import sys
import tempfile

from native_window import live_window
from node_window import application_environment

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
out = parser.parse_args().screenshots_dir.resolve()
out.mkdir(parents=True, exist_ok=True)

with tempfile.TemporaryDirectory(prefix="flyenv-port-tool-") as temporary:
    base = Path(temporary).resolve()
    home = base / "data"
    home.mkdir()
    inventory = Path(__file__).resolve().parents[2] / "docs/v1/INVENTORY.json"
    entries = json.loads(inventory.read_text())["entries"]
    visible = {i["id"][7:]: i["id"] == "module.tools" for i in entries if i["id"].startswith("module.")}
    (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
    (home / "settings.json").write_text(json.dumps(dict(locale="en", theme="light", accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    user = base / "user"
    user.mkdir()
    env.update(HOME=str(user), ZDOTDIR=str(user), CFFIXED_USER_HOME=str(user))
    enter = """
await app.waitFor("id:nav-tools")
await app.press("id:nav-tools")
await app.waitFor("id:tools-search")
await app.paste("id:tools-search",{text:"Port Kill"})
await app.waitFor("id:tools-open-PortKill")
await app.press("id:tools-open-PortKill")
await app.waitFor("id:port-input")
expect(String(app.accessibility("id:port-sudo").checked)).toBe("false")
expect(app.accessibility("id:port-kill-all").disabled).toBe(true)
"""
    source = ("import socket, time; sock = socket.socket(); sock.bind(('127.0.0.1', 0)); "
              "sock.listen(); print(sock.getsockname()[1], flush=True); time.sleep(240)")
    with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
        step(enter)
        child = subprocess.Popen([sys.executable, "-I", "-S", "-c", source], stdout=subprocess.PIPE,
                                 text=True, start_new_session=True)
        try:
            port = int(child.stdout.readline())
            step(f"""
await app.paste("id:port-input",{{text:"{port}"}})
await app.press("id:port-search")
await app.waitFor("id:port-row-{child.pid}",{{timeout:20000}})
expect(app.accessibility("id:port-kill-selected").disabled).toBe(true)
await app.press("id:port-select-{child.pid}")
expect(app.accessibility("id:port-kill-selected").disabled).toBe(false)
await app.wait(400)
await app.screenshot({json.dumps(str(out / 'selected.png'))})
await app.press("id:port-kill-all")
await app.waitFor("id:port-cancel")
await app.press("id:port-cancel")
await app.wait(400)
expect(app.shows("id:port-confirm")).toBe(false)
""")
            assert child.poll() is None, "Cancel must leave the fixture running"
            # No external owner, no child and no other selected row are accepted.
            # Match by both PID and the test executable, then use only Clean Select.
            step(f"""
expect(app.shows("id:port-row-{child.pid}")).toBe(true)
expect(app.texts().some(item=>item.includes("sock.listen()"))).toBe(true)
expect(String(app.accessibility("id:port-select-{child.pid}").checked)).toBe("true")
expect(String(app.accessibility("id:port-sudo").checked)).toBe("false")
await app.press("id:port-kill-selected")
await app.waitFor("text:Are you sure to end the selected process?")
await app.wait(350)
await app.screenshot({json.dumps(str(out / 'confirm.png'))})
""")
            assert child.poll() is None
            step(f"""
await app.press("id:port-approve")
await app.waitFor("id:port-empty",{{timeout:20000}})
expect(app.shows("id:port-row-{child.pid}")).toBe(false)
expect(app.shows("id:port-sudo-dialog")).toBe(false)
expect(app.shows("id:message-success")).toBe(true)
expect(app.shows("id:message-warning")).toBe(true)
await app.screenshot({json.dumps(str(out / 'refresh.png'))})
""")
            assert child.wait(timeout=4) == -signal.SIGKILL
        finally:
            if child.poll() is None:
                child.terminate()
                child.wait(timeout=5)
            child.stdout.close()
    with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
        step(enter + f"""
await app.type("id:port-input","{str(port)[0]}")
await app.waitFor("id:port-history-0")
expect(app.shows("text:{port}")).toBe(true)
await app.press("id:port-history-0")
await app.waitFor("id:message-warning",{{timeout:20000}})
await app.hover("id:port-input")
await app.waitFor("id:port-clear")
await app.press("id:port-clear")
expect(app.accessibility("id:port-search").disabled).toBe(true)
""")
    print("PASS real macOS listener, cancel, selected-only signal, empty refresh and history after relaunch")
