# 正则备忘录独立后审

Reviewer `/root/regex_post` 独立复核实际 diff、固定原版 Markdown 和历史、AppKit 800/1200/1519 点截图、测试断言及真实 OS 回执。结论 APPROVED。没有阻塞级或高优先级问题。

| 行为 | 独立复核 |
| --- | --- |
| tools.regex-cheatsheet | 目录、独立滚动、两档窗口、标题本地化和收藏持久化的入口和证据符合清单。默认验收必须看到原生详情 header，目录断言不得因缺失选择器静默跳过。已修订测试，将旧共享外壳支持设为显式参数。 |
| tools.regex-cheatsheet.document | 复核源 SHA、九张表和 50 条数据行、空白/竖线、标题与列表。正文拖选截图为实窗高亮，Swift NSPasteboard 变更及含 carriage 的内容确认了真实复制，旧表示已恢复。原生表格列宽、行内代码底色、列表标记和行距适配记录于证据。 |
| tools.regex-cheatsheet.links | 历史空 href 守卫保持。两个原生 link 角色、实际浏览器两次鼠标跳转与 Return 激活证据齐全。普通正文点击的断言补入 fixture。 |

低优先级差异已处理：原版整个 article 可选，新版正文选择域止于 References and tools 标题，两条参考标签为独立聚焦控件，保留正文正常复制及键盘链接交互。参考截图新版已经收藏，原版为空星，此状态差异已记录。800 点右列约右移 14 点，标题与首行低 4–6 点，正文 x100、表宽 645 点一致。1519 点正文宽度上限实测为 655 点。

外框使用工作区现有 `Module.tsx` 和主题变更，不纳入本次目标提交。对应 blob、固定运行环境和测试记录见[验收证据](../evidence/macos/tools-regex-cheatsheet/README.md)。

2026-12-20，主 Agent 提交最终定向 fixture 回执，使用隔离 Tools 数据根，正文无跳转、键盘 RegExplained、指针 MDN 同一条测试 1/1 通过，退出码 0。此前两项静态文档断言均已通过。
