# Node 普通前台项目独立后审

Reviewer visual，行为 `node.project-foreground`。macOS arm64 的普通用户前台运行、按项目操作及模块组操作已通过。审查包括 69eedba、2f3e992、f64fd5f 与实际启动时使用的进程组 owner。每个目标先以模块登记 ID 取项目，自有实例锁控制同一 ID 的操作；退出收集全部项目，逐项尝试关闭并反馈错误。[前审与原版 shell 执行结果](node-project-run-pre.md) · [正常窗口记录](../evidence/macos/node-project-run.md)

- 独立运行 `python3 tests/ui/verify-node-running.py`，使用冻结的同一生产界面与 Rust 实现。两份普通临时项目经真实 HTTP 回报各自工作目录、二进制、环境及 PID。A 使用 Node 22.23.3、command，B 使用 22.14.0、实际启动文件。首次端口 56800、56801，回报 PID 19841、19853。单停 A 后 B 的 PID 与响应不变。A 启动脚本主动退出 17 时，错误留在该行，B 保持服务；恢复 A 文件后侧栏组操作产生两份新 PID 19922、19921。离开项目页仍可访问；正常退出后所有 PID 和监听均消失。实看宽窗，两行各自显示 Stop、实际 PID 和端口。[生产截图](../evidence/macos/node-running.png)
- 独立重跑 `cargo test --locked -p flyenv-application --test node_running -- --ignored --test-threads=1`，1/1 通过。使用两套真实 Node。编辑在运行项目时，过期 revision 和坏端口在停止前被拒，先前实例继续应答。保存有效环境后重新启动对应项，另一项不受影响；启动文件失效时保留已提交记录并反馈服务错误。恢复文件后能重启，移除运行中的项目确认进程退出和目录文件存留。
- 独立运行 `node --experimental-transform-types tests/architecture/node-project-runs.mjs`，覆盖同一行重复操作、操作期间迟到状态、不同项目同时操作、重复组端口、部分失败、已释放控制器。第一次冻结源码核验遗漏共享能力注册与惰性服务适配，分别表现为能力校验拒绝和侧栏禁用；补齐同一生产提交的两个文件后完整实测退出 0。

该裁定限普通前台命令与启动文件。交互式 PTY、系统外部终端、sudo、任意自定义 PID 文件接管、跨应用崩溃的进程接管和 Windows/Linux 的实际运行另验。未人为制造操作系统拒绝终止自有进程的失败；该平台结果不在本次通过项内。
PARITY module.node node.project-foreground visual APPROVED fd047e155beb51de03ab3b07519a9704434fe48fbd2d16bb5b84937df77438d1
