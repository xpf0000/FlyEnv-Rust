# 插件清单与宿主准入前审

审查人 visual。对照固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 `src/main/plugins/PluginManager.ts`、`src/fork/PluginLoader.ts`、`src/main/core/PluginWorkerRegistry.ts` 和 `src/shared/plugin/PluginManifest.ts`。原版 `9cd4d920` 把 worker 的所有权保持到真实退出；`9082a1d4` 补失败恢复与代次隔离。

- **可实施的首段**。从应用私有、已授予的插件目录读取清单，输出已发现、启用偏好、兼容资格和逐项诊断。枚举/刷新不加载 renderer、fork 入口或插件声明的工具。对平台、架构、应用及 API 版本、保留模块名和重复 ID/模块/工具分别裁定。损坏清单单项报告；状态文件不能读取则保留此前状态并禁止覆盖。启停偏好存储失败要可重试，重开可查。该段可在私有架设的清单目录、零子进程下验收。
- **安装与运行依赖**。原 Manager 串行处理购买授权、来源与更新，保留备份并恢复失败的状态；`getRendererPlugins` 会读取启用插件的 JS 与 CSS。原 Loader 以 entry、version 与 mtime 复用 promise 并区分是否是专属 worker。新版应按签名与能力授予发布可执行代次，单纯发现清单不能注册或调用代码。原 Node 或 Vue 插件未移植；外部包、下载与系统权限需要独立交付。[现有签名包实证](../../PLUGIN-FEASIBILITY.md)
- **在后续启用执行前**。并发打开合并，canonical 数据根只能有一个 owner；installGeneration 和 workerGeneration 都必须匹配，发往 worker 前重查授权。disable、update、卸载和关停要在进程实际退出之前保留归属；超时/未知结果不得启动替代进程。状态持久化失败可延迟重开此前运行环境，同时保留主操作原错误。普通 built-in 模块的受信 request 不适合作为插件桥。[既有内置与插件边界](../../architecture/HELPER-AND-PLUGINS.md)

本机 macOS arm64 使用 pin 的既有依赖执行 `./node_modules/.bin/tsx --test test/plugin-worker-lifecycle.test.ts`。13 项通过。夹具使用临时目录、假 worker 和受控实际退出事件，覆盖并发、关停时未完成的目录解析、旧代回执、未授权调度和恢复。未下载、安装、启动任何外部插件。
