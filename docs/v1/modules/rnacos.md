# R-Nacos

macOS 对照固定原版 c39c72d。普通服务与来源按 R1–R8 分项验收，[独立前审](../reviews/rnacos-pre.md)和[原生窗口](../evidence/macos/rnacos-window.md)分别记录适用行为和验证边界。

- 治理类第 4 项，服务、版本、配置和日志。安装发现使用 rnacos --version、r-nacos 公式名、目录批次与成功探测缓存。同名不同路径分别保留，当前版本失效回退首个有效项，版本文字不单独切换。无安装仍可访问配置。
- 配置为 rnacos.env。首次初始化带实际数据路径和当前语言。恢复默认使用原版独立模板。INI 源码、导入及另存、⌘S、保存后重启共用文档修订。历史 b303f14f 的原版控制台解析器读取 rnacos.conf，实际启动与编辑读取 .env。保留 .conf 解析与端口范围规则，核对两者冲突时的真实监听，优先已核实的运行端口。不增加独立配置页。
- 复用 OwnedService、专属 PID 和按版本的 out 与 error 日志。启动用 -e，保留原版 env 行语义，数据强制指向模块 data，核对 cwd、HTTP、gRPC、控制台和数据重开。切换前检查文件、端口及数据归属，保留已有运行实例，停止只向所监管目标发 SIGINT。共享消费者另验。
- 来源仅 Static 与 Homebrew。原版 app=r-nacos，macOS 预编译 tgz，安装目标 rnacos。校验真实发布包与程序，限定处理本次安装，复用删除确认、缓存和刷新。Homebrew 在确认后添加官方 r-nacos/r-nacos，单公式 r-nacos。系统变更只在隔离夹具验收。
