"""Exercise AI Memory diagnostics with a disposable macOS window, worker and loopback MCP."""
import argparse
import http.client
import json
import os
from pathlib import Path
import runpy
import secrets
import shutil
import socket
import struct
import subprocess
import sys
import tempfile
from uuid import uuid4

from native_window import live_window

fixture = runpy.run_path(str(Path(__file__).with_name("verify-ai-memory.py")))
press, wait, text, until = (fixture[key] for key in ("press", "wait", "text", "until"))
READ = ["flyenv_memory_search", "flyenv_memory_get"]
TOOLS = READ + ["flyenv_memory_store", "flyenv_memory_update", "flyenv_memory_forget"]
HOST = "127.0.0.1"
PRIVATE = "PRIVATE-BODY-OMIT-FROM-AUDIT"


def prepare(base, binary, appearance, port, token):
    _, locale, theme, _ = appearance
    home = fixture["setup"](base, locale, theme)
    nav = home / "module-visibility.json"
    visibility = json.loads(nav.read_text())
    visibility["showItem"]["mcp"] = True
    nav.write_text(json.dumps(visibility))
    # All other tools, remote access and automatic startup stay disabled.
    config = home / "mcp.json"
    config.write_text(json.dumps(dict(host=HOST, port=port, token=token, enabledTools=READ,
                                      autoStart=False, allowRemote=False, allowedOrigins=[],
                                      independentService=False, maskSecrets=True)))
    assert config.stat().st_mode & 0o077 == 0
    with fixture["owner"](binary, home) as call:
        draft = dict(fixture["draft"](0), content=PRIVATE)
        record = call("store", draft)["id"]
    with fixture["owner"](binary, home) as call:
        assert call("get", {"scope": "global", "id": record})["content"] == PRIVATE
    return home, record


def rpc(port, token, sequence, method, params):
    conn = http.client.HTTPConnection(HOST, port, timeout=12)
    try:
        body = json.dumps(dict(jsonrpc="2.0", id=sequence, method=method, params=params))
        conn.request("POST", "/mcp", body, {
            "Content-Type": "application/json", "Accept": "application/json, text/event-stream",
            "Authorization": "Bearer " + token, "Connection": "close"})
        response = conn.getresponse()
        assert response.status == 200, response.status
        for line in response:
            if line.startswith(b"data: "):
                event = json.loads(line[6:])
                assert event["id"] == sequence and "result" in event
                return event["result"]
        raise AssertionError("Missing MCP result event")
    finally:
        conn.close()


def exercise(port, token, record):
    available = rpc(port, token, 1, "tools/list", {})
    assert sorted(t["name"] for t in available["tools"]) == sorted(READ)

    def read(seq, tool, expected, **fields):
        reply = rpc(port, token, seq, "tools/call", dict(name=tool, arguments=dict(scope="global", **fields)))
        assert reply["isError"] == (expected != "success")
        value = json.loads(reply["content"][0]["text"])
        assert value["outcome"] == expected
        return value.get("data")

    found = read(2, READ[0], "success", queries=["Review language"])
    assert [hit["id"] for hit in found["results"]] == [record]
    read(3, READ[1], "failed", id=str(uuid4()))
    retrieved = read(4, READ[1], "success", id=record)
    assert retrieved["id"] == record and retrieved["content"] == PRIVATE


def check_log(home, token):
    raw = (home / "mcp/audit.log").read_text()
    assert token not in raw and PRIVATE not in raw and "Review language" not in raw
    rows = [json.loads(s) for s in raw.splitlines() if s.strip()]
    assert [r["tool"] for r in rows] == [READ[0], READ[1], READ[1]]
    assert [r["success"] for r in rows] == [True, False, True]
    assert all(r["pluginId"] == "ai-memory" and r["args"] == {} for r in rows)


