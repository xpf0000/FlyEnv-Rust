"""Check the pinned Vue market images, DOM measurements and isolated IPC receipts."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import struct

shots = Path(__file__).resolve().parent / "shots"
states = """
loading official-empty installed-empty sources-empty refresh-error locked license-confirm
official updating updated install-error installed disabling disabled restart-confirm restart-required
uninstall-confirm uninstalling removed source-error source-adding sources third-party trust-confirm
third-installed installed-mixed source-removing
""".split()
layouts = [json.loads(line) for line in (shots / "layout.jsonl").read_text().splitlines()]
receipts = (shots / "renderer.log").read_text().splitlines()
hashes = {name: sha for sha, name in (line.split() for line in (shots / "sha256.txt").read_text().splitlines())}
assert len(receipts) == 2 and len(hashes) == len(layouts) == len(states) * 2 == 54
assert len(set(hashes.values())) == 54
assert set(hashes) == {p.name for p in shots.glob("*.png")}
source = "https://example.invalid/plugins.json"

for lang, width, theme in [("en", 1200, "light"), ("zh", 900, "dark")]:
    en = lang == "en"
    prefix = f"{lang}-{width}-{theme}-plugin-market"
    record, = [json.loads(s.split(" ", 2)[2]) for s in receipts if s.startswith("MARKET_PASS " + prefix + " ")]
    calls = record["calls"]
    assert record["off"] == len(calls) == 54
    assert not record["errors"] and record["reloads"] == 8
    assert record["expectedHotSyncErrors"] == 2
    assert record["relaunch"] == [["application:relaunch", "plugin-relaunch"]]
    assert Counter(r[0] for r in calls) == {
        "market-list": 14, "installed": 14, "sources": 14, "install": 4, "toggle": 4,
        "source-add": 2, "source-remove": 1, "uninstall": 1,
    }
    assert [c for c in calls if c[0].startswith("source-")] == [
        ["source-add", source], ["source-add", source], ["source-remove", source],
    ]
    assert [(r["id"], r["version"], r["source"]) for cmd, *data in calls if cmd == "install" for r in data] == [
        ("local.clock", "2.1.0", "official"), ("example.notes", "1.0.0", "official"),
        ("sample.board", "1.1.0", source), ("demo.timer", "1.0.2", source),
    ]
    assert [c[1:] for c in calls if c[0] == "toggle"] == [
        ["local.clock", False], ["local.clock", True], ["theme.preview", True], ["theme.preview", False],
    ]
    assert ["uninstall", "local.clock"] in calls
    for state in states:
        name = prefix + "-" + state
        layout, = [r for r in layouts if r["name"] == name]
        assert layout["viewport"] == [width, 800, 2]
        path = shots / ("original-" + name + ".png")
        data = path.read_bytes()
        assert data[:8] == b"\x89PNG\r\n\x1a\n"
        assert struct.unpack(">II", data[16:24]) == (width * 2, 1600)
        assert hashlib.sha256(data).hexdigest() == hashes[path.name]

        def boxes(*classes):
            return [b for b in layout["boxes"] if set(classes).issubset(b["name"].split())]

        assert ("fold" in boxes("aside")[0]["name"]) == (width == 900)
        assert [b["text"] for b in boxes("cursor-pointer")] == (
            ["Setting", "Module", "UI", "License", "About", "Plugin Market", "Official", "Installed", "Third-party sources"]
            if en else ["通用", "模块", "UI", "许可证", "关于我们", "插件市场", "官方插件", "已安装", "第三方源"]
        )
        assert [b.get("active") for b in boxes("cursor-pointer")][:6] == ["false"] * 5 + ["true"]
        buttons = boxes("el-button")
        labels = [b["text"] for b in buttons]
        assert labels[0] == ("Refresh" if en else "刷新")
        if state == "loading":
            assert len(buttons) == 1 and boxes("el-button", "is-loading")
        if state == "official-empty":
            assert labels[1] == ("Check again" if en else "重新检查")
        if state == "sources-empty":
            assert len(boxes("el-empty")) == 2
        if state in ("refresh-error", "install-error", "source-error"):
            assert len(boxes("el-message--error")) == 1
            assert len(boxes("el-alert--error")) == int(state == "refresh-error")
        if state in ("official", "locked"):
            assert labels[1:] == (
                ["Install", "Update", "Reinstall", "Update FlyEnv"] if en else ["安装", "更新", "重新安装", "请升级 FlyEnv"]
            )
            assert buttons[-1]["disabled"]
            assert len(boxes("el-button--warning")) == (4 if state == "locked" else 1)
            assert [b["text"] for b in boxes("select-none")] == ["E", "L", "T", "F"]
            assert all(b["gradient"].startswith("linear-gradient(135deg") for b in boxes("select-none"))
        if state == "updated":
            assert labels[2] == labels[3]
        if state.endswith("-confirm"):
            assert labels[-2:] == (["Cancel", "OK"] if en else ["取消", "确定"])
            assert len(boxes("el-message-box__message")) == 1
        if state in ("restart-confirm", "restart-required"):
            assert len(boxes("el-alert--info")) == 1
        if state in ("installed", "disabled"):
            assert len(boxes("el-switch")) == 2
            assert len(boxes("el-switch", "is-checked")) == int(state == "installed")
            assert boxes("items-start")[1]["opacity"] == "0.55"
        if state == "installed-mixed":
            assert len(boxes("el-switch")) == 3
            assert len(boxes("el-tag--warning")) == 2
        if state == "third-party":
            assert len(boxes("el-tag--warning")) == 2
            assert max(b["y"] + b["height"] for b in buttons) < 800
    print(prefix, len(states), "Vue states and", len(calls), "isolated requests passed")
