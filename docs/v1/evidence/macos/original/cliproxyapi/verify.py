"""Check both cliproxyapi renderer runs, key UI states, PNG dimensions and hashes."""
import hashlib
import json
from pathlib import Path
import struct

shots = Path(__file__).resolve().parent / "shots"
states = set("""
missing service-empty logs-empty service running versions brew config env logs logs-error
""".split())
hashes = {f:d for d, f in (line.split() for line in (shots/"sha256.txt").read_text().splitlines())}
layouts = [json.loads(line) for line in (shots/"layout.jsonl").read_text().splitlines()]
runs = (shots/"renderer.log").read_text().splitlines()
assert len(runs) == 2
assert len(hashes) == len(layouts) == 2 * len(states) == 22
for lang,width,theme in (("en",1200,"light"),("zh",900,"dark")):
    prefix = f"{lang}-{width}-{theme}-cliproxyapi"
    receipt, = [json.loads(line.split(" ",2)[2]) for line in runs if line.startswith("CLIPROXYAPI_PASS "+prefix+" ")]
    assert not receipt["errors"]
    assert receipt["requests"] == ["initConfig"]
    assert receipt["closed"] == ["fixture-1"]
    assert receipt["opens"] == [
        "http://127.0.0.1:8317/management.html",
        "https://github.com/router-for-me/CLIProxyAPI/releases",
        "https://help.router-for.me/configuration/basic.html",
        "https://help.router-for.me/configuration/storage/git.html",
        "http://127.0.0.1:18317/management.html",
    ]
    assert receipt["serviceActions"] == [["6.9.2","start"],["6.9.2","stop"]]
    for filename in ["config.yaml","cliproxyapi.env","cliproxyapi-6.9.2-start-out.log","cliproxyapi-6.9.2-start-error.log","cliproxyapi.zh.yaml" if lang == "zh" else "cliproxyapi.yaml"]:
        assert any(f.endswith("/"+filename) for f in receipt["files"])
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
        expected = "Service Version Configuration Env Log" if english else "服务 版本管理 配置文件 环境变量 日志"
        assert [b["text"] for b in boxes("el-radio-button")[:5]] == expected.split()
        if state in ("versions","missing","brew"):
            assert [b["text"] for b in boxes("el-radio-button")[5:]] == ["Static","Homebrew"]
        if state in ("versions","missing"):
            assert len(boxes("el-table-v2__row")) == 5
        if state in ("service","running","service-empty","brew"):
            assert len(boxes("el-table__row")) == {"brew":1,"service-empty":0}.get(state,2)
        if state in ("logs","logs-error","config","env"):
            assert boxes("monaco-editor")
        if state in ("config","env"):
            buttons=boxes("el-button")
            assert len(buttons)==6
            assert bool(buttons[2].get("disabled"))==(state=="env")
    print(prefix,len(states),"states passed")
