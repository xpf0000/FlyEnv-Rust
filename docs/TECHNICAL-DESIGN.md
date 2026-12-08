# Native Shell 与 Rust 的边界

基线为 Native Shell v0.8.1（98b97b1），由官方 `nsh init --template mixed` 初始化。主窗口采用 AppKit，默认 1200 × 800 pt，应用 ID 为 com.flyenv.native.poc。原版对照来自本机 ../FlyEnv 的 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 和 FlyEnv.app 4.21.2。PoC 的应用运行时为 QuickJS，无需安装 Node。

| 边界 | 入口 | 约束 |
|---|---|---|
| 原生窗口、导航、五个 Nginx 标签 | App.tsx、src/FlyEnv.tsx | NSH signals 驱动窗口与控件。外部数据只通过桥写入状态 |
| TSX ↔ Rust | src/bridge.ts、ext/flyenv-native/src/lib.rs | nshm 导出的异步 request，参数和返回值为 JSON。系统操作在 blocking 线程执行，错误携带 code 与 message |
| 版本、进程、配置、日志、下载 | crates/nginx/src | 同一应用实例共用后端，独占数据前缀。可读取原安装的二进制路径，配置、日志、pid 和安装目标属于 PoC |
| 交互终端 | src/Terminal.tsx、crates/terminal | NSH Terminal 负责 VT 渲染，portable-pty 持有系统 PTY 及 shell。视图与子进程分开管理 |
| 文本编辑 | NSH Editor、ext/flyenv-native/src/highlight.rs | 注册 Nginx 行级词法高亮，标记指令、变量、数字、字符串及注释。语法正确性由 nginx -t 判断 |
| 偏好 | ext/flyenv-native/src/settings.rs、src/preferences.ts | 校验语言、主题、色值后同目录临时文件替换。系统默认主题由宿主解析 |

宏生成的声明位于 .nsh/types。主工程的 Cargo.lock 锁定 Rust workspace，NSH CLI 另行生成包含各平台 runner 的 workspace。功能测试使用 FLYENV_POC_HOME 指向新临时目录。现有 FlyEnv 的许可证、服务与用户设置都不用于初始化 PoC。

原项目在低端口、共享站点、宿主服务操作中用到特权 helper。本次控制范围是应用自己启动的 Nginx 与显式确认的 Homebrew 操作，默认只监听回环非特权端口。真实桌面终端、编辑器、下载源和三平台运行结果各自在 Gate 报告内记录。
