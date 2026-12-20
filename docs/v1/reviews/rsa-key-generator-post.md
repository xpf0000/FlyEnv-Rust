# 独立后审 APPROVED

/root/post 核对 c39c72df 原版、dfa55151 生产差异、[清单](../migration/rsa-key-generator.json)、测试及[证据](../evidence/macos/rsa-key-generator/README.md)。复核宿主摘要一致，无阻塞或高优先级遗留。

- tool.rsa-key-generator.R1 正式入口、收藏、搜索重开通过。
- tool.rsa-key-generator.R2 默认、键盘步进、非法恢复、拖动和重入保留通过。
- tool.rsa-key-generator.R3 自动生成、手动换对、格式与系统配对通过。
- tool.rsa-key-generator.R4 加入离页取消夹具，防抖、迟到隔离、重试及 Rust 真实替换、退出回收通过。16384 仅启动与回收，900 秒上限由生成轮询检查，导出同步。
- tool.rsa-key-generator.R5 加严 Swift 对非文本剪贴板的保护后复验公私钥、空值和恢复通过。
- tool.rsa-key-generator.R6 修正原版动画中测量，补滚动坐标断言。两档截图位置和尺寸一致，原生外观差异已记录。
