# Gate A0 · 架构审计与基线

起点 `679d43e`；终点为本报告所在提交 `Gate A0: capture architecture and executable baselines`。保留用户提供的任务书和原版工作树。本门重建实际行为基线，产品代码变更从 A1 开始。

- 阅读本地原版服务、非服务、后台、插件和 Helper 实现。追踪 Nginx 启停、静态安装、Homebrew、文档保存、增量日志及终端恢复。NodeJS 在原版确实声明 isService，另查 Git 作为非服务反例。[原版映射](LEGACY-MAPPING.md)
- 盘点 PoC 前后端 25 个既有路由、窗口与任务所有者、Cargo 生产与测试依赖、数据根及安全策略。将服务状态、后台终端、安装和文档拆成有独立生命周期的契约，保留现有响应和磁盘格式。[审计](ARCHITECTURE-AUDIT.md) · [架构决策](TARGET-ARCHITECTURE.md)
- macOS arm64 运行 fmt、check、Clippy 和 cargo test。默认 19 项通过、4 项 opt-in；Nginx 集成 7 项全部通过，实际下载 1,825,696 字节，真实 HTTP、端口冲突和崩溃回收通过。终端 2 项单元和 5 项集成通过，Homebrew 仅查询版本。[Rust 结果、命令和原始输出](BASELINE-RUST.md)
- ohmyrust 0.2.1 的 strict gate 实际退出 2。根因是 NSH 生成目录中 42 项 ALLOW_WITHOUT_REASON，其他五个检查通过；手写源单独 audit 为 100。此结果作为后续对照，整体严格检查保留原始失败。[基线证据](evidence/A0/)
- 从原 Release 验签后，按其自己的 bundle 标识、窗口、独立前缀实测首窗、服务页和编辑器内存及交互时间，后续与同一 Nginx 切片比较。[测量与数据](BASELINE.md)
- NSH 0.8.1 在 macOS 实跑 check、Gate0、Appearance、EditorCommands、Terminal、完整下载到 HTTP 和重启的工作流、补充宽窄窗口 Shell 验证。七组命令退出码均为 0，留存十张同机截图。[原始日志与截图](evidence/A0/ui/)
- 独立 AppKit 宿主内，0、1、5 个真实 shell 的宿主及子进程合计 physical footprint 中位数为 18.11、22.80、35.35 MiB。退出后检查进程回收。[样本和范围](evidence/A0/terminal/README.md)

结论 **CONDITIONAL**。本机功能基线可复现，保留 NSH 生成代码的严格审计失败、其他平台和真实包管理修改的未测边界。
