"""Check captured AI CLI layouts, view states and archive digests without rerunning Electron."""
from pathlib import Path
import json
import hashlib

root=Path(__file__).resolve().parent/"shots"
rows=[json.loads(line) for line in (root/"layout.jsonl").read_text().splitlines()]
expected={}
commands=dict(kimi=13,claudeCode=11,codex=12,openCode=12,antigravity=11,copilotCli=11)
basic=dict(kimi=3,claudeCode=4,codex=4,openCode=4,antigravity=4,copilotCli=3)
extras={"kimi":["common","logs"],"claudeCode":["common","plugins"],"codex":["common","plugins"],"openCode":["stats","providers"],"antigravity":["common","skills"],"copilotCli":["skills"]}
for prefix in ["en-1200-light","zh-900-dark"]:
    for flag in extras:
        for view in ["missing","installed","commands","config","sessions","mcp","mcp-add",*extras[flag]]:
            expected[f"{prefix}-{flag}-{view}"]=(flag,view)
assert len(rows)==len(expected)==106
assert {row["name"] for row in rows}==set(expected)
digests={filename:sha for sha,filename in (line.split() for line in (root/"sha256.txt").read_text().splitlines())}
assert set(digests)=={f"original-{name}.png" for name in expected}
for row in rows:
    key=row["name"]
    filename=f"original-{key}.png"
    assert hashlib.sha256((root/filename).read_bytes()).hexdigest()==digests[filename]
    flag,view=expected[key]
    width=1200 if row["lang"]=="en" else 900
    assert row["viewport"]==[width,800,2]
    def count(cls):
        return sum(cls in b["name"].split() for b in row["boxes"])
    assert count("soft-index-panel")==1, key
    assert count("fold" if width==900 else "expanded")>=1,key
    if view in ("installed","commands"):
        n=commands[flag] if view=="commands" else basic[flag]
        assert count("command-btn")==n,(key,n,count("command-btn"))
    for target,cls in {"missing":"app-html-block","config":"monaco-editor","logs":"monaco-editor","mcp-add":"el-dialog","sessions":"el-table-v2__row"}.items():
        if view==target:
            assert count(cls)>0,(key,cls)
    if view=="common":
        assert count("monaco-editor")==0,key
print("106 AI CLI captures, viewports, control states and digests verified.")
