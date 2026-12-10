# Node 项目前台监管

macOS arm64，AppContext 使用正常注册表、全新私有数据根和临时项目。以 FLYENV_TEST_NODE_A 和 FLYENV_TEST_NODE_B 指定两套已有 Node 的可执行文件，执行 `cargo test -p flyenv-application --test node_running --locked -- --ignored --nocapture`。2026-12-11 首轮实际运行 1/1 通过，用时 0.76 秒。

- 项目 A 使用命令和内联环境，项目 B 使用可执行文件和相对路径环境文件。真实 22.23.3 和 22.14.0 分别监听临时回环端口 54922 和 54923。HTTP 回读核对实际 PID、process.execPath、工作目录以及包含空格和等号的环境值。两个登记的展示端口均为 3000。
- 同时两次启动 A 返回同一受管 PID。停止 A 后仅 A 的端口关闭。删除 A 的入口再启动返回错误，B 仍用先前 PID 响应 HTTP。正常应用关闭回收 B，两个原始项目的执行文件仍保留。
- 此轮从正常 Rust 路由运行。AppKit 控件、运行中编辑/删除、系统终端、特权、外部 PID 文件和其他平台另验。
