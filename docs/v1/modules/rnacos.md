# R-Nacos

2026-12-31 按[服务治理分组](../reviews/governance-pre.md)复核正式入口。[R-Nacos 实测](../evidence/macos/service-governance/rnacos/checks.md) · [双向记录](../evidence/macos/service-governance/rnacos/parity.md)。旧验收的目录、版本快照和未验项以[本轮范围](../evidence/macos/service-governance/README.md)为准。

macOS 对照固定原版 c39c72d。普通服务与来源按 R1–R8 分项验收，[独立前审](../reviews/rnacos-pre.md)和[原生窗口](../evidence/macos/rnacos-window.md)分别记录适用行为和验证边界。

- 治理类第 4 项，服务、版本、配置和日志。安装发现使用 rnacos --version、r-nacos 公式名、目录批次与成功探测缓存。同名不同路径分别保留，当前版本失效回退首个有效项，版本文字不单独切换。无安装仍可访问配置。
- 配置为 rnacos.env。首次初始化带实际数据路径和当前语言。恢复默认使用原版独立模板。INI 源码、导入及另存、⌘S、保存后重启共用文档修订。历史 b303f14f 的原版控制台解析器读取 rnacos.conf，实际启动与编辑读取 .env。保留 .conf 解析与端口范围规则，核对两者冲突时的真实监听，优先已核实的运行端口。不增加独立配置页。
- 复用 OwnedService、专属 PID 和按版本的 out 与 error 日志。启动用 -e，保留原版 env 行语义，数据强制指向模块 data，核对 cwd、HTTP、gRPC、控制台和数据重开。切换前检查文件、端口及数据归属，保留已有运行实例，停止只向所监管目标发 SIGINT。侧栏、启动组、托盘控制器及 MCP 按各自目标复验，暂停 10 秒后保留原登记，恢复后重试。
- 来源仅 Static 与 Homebrew。原版 app=r-nacos，macOS 预编译 tgz，安装目标 rnacos。校验真实发布包与程序，限定处理本次安装，复用删除确认、缓存和刷新。Homebrew 在确认后添加官方 r-nacos/r-nacos，单公式 r-nacos。系统变更只在隔离夹具验收。

## 桌面兼容

原版各版本共用 `server/rnacos/data`。没有已登记身份或私有数据时，首次接续核实安装与启动记录、原目录、`db_lock`、索引和分段。只在实际进程与端口匹配、HTTP 就绪、PID 文件独占登记成功后绑定身份，数据目录内不加标记。失败清理保留其他进程写入的同号 PID 文件。0.7.10 使用实际提供的 `/health` 和 `success`，0.8.6 等沿用 readiness 和 `OK`，每次探测只请求对应端点。见[桌面重开及切换](../evidence/macos/service-governance/existing.md)和[离线 0.7.10 复测](../evidence/linux/service-governance-existing.md)。

原版程序目录为 `app/rnacos/V`，版本目录键仍是 `r-nacos`。直接启动不预写编辑器的 rnacos.env。私有启动快照按首等号拆分，强制使用本模块的数据文件夹。配置页首次访问时按语言创建文件。控制台读取旧 rnacos.conf，识别引号和第一个匹配项，默认回环端口 10848，无法确认目标归属时保留原有运行端口保护。
