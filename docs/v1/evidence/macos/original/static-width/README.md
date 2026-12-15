# 固定原版 Static 在有效窄窗的实际布局

`rust_projects` 使用 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 VersionManager 与 Static Vue、公共 SCSS、原版语言上下文，在隔离 macOS Electron 2× 窗口执行四组 DOM 断言。Neo4j 标准 Static 页提供相同四个样本，目录、安装请求和现有应用数据隔离。 [独立前审](../../../../reviews/shared-tables-pre.md)

| 主窗口 | 侧栏 | 卡片外宽 | Library、Progress、Version、Installed、Action |
| --- | --- | --- | --- |
| [800×600 英文浅色](original-static-800-600-en.png) | 45 | 719 | 135.5、135.5、200、120、120 |
| [860×640 英文浅色](original-static-860-640-en.png) | 45 | 779 | 165.5、165.5、200、120、120 |
| [960×600 英文浅色](original-static-960-600-en.png) | 280 | 644 | 98、98、200、120、120 |
| [960×600 中文深色](original-static-960-600-zh.png) | 280 | 644 | 98、98、200、120、120 |

Element Plus 给该表保留 6 点竖滚动槽，表头与行外高均 59。四组窗口使用 `elementFromPoint` 证实第一行 Action 的实际中心均命中按钮。原版 `Aside/Index.vue` 在主窗口宽度小于 960 时锁定折叠，960 是可展开的最小主窗口宽度。 [原始布局记录](layout.jsonl)

```sh
python3 -B tests/parity/original-renderer/neo4j-probe.py --original-checkout ../FlyEnv \
  --static-dimensions --screenshots-dir OUTPUT
```
