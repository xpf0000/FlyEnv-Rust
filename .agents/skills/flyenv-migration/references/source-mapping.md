# 从用户动作追到系统效果

路径相对于原版 FlyEnv 的实际 checkout。文件移动后用符号和 git log --follow 定位，引用时固定当次调查的 SHA。

| 问题 | 追踪起点与终点 |
|---|---|
| 导航与安装行 | render/core/AppModules、各模块 Module.ts、ModuleVisibility → Module.fetchInstalled → fork/module/Version → 软件模块 allInstalledVersions → 选择、行操作与侧栏更新。对照标准服务、语言项目和 MkCert/Git。以上各目录位于 src/。 |
| 二进制版本下载与安装 | 从原版版本列表中实际安装按钮追到模块方法、共享下载器、解包、发布目录与刷新。分开追踪版本查询和点击安装，查缓存命中与未命中、平台分支、后台任务和失败传播。记录实际符号与固定提交。 |
| Rust 反查 | 从目标正式入口经桥接、provider、公共客户端和默认配置到真正的网络、磁盘与子进程操作。逐个反查触发条件、调用次数、失败是否阻断和原版依据。区分应用发起的逻辑请求与传输层重定向。 |
| 初始化与缓存 | src/main/core/lazy/LazyRuntime、ForkManager、ForkIdleLifecycle → src/fork/BaseManager → util/Version、BinVersionCache → main/core/BinVersionCacheStore、Persistence。分别查并发 miss、指纹、失败重试与退出刷新。 |
| 终端与退出 | src/render/util/XTerm、ForkTerminalRequest、VersionManager/brew → src/main/core/NodePTY、HomebrewOperationCoordinator。沿 ServiceLifecycle、Launcher、ForkManager、ServiceProcess 到实际被停止的 worker、进程及晚到结果。 |
| 专属操作、契约、插件 | src/fork/BaseManager → 对应模块导出的方法和参数，结合 PHP 扩展等消费者。比较 src/helper-go/contract、scripts/helper-contract-check.ts、src/main/core/PluginWorkerRegistry、test/plugin-worker-lifecycle.test.ts 的权限和代次。 |

原版模块约束在 .codex/skills/flyenv-module-boundaries，失败规则在 docs/skills/flyenv-failure-boundaries。查 scripts/ 与 package.json 中各项专项脚本，必要时 git log --all --diff-filter=D -- 寻找已移除的测试。

沿上表反查 Rust 正式入口继承的默认副作用，按[双向行为门禁](../../../../docs/v1/migration/README.md#双向行为门禁)区分原版源码、起点存量和明确授权。
