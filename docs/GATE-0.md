# Gate 0 · 源码与技术可行性

在目标目录新建 mixed 项目。原项目路径和对应文件见 SOURCE-ANALYSIS.md、FEATURE-MAPPING.md，架构边界见 TECHNICAL-DESIGN.md。采用 NSH 0.8.1 发布版的 AppKit runner 和 nshm，官方源码检出 v0.8.1 用于核实组件、签名及线程 API。

| 检查 | 实际结果 |
|---|---|
| 环境 | 原 rustup 默认 1.81.0，PATH 另有 MacPorts rustc 1.86.0。安装额外 stable 1.100.1、rustfmt、Clippy，项目选择 stable。无全局 Cargo 配置或 RUSTC_WRAPPER 变更 |
| 模板 | nsh init --template mixed，首次 nsh check 检查并构建原生扩展。官方 App.test.tsx 按两次按钮，经 Rust 类计数并返回文案；1 个 headless 测试通过 |
| 桥接 | ext/flyenv-native 导出 request 和 watchDownload；异步文件与进程调用在工作线程，下载快照通过 Callback 返回引擎线程。编译核实 blocking 返回 JoinHandle，正确处理 JoinError 后再返回业务结果 |
| 终端 | 本机真实 shell、PTY、读写、退出、Homebrew 版本已验证。0.8.1 的 nsh/base Terminal 自带 VT 模拟器；详见 TERMINAL-FEASIBILITY.md |
| 编辑/绘制 | tests/NativeProbe.tsx 和 Gate0.test.tsx 覆盖 Switch、Table、Canvas、Editor、键盘和主题；真实 AppKit 结果见综合验收日志 |
| 插件 | 独立 TSX 包签名/验签正反用例通过；宿主挂载与独立权限尚须项目侧实现 |
| Rust 工具 | 官方 ohmyrust 0.2.1 CLI 与项目/用户技能安装完成。port 建议分模块迁移；doctor 列出缺失的可选工具；init 仅 dry-run。保留实际输出于 evidence/ |

原版的共享配置、管理员 Helper、全机服务处理被隔离前缀和进程所有权控制替代。此处验证选型所需最小链路，完整交互与跨平台结论以 Gate 6 为准。

AppKit 实测暴露了异步订阅的线程约束。在同步导出方法中直接调用 spawn 会因缺少响应式运行时而退出。扩展改用调用上下文 CallCx.start 调度，访问文件和进程的工作仍在 blocking 线程执行，视图卸载会停止订阅。修复后在 macOS 窗口运行 Gate0.test.tsx，Rust 快照回调、原生控件输入和主题断言通过，1 项通过、0 项失败。技术验证通过，插件宿主隔离及其他平台验证转入后续选型条件。[AppKit 原始日志](evidence/gate0-appkit.txt)
