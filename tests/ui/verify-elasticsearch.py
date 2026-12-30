"""Verify two real Elasticsearch authenticated distributions through the macOS application."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import time
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment
from search_window import show_search_navigation


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--elasticsearch", nargs=2, required=True, type=Path)
parser.add_argument("--screenshots-dir", type=Path)
parser.add_argument("--original-fixtures", type=Path)
args = parser.parse_args()
distributions = [p.resolve(strict=True).parent.parent for p in args.elasticsearch]
if args.screenshots_dir:
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)


def wait(item):
    return f'await app.waitFor("id:{item}",{{timeout:85000}})\n'


def press(item):
    return wait(item) + f'await app.press("id:{item}")\n'


def shot(name):
    if not args.screenshots_dir:
        return ""
    path = args.screenshots_dir.resolve() / f"elasticsearch-{name}.png"
    return f'await app.screenshot({json.dumps(str(path))})\n'


def act(i, start=True):
    verb, terminal = ("start", "stop") if start else ("stop", "start")
    return (press(f"service-{verb}-{rows[i]}") + wait(f"service-{terminal}-{rows[i]}")
            + f'await app.waitUntil(()=>app.enabled("id:service-{terminal}-{rows[i]}"),{{timeout:85000}})\n')


def save(text):
    code = "elasticsearch-config-0"
    return (wait(code) + f'await app.paste("id:{code}",{{text:" "}})\nawait app.keyboard.press("mod+a")\n'
            + f'await app.paste("id:{code}",{{text:{json.dumps(text)}}})\nawait app.keyboard.press("mod+s")\n'
            + 'await app.waitUntil(()=>app.texts().includes("Success"))\n' + press("message-close"))


with tempfile.TemporaryDirectory(prefix="flyenv-elasticsearch-window-") as fixture:
    base = Path(fixture).resolve()
    home = base / "application"
    home.mkdir()
    show_search_navigation(home, "elasticsearch")
    # Keep users, TLS keys, logs, JVM directories and indexes inside this
    # temporary tree. The launchers and libraries are copied from code only.
    fixture = Path(__file__).resolve().parents[1] / "parity/elasticsearch-auth-fixture.py"
    engines, credentials, versions = [], [], []
    for i, dist in enumerate(distributions):
        workspace = base / f"distribution {i}"
        workspace.mkdir()
        state = subprocess.check_output([sys.executable, "-B", fixture, "prepare", dist, workspace])
        credentials.append(json.loads(state))
        engines.append(workspace / "0")
        jar, = (dist / "lib").glob("elasticsearch-[0-9]*.jar")
        versions.append(jar.stem.removeprefix("elasticsearch-"))
    bins = [root / "bin/elasticsearch" for root in engines]
    rows = [quote(str(p), safe="") for p in bins]
    env = application_environment(base, base/"fnm", base/"nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base))
    env["PATH"] = os.pathsep.join([*(str(p.parent) for p in bins), env["PATH"]])
    enter = press("nav-elasticsearch") + wait("elasticsearch-tabs") + press("tab-service")
    pids = []
    ports = [c[k] for c in credentials for k in ("http", "transport")]

    def verify(i, mode):
        pid = home / "elasticsearch/elasticsearch.pid"
        until = time.monotonic() + 90
        while not pid.is_file() or not pid.read_text().strip().isdigit():
            assert time.monotonic() < until, "JVM did not publish its PID"
            time.sleep(.2)
        pids.append(int(pid.read_text()))
        subprocess.run([sys.executable, "-B", fixture, mode, engines[i], str(pids[-1]), versions[i]],
                       input=json.dumps(credentials[i]).encode(), check=True)
        assert (engines[i]/"config/users").read_bytes() == realms[i]
        print(versions[i], mode, pids[-1], flush=True)

    realms = [(engine/"config/users").read_bytes() for engine in engines]
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(enter + wait("service-start-" + rows[0]) + wait("service-start-" + rows[1])
              + 'expect(app.count("id:elasticsearch-enable")).toBe(0)\n'
              + 'expect(app.count("id:elasticsearch-profile")).toBe(0)\n' + shot("stopped"))
        for i in range(2):
            steps(act(i) + shot("running-" + str(i + 1)))
            verify(i, "create")
            steps(press("tab-config-0") + wait("elasticsearch-config-0")
                  + (shot("config") if i == 0 else "")
                  + press("tab-config-1") + wait("elasticsearch-config-1")
                  + press("tab-config-2") + wait("elasticsearch-config-2")
                  + press("tab-logs") + wait("elasticsearch-log")
                  + 'await app.waitUntil(()=>app.enabled("id:log-refresh"))\n' + (shot("log") if i == 1 else "")
                  + press("tab-service") + act(i, False))
            profile = engines[i]
            config = profile / "config/elasticsearch.yml"
            text = config.read_text() + "\n# Private UI edit\n"
            steps(press("tab-config-0") + save(text) + press("tab-service"))
            assert config.read_text().rstrip() == text.rstrip()
            if args.original_fixtures:
                args.original_fixtures.mkdir(parents=True, exist_ok=True)
                for name in ("elasticsearch.yml", "jvm.options", "log4j2.properties"):
                    (args.original_fixtures / f"{i}-{name}").write_bytes((profile / "config" / name).read_bytes())
                (args.original_fixtures / f"{i}-elasticsearch.log").write_bytes((profile / "logs/elasticsearch.log").read_bytes())
        assert versions[0] != versions[1] and pids[0] != pids[1]
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(enter + wait("select-" + rows[1])
              + f'await app.waitUntil(()=>app.accessibility("id:select-{rows[1]}")?.selected===true)\n')
        for i in [1, 0]:
            steps(act(i))
            verify(i, "reopen")
            steps(act(i, False))
    for port in ports:
        with socket.socket() as sock:
            assert sock.connect_ex(("127.0.0.1",port)) != 0
    if args.original_fixtures:
        records = [{"bin": str(p), "path": str(p.parent.parent), "version": version, "inEnvironment": False,
                    "running": False, "enable": True, "pid": pid} for p, version, pid in zip(bins, versions, pids[:2])]
        (args.original_fixtures / "rows.json").write_text(json.dumps(records))
    print(f"Verified Elasticsearch {versions}, server JVMs {pids}, both persistent indexes, both listeners released.")
