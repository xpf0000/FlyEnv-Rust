# 快捷命令

原版参考为 FlyEnv c39c72d 下的同名目录。原版历史入口为 b4e114ba。

- `plugin.json` 指向原生插件源码入口。`official.json` 保留正式宿主核对原版 0.1.3 包时使用的完整清单。
- `render/` 保存页面、表单、控制器和调用接口，`lang/` 保存词典，`shared.ts` 描述目录数据。公共主题、控件、图标和响应式工具仍由项目提供。
- `fork/mod.rs` 共享读写、校验、路径和终端业务，`fork/tests.rs` 是其回归测试。正式应用的 `crates/application/src/plugins/shortcuts.rs` 负责官方身份、运行许可和更新期间的锁。
- 正式应用仍由 `src/plugins/Registry.tsx` 引入页面，使用 `render/host.ts`。独立实验从 `render/Module.tsx` 加载，在临时副本中选用 `render/standalone.ts` 和 `transport.ts`，经标准输入输出调用 `fork/main.rs`。独立进程只允许目录读写与路径验证，无法打开 Finder 或 Terminal，实验窗口不提供系统选目录能力。

在仓库根运行 `python3 -B tests/probes/plugin-loading/run.py command-shortcuts`。构建工具会在临时工作区装配项目公共依赖、编译两版并执行安装测试。详见[实测记录](../../docs/v1/evidence/macos/command-shortcuts.md#独立插件包)。

运行 `python3 -B tests/parity/command-shortcuts-window/replay.py` 复跑原版控制器用例和 `tests/manager.test.ts.in` 的适配层回归。后端使用 `cargo test -p flyenv-application --lib shortcuts`。
