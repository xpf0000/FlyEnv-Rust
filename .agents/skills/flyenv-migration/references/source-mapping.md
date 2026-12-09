# 从用户动作追到系统效果

路径相对于原版 FlyEnv 的实际 checkout。文件移动后用符号和 git log --follow 定位，引用时固定当次调查的 SHA。

| 问题 | 追踪起点与终点 |
|---|---|
| 导航与安装行 | render/core/AppModules、各模块 Module.ts、ModuleVisibility → Module.fetchInstalled → fork/module/Version → 软件模块 allInstalledVersions → 选择、行操作与侧栏更新。对照标准服务、语言项目和 MkCert/Git。以上各目录位于 src/。 |
| 初始化与缓存 | src/main/core/lazy/LazyRuntime、ForkManager、ForkIdleLifecycle → src/fork/BaseManager → util/Version、BinVersionCache → main/core/BinVersionCacheStore、Persistence。分别查并发 miss、指纹、失败重试与退出刷新。 |
| 终端与退出 | src/render/util/XTerm、ForkTerminalRequest、VersionManager/brew → src/main/core/NodePTY、HomebrewOperationCoordinator。沿 ServiceLifecycle、Launcher、ForkManager、ServiceProcess 到实际被停止的 worker、进程及晚到结果。 |
| 专属操作、契约、插件 | src/fork/BaseManager → 对应模块导出的方法和参数，结合 PHP 扩展等消费者。比较 src/helper-go/contract、scripts/helper-contract-check.ts、src/main/core/PluginWorkerRegistry、test/plugin-worker-lifecycle.test.ts 的权限和代次。 |

原版模块约束在 .codex/skills/flyenv-module-boundaries，失败规则在 docs/skills/flyenv-failure-boundaries。查 scripts/ 与 package.json 中各项专项脚本，必要时 git log --all --diff-filter=D -- 寻找已移除的测试。
