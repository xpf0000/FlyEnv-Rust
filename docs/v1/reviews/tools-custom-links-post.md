# Tools custom links 后置审查

状态：CHANGES_REQUIRED。独立审查人 `tools_custom_post_review`。条目 `tools.custom-links-and-legacy-preferences`。

范围固定为原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 `Tools/store.ts`、`Tools/Index.vue` 和 `Tools/add.vue`。

已完成的实现核对

- Rust `tools.customTools` 与 `tools.setCustom` 使用私有 `tools/app.tools.json`，带修订冲突检查。
- 更新保留自定义对象中的未知字段，删除同时移除关联收藏，符合原版删除语义。
- 写入沿用原版名称与地址非空检查。外部打开经 NSH 处理并报告失败。
- 自定义链接和收藏的快照由同一次 Rust 读取或写入返回，修订号对应两份列表。已修正初版分别读取、混用修订号的问题。

待补证

- 旧运行根 `app.tools.json` 的显式导入已接入，内置 ID 冲突会跳过并保留来源文件。
- 原版首页和收藏卡片的原地操作、页面内嵌预览和同状态视觉对照尚未完成。当前可从详情打开浏览器。
- macOS 实窗已覆盖旧数据导入的取消、确认、重复导入和重启读回。自定义链接的实际外部打开仍需补充系统浏览器结果证据。
## 旧数据导入复核

独立后审指出的首版问题已修复并复测。历史自定义 ID 采用非空、长度上限和安全字符校验，不强制 32 位。内置工具 ID 在合并前显式冲突跳过。目标偏好文件不存在时，预览不会创建它。来源文件使用 `O_NOFOLLOW`、单硬链接和读取前后身份检查。确认阶段再次读取来源摘要和目标修订，来源或目标变化会拒绝写入。

Rust `flyenv-tools` 10 项单元测试、核心配置交换测试、wire、架构与迁移清单校验均通过。macOS 原生脚本在 1200×800 通过 AppKit 文件选择、预览、取消、确认、重复导入和重启读回。该复核仍不覆盖内嵌网页预览或工具卡片动作的视觉对照。
