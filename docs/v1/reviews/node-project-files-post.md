# 已登记 Node 项目配置与日志独立后审

macOS arm64 通过。复核了 Rust 后端 0267b0f、文件边界回归 494bb04 和独立冻结的 UI a0168d4，对照 FlyEnv c39c72d 的 LanguageProjects/ConfigViewer 和 LogViewer。两个抽屉按项目登记顺序选择资源，配置按扩展名选择语法，日志固定从 stdout、stderr 开始，随后列出自定义项。产品的实际 stdout/stderr 由项目进程所有者提供。[原版及差异](node-project-files-scripts-pre.md) · [项目进程验证](node-project-run-post.md)

- 独立执行 `cargo test --locked -p flyenv-application --test node_projects`，5/5 通过。检查了按项目、类型、次序和路径重解目标，旧文件被等字节新文件替换时拒绝旧 revision，重新加载后保留 UTF-8 BOM 和 CRLF。真实外部文件选择回执按项目、路径和用途批准，进程重开后可读取；普通表单值无法授予外部路径。条目重排使旧目标失效，日志轮转重置游标，替换为符号链接后清空被拒。
- 独立执行 `node --experimental-transform-types tests/architecture/node-project-documents.mjs`，通过迟到列表、切换与关闭时取消、旧 revision 和重新选项。模块持有草稿，表单的文件实例由 key 决定，保存中禁止切换。
- 独立执行普通 AppKit `python3 tests/ui/verify-node-project-files.py --screenshots-dir /tmp/flyenv-inventory-project-files`。一个新测试根、两个同名配置和日志的实际登记项目，7 段连接到正常窗口的操作通过，整轮退出 0。第二项保存后只改动对应项目的原文件；外部更改导致保存冲突，抽屉中显示错误且草稿可恢复；未获授权的外部文件保持原字节。日志三项分别读到缺失的 stdout、真实 stderr 和 audit.log，确认或取消清空及之后追加均读回预期内容。
- 独立打开截图核对。配置 2400×1600 像素，右侧四分之三宽，顶部明确选中 Second，正文为已保存的 active=1。日志 1720×1280 像素，左侧项目列表仍可见，抽屉明确选中 Audit，正文、缩略图与底部文件操作可见。首次独立运行使用冷构建目录，150 秒内未启动窗口；改用仓库共享热 target 后完整通过。[已归档宽窄窗口和复跑入口](../evidence/macos/node-project-documents.md)

系统原生文件选择对话框的手动操作、Linux/Windows 窗口表现、项目固定 .flyenv 编辑入口仍待另验。包脚本由另一份独立后审覆盖。[npm、Yarn、pnpm 实测](node-package-scripts-post.md)
