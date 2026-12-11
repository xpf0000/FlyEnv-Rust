# Go 工具链和项目

- 从 PATH、FlyEnv 安装目录、自定义目录、Homebrew、MacPorts 和 GVM 的 `gos` 找到实际 Go。Unix 要有同目录可执行 gofmt，绝对路径去重，依版本排序。读取缓存前复查 gofmt，版本命令使用该行绝对 GOROOT、`GOENV=off` 和 `GOTOOLCHAIN=local`。
- 共用语言项目登记。每个项目独立持久化工具链、命令、工作目录、端口和环境设置。显式版本以私有启动器优先调用选中的 go，运行时固定 GOROOT 与 GOTOOLCHAIN，项目的其他环境变量照常传入。绑定的 Go 版本变化后需重新选择。
- 共用前台服务所有者管理每个项目的进程组、日志、退出和启动组。列表 PID 属于启动命令，`go run` 可以在同组内运行独立 HTTP 工作进程。停止以受管组为依据。
- Go 版本库已接通系统软件源共用路由。本阶段验收已安装列表和两个真实的项目。GVM 在 macOS 已通过真实缓存安装、默认切换、失效默认修复、指定版本卸载和官方列表。默认选择原子保存 GVM 自带环境，命令使用共用受管终端。官方静态发行使用 SHA256、私有 staging 和原子发布，已验证两份真实版本。全新 GVM 安装器、GoLand、模板、旧应用数据和其他平台继续验证。

[原版前审](../reviews/go-projects-pre.md) · [普通窗口的运行证据](../evidence/macos/go-projects.md)

[GVM 正常窗口](../evidence/macos/go-gvm.md)

首次安装管理器已在 macOS 用同一上游安装器验证默认初始化、保留 shell profile、重开 Bash 和重复保护。正式页面的首次提示、受管终端、取消和重新发现继续验收。[首次安装调查](../reviews/go-gvm-bootstrap-pre.md)

[静态安装](../evidence/macos/go-static.md)

[新建项目的原版复跑与冲突断言](../reviews/go-templates-pre.md)
