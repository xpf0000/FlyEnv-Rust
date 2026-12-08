# Gate A4 · 公共 Rust 基础设施

起点 `e5f6e9a`。终点为本报告所在提交 `Gate A4: extract owned process, transfer, file and terminal infrastructure`。

- [shared](../../crates/shared/src/) 持有带原错误码的 Error、流式安全解包、单实例目录与 lease。未标记的陌生目录不写入，文件及目录的符号链接/归属校验仍生效。
- [platform](../../crates/platform/src/) 管理子进程与版本命令探测；[core](../../crates/core/src/) 管理状态、下载/取消/暂存、校验、有界日志、配置编码与包管理互斥；[module-api](../../crates/module-api/src/) 提供真实传输和文件 DTO。Nginx 注入 QUIT 策略，仍负责 config -t、启动参数、PID 文件、就绪、发布源及签名验证。
- [terminal](../../crates/terminal/src/) 接受可信 Rust 调用方提供的 CommandSpec；普通 shell、包任务和会话恢复使用显式身份。固定 Homebrew 脚本与确认归 core/package_manager。适配层负责协议解码，真实 PTY 与原生终端控件测试保留。
- 按实际 crate 显式列 workspace，根锁与生成 runner 的锁同步更新。平台特有的退出命令保持在服务策略中。

macOS arm64 的 fmt/check/Clippy/workspace tests 通过。原 Nginx 全量 opt-in 7/7，包括实际 1.28.0 下载 1,825,696 字节、校验、HTTP、端口冲突、退出和卸载。公共层另测归档路径/重复/链接、未知长度/网络中断、取消与重试、配置冲突、100 MiB 日志轮转、独立进程身份、目录 lease 和 PTY。完整 NSH E2E 验证编辑、日志和跨进程偏好。[执行记录与截图](evidence/A4/) · [真实下载](evidence/A4/download/native-workflow.txt)

ohmyrust 首次将单元测试子文件误识别为生产代码，调整测试模块位置后复跑，audit 已无 error。最终 strict 仍因生成的 NSH 代码保留与 A0 相同的 42 个警告。[完整 strict 输出](evidence/A4/final-strict.log)

结论 **CONDITIONAL**。本机真实行为与手写代码检查通过。严格质量门保留 A0 已记录的生成代码条件。
