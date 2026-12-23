# 四项参考工具独立后审

`json_review` 只读核对固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、Rust/TSX 和 1200 点首次实拍。独立结论 `CHANGES_REQUIRED`。

| 入口 | 已核实 | 剩余事项 |
| --- | --- | --- |
| tools.http-status-codes | 63 条记录、分类顺序和五字段搜索与原版一致。 | 补第二档窗口和完整同态视觉复核。 |
| tools.mime-types | 两个完整有序的数据集和首选类型与原版一致。 | 固定 42 点数据行无法容纳有 22 个扩展的 `application/octet-stream`。复跑应确认最后的 `.buffer` 可见可选。 |
| tools.git-cheatsheet | 英文及越南语源 Markdown 字节一致，中文沿用英文正文。 | 复制按钮可见但测试驱动未找到节点，换无特殊字符的标识后复测仍在定位处失败。亮色窗口的代码高亮在深色代码底上对比度较低，两行代码块约 112 点，原版约 64 点。成功提示也与原版不同。 |
| tools.regex-cheatsheet | 备忘录源 Markdown 字节一致。原版隔离验证覆盖两条参考链接。 | 新版正常入口复验滚动、可选文本和两条链接的系统交接。 |

新旧实测边界见[参考工具 macOS 证据](../evidence/macos/tools-references.md)。

## 共享 Markdown

`/root/regex_post` 对 `tools.git-cheatsheet`、正则备忘录和共享渲染改动给出 `APPROVED`。补齐表格外侧管道时误改列表内代码的缺陷已修复，独立复核确认代码原文和后续表格均完整。链接列表适配保留任务列表及链接回调。Git 两档窗口核对了首块的边界和高度。整块复制遵循用户的新决定，命令文字使用原版着色规则和系统字体。[复验与截图](../evidence/macos/tools-references.md#共享-markdown-复验)

`/root/regex_post` 对 Branching 列表修正给出 `APPROVED`。1200 点英文浅色和 800 点中文深色原生截图均对照了固定原版。圆点隐藏，两档窗口的前两项左缘一致，代码块上缘差约 0.5 点。独立复核确认任务复选框和外链处理。三行代码块约高 4 点，斜体注释字宽仍有差异。[列表复验与截图](../evidence/macos/tools-references.md#markdown-列表对照)