def run(base, binary, appearance, output, seed_only):
    language, _, theme, width = appearance
    token = secrets.token_hex(32)
    states = []
    def shot(name):
        if output is None:
            return ""
        target = base / f"{language}-{width}-{theme}-ai-memory-{name}.png"
        states.append(target)
        # Capture only the diagnostics view. Never capture a server or client credentials field.
        return (wait("memory-calls") + 'await app.wait(400)\n'
                'expect(app.count("id:mcp-token")).toBe(0)\n'
                'expect(app.count("id:mcp-control")).toBe(0)\n'
                'expect(app.shows("id:memory-calls-error")).toBe(false)\n'
                f'await app.screenshot({json.dumps(str(target))})\n')

    with socket.socket() as reserved:
        reserved.bind((HOST, 0))
        port = reserved.getsockname()[1]
        home, record = prepare(base, binary, appearance, port, token)
        if seed_only:
            return
        env = fixture["environment"](base, binary)
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(f"await app.setViewport({width},800)\n" + press("nav-mcp") + wait("mcp-control")
                 + until('app.enabled("id:mcp-control") && app.enabled("id:mcp-host")'))
            reserved.close()
            step(press("mcp-control") + until('app.enabled("id:mcp-control") && !app.enabled("id:mcp-host")')
                 + press("notice-close") + press("tab-tools") + wait("mcp-group-builtin")
                 + press("mcp-group-plugin:ai-memory") + "".join(wait("mcp-toggle-" + name) for name in TOOLS)
                 + 'expect(app.count("id:mcp-toggle-list_services")).toBe(0)\n')
            step(press("nav-ai-memory") + wait("ai-memory-page") + press("tab-calls")
                 + wait("memory-calls-empty") + 'await app.wait(350)\n'
                 + 'expect(app.shows("id:memory-calls-error")).toBe(false)\n')
            exercise(port, token, record)
            step(press("memory-calls-refresh") + wait("memory-call-3") + wait("memory-call-2")
                 + wait("memory-call-1") + 'expect(app.shows("id:memory-calls-empty")).toBe(false)\n'
                 + 'expect(app.layout("id:memory-call-3").y < app.layout("id:memory-call-2").y).toBe(true)\n'
                 + 'expect(app.layout("id:memory-call-2").y < app.layout("id:memory-call-1").y).toBe(true)\n'
                 + shot("calls"))
            step(press("memory-call-3") + text(record) + text("Review language")
                 + f'expect(app.texts().some(s=>s.includes("{PRIVATE}"))).toBe(false)\n'
                 + 'expect(app.texts().some(s=>s.includes(\'"content"\'))).toBe(false)\n'
                 + shot("call-detail"))
            # Return through the normal router. Re-selecting tab-calls would hide a lifecycle regression.
            step(press("nav-mcp") + press("tab-service") + wait("mcp-control")
                 + until('app.enabled("id:mcp-control") && !app.enabled("id:mcp-host")')
                 + press("mcp-control") + until('app.enabled("id:mcp-host")') + press("notice-close"))
            with socket.socket() as check:
                assert check.connect_ex((HOST, port)) != 0
            step(press("nav-ai-memory") + wait("memory-calls") + wait("memory-call-3")
                 + press("memory-calls-refresh") + wait("memory-call-1") + 'await app.wait(400)\n'
                 + 'expect(app.shows("id:memory-calls-error")).toBe(false)\n')
            check_log(home, token)
    with fixture["owner"](binary, home) as call:
        assert call("get", {"scope": "global", "id": record})["revision"] == 1
    if output is not None:
        for target in states:
            if struct.unpack(">II", target.read_bytes()[16:24]) != (width, 800):
                subprocess.run(["/usr/bin/sips", "--resampleWidth", str(width), target], check=True,
                               stdout=subprocess.DEVNULL)
            assert struct.unpack(">II", target.read_bytes()[16:24]) == (width, 800)
        assert len(states) == 2 and states[0].read_bytes() != states[1].read_bytes()
        output.mkdir(exist_ok=True, parents=True)
        for target in states:
            shutil.copyfile(target, output / target.name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--language", choices=("en", "zh"))
    parser.add_argument("--screenshots-dir", type=Path)
    parser.add_argument("--seed-only", action="store_true")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS")
    binary = (Path(os.environ.get("CARGO_TARGET_DIR", fixture["ROOT"] / "target"))
              / "debug/flyenv-plugin-worker").resolve()
    if not binary.is_file():
        parser.error("Build flyenv-plugin-worker first")
    for appearance in fixture["APPEARANCES"]:
        if not args.language or args.language == appearance[0]:
            with tempfile.TemporaryDirectory(prefix="flyenv-memory-calls-") as tmp:
                run(Path(tmp).resolve(), binary, appearance, args.screenshots_dir, args.seed_only)
            action = "isolated worker seed" if args.seed_only else "MCP tools, refresh, redaction and return to calls"
            print(appearance[0], action, "passed", flush=True)


if __name__ == "__main__":
    main()
