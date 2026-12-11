# Nginx 和 Redis 系统包行操作后审

独立复核提交 `4608887`，原版为 `c39c72d`。本次覆盖两个模块在 macOS 的 Homebrew、MacPorts 行，以及 Nginx 旧底栏之间的互斥。

- 对照固定版 `VersionManager/{brew,port}/setup.ts`、两模块来源筛选、[前审](package-row-actions-pre.md)和本次生产 diff。Nginx 的固定公式、静态来源和旧工具栏仍可访问。Redis 的完整 tap / version 名传至 Rust 并在执行前复查。inactive 的 MacPorts 安装仍能选择卸载，未装行选择安装。两模块使用同一系统包写入锁，终端和刷新结果由发起模块持有。
- 独立运行 `cargo test --locked -p flyenv-application --test server_package_rows --test mongodb_packages`，两套 AppContext 集成各通过 1 项。新旧底栏与另一模块争用时返回 busy；活跃会话可恢复。已变化的目录行被拒绝，MacPorts clean 返回 23 时保留失败并能重试。真实 PTY 启动私有管理器，操作日志和磁盘状态共同证明四条安装、卸载路线。
- 独立运行正常 AppKit 窗口 `python3 tests/ui/verify-server-package-rows.py --screenshots-dir /tmp/flyenv-review-server-package-rows`，系统和受控两个模式均通过。本机四次系统确认均已取消。逐张检查新生成的 2400×1600 图片，Nginx 能区分 Homebrew 已装 1.27.5 与 MacPorts 未装；Redis 能区分 Homebrew 已装 8.6.0 与 MacPorts 7.2.1_0 inactive。附带的 MacPorts 索引过期警告没有吞掉成功行。正常窗口再完成四组私有安装与卸载，已选 Nginx、Redis 两条二进制的偏好保持。实现者遇到过开发宿主 SIGSEGV；此次两个模式连续运行均正常结束。[实现方截图与版本](../evidence/macos/server-package-rows.md)
- 此次通过限于上述行操作。真实系统包写入、系统提权确认、Linux Homebrew、已运行服务的自动停止/升级仍需单独验收。
