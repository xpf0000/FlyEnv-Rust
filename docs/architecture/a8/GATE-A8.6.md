# Gate A8.6 版本发现缓存对齐

**专项通过（macOS arm64，产品 Nginx 与 opt-in Redis）。** 本轮沿用 A8.5 的全部扫描来源。比较起点为 `2b5796d`，原版 FlyEnv 为 `c39c72df`。原版启动检测、环境同步、批次目录缓存和遍历去重均已追溯至源码与历史回归。[环境调用链与原版回归](A8.6-ENV.md) · [目录调用链与原版回归](A8.6-DIRS.md)

| 验收问题 | 实现和实际证据 |
|---|---|
| 谁执行包管理器环境命令 | AppContext 启动时异步预热。Nginx、Redis 的注册工厂持有同一环境对象。真实 Homebrew 在预热完成前执行 1 条 shellenv，之后两次 Nginx 和两次 Redis 完整扫描合计 0 条环境查询。10、30、70 个模拟消费者各组均为 1 条，后续三轮普通刷新额外 0 条。[管理器实际调用计数](evidence/A8.6/environment-tests.log) · [真实软件分阶段命令](evidence/A8.6/after-ready.jsonl) |
| 环境变化或失败后如何恢复 | 沿用多前缀、多管理器及备用根，区分已确认缺失、部分管理器失败和应用关闭。PATH 或管理器文件变化时提高环境修订，主动重探共用检测任务。实测在已知路径创建、删除 Cellar 或更换其链接目标的四次变化也没有额外管理器命令。一个查询离开不会取消别的消费者；正常关闭先回收模块和终端，再关闭环境检测。A8.5 以同一测试入口启动后没有环境探测，新版的双模块查询、主动重探和同路径替换均验证通过。[基线](evidence/A8.6/startup-before.log) · [新版](evidence/A8.6/cargo-test---locked--p-flyenv-application---test-discovery_environment------nocapture.log) |
| 目录共享和去重是否实际生效 | 每个真实查询新建一个 DirectoryBatch，批量请求中的各模块共用。八个并发读者实际枚举 1 次、命中 7 次。真实双模块每批从 A8.5 的 117 次 read_dir 降至 54 次，另有 15 次目录缓存命中（21.7%）和 11 次已覆盖入口跳过。变化、取消、不同深度及信任边界均有单独断言。[测试](evidence/A8.6/directories.log) · [产品批量记录](evidence/A8.6/batch.jsonl) |
| 安装与卸载后能否通过 load 发现新状态 | 复用原有真实发行包下载、校验、启停和卸载测试。在安装前、发布后和卸载后均通过真实 application.installed 的 load 路由读取，受管行数依次为 0、1、0。发行包自身 revision 使 L1 失效，目录批次随查询新建。[真实包回归](evidence/A8.6/cargo-test--p-flyenv-application---locked---test-workflow------include-ignored---nocapture---test-th-run2.log) |
| 超过 256 项时的跨进程命中率 | 同一批 300 个不同候选，A8.5 同序重启命中 0/300，逆序 256/300。按用户决定取消固定条数及整文件字节上限，保留 schema 1。新版两种次序均为 300/300，旧格式的 2 MiB 以上有效快照也通过恢复、保存与重启。键、文件指纹、解析器校验、并发合并和原子写继续适用。[旧上限](evidence/A8.6/capacity-baseline.log) · [新版独立 PID 与命令](evidence/A8.6/capacity.log) |

A8.5 与最终 A8.6 正常启动后，依次取得两模块列表的五轮中位数分别为冷启动 262.4 → 196.4 ms，同根重启 185.6 → 146.5 ms。用于测量的源码快照为 `fe82eb4`，对比本阶段提交中各 crate，差异仅为独立队列测试。两版实机结果的二进制路径、版本、来源、PATH、别名和安装目录一致。[性能报告](A8.6-PERFORMANCE.md)分别列出正常启动、等待环境就绪后的顺序扫描、同批并行扫描，以及每次实际命令和返回的版本行。[查询契约](VERSION-DISCOVERY-CONTRACT.md)说明何时可以复用每一级结果。持久化文件大小取决于曾探测过的不同路径与规则，更新同一键会替换旧值。

发行版交替启动 20 次，每版各取五轮冷启动和同根重启。首个可选 Nginx 版本行的中位时间从 301.3 / 276.1 ms 变为 310.7 / 284.8 ms。这组样本中，完整扫描耗时下降，界面首行出现时间略有增加。辅助功能树的轮询间隔为 10 ms。[每次启动的 PID、首窗和首行耗时](evidence/A8.6/windows.csv)

## 工程及真实工作流

Cargo 锁定工作区、Clippy、格式、架构与 wire、协议与架构负例以及 64 模块调度均已运行。AppKit 工作流使用临时数据根，核对 Nginx 真实包下载、配置、HTTP、日志、选择与备注，Redis 运行中配置、RESP、双服务隔离与同键 PTY。服务命令、Supervisor、OwnedProcess、OwnedService、私有控制管道及 Helper 均沿用现有实现。[全部命令、退出码与日志](evidence/A8.6/commands.tsv)

验证期间，旧版测量归档与工作区共用 Cargo target，造成三个检查在编译时拿到旧 shared crate。基准构建现按提交使用独立子目录，工作区从本轮源码重新构建后，架构、wire、真实 Nginx 下载回归均通过。一次未使用本机代理的 cargo deny 拉取 RustSec 数据库超时，已保留该次日志并按项目网络配置复跑。双管理器测试的 1.2 秒人工期限在并行构建下不足，改用生产 8 秒预算重跑，仍要求慢命令回收且健康来源可用。ohmyrust 的手写代码诊断已处理；strict 退出 2，剩下 42 条均为 NSH 生成 runner 的既有警告，fmt、Clippy、test、deny、machete 子门通过。[strict 分项结果](evidence/A8.6/ohmyrust-gate---cwd-.---strict---json-run4.log)

Windows 和 Linux 未做对应系统实测，NanoBrew 多位置与失败恢复采用真实执行的受控命令。此次没有安装或移除系统级包管理器。

在并行编译和测试时，A8.4 的队列期限测试两次在临时脚本写出后代 PID 前到达 1.2 秒期限。将测试文件准备移到计时前，使用系统 shell 执行同一脚本；3 秒测试预算包含 1.2 秒排队，必须在 4 秒内完成且后代 PID 消失。若排队后重置 3 秒预算，最早需要 4.2 秒；重置为候选默认 5 秒则更迟。生产扫描的 30 秒总预算保持原值，环境位置复核也计入旧单模块入口与直接模块调用的预算。[实际超时和后代回收](evidence/A8.6/cargo-test--p-flyenv-platform---locked-scan-budget_tests------nocapture.log)
