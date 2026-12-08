# 桌面平台

| 平台 | 本轮证据 | 迁移约束 |
|---|---|---|
| macOS arm64 | 实机 Apple M1、8 GB、macOS 15.0.1、Xcode；实际运行和打包结果见 Gate 6 | NSH AppKit 最低 macOS 14。GUI 启动环境可能缺少 Homebrew，需兼顾 /opt/homebrew、/usr/local 和登录 shell。发布给第三方还需签名与公证 |
| Windows | 此机未运行 Windows runner，未验证 Windows 构建 | 官方桌面宿主要求 Windows 10 1809+；本项目不使用 WebView2 内容。portable-pty 的 ConPTY 需要实测 UTF-8、窗口尺寸与 Ctrl+C。nginx.exe 的停止、句柄归属及 UAC 不能套用 POSIX 信号。需要实测 ZIP、长路径、配置编码和共享文件替换 |
| Linux | 此机未运行 GTK runner，未验证 Linux 构建 | 官方预编译发行版要求 GTK 4.14+ 与 glibc 2.39。需在 Wayland 和 X11 分别验证选区、剪贴板、中文输入、DPI 与键盘。TTY 用 Unix PTY，不能据 macOS 结果推断发行版的 sudo/polkit、包仓库和服务管理行为 |
| macOS x86_64 | 未在 Intel 机器运行 | CLI 原生支持 Intel；独立验证编译、Intel 包源、Homebrew 前缀和包的最低系统版本 |

同一 TSX 和 Rust 代码有多个条件编译目标，跨平台支持范围以对应宿主的实际验证为准。NSH 安装文档给出了 [桌面依赖](https://nsh.dev/docs/installation.md)，ConPTY 后端见 [portable-pty](https://docs.rs/portable-pty/)。
