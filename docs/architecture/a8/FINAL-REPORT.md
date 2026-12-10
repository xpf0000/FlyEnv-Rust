# Gate A8 版本查询专项验收

**CONDITIONAL PASS。** macOS arm64 的 Nginx 与 opt-in Redis 版本查询通过专项验收，可以进入下一项业务模块迁移。实施起点为 b1120ad，原版只读基准为 c39c72df。工作区原有三份未跟踪任务书由用户保留。阶段提交在 gate/a8-version-parity 本地分支。

| Gate | 结果与证据 | 提交 |
|---|---|---|
| A8.0 | 追踪 UI、启动、托盘、MCP 到列表 owner、模块 provider、Worker 探测和落盘。重启 A7 后两个版本命令均重跑。[原版调查](LEGACY-ALIGNMENT.md) · [基线](BASELINE.md) | 066449c |
| A8.1 | 共用有界深度的候选发现，两个模块分别解析 -v；处理包根、PATH 顺序、规范路径、重复、别名和数字排序。[发现证据](GATE-A8.1.md) | 8146f03 |
| A8.2 | 注册条目持有列表，支持单查/批查、只读、缺失加载及强制刷新。并发请求合并，丢弃旧代发布，失败保留旧行并标记状态。静态包提交/删除推进修订，目录和 Shell 变化触发失效或刷新。[查询契约](VERSION-DISCOVERY-CONTRACT.md) | e266cb3 |
| A8.3 | 应用数据根持有按规范路径、文件身份、大小、mtime 和解析规则区分的 L2。两次指纹核验、逐规则值校验、排他租约、原子替换、2 秒合并写、revision 和退出 flush 均接入产品。[跨进程证据](GATE-A8.3.md) | 6720b93 |
| A8.4 | 两个扫描许可和单次/批次的 30 秒预算涵盖 L1 等待、枚举和实际命令。两模块共享超时测试回收了两个后代进程。标准 Homebrew 一次取回两个根。[调度证据](GATE-A8.4.md) | 7a4ec0e |
| A8.5 | 最终性能、实机工作流、门禁和平台限制。[回归报告](REGRESSION-REPORT.md) · [性能报告](PERFORMANCE-REPORT.md) | 本文件首次提交 |

**缓存的实际效果。** 比较采用同机、同构建模式、同软件集合和交替顺序。五轮中，Nginx 1.27.5 与 Redis 8.6.0 首次每轮各执行一次版本命令，同数据根独立重启后两项均可见、实际版本命令为零。替换同大小且保留 mtime 的 Redis 后仅重新探测 Redis。换解析规则、坏值、损坏文件、未知 schema、独立数据根、写入失败、异常退出和正常关闭的结果见[失效及恢复记录](evidence/A8.5/invalidations.jsonl)。

**实际耗时。** 最终暖启动从创建进程到取得首份 Nginx 列表的中位数为 102.5 ms，A7 为 104.4 ms。真实 Release 窗口中首条可选择行冷/暖启动为 305.0/284.6 ms，A7 为 297.8/286.7 ms。强制扫描现在为 Redis 遍历完整来源；暖启动依次取得两份列表用时 191.0 ms，A7 为 125.7 ms。采样时未清操作系统页缓存，原始数据保留首轮异常值。缓存命令数下降不能外推到任意模块的总启动耗时。[同机样本、命中率、CPU/RSS](PERFORMANCE-REPORT.md)

为单独量出缓存效果，另在同一提交、同一已初始化数据根中交替进行十组测试，只改变启动前是否有有效的持久化探测结果。两份列表可用的中位数从 181.7 降至 134.6 ms，每组都返回相同安装行，十轮实际版本命令从 20 次降到 0 次。[原始对照](evidence/A8.5/cache-control.jsonl)

**服务边界。** OwnedProcess、OwnedService、Supervisor、私有控制管道以及 Nginx daemon off 的启动参数、停止策略和所有权保持 A7 行为。process.rs 提取了版本输出文本拼接，command.rs 为扫描增加检查回调；通用命令仍使用原有准入检查。两个模块选中待操作的程序时重新检查真实版本，防止持久化显示结果成为操作授权。Nginx 包发布或移除后推进列表修订，正常退出在服务和终端清理之后尝试 flush。进程模型、Stopping 观察、特权 Helper 和跨平台服务管理留给独立任务。

**覆盖边界。** 原版 53800878 缓存回归及两个现行升级刷新用例实际运行通过。最后保留旧缓存套件的版本在源码结构正则处失败，原始输出和断言边界已记录。Node、Java、PHP、Python、Go 等软件专属规则由各自模块移植；MacPorts 实装样本及 Windows/Linux 原生验证仍待补齐。[行为与验证矩阵](VERSION-DISCOVERY-PARITY.md)

**工程门禁与剩余工作。** 本地 Cargo fmt、locked check、Clippy、workspace test、nsh check、架构与 wire 负例、TS 调度、AppKit 与两模块实机工作流均通过。Nginx 选中程序、安装来源及备注在原生重启或刷新中得到验证。ohmyrust strict 仍退出 2，42 条警告全部位于 NSH 生成的 runner，与 A7 一致；其余子门通过。远端 CI 未触发。发现范围按原版 FlyEnv 保留，包括 Redis 新增来源及其耗时。实测范围外的系统和模块仍要各自验收。[回归报告与逐项退出码](REGRESSION-REPORT.md)
