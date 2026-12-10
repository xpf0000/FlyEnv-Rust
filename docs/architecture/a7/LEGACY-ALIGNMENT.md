# 原版调查与迁移决策

原版与新版 SHA、可运行的失败场景以及原始输入见[基线](BASELINE.md)。下列调查在实施前形成；每个 Gate 报告补充采用的实现、断言和未决项。原版路径均相对于独立的 FlyEnv checkout。

| 问题 | 原版调用链、历史及测试 | 初步决策及须保留的行为 |
|---|---|---|
| 安装项发现、服务控制、配置检查 | [模块与契约](evidence/A7.0/capabilities.md) | ADAPT。版本探测独立于 daemon，语言项目的 isService 语义保留；操作可用性来自实际 provider。 |
| 专属方法与元数据 | [模块与契约](evidence/A7.0/capabilities.md) | ADAPT。业务方法与元数据由模块拥有，受信任桥只分发已声明的操作。 |
| 初始化、版本缓存、状态观察 | [启动与扫描](evidence/A7.0/scheduling.md) | ADAPT。保留并发去重、可重试失效、隐藏后仍运行的资源和按需加载；沿用 Rust registry 的惰性工厂。 |
| 同名会话与包操作 | [会话与退出](evidence/A7.0/lifecycle.md) | ADAPT。恢复由持有的会话身份决定，包操作具有独立的一次执行身份、真实退出码与刷新结果。 |
| 退出准入与进程回收 | [会话与退出](evidence/A7.0/lifecycle.md) | ADAPT。先关闭准入，再排空或报告未知；超时撤销后必须处理真实工作，所有权独立于视图。 |
| 错误、共享协议、插件与 CI | [模块与契约](evidence/A7.0/capabilities.md) | ADAPT 契约验证；DEFERRED 第三方插件、Helper 和签名发布。现有内置可信边界保持封闭。 |

## 实施结果

以下路径相对于仓库根。每个阶段报告链接到实际命令、退出码及断言。后续开发可据此找到原版证据和新版改动。

| 决策 | 新版实现与回归 | 实测结果 |
|---|---|---|
| ADAPT 安装项及按项目操作；REDESIGN 受信任模块的专属路由 | crates/module-api、crates/application/src/routes.rs、src/modules/Nginx/Api.ts；测试覆盖 scan-only、无服务工具和两个不同项目的状态 | [A7.2](GATE-A7.2.md) 的原生 manifest 和只读扩展通过；实际语言项目启动留给对应模块。 |
| ADAPT 原版按需加载、成功缓存与后台跟踪；ALREADY-FIXED Rust registry 的惰性工厂 | src/app/Bootstrap.ts、src/core/Module/LazyService.ts、crates/platform/src/scan.rs；64 个定义、切页、文件替换、并发探测和过期回调 | [A7.3](GATE-A7.3.md) 首次只有 1 个活动模块，最后一个活动任务退出后定时器归零。 |
| ADAPT NodePTY 与 Homebrew 执行身份 | src/components/Terminal、各模块的 Terminal provider、tests/architecture/redis；相同 key 的两条模块 PTY 与全局 Shell | [A7.4](GATE-A7.4.md) 与[最终回归](REGRESSION-REPORT.md)收到各自退出码，另一模块继续执行。 |
| ADAPT 准入及未知结果；REDESIGN Unix 本地命令回收 | crates/application/src/admission.rs、crates/platform/src/command.rs 及 command_tests.rs；正常退出、超时、宿主死亡、无关 PID 存活 | [A7.5](GATE-A7.5.md) 及 [A7.7 的正常退出修复](GATE-A7.7.md)通过。Windows 进程树与脱离本进程组的后代仍有边界。 |
| REUSE Helper 的机器契约检查思路；ADAPT Serde 样本、模块发现与只读 CI | contracts/bridge.json、src/modules/Nginx/contract.json、scripts/check-wire.py、scripts/check-architecture.py、.github/workflows/architecture.yml | [A7.6](GATE-A7.6.md) 的第三模块和协议漂移负例均按预期拒绝。 |
| DEFERRED 第三方插件卸载、Helper 权限和系统级包变更 | [Helper 与插件边界](../HELPER-AND-PLUGINS.md) | 当前内置注册入口的验证范围不涵盖第三方代码执行。 |
