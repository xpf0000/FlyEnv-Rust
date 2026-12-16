"""Check both n8n renderer runs, modal sizes, key UI states, PNG dimensions and hashes."""
import hashlib
import json
from pathlib import Path
import struct

shots = Path(__file__).resolve().parent / "shots"
states = set("""
missing service-empty service running versions versions-empty loading install done config common common-bottom reset
users scan add role-options owner-password owner-menu menu name password role delete users-empty logs
""".split())
dialogs = {"scan":520, "add":480, "role-options":480, "owner-password":480, "name":440, "password":440, "role":400, "delete":440}
hashes = {f:d for d, f in (line.split() for line in (shots/"sha256.txt").read_text().splitlines())}
layouts = [json.loads(line) for line in (shots/"layout.jsonl").read_text().splitlines()]
runs = (shots/"renderer.log").read_text().splitlines()
assert len(runs) == 2
assert len(hashes) == len(layouts) == 2 * len(states) == 52
for lang,width,theme in (("en",1200,"light"),("zh",900,"dark")):
    prefix = f"{lang}-{width}-{theme}-n8n"
    receipt, = [json.loads(line.split(" ",2)[2]) for line in runs if line.startswith("N8N_PASS "+prefix+" ")]
    assert not receipt["errors"] and not receipt["opens"]
    assert all(f"fixture-{i+1}" in receipt["closed"] for i in range(len(receipt["requests"])))
    assert receipt["commands"] == ["npm install -g n8n@2.3.0"]
    assert receipt["serviceActions"] == [["2.2.1","start"],["2.2.1","stop"]]
    assert receipt["requests"].count("userList") == 2
    assert receipt["requests"].count("fetchAllOnlineVersion") == 3
    assert receipt["requests"].count("scanDataDir") == 1
    assert any(f.endswith("/n8n.env") for f in receipt["files"])
    assert any(f.endswith("/n8n-2.2.1-start-out.log") for f in receipt["files"])
    for state in sorted(states):
        name = prefix+"-"+state
        file = shots/("original-"+name+".png")
        data = file.read_bytes()
        assert data[:8] == b"\x89PNG\r\n\x1a\n"
        assert struct.unpack(">II",data[16:24]) == (width*2,1600)
        assert hashlib.sha256(data).hexdigest() == hashes[file.name]
        layout, = [r for r in layouts if r["name"] == name]
        assert layout["viewport"] == [width,800,2]
        def boxes(cls):
            return [b for b in layout["boxes"] if cls in b["name"].split()]
        aside, = boxes("aside")
        assert ("fold" in aside["name"]) == (width == 900)
        english = lang == "en"
        expected = "Service Version Configuration Users Log" if english else "服务 版本管理 配置文件 用户 日志"
        assert [b["text"] for b in boxes("el-radio-button")[:5]] == expected.split()
        if state == "users":
            tags = "Active Disabled Pending" if english else "已启用 已禁用 待定"
            assert [b["text"] for b in boxes("el-tag")] == tags.split()
        if state == "role-options":
            options = "Member Admin" if english else "成员 管理员"
            assert [b["text"] for b in boxes("el-select-dropdown__item")] == options.split()
        if state == "common-bottom":
            assert 0 < boxes("el-divider")[0]["y"] < 700
        if state in dialogs:
            modal, = boxes("el-dialog")
            assert modal["width"] == dialogs[state], (state,modal)
        if state == "common":
            assert len(boxes("el-input")) == 13
        if state in ("users","service","versions","missing","users-empty"):
            assert len(boxes("el-table__row")) == dict(users=3,service=2,versions=5,missing=5).get(state,0)
        if state in ("owner-menu","menu"):
            assert len(boxes("el-dropdown-menu__item")) == (2 if state=="owner-menu" else 5)
        if state in ("install","done"):
            assert boxes("xterm")
        if state in ("logs","config"):
            assert boxes("monaco-editor")
        if state == "reset":
            assert boxes("el-message-box")
    print(prefix, len(states), "states passed")
