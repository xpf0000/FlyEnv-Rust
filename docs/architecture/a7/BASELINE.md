# A7 实施前基线

新版起点为 `6c971095ed50b8ef5f79788bfd0099d3f2278ede`，本地与远程 main 一致。原版为独立 checkout 的 master `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，工作树干净。新版工作树最初有两份未跟踪的用户任务书，实施分支为 `gate/a7-legacy-alignment`。

## 可重复的问题

- 在仓库根运行 `node docs/architecture/a7/evidence/A7.0/baseline.cjs`。脚本从 Git 读取固定 A6 版本的 Bootstrap 和 TerminalSessions，仅替换 NSH signal、时钟与 I/O，并直接运行原函数。注册 64 个带计数器的定义后，未进入其他页面也触发 64 次 initialize；驱动一轮时钟得到 64 次 tick。这组计数指回调，真实网络或进程次数取决于各模块实现。再向同一个 TerminalSessions 登记不同 owner、相同业务 key 的两个已打开会话，31 和 47 中只保留了 47。[实测](evidence/A7.0/baseline.json)
- `python3 docs/architecture/a7/evidence/A7.0/probe.py` 从 Git 编译 A6 的真实 version_output，以临时可执行文件主动握手后等待释放。750 ms 观察点调用方仍被阻塞，释放文件后进程正常返回。源码中 Command::output 无超时，AppContext::request 的读锁跨越该调用。750 ms 是观测点。[实测](evidence/A7.0/probe.json)
- A6 的安装项扫描只能通过 service provider，且每个服务必须实现语法检查。buildNavigation 以 legacy catalogue 覆写已接入模块元数据。A6 协议的 TS 声明接受任意 service 状态字符串；生产门禁的硬编码检查仅枚举 Nginx/Redis。这些限制可以用新模块、非法状态和第三种模块名构造有界反例。
- 运行 `gh run list --repo xpf0000/FlyEnv-Rust --branch main --limit 5 --json headSha,status,conclusion,workflowName` 返回空数组；A6 Git 树中没有 .github/workflows。原版有跨平台构建及签名发布任务，本轮只需要无凭证的验证任务。

## 环境与命令

Apple Silicon、macOS 15.0.1、Rust stable 1.100.1、Native Shell 0.8.1、ohmyrust 0.2.1。命令使用 rustup stable、独立 FLYENV_POC_HOME、同一 checkout 的 target、CARGO_BUILD_JOBS=2、CARGO_PROFILE_DEV_DEBUG=0 与 CARGO_INCREMENTAL=0。SCREENSHOTS 表示每次验证新建的临时目录。每条命令的参数、退出码、秒数和对应日志见[实测清单](evidence/A7.0/commands.tsv)。比较 Release 时保留 A6 的本机 bundle 与[上一轮高低 RSS 档位](../REGRESSION-REPORT.md)。

在原版根运行 `node_modules/.bin/tsx scripts/helper-contract-check.ts` 与 `node_modules/.bin/tsx --test test/plugin-worker-lifecycle.test.ts`，退出码均为 0。后者实际执行 13 个测试，包括代次变化与调用方授权重检。这两项仅执行本地校验和 fixture。[Helper](evidence/A7.0/legacy-helper-contract.log) · [插件 worker](evidence/A7.0/legacy-plugin-lifecycle.log)

首次重建 AppKit 时，单独 target 产生重复依赖缓存，磁盘空间不足导致日志记录器退出，无法据此判断测试结果。用 cargo clean 清理本仓库受 Git 忽略的编译缓存，桌面回归改用 A6 已建好、带 CACHEDIR.TAG 的独立 Cargo 缓存。Release 产物继续保存在 dist/architecture。
