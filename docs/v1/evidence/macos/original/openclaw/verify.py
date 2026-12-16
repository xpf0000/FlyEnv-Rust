"""Verify pinned OpenClaw Vue evidence offline."""
import hashlib
import json
from pathlib import Path
import struct

shots = Path(__file__).resolve().parent / "shots"
states = set("""
missing loading install install-done gateway-missing gateway-install gateway-install-done installed collapsed
commands-basic commands-gateway commands-browser commands-nodes commands-skills commands-sessions commands-plugins
command-input command command-done command-install command-install-done update update-done
starting running running-no-dashboard stopping gateway-error config update-ref-error
""".split())
layouts = [json.loads(line) for line in (shots / "layout.jsonl").read_text().splitlines()]
receipts = (shots / "renderer.log").read_text().splitlines()
hashes = {name: sha for sha, name in (line.split() for line in (shots / "sha256.txt").read_text().splitlines())}
assert len(receipts) == 2
assert len(hashes) == len(layouts) == len(states) * 2 == 60
assert set(hashes) == {p.name for p in shots.glob("*.png")}
commands = [
    "curl -fsSL https://openclaw.ai/install.sh | bash",
    "sudo openclaw gateway install --force",
    "launchctl bootstrap gui/$UID ~/Library/LaunchAgents/ai.openclaw.gateway.plist",
    "openclaw gateway status --deep",
    "openclaw config get ", "openclaw help", "openclaw gateway install", "openclaw update",
]
for lang, width, theme in [("en", 1200, "light"), ("zh", 900, "dark")]:
    prefix = f"{lang}-{width}-{theme}-openclaw"
    record, = [json.loads(line.split(" ", 2)[2]) for line in receipts if line.startswith(f"OpenClaw_PASS {prefix} ")]
    assert not record["errors"] and record["commands"] == commands
    assert set(record["files"]) == {"/private/tmp/flyenv-openclaw-preview/.openclaw/openclaw.json"}
    assert record["opens"] == ["https://docs.openclaw.ai/", "http://127.0.0.1:18789/"]
    assert record["updateErrors"] == ["TypeError: Cannot read properties of undefined (reading 'value')"]
    requests = record["requests"]
    assert requests.count(["startGateway"]) == 3
    assert requests.count(["stopGateway"]) == (3 if lang == "en" else 2)
    assert requests.count(["getGatewayStatus"]) == requests.count(["checkInstalled"]) == 8
    refresh = ["checkInstalled", "getGatewayStatus"]
    execute = ["NodePty:init", "NodePty:exec"]
    assert [key for key, in requests if key != "NodePty:resize"] == (
        refresh * 2 + (execute + refresh) * 2 + ["NodePty:init", "NodePty:stop"] +
        execute + (execute + refresh) * 2 + ["startGateway"] + refresh +
        ["stopGateway", "startGateway"] + refresh + ["startGateway"] + ["stopGateway"] * (2 if lang == "en" else 1)
    )
    cancel, done = ("Cancel", "OK") if lang == "en" else ("取消", "确定")
    observed = set()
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
        assert tabs == ("Service Configuration" if lang == "en" else "服务 配置文件").split()
        if state == "config":
            assert boxes("monaco-editor")
        if state in ("install", "install-done", "gateway-install", "gateway-install-done",
                     "command", "command-input", "command-done", "command-install",
                     "command-install-done", "update", "update-done"):
            assert len(boxes("xterm")) == 1
            assert boxes("el-card__footer")[0]["text"] == (done if state.endswith("-done") else cancel)
        if state == "installed":
            assert boxes("ml-3")[0]["text"] == ("Update OpenClaw" if lang == "en" else "更新OpenClaw")
        if state in ("missing", "gateway-missing"):
            expected = {
                "missing": ("OpenClaw is not installed. Please install it first.", "OpenClaw 未安装，请先安装。"),
                "gateway-missing": ("Gateway is not installed. Please install the gateway first.", "网关未安装，请先安装网关。"),
            }
            assert boxes("app-html-block")[0]["text"] == expected[state][int(lang == "zh")]
        if state == "update-ref-error":
            assert not boxes("xterm") and boxes("el-card__footer")[0]["text"] == cancel
        if state == "gateway-error":
            assert boxes("el-message--error")[0]["text"] == ("Gateway start failed" if lang == "en" else "网关启动失败")
        if state in ("running", "running-no-dashboard"):
            assert len(boxes("el-button")) - len(boxes("command-btn")) == (5 if state == "running" else 4)
        command_count = {"installed": 8, "collapsed": 0, "commands-basic": 16, "commands-gateway": 22,
                         "commands-browser": 20, "commands-nodes": 19, "commands-skills": 15,
                         "commands-sessions": 9, "commands-plugins": 18}
        if state in command_count:
            assert len(boxes("command-btn")) == command_count[state], state
            assert len(boxes("el-collapse-item__header")) == 14
            observed.update(b["text"] for b in boxes("command-btn"))
    assert len(observed) == 119
    print(prefix, len(states), "states passed")
