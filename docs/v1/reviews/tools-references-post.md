# 四项参考工具独立后审

`json_review` 只读核对固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、Rust/TSX 和 1200 点首次实拍。独立结论 `CHANGES_REQUIRED`。

| 入口 | 已核实 | 剩余事项 |
| --- | --- | --- |
| tools.http-status-codes | 63 条记录、分类顺序和五字段搜索与原版一致。 | 补第二档窗口和完整同态视觉复核。 |
| tools.mime-types | 两个完整有序的数据集和首选类型与原版一致。 | 固定 42 点数据行无法容纳有 22 个扩展的 `application/octet-stream`。复跑应确认最后的 `.buffer` 可见可选。 |
| tools.git-cheatsheet | 英文及越南语源 Markdown 字节一致，中文沿用英文正文。 | 复制按钮可见但测试驱动未找到节点，换无特殊字符的标识后复测仍在定位处失败。亮色窗口的代码高亮在深色代码底上对比度较低，两行代码块约 112 点，原版约 64 点。成功提示也与原版不同。 |
| tools.regex-cheatsheet | 备忘录源 Markdown 字节一致。原版隔离验证覆盖两条参考链接。 | 新版正常入口复验滚动、可选文本和两条链接的系统交接。 |

新旧实测边界见[参考工具 macOS 证据](../evidence/macos/tools-references.md)。
