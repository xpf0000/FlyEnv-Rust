# 配置页固定底栏按钮组

依据固定原版 Vue 的 Conf/index.vue、嵌套 Conf/tool.vue 和 Element Plus ButtonGroup，定位／保存／可选默认与导入／导出独立成组。同组外角、1 点重叠和 12 点组间距按原版。日志工具独立。保留配置动作、被禁用状态、焦点与未保存指示。 [共享前审](../../../reviews/shared-tables-pre.md)

macOS arm64 通过正常 Neo4j 英文浅色 1200×800 和简体中文深色 900×800，两个 AppKit 进程均退出 0。测量六个真实控件，52×32 点，同基线，x 的相对距离为 0、51、102、166、217、281；无安装时定位、保存和默认禁用，官方文档仍可操作。 [英文](en-neo4j-no-installation-config.png) · [中文](zh-neo4j-no-installation-config.png)

正常 RustFS AppKit 两语言与两个官方包另验带 Code / Common 细分、隐藏默认的配置底栏。Nginx 正常入口的 Common 改值、重开和设置默认均复跑并比对写盘内容。共享 Monaco 缩略图另有独立对照与事件验收。

```sh
python3 -B tests/ui/verify-neo4j.py --empty-only --screenshots-dir OUTPUT
python3 -B scripts/verify-workflow.py --common-fields-only --screenshots-dir OUTPUT
```
