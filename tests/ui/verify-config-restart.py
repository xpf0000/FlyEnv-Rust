"""Save while a real module is running and observe its new PID and live configuration."""
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import threading
from urllib.parse import quote

project = Path(__file__).resolve().parents[2]
redis_entry = project / "tests/architecture/redis"
template = (project / "crates/modules/nginx/src/nginx.conf").read_text()


def observe(module, port, pidfile):
    before = pidfile.read_text()
    with socket.create_connection(("127.0.0.1", port), timeout=0.5) as client:
        if module == "nginx":
            client.sendall(b"GET /config-restart HTTP/1.0\r\nHost: localhost\r\n\r\n")
            response = client.makefile("rb").read()
            header, body = response.split(b"\r\n\r\n", 1)
            assert b" 200 " in header
            value = body.decode().strip()
        else:
            client.sendall(b"*3\r\n$6\r\nCONFIG\r\n$3\r\nGET\r\n$7\r\ntimeout\r\n")
            with client.makefile("rb") as reader:
                fields = [reader.readline().strip() for _ in range(5)]
                assert fields[:4] == [b"*2", b"$7", b"timeout", b"$2"]
                value = fields[4].decode()
    if before == pidfile.read_text():
        return int(before.strip()), value


def run(module):
    is_nginx = module == "nginx"
    command = "nginx" if is_nginx else "redis-server"
    binary = shutil.which(command)
    if not binary:
        raise SystemExit(f"{command} missing from PATH")
    suffixes = [quote(path, safe="") for path in {binary, str(Path(binary).resolve())}]
    where = project if is_nginx else redis_entry
    entry = "./App.tsx" if is_nginx else "./RedisHarness.tsx"
    with tempfile.TemporaryDirectory(prefix="flyenv-config-restart-") as tmp:
        (Path(tmp) / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
        home = Path(tmp)
        pidfile = home / ("nginx/common/logs/nginx.pid" if is_nginx else "redis/instance/server.pid")
        config = home / ("nginx/common/conf/nginx.conf" if is_nginx else "redis/instance/redis.conf")
        with socket.socket() as reserved:
            reserved.bind(("127.0.0.1", 0))
            port = reserved.getsockname()[1]
        initial = (template.replace(":18088", f":{port}").replace("FlyEnv Native PoC", "before-save")
                   if is_nginx else f"bind 127.0.0.1\nport {port}\ntimeout 31\n")
        changed = initial.replace("before-save", "after-save") if is_nginx else initial.replace("timeout 31\n", "timeout 42\n")
        first, last = ("before-save", "after-save") if is_nginx else ("31", "42")
        observations = {}
        done = threading.Event()

        def probe():
            # Keep the proof request in the visible portion of the log editor.
            while not done.wait(0.6 if is_nginx else 0.04):
                try:
                    result = observe(module, port, pidfile)
                    if result:
                        pid, value = result
                        observations.setdefault(value, set()).add(pid)
                        # Only the external observer can append this Nginx request after the new body is live.
                        if is_nginx and value == last:
                            with socket.create_connection(("127.0.0.1", port), timeout=0.5) as proof:
                                proof.sendall(b"GET /restart-proof HTTP/1.0\r\nHost: localhost\r\n\r\n")
                                proof.makefile("rb").read()
                except (OSError, ValueError):
                    continue

        thread = threading.Thread(target=probe, daemon=True)
        thread.start()
        log_tab = "tab-accessLog" if is_nginx else "tab-serverLog"
        saved = 'line === "Success"' if is_nginx else 'line.startsWith("Saved")'
        initial_evidence = 'lines.some(v => v.includes("/config-restart"))' if is_nginx else 'lines.some(v => v.toLowerCase().includes("ready to accept connections"))'
        final_evidence = 'lines.some(v => v.includes("/restart-proof"))' if is_nginx else 'lines.filter(v => v.toLowerCase().includes("ready to accept connections")).length >= 2'
        source = f'''import {{ expect, open, test }} from "nsh/test"
test("apply the saved {module} configuration after leaving its editor", async () => {{
 const app = await open({json.dumps(entry)}, {{platform:"macos"}})
 const suffixes = {json.dumps(suffixes)}
 const action = async prefix => {{
   let id
   await app.waitUntil(() => {{ id = suffixes.map(s => "id:" + prefix + s).find(s => app.shows(s)); return !!id }}, {{timeout:20000}})
   await app.press(id)
 }}
 const edit = async text => {{
   await app.press("id:tab-config")
   const editor = "id:{module}-config-editor"
   await app.waitFor(editor)
   await app.paste(editor, {{text:" "}})
   await app.keyboard.press("mod+a")
   await app.paste(editor, {{text}})
   await app.keyboard.press("mod+s")
   await app.waitUntil(() => app.texts().some(line=>{saved}))
   await app.press("id:notice-close")
 }}
 await app.press("id:tab-service")
 await action("select-")
 await edit({json.dumps(initial)})
 await app.press("id:tab-service")
 await action("service-start-")
 await app.waitUntil(() => suffixes.some(s => app.shows("id:service-stop-" + s) && app.enabled("id:service-stop-" + s)), {{timeout:20000}})
 await app.press("id:{log_tab}")
 await app.waitUntil(() => {{const lines = app.texts(); return {initial_evidence} }}, {{timeout:15000}})
 await edit({json.dumps(changed)})
 await app.press("id:{log_tab}")
 await app.waitUntil(() => {{const lines = app.texts(); return {final_evidence} }}, {{timeout:15000}})
 await app.press("id:tab-service")
 await action("service-stop-")
}}, 60000)
'''
        env = dict(os.environ, FLYENV_POC_HOME=str(home), FLYENV_ARCH_REDIS="1" if not is_nginx else "0")
        try:
            with tempfile.NamedTemporaryFile(mode="w", dir=where, prefix="VerifySave", suffix=".test.tsx") as suite:
                suite.write(source)
                suite.flush()
                subprocess.run(["nsh", "test", "--target", "macos", suite.name], env=env, cwd=project, check=True)
            assert config.read_text() == changed
            assert len(observations.get(first, [])) == len(observations.get(last, [])) == 1, observations
            assert observations[first].isdisjoint(observations[last]), observations
            print(f"{module}: {observations}, file verified", flush=True)
        finally:
            done.set()
            thread.join()


if __name__ == "__main__":
    run("nginx")
    run("redis")
