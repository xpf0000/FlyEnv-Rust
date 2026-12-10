# A7 原版架构对齐验收

**CONDITIONAL PASS。可以开始下一项使用现有非特权能力的内置模块迁移。** Nginx、opt-in Redis 及关键资源所有权已通过 macOS arm64 回归。桌面锁定使物理输入法复验和部分 Release 页面性能对照未完成。涉及新平台进程树、Helper 权限或不受信任插件的工作须先完成其各自的验收。Native Shell 全产品选型维持 **CONDITIONAL GO**。[测试与未验项](REGRESSION-REPORT.md)

| 验收问题 | 结论及证据 |
|---|---|
| 1. Review 指出的问题是否真实存在？ | A6 注册 64 个定义触发 64 次 initialize、首拍 64 次 tick；同名会话登记互相覆盖；版本探测能一直阻塞，退出读锁横跨系统工作。扫描依赖服务、导航数据被旧目录覆盖、类型与新增模块门禁缺口也已复核。Rust 已有按模块的惰性工厂、隔离数据目录和下载发布边界，继续复用。[基线与复现](BASELINE.md) |
| 2. 继承了哪些原版做法？ | 原版 LazyRuntime 失败重试与并发合并、BinVersionCache 指纹与失效、ForkIdleLifecycle 工作计数、NodePTY 和 Homebrew 任务身份、ServiceLifecycle 撤销及 unknown 语义均有源码、历史和测试。例有 53800878 的缓存测试、a36f299f 的空闲回收测试、84a1a1f5 的所选 PHP 运行时差异。旧测试标明实际运行或仅按历史版本阅读。原版启动会扫描可见服务，也没有本地 Rust 进程组或本轮的强类型专属路由。[逐问题决策与实施结果](LEGACY-ALIGNMENT.md) |
| 3. 如何覆盖不同业务类型？ | 安装项、静态版本管理、服务、配置检查及专属调用分别由注册的 provider 声明；导航排序、平台与文案来自模块。scan-only、独立工具和两个项目的不同状态均有 fixture，原生 Nginx 专属方法贯通 TSX、桥和 Rust；语言项目的进程身份仍由对应产品模块实现。[能力、注册与专属方法](GATE-A7.2.md) |
| 4. 大量注册和缓存失效如何验证？ | 64 个定义首次只构造 1 个 runtime，扫描 1 次、状态查询 1 次，空闲无定时器；隐藏运行服务每拍 1 次查询，结束归零。同一指纹 8 个并发调用实际探测 1 次。路径替换、删除、探测时更改、换解析规则和失败重试均验证，限制 2 个同时扫描的许可。[调度与缓存](GATE-A7.3.md) |
| 5. 相同终端 key 能否隔离？ | 同一 AppKit 窗口中两模块使用 shell，全局 Shell 独立。隐藏及恢复后，标记、退出码和清理分别归属原 owner。结束 Nginx 后 Redis 继续执行。Rust 真实 PTY 和 Controller 均验证过期回调及错误重用。[真实 UI 与后台会话](GATE-A7.4.md) |
| 6. 退出是否真正停止工作？ | 短临界区内关闭准入；受理工作持 permit，已开始的清理继续持有资源。重复请求共享清理结果，等待超出 30 秒返回 shutdown_unknown。Unix 探测由私有进程组和管道守卫回收；测试检查子进程消失并证明无关进程仍存活。最终回归还修复 Darwin 正常退出时结果被清理错误覆盖的问题。[退出边界](GATE-A7.5.md) · [正常退出回归](GATE-A7.7.md) |
| 7. 契约、门禁和 CI 如何发现违规？ | TypeScript 类型来自可再生契约，Rust 实际 Serde 样本验证 14 个 DTO/枚举及 2 个模块方法，6 项变异均被拒绝。架构扫描动态取得模块 ID，并用编译、实际注册表和第三模块负例补足源码匹配限制。只读 macOS CI 已通过本地工作流语法和命令验证，托管执行尚待远端提交。[契约与 CI](GATE-A7.6.md) |
| 8. 哪些技术差异是刻意保留的？ | 原版 Electron worker 的跨进程缓存改为当前 Rust 进程内、按规范路径和文件身份核验的有界缓存。原生 TSX 视图可卸载，文档、后台任务及 PTY 的 owner 独立存在。内置专属路由需显式声明参数和返回类型。插件卸载和特权调用仍有单独的授权与代次要求。[迁移规则](../../../.agents/skills/flyenv-migration/SKILL.md) · [Helper 与插件](../HELPER-AND-PLUGINS.md) |
| 9. 已有业务、性能和质量表现如何？ | 真实 Nginx 安装、取消重试、服务、文件和日志通过；双服务同时响应 HTTP/RESP，独立配置、端口、PID 和日志通过；草稿、外观、语言与重启恢复通过。workspace 52 项通过，5 项 opt-in 均另行运行。首窗在互换顺序时差异改变方向，四次额外服务页 footprint 均约 31 MiB。手写 Rust 零 findings，全树 strict 退出 2。[回归矩阵与性能原始数据](REGRESSION-REPORT.md) |
| 10. 下一模块的实际限制是什么？ | 可按永久迁移 Skill 开始一项内置模块。若依赖语言项目生命周期，应先复现该原版项目的启动、独立身份、停止与迟到回包。Windows/Linux 构建、测试、GUI，Windows 进程树、第三方插件停用、Helper 权限、系统级 brew 修改、IME 候选窗、系统剪贴板、高 RSS 档位与完整 Release 页面测量仍有独立验证责任。[接入手册](../ADDING-A-MODULE.md) · [验证与采用条件](REGRESSION-REPORT.md) |

## 提交与交接

| Gate | 本地提交 | Gate | 本地提交 |
|---|---|---|---|
| A7.0 | 402e848 | A7.4 | bf170d3 |
| A7.1 | c058be4 | A7.5 | f18afa9 |
| A7.2 | 9f976f8 | A7.6 | 8440afa |
| A7.3 | b258c0c | A7.7 | 本报告首次提交，执行 git log --diff-filter=A -- docs/architecture/a7/FINAL-REPORT.md 可定位 |

实施分支 gate/a7-legacy-alignment，基线 main 为 6c97109，原版 FlyEnv 保持在 c39c72df。本轮按任务书保留本地分支；GitHub 托管 CI 状态待查。接手开发从[项目手册](../../DEVELOPMENT.md)及[原版证据索引](LEGACY-ALIGNMENT.md)进入。
