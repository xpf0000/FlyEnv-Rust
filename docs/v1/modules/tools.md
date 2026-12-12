# 工具箱与文本转换

正式 Tools 模块的首页、分类、搜索和收藏使用同一份注册目录。首段接入 Base64 String Converter、URL Parser、URL Encode and Decode。原版注册、工具字段及回归样本见[前审](../reviews/tools-converters-pre.md)和[独立后审](../reviews/tools-converters-post.md)。

- 首页和收藏支持工具标签与查询的双向包含，按固定原版规则处理大小写。收藏以工具 ID 保存在私有 `tools/app.tools.json`，原文件中的未知 ID、自定义数组和其他属性会保留。修改使用修订检查，冲突会提示重新读取。
- Base64 标准与 URL 安全模式独立选择，UTF-8 文本按原版转换。无效输入清除旧结果，再编辑或切换模式可恢复。URL Parser 保留 URL 字段的原样与解码后查询值，重复键取最后项，规范数字键排在其他属性之前。解析过程没有网络请求。
- URL Encode and Decode 使用 URI component 语义处理百分号编码、加号、多字节字符和无效 UTF-8。结果复制在原生页面上由用户显式触发。
- 原版应用根配置的显式导入、自定义工具、悬浮入口和其他工具待交付。当前三件工具的正常窗口、持久化和平台范围见[macOS 实测](../evidence/macos/tools.md)。
- 自定义工具验收覆盖旧文件显式导入、稳定 ID、有序收藏、编辑后保存、删除后移除收藏、取消和重开。原版实际 store 已用私有副本复跑，正式接入待独立前审。[原版自定义工具调查](../reviews/tools-custom-links-pre.md)
- 时间戳工具验收覆盖两向单位转换、本地时区、零点与负值、复制和关闭后停止计时。原版组件已用 Vue 在 UTC 与 America/New_York 复跑，正式接入待独立前审。[原版时间戳调查](../reviews/tools-timestamp-pre.md)
- Hash Text 验收覆盖八种算法、四种编码、当前行复制及窄窗滚动。原版 `SHA3` 行的 Keccak-512 输出已有两份独立向量复验，正式接入待独立前审。[原版摘要调查](../reviews/tools-hash-text-pre.md)
- Code Library 验收覆盖旧片段与分组、按语言选择、批量操作及读写失败恢复。原版真实 IndexedDB 已复跑，确认快速修改会重复保存，读失败后未重试。正式接入待独立前审。[原版代码库调查](../reviews/tools-code-library-pre.md)
