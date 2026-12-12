# V1 候选验收

以固定原版 c39c72d 和本地任务书第 9 节逐项核实。下表记录 macOS arm64 候选的剩余门槛。Windows、Linux 需各自列出构建和实测结果。

| 项目 | 当前证据与剩余验收 |
| --- | --- |
| 产品范围 | 174 个入口已登记。仍须逐项拆出菜单、发现、安装、权限、后台消费者与历史修复的独立行为并落实。 |
| UI | Nginx 三个公共页面有实际 NSH 运行证据，见 tracker 和独立评审。macOS 预检包通过真实扫描目录面板取消并保留设置。正向目录选择与替换、壳层及全部模块的主题、语言、操作和同状态原版窗口仍需逐项复核。[扫描目录实测](evidence/macos/service-table.md#系统目录面板取消) |
| 默认入口 | Nginx 已在解包后的集成包完成真实 HTTP、日志、配置和选择重开及正常退出。Redis 已有普通窗口的双版持久化证据。其他模块的实装范围见 STATUS，仍须核对各自默认入口和完整工作流。 |
| 系统与数据 | 原版设置与服务路径分流已复现。需要隔离旧数据副本迁移及回滚、Helper 受控授权、真实系统资源身份验证、启动组部分失败、插件全生命周期及实际 MCP 工具工作流。[旧版数据目录](reviews/legacy-data-pre.md) |
| 工程 | Linux arm64 锁定工作区 212 项通过，真实 Nginx 和双版本 Redis 后端已复验。Ubuntu arm64 原生 GTK 窗口和 Nginx 实装也已通过预检。Windows x64 与 arm64 GNU LLVM 交叉检查及工作流测试链接通过，Windows 实机执行为 NOT_RUN。继续完整平台和模块矩阵。[Linux 后端](evidence/linux/arm64-workspace.md) · [Ubuntu 窗口](evidence/linux/release-preflight-e89b50c.md) · [Windows 交叉预检](evidence/windows/cross-check-5ebbbed.md) |
| 性能与稳定性 | macOS 和 Linux arm64 已验证真实 Nginx、Redis 与两个 PTY 的独立性和退出回收。macOS 的五分钟混合运行 60 次检查通过。macOS 已实测 A8.6 与 `fd793df` 的同机 Nginx 发行窗口和版本行，有可重复的版本行差异待定位。完整产品、实际规模、长时间资源趋势及取消仍需复测。[macOS 并行进程](evidence/macos/mixed-runtime.md) · [Linux 并行进程](evidence/linux/mixed-runtime-ae259a8.md) · [原生发行窗口](evidence/macos/window-fd793df/README.md) |
| 候选交付 | macOS arm64 集成预检 `1044e6e` 已完成干净构建、哈希、许可证、解包签名和启动，包内真实验收包括 Nginx、扫描目录、配置取消与 Finder，以及 PostgreSQL 两个 major 持久化和切换。Linux arm64 预检 `e89b50c` 已完成官方打包、归档校验、解包真实窗口和 Nginx 重开。保留的 Linux 归档已补入发行声明，全部应用文件与实测包逐项一致。V1 候选须在全范围验收后从最终源码重建与复跑。[macOS 原生预检](evidence/macos/release-preflight-1044e6e.md) · [Linux 原生预检](evidence/linux/release-preflight-e89b50c.md) |
| 交接 | 全部成立后填写 FINAL-REPORT，列出精确 SHA、命令、包、平台及证据。公开发布另行授权。 |
