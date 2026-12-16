"""Check original FlyEnv MCP captures and approval receipts without launching Electron."""
import hashlib
import json
from pathlib import Path
import struct

shots = Path(__file__).resolve().parent / "shots"
service = "service preferences invalid-origin remote-warning remote-enabled start-error starting running stop-error stopping".split()
client = "http-claude copied add-success http-antigravity http-codex http-copilot http-opencode http-kimi add-error stdio".split()
tools = "tools disabled tool-error tools-middle tools-risky approval automatic tools-groups plugin plugin-auto".split()
audit = "audit-no-path audit-missing audit audit-appended audit-fallback audit-read-error audit-clear-error audit-cleared".split()
states = service + client + tools + audit
layouts = [json.loads(line) for line in (shots / "layout.jsonl").read_text().splitlines()]
receipts = (shots / "renderer.log").read_text().splitlines()
approvals = json.loads((shots / "approval.json").read_text())
hashes = {name: sha for sha, name in (line.split() for line in (shots / "sha256.txt").read_text().splitlines())}
assert len(receipts) == 2 and len(approvals) == 12
assert len(hashes) == len(layouts) == len(states) * 2 == 76
assert set(hashes) == {p.name for p in shots.glob("*.png")}

for lang, width, theme in [("en", 1200, "light"), ("zh", 900, "dark")]:
    prefix = f"{lang}-{width}-{theme}-mcp"
    record, = [json.loads(s.split(" ", 2)[2]) for s in receipts if s.startswith("MCP_PASS " + prefix + " ")]
    assert not record["errors"] and not record["running"] and record["watcherCount"] == 0
    assert record["clients"] == [[k, "remote" if k == "openCode" else "http"]
                                  for k in "claudeCode antigravity codex copilotCli openCode kimi codex".split()]
    assert record["copies"] == ["http", "stdio"] and record["opens"] == ["audit"]
    assert record["requests"][:4] == ["mcp:listTools", "mcp:getConfig", "mcp:status", "mcp:getBridgePath"]
    assert record["requests"].count("mcp:start") == record["requests"].count("mcp:stop") == 2
    assert record["requests"].count("app-fork:tools") == 2
    assert record["writes"] == [
        {"autoStart": True, "independentService": False}, {"autoStart": True, "independentService": True},
        {"allowedOrigins": ["http://127.0.0.1:9931"]},
        {"host": "127.0.0.1", "port": 7682, "allowRemote": True},
        {"host": "127.0.0.1", "port": 7682, "allowRemote": False},
        {"toggle": ["list_services"], "enabled": False}, {"toggle": ["list_services"], "enabled": True},
        {"approval": {"start_service": "auto"}}, {"approval": {"start_service": "confirm"}},
        {"toggle": ["example_notes_add"], "enabled": True}, {"approval": {"example_notes_add": "auto"}},
        "clear", {"regenerated": 32},
    ]
    cases = [c for c in approvals if c["lang"] == lang]
    assert [c["answer"] for c in cases] == [0, 1, 2, "closed", "write-error", "dialog-error"]
    assert [c["allowed"] for c in cases] == [False, True, True, False, True, False]
    for c in cases:
        params = c["actions"][0]
        assert params["defaultId"] == params["cancelId"] == 0 and len(params["buttons"]) == 3
        assert "start_service" in params["message"] and params["detail"].startswith("flag: php\nversion: 8.3")
        assert len(c["actions"]) == (3 if c["answer"] == 2 else 2 if c["answer"] == "write-error" else 1)
    en = lang == "en"
    tabs = ["Server", "Client Config", "Tools", "Audit Log"] if en else ["服务", "客户端配置", "工具", "审计日志"]
    for state in states:
        name = prefix + "-" + state
        layout, = [r for r in layouts if r["name"] == name]
        assert layout["viewport"] == [width, 800, 2]
        path = shots / f"original-{name}.png"
        data = path.read_bytes()
        assert data[:8] == b"\x89PNG\r\n\x1a\n"
        assert struct.unpack(">II", data[16:24]) == (width * 2, 1600)
        assert hashlib.sha256(data).hexdigest() == hashes[path.name]

        def boxes(*classes):
            return [b for b in layout["boxes"] if set(classes).issubset(b["name"].split())]

        assert ("fold" in boxes("aside")[0]["name"]) == (width == 900)
        assert [b["text"] for b in boxes("el-radio-button")][:4] == tabs
        active = [b["text"] for b in boxes("el-radio-button", "is-active")]
        assert active[0] == tabs[next(i for i, page in enumerate([service, client, tools, audit]) if state in page)]
        if state in service:
            assert len(boxes("el-form-item")) == 7
            assert len(boxes("el-button", "is-loading")) == int(state in ["starting", "stopping"])
            assert len(boxes("el-switch", "is-checked")) == (0 if state == "service" else 2) + int(
                en and state in ["running", "stop-error", "stopping"])
            if state == "remote-warning":
                assert len(boxes("el-message-box__message")) == 1
        elif state in client:
            assert active[1] == ("stdio" if state == "stdio" else "HTTP")
            assert len(boxes("bg-gray-900")) == 1
            if state == "http-codex":
                assert "features.rmcp_client" in boxes("bg-gray-900")[0]["text"]
        elif state in tools:
            if state.startswith("plugin"):
                assert active[1] == "Example Notes\n2"
                assert len(boxes("font-mono")) == 3
                assert len(boxes("el-switch", "is-checked")) == int(state == "plugin-auto")
            else:
                assert active[1].endswith("\n18") and len(active) == 9
                assert len(boxes("font-mono")) == 25 and len(boxes("el-tag")) == 7
                assert len(boxes("el-switch", "is-checked")) == (15 if state in ["disabled", "tool-error"] else 16)
                assert active[2:].count("Confirm" if en else "弹窗确认") == (6 if state in ["automatic", "tools-groups"] else 7)
        else:
            assert len(boxes("monaco-editor")) == len(boxes("tool")) == 1
            assert len(boxes("el-button")) == 3
            assert sum(bool(b.get("disabled")) for b in boxes("el-button")) == (3 if state in ["audit-no-path", "audit-missing"] else 0)
        if state in ["invalid-origin", "start-error", "stop-error", "add-error", "tool-error", "audit-clear-error"]:
            assert len(boxes("el-message--error")) == 1
    print(prefix, len(states), "states and 6 native dialog contract cases passed")
