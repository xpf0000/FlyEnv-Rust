# Gate 4 · 配置文件和日志

**当前验收范围**　真实配置读写、冲突处理、Nginx 配置测试以及有界增量日志已在本机通过。中文输入法、系统剪贴板、Editor 快捷键需要桌面原生窗口的独立测试，其验收不能从文件测试推断。

**实现位置**　`src/Files.tsx` 连接 Native Shell Editor 和日志视图，`ext/flyenv-native/src/highlight.rs` 提供 Nginx 语法支持，`crates/nginx/src/files.rs` 负责磁盘操作。保存和预检分别通过 configSave/check 路由调用。保存保留内部链接、原权限、UTF-8/UTF-16 BOM 和原主换行风格，先写临时文件并 sync，复核 SHA-256 再替换。初次创建私有配置，日后缺失会明确报告。外部链接及未支持的编码返回错误。

**实际测试**　UTF-16LE 中文、CRLF、只读权限、保留 0640、目标链接、外部修改冲突、删除后重开均在临时目录验证。保存后的配置通过 nginx -t 并服务 HTTP。日志访问真实 error.log/access.log；分别测试空/缺失文件、追加、跨块 UTF-8、轮转、截断、清空。游标带文件身份、字节偏移及前缘摘要，单次最多读取 64 KiB。Release 下读取 128 MiB 实文件尾部，预热后取 31 个样本，中位 61 µs，P95 为 68 µs（M1 Mac mini，8 GiB，macOS 15.0.1）。数据为 Rust 层有界 I/O 和 JSON Value 构建时间。

**差异与限制**　初次显示日志从尾部读取，过往大文件的全量历史不载入界面。配置保存与外部写入者之间没有跨应用的系统级写锁；写入期间与最终 rename 前均校验修订，极短的跨进程竞争仍有可能。混合换行文章保存时统一为既有 CRLF 或 LF 风格。中文输入和桌面组合键需结合实际桌面截图/交互补充。

命令与测量口径见 [backend-evidence.md](backend-evidence.md)。

AppKit 真机补测已通过粘贴、Cmd+S 到磁盘、查找替换、Tab 缩进、撤销及重做。原先使用 Cmd+H 导致 macOS 拒绝绑定并中断配置页挂载，已修正为 macOS Cmd+Option+F；其他平台保留 Ctrl+H。实测结果见[独立编辑器测试](evidence/editor-commands-appkit.txt)及[业务界面保存和 HTTP 测试](evidence/native-workflow.txt)。
