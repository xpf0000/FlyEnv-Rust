# Gate 3 · 版本安装与下载

**当前验收范围**　macOS arm64 的真实版本、二进制下载、取消/重试、安装、启动核验和确认卸载已在独立前缀验证。真实 Homebrew install/uninstall 修改本机包状态，留作专用环境中的人工验收。桌面的进度组件和终端交互需另看整体验收证据。

**实现位置**　`src/Versions.tsx`、`src/Terminal.tsx`、`crates/nginx/src/{download,archive,github}.rs`、`crates/terminal/`。Rust 根据实际 OS 和架构向 FlyEnv 版本 API 请求 JSON；下载线程产生字节数、总长度和传输速率。总长度缺失时百分比为空。后台任务在视图关闭后可再次查询。软件发布使用同盘暂存和目录 rename。手动删除需确认归属，正在运行的版本不可卸载。

**实际测试**　`live_install_cancel_retry_serve_uninstall` 从 FlyEnv API 收到 GitHub release 地址。读取部分响应后取消，暂存目录恢复为空，再次下载到 1,825,696 字节，校验 xz、包内文件结构与二进制版本，访问真实 HTTP 与日志，最后停止并移除该次安装。异常网络测试使用真实 TCP 连接，覆盖 HTTP 404、断流、未知长度和摘要不匹配。解包测试覆盖常规 ZIP、路径边界、重复条目和链接处理。该 macOS 版本所用发布未提供签名或摘要；GitHub API 如提供 SHA-256 就校验，Windows nginx.org ZIP 使用可信 keyring 进行签名校验。

**差异与限制**　PoC 一次运行一个带取消能力的下载任务，保留安装结果摘要，暂存包在成功或失败后清理。Windows 需要可用的 gpgv 及显式 `FLYENV_NGINX_KEYRING`；下载与安装仍需 Windows 实机复核。npm、MacPorts 等其他包管理入口和系统修改未涵盖。Homebrew 的 PTY 证明及剩余手工验收见 [TERMINAL-FEASIBILITY.md](TERMINAL-FEASIBILITY.md)。

传输实测、源文件和复现命令见 [backend-evidence.md](backend-evidence.md)。


**GitHub 限流复测**　在公开 API 实际返回 403 且 `x-ratelimit-remaining: 0` 期间，版本 1.28.0 使用 GitHub 官方 release 附件页完成下载、摘要比对、安装和 HTTP 访问。进度记录显示 `metadataSource=github-release-page`。附件页未显示摘要的历史包还必须匹配仓库中该 URL 的既有 SHA-256。遇到未知来源、独立签名待验或无法识别的附件列表会保留错误。详见 [后端验证记录](backend-evidence.md)。
