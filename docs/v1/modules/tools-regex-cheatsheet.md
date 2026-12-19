# 正则备忘录

原版固定为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，迁移开发起点 `dd78e39b883946dc9a10b53f5bb99069439fd115`。目标为 macOS arm64 正式 Tools 入口的正则备忘录。验收记录和目标源码指纹见[证据](../evidence/macos/tools-regex-cheatsheet/README.md)。

| 行为 | 执行队列与迁移去向 |
| --- | --- |
| `tools.regex-cheatsheet` | CLOSED 复用既有注册、Development 索引 2、图标、标题翻译和收藏契约。DELTA 补正式入口、窄窗目录、收藏增加和重启取消读回。 |
| `tools.regex-cheatsheet.document` | CLOSED 复用英文原文，保留行内代码和说明。DELTA 修复 NSH 表格数据行解析、详情滚动留白及正文最大宽度，验证同状态和文本选择。 |
| `tools.regex-cheatsheet.links` | DELTA 由解析出的最后一个参考列表生成两个可访问的原生 Link，沿用缺失 href 的防护和系统外链委托。 |
| NEW | 无新增业务行为。 |

完成状态 VERIFIED / COMPLETE — 正则备忘录 macOS V1。三项行为、十项必需断言全部通过，独立前后审 APPROVED。定向 fixture、真实 AppKit 与 OS 证据已归档。唯一下一动作是结束此 Goal。

正文由工具页面拥有，离开详情释放滚动和选择。共享 Tools 管理收藏持久化。原版没有独立配置、版本、权限、进程、后台任务、异步结果、文件导入或额外消费者，这些维度在本目标不适用。Windows、Linux 注册保持适用，运行状态为 NOT_RUN。

[行为与断言](../migration/tools-regex-cheatsheet/regex-cheatsheet.json) · [独立前审](../reviews/tools-regex-cheatsheet-pre.md) · [独立后审](../reviews/tools-regex-cheatsheet-post.md) · [验收证据](../evidence/macos/tools-regex-cheatsheet/README.md)
