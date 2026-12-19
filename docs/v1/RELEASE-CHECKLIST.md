# V1 候选验收

2026-12-19 状态为 `IN_PROGRESS`，当前代码尚未构建或验收为候选包。已按用户要求交接，复接顺序与未关闭检查见 [GOAL-HANDOFF](GOAL-HANDOFF.md)。

以固定原版 c39c72d 的 macOS 行为、本地任务书第 9 节和 2026-12-12 用户确认的 macOS 范围逐项核实。Windows 和 Linux 的既有结果作为历史证据。本轮第三方系统软件构建由原版已集成的包管理器处理。[任务边界](GOAL.md)

| 项目 | 当前证据与剩余验收 |
| --- | --- |
| 产品范围 | 174 个原版入口已登记，工具箱 38 个原版入口中有 3 个由用户明确移出 V1。当前正常 Tools 目录注册了 13 个原版内置工具，另有 22 个适用工具尚未注册。其余适用入口仍需核对菜单、权限、后台消费者和历史修复。 |
| UI | Nginx 三个公共页面有实际 NSH 运行证据，见[迁移清单](migration/README.md)和独立评审。macOS 预检包通过实际扫描目录面板、首次启动、模块显隐、英中与外观设置提交和拒写恢复、两种原生托盘。原版语言目录、壳层及全部模块的主题、语言、操作和同状态原版窗口仍需逐项复核。[扫描目录实测](evidence/macos/service-table.md#系统目录面板取消) · [签名包设置](evidence/macos/release-preflight-a9130f5.md) |
| 默认入口 | Nginx 已在解包后的集成包完成真实 HTTP、日志、配置、两种系统包管理器目录及操作取消。Redis 已在同一签名包验证双版持久化、真实托盘启停和具名组。其他模块的实装范围见 STATUS，仍须核对各自默认入口和完整工作流。 |
| 系统与数据 | 原版设置与服务路径分流已复现。需要隔离旧数据副本迁移及回滚、Helper 受控授权、真实系统资源身份验证、启动组部分失败、插件全生命周期及实际 MCP 工具工作流。[旧版数据目录](reviews/legacy-data-pre.md) |
| 工程 | 历史 macOS arm64 锁定工作区有 229 项通过。当前检查点 15 项工具 Rust 测试、类型检查、wire、架构和迁移检查通过，全工作区格式检查有六个既有文件差异。最终提交仍需工程门禁和对应真实入口复验。[工作区及实际窗口](evidence/macos/postgresql-status-retirement.md) |
| 性能与稳定性 | macOS 已验证真实 Nginx、Redis 与两个 PTY 的独立性和退出回收。五分钟混合运行 60 次检查通过。`eae1a62` 与 A8.6 的 Nginx 对照在两版均直接进入 Service 和均切换页签两种条件下通过 40 次实测。各自走相同入口时，版本行的中位差在一次 10 ms 轮询间隔内。完整产品、实际规模、长时间资源趋势及取消仍需复测。[macOS 并行进程](evidence/macos/mixed-runtime.md) · [原生发行窗口](evidence/macos/window-eae1a62/README.md) |
| 候选交付 | macOS arm64 集成预检 `eae1a62` 已完成干净构建、哈希、许可证、解包签名和启动。包内真实验收包括 Nginx、系统文件面板与 Finder、PostgreSQL、Redis 和 MongoDB 的双版本持久化、两种托盘、PHP-FPM 双版本并行、旧站点在线换绑及自动 HTTPS 换发。更新的 `a9130f5` 签名预检包有设置和托盘的定向验收。当前本地可取的历史预检包为 `0e9e0c92` 和 `c32cd62b`。V1 候选须从最终源码重建并复跑完整 macOS 验收。[应用集成预检](evidence/macos/release-preflight-eae1a62.md) · [设置预检](evidence/macos/release-preflight-a9130f5.md) |
| 交接 | 当前会话已记录可恢复提交、实测与夹具证据、缺口及优先级。所有发布条件成立后再填写 FINAL-REPORT。公开发布另行授权。[会话交接](GOAL-HANDOFF.md) |
