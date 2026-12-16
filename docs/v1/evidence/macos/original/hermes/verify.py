"""Verify pinned Hermes Vue evidence without running Electron."""
import hashlib
import json
from pathlib import Path
import struct

shots = Path(__file__).resolve().parent / "shots"
states = set("""
missing loading install install-done installed commands collapsed commands-gateway commands-providers
commands-memory commands-logs commands-dashboard command-input command command-done starting running
gateway-error config env soul gateway-log hermes-log sessions sessions-filter session-delete session-task
session-task-done sessions-empty sessions-busy skills-loading skills skills-filter skills-empty builtin-menu
hub-menu uninstall reset local-menu enabled skill-both skill-code skill-preview skills-all skills-official
skills-skills-sh skills-well-known skills-github skills-clawhub skills-lobehub skills-page page-sizes
online-empty skills-search online-menu skill-inspect skill-install skill-install-done
""".split())
layouts = [json.loads(line) for line in (shots / "layout.jsonl").read_text().splitlines()]
receipts = (shots / "renderer.log").read_text().splitlines()
hashes = {name: sha for sha, name in (line.split() for line in (shots / "sha256.txt").read_text().splitlines())}
assert len(receipts) == 2
assert len(hashes) == len(layouts) == len(states) * 2 == 116
assert set(hashes) == {p.name for p in shots.glob("*.png")}
commands = [
    "curl -fsSL https://hermes-agent.nousresearch.com/install.sh | bash",
    "hermes chat -q ", "hermes --help", 'hermes sessions delete "session-001"', "hermes skills install check-1",
]
for lang, width, theme in [("en", 1200, "light"), ("zh", 900, "dark")]:
    prefix = f"{lang}-{width}-{theme}-hermes"
    record, = [json.loads(line.split(" ", 2)[2]) for line in receipts if line.startswith(f"Hermes_PASS {prefix} ")]
    assert not record["errors"] and record["commands"] == commands
    assert all(f.startswith("/private/tmp/flyenv-hermes-preview/.hermes/") for f in record["files"])
    assert [f for f in record["opens"] if f.startswith("https:")] == [
        "https://hermes-agent.nousresearch.com/", "https://hermes-agent.nousresearch.com/docs/skills"]
    requests = record["requests"]
    assert requests.count(["startGateway"]) == 2
    assert requests.count(["stopGateway"]) == (2 if lang == "en" else 1)
    assert requests.count(["listSessions"]) == 3
    assert ["setSkillConfig", []] in requests
    for source in ["all", "official", "skills-sh", "well-known", "github", "clawhub", "lobehub"]:
        assert ["browseSkills", 1, 20, source] in requests
    for event in [["browseSkills", 2, 20, "all"], ["browseSkills", 2, 10, "all"],
                  ["searchSkills", "check", 10], ["inspectSkill", "check-1"]]:
        assert event in requests
    for state in sorted(states):
        name = f"{prefix}-{state}"
        layout, = [r for r in layouts if r["name"] == name]
        assert layout["viewport"] == [width, 800, 2]
        path = shots / f"original-{name}.png"
        data = path.read_bytes()
        assert data[:8] == b"\x89PNG\r\n\x1a\n"
        assert struct.unpack(">II", data[16:24]) == (width * 2, 1600)
        assert hashlib.sha256(data).hexdigest() == hashes[path.name]

        def boxes(cls):
            return [box for box in layout["boxes"] if cls in box["name"].split()]

        aside, = boxes("aside")
        assert ("fold" in aside["name"]) == (width == 900)
        tabs = [b["text"] for b in boxes("el-radio-button")]
        assert tabs[:5] == ("Service Configuration Log Skills Sessions" if lang == "en" else "服务 配置文件 日志 技能 会话").split()
        if state in ("config", "env", "soul"):
            assert tabs[5:] == ["config.yaml", ".env", "SOUL.md"] and boxes("monaco-editor")
        if state in ("gateway-log", "hermes-log"):
            assert tabs[5:] == ["gateway", "hermes"] and boxes("monaco-editor")
        if state in ("session-delete", "uninstall", "reset"):
            assert boxes("el-message-box")[0]["width"] == 420
        if state in ("install", "install-done", "command", "command-input", "command-done",
                     "skill-install", "skill-install-done", "session-task", "session-task-done"):
            assert len(boxes("xterm")) == 1
        if state in ("skills-empty", "online-empty", "sessions-empty"):
            assert len(boxes("el-table__empty-text")) == 1
        if state in ("sessions", "skills"):
            assert len(boxes("el-table__row")) == 3
            widths = [int(cell["width"]) for cell in boxes("el-table__cell")]
            assert widths[-4:] == ([140, 100, 220, 100] if state == "sessions" else [100, 120, 90, 100])
        if state.endswith("-menu"):
            menu, = boxes("host-list-menu")
            assert len(menu["text"].splitlines()) == {"builtin-menu":3, "hub-menu":5, "local-menu":5, "online-menu":2}[state]
        if state in ("skill-both", "skill-preview", "skill-code"):
            assert boxes("el-drawer")[0]["width"] == width * 0.8
        if state == "skill-inspect":
            assert "check-1" in boxes("el-drawer")[0]["text"]
        command_count = {"installed":6, "commands":23, "collapsed":0, "commands-gateway":16,
                         "commands-providers":18, "commands-memory":12, "commands-logs":15, "commands-dashboard":8}
        if state in command_count:
            assert len(boxes("command-btn")) == command_count[state], state
    print(prefix, len(states), "states passed")
