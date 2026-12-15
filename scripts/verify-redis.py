"""Verify Redis and Nginx through an opt-in AppKit composition and two real loopback clients."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import socket
import subprocess
import tempfile
import threading
from urllib.request import urlopen

project = Path(__file__).resolve().parents[1]
fixture = project / "tests/architecture/redis"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--terminal-target", choices=["headless", "macos"],
                    help="Run only the three real PTYs with the selected NSH host")
options = parser.parse_args()
screens = (project / options.screenshots_dir).resolve()
screens.mkdir(parents=True, exist_ok=True)


def executable_names(name):
    binary = shutil.which(name)
    if not binary:
        raise SystemExit(f"BLOCKED: {name} must already be installed and discoverable on PATH")
    return [binary, str(Path(binary).resolve())]


def suite(title, steps, env, target="macos"):
    with tempfile.NamedTemporaryFile(mode="w", prefix="RedisWorkflow", suffix=".test.tsx",
                                     dir=fixture) as source:
        source.write('import {expect, open, test} from "nsh/test"\n')
        source.write(f'test({json.dumps(title)}, async()=>{{\n')
        source.write('const app=await open("./RedisHarness.tsx",{width:1519,height:934,platform:"macos"})\n')
        source.write(steps)
        source.write('\n},120000)\n')
        source.flush()
        target_args = [] if target == "headless" else ["--target", target]
        subprocess.run(["nsh", "test", *target_args, source.name], cwd=project, env=env, check=True)


def port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def verify_redis(port):
    with socket.create_connection(("127.0.0.1", port), timeout=1) as client:
        client.sendall(b"*1\r\n$4\r\nPING\r\n")
        with client.makefile("rb") as reader:
            if reader.readline() != b"+PONG\r\n":
                return False
            client.sendall(b"*3\r\n$6\r\nCONFIG\r\n$3\r\nGET\r\n$7\r\ntimeout\r\n")
            return [reader.readline() for _ in range(5)] == [
                b"*2\r\n", b"$7\r\n", b"timeout\r\n", b"$2\r\n", b"23\r\n"
            ]


terminal_steps = (fixture / "terminals.steps").read_text()
if options.terminal_target:
    with tempfile.TemporaryDirectory(prefix="flyenv-pty-") as root:
        (Path(root) / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
        env = dict(os.environ, FLYENV_POC_HOME=root, FLYENV_ARCH_REDIS="1", HISTFILE="/dev/null")
        image = str(screens / "redis-terminal.png") if options.terminal_target == "macos" else None
        steps = terminal_steps.replace("REDIS_TERMINAL_IMAGE", json.dumps(image))
        suite("same-key native module shells and global shell keep their output and exit callbacks",
              steps, env, options.terminal_target)
    raise SystemExit(0)

redis_bins, nginx_bins = executable_names("redis-server"), executable_names("nginx")
with tempfile.TemporaryDirectory(prefix="flyenv-redis-appkit-") as home:
    (Path(home) / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    root = Path(home)
    env = dict(os.environ, FLYENV_POC_HOME=home, FLYENV_ARCH_REDIS="1")
    print(f"Redis = {redis_bins[-1]}\nNginx = {nginx_bins[-1]}\nIsolated root = {root}", flush=True)
    suite("initialize isolated module configuration", '''
await app.waitFor("id:redis-tabs")
await app.press("id:tab-config")
await app.waitFor("id:redis-config-editor")
await app.waitFor("id:config-overview")
''', env)
    assert not (root / "nginx").exists(), "Opening Redis must not construct the Nginx backend"
    suite("activate Nginx before configuring its owned prefix", '''
await app.waitFor("id:nav-redis")
await app.scroll("id:nav-redis", -3200)
await app.press("id:nav-nginx")
await app.waitFor("id:nginx-tabs")
await app.press("id:tab-config")
await app.waitFor("id:nginx-config-editor")
''', env)
    config = root / "redis/instance/redis.conf"
    original = config.read_text()
    updated, count = re.subn(r"^timeout 0$", "timeout 23", original, flags=re.MULTILINE)
    assert count == 1, "Expected one idle timeout in the pristine Redis template"
    redis_config = "# verified with AppKit\n" + updated
    match = re.search(r"^port\s+(\d+)\s*$", original, re.MULTILINE)
    assert match, "Redis configuration must contain its isolated loopback port"
    redis_port = int(match.group(1))
    nginx_port = port()
    while redis_port == nginx_port:
        nginx_port = port()
    nginx_config_path = root / "nginx/common/conf/nginx.conf"
    nginx_config = (project / "crates/modules/nginx/src/nginx.conf").read_text().replace(":18088",f":{nginx_port}")
    nginx_config_path.write_text(nginx_config)
    overlap = threading.Event()
    continued = threading.Event()
    done = threading.Event()

    def probe():
        while not done.wait(0.15):
            try:
                if not verify_redis(redis_port):
                    continue
            except OSError:
                continue
            try:
                with urlopen(f"http://127.0.0.1:{nginx_port}/redis-isolation",timeout=1) as resp:
                    if resp.status == 200 and resp.read() == b"FlyEnv Native PoC\n":
                        overlap.set()
            except OSError:
                if overlap.is_set():
                    continued.set()
                    return

    worker = threading.Thread(target=probe, daemon=True)
    worker.start()
    names = {"REDIS_BINS":redis_bins, "NGINX_BINS":nginx_bins, "REDIS_CONFIG":redis_config}
    for image in ("config","service","log","terminal"):
        names["REDIS_"+image.upper()+"_IMAGE"] = str(screens / ("redis-"+image+".png"))
    lines = (fixture / "redis.steps").read_text().replace("TERMINAL_WORKFLOW", terminal_steps)
    for key in sorted(names, key=len, reverse=True):
        lines = lines.replace(key,json.dumps(names[key]))
    try:
        suite("edit Redis, run both isolated services, inspect Redis logs and reuse its shell",lines,env)
    finally:
        done.set()
        worker.join()
    assert overlap.is_set(), "No concurrent RESP PONG and HTTP 200 from the two distinct modules"
    assert continued.is_set(), "Redis should keep serving after Nginx stops"
    assert config.read_text() == redis_config, "Redis editor changes were not persisted exactly"
    assert nginx_config_path.read_text() == nginx_config, "Nginx configuration changed during the Redis session"
    assert "ready to accept connections" in (root / "redis/instance/server.log").read_text().lower()
    assert "/redis-isolation" in (root / "nginx/common/logs/access.log").read_text()
    for closed in (redis_port,nginx_port):
        with socket.socket() as sock:
            assert sock.connect_ex(("127.0.0.1",closed)) != 0, f"Port {closed} still accepting connections"
    print(f"Verified RESP PONG on {redis_port}, concurrent HTTP 200 on {nginx_port}, Redis CONFIG GET timeout = 23, continued Redis after Nginx stopped, both logs and both closed ports.")
