# 公共配置文件操作首段后审

独立 reviewer `ui_pre` 对照 `conf-tools-pre.md` 与固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，复查 Nginx 正常入口、公共 `Configuration`、`DocumentController`、宿主 chooser 和 Rust 文件边界。操作系统为 macOS arm64，验证数据只在独立临时目录中。**模板与模式、草稿状态及下述磁盘边界通过，原生系统文件面板与 Finder 交互待验。完整 `conf.file-actions` 继续开放。**

| 检查 | 观察结果 |
| --- | --- |
| Nginx 正常页面与再次启动 | 第一次从 `App.tsx` 进入配置，将常用字段 `keepalive_timeout` 改为 174 后保存。载入默认立即显示 60，退出后的真实文件仍为 174，模式偏好文件值为 `true`。以同一临时根启动第二个 AppKit 进程，直接恢复常用模式与 174，再载入默认并显式保存，文件逐字节等于 `crates/modules/nginx/src/nginx.conf`。两个进程各 1/1 通过。仓内相应复测入口为 `python3 scripts/verify-workflow.py --common-fields-only`。 |
| 导入、取消与迟到 | 实际公共组件挂载在 AppKit 测试窗中，测试替身仅提供模块存储及选择器结果。选择中按保存快捷键没有写入，取消保留草稿和基线。导入过程中发生新草稿、离页，或有连续两次无效常用字段输入时，迟到结果被忽略。有效导入保留旧磁盘基线，不继续输入直接点保存，写一次且内容正确。 |
| 另存与源文件消失 | 移除测试替身的源文件，使后续读写该源会失败。已载入文档仍可把 `main.conf` 用作另存建议名，并导出当次草稿。普通保存目标和磁盘快照保持原值，草稿仍是已修改态。宿主取建议名末级、按模块扩展过滤，写入目标来自实际面板回复。 |
| 磁盘契约 | Rust 测试在临时根读入恰好 5 MiB 的普通文件、拒绝超过 1 字节的文件、正确解码带 BOM 的 UTF-16，创建再替换受选文件。受管目标、指向它的目标链接及父目录链接被拒绝，之后复查受管文件字节。复核 `import_config` 从同一打开句柄取元数据并有界读取。 |
| 定位及第二消费者 | 宿主定位入口以模块 ID 向应用解析当前受管文档，由原生文件管理器处理。此轮无 Finder 选中项观测。Redis 当前只在验证 harness 中使用公共原文配置；其 per-major 默认模板和日志按 `redis-pre.md` 进入正式模块工作包。 |

复查中发现的快捷键并发保存、另存依赖重读源文件，以及连续两次无效输入无法使迟到导入失效的问题，均已修正并由同一回归覆盖。搜索的点击入口也已恢复。`nsh test tests/ui/ConfigActionsReview.test.tsx --target macos` 退出 0，1/1；`nsh test tests/architecture/Document.test.tsx --target macos` 退出 0；`cargo test --locked -p flyenv-core --test config_exchange` 退出 0。上述测试未访问个人配置文件。

仍需从应用点击系统 Open / Save，对新建目录、隐藏文件、覆盖确认与取消、拒绝权限后的重试和 Finder 定位逐项观测；NSH 0.8.1 OpenDialog 没有显式显示隐藏文件的参数。真实 Redis per-major 文件入口、其他平台系统对话框、文档链接及抽屉消费者、成功保存后运行实例重启与失败回收亦各待其工作包验收。

实际系统面板复测时，macOS 已授予本进程辅助功能权限，但桌面处于锁定状态。两个独立的真实 AppKit 进程分别点击了导入和另存，并进入选择等待；其可访问性树中没有可操作的系统面板。系统取消、完成选择、覆盖确认和 Finder 选中文件均有具体环境阻塞。[命令、运行观测与未锁定桌面的复测步骤](../evidence/macos/config-system-panel.md)
