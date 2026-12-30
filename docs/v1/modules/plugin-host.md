# macOS 插件宿主与市场

macOS 正式入口按原版 RunPath 查找插件包、登记、v2 安装身份和专用 worker 数据。仅在当前账户的标准目录下按需请求系统校验，拒绝时保留原件。仅旧 Rust 安装仍留在其用户配置根。双根优先级与测试边界见[原地替换验证](../evidence/macos/plugin-desktop.md)。

[首次模块注册](../evidence/macos/plugin-desktop-late.md)允许等待系统授权。若同时进入插件市场，市场查询仍在原期限结束，桌面只接收当前监听者和最新扫描的结果。

依据 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。已有[本地清单](plugin-catalog.md)只对现有目录做只读检查。下列范围需独立核差与实现验证。此文不授予插件执行权。

| 范围 | 原版调用链及验收 |
| --- | --- |
| 范围 1 | src/render/components/Setup/Plugins/index.vue、controller.ts。按原组件转写官方、已安装、第三方，保留刷新、空白、分项忙状态、失败恢复、描述语言、版本比较、重启提示和第三方确认。验证 macOS 支持宽度内真实原版和 NSH 同状态。 |
| 范围 2 | src/main/plugins/PluginManager.ts 的 listSources 到 listCatalog。官方优先，按源隔离超时与失效，经宿主代理和原版地址校验，过滤平台后按 ID 首条去重，标示 API 兼容和本地启用版本。不修改线上目录。 |
| 范围 3 | readStateFile、refreshLoaded、assertScannedPluginAllowed、computeInstallToken。保留损坏状态保护、历史许可约束、安装身份及清单原始字节、待删除目录清理、同名冲突、启用偏好、当前激活版本、开发来源与正式来源边界。 |
| 范围 4 | installInternal、validateExtractedTree、validatePackageRoot。开始前核对 API、许可和来源，受限下载与哈希比对，检查列表、解包树、包装层、入口、模块、平台和身份。以隔离副本和授权 fixture 验证，拒绝未授权执行。 |
| 范围 5 | setEnabled、update、uninstall、failAfterRuntimeRecovery。每插件串行，替换前等待真实停止，保留同版备份、失败回滚、二次失败和卸载受占用的待清理状态。独立成功不随另一个来源失效而丢弃。 |
| 范围 6 | src/main/core/PluginWorkerRegistry.ts、src/fork/PluginLoader.ts、src/render/core/Plugin.ts 与 PluginStyles.ts。进程所有者绑定插件和安装代次，惰性初始化、并发合并、退出重开、迟到回复、关闭应用时拒绝新请求。Vue/Node 入口按已审查的 NSH/Rust 适配清单处理，不开放宿主内部路由。 |
| 范围 7 | PluginMCPRegistry.ts 与 shared/plugin/PluginMCP。动态目录独立于 HTTP 服务，替换前完成各工具校验，拒绝重名，保留停用历史。调用前和确认后核对启用、安装代次、工具模式和归属，实际发送前再次核对，区分禁用、取消、失败、未知结果。 |
| 范围 8 | PluginMCPAudit.ts、MCPAudit.ts。受限诊断与文件审计分开，屏蔽正文和任意错误，校验允许的元数据。记录失败不改变调用结果。与 MCP16、17 及 AI Memory 的真实工具联合验收。 |

前置回归来源包括 043533fa 下的 scripts/plugin-manager-test.ts、plugin-market-ui-test.ts、plugin-proxy-test.ts、plugin-system-test.ts 和 plugin-runtime-smoke.ts。现存 test/plugin-worker-lifecycle.test.ts、plugin-mcp-registry.test.ts、plugin-mcp-audit.test.ts 对应 ee0910ed、9cd4d920、cb4b6a7a、9082a1d4、21b039f3。保留官方插件各自业务清单和平台结论。未经专门审查不执行外来代码，不使用真实许可、账户或用户插件目录做安装试验。

## 与独立清单合并

[独立前审](../reviews/plugin-host-pre.md) PH01–25 为逐项验收依据。上表只做导航。范围 1 对应 PH12–14，范围 2 对应 PH08，范围 3–5 对应 PH01–07、PH09–11，范围 6 对应 PH15–20，范围 7–8 对应 PH21–25。每项均保留原版历史断言、失败终态和跨进程验证。

- PH02、PH03、PH17 对齐实际执行方法边界。声明可过而派发被拒的 initialize 不能成为外部工具入口，提前在声明校验拒绝并给出原因。
- PH10、PH18 升级遇到 typeFlag 变化以已安装实例身份停旧 owner，并核对新身份冲突。伴随进程仍存活时禁止替换。PH19、PH20 以真实 dataRoot 持有独占锁到进程退出，不能仅看代次和响应。
- PH15–17 必须用真实外部包验收 UI、样式撤销、模块调用、同版本重装、恢复和执行权限。对原版 Vue 和 fork 的直接加载采用原生适配，记录实际支持清单与差异。未完成安全审查的包仅展示诊断。
- PH21–25 权限和代次在捕获、审批后和执行前分别核验。诊断保留最近 200 项且按归属隔离，持久日志只写受限字段。两个通道分别测试。

## 市场与管理进度

### 插件源目录与宿主适配器边界

当前仓库保留两层目录。`plugins/<id>/` 是可打包的插件源目录，包含前端、Rust fork、共享代码、语言包和 `plugin.json`。已完成独立包闭环验证的 Command Shortcuts 位于 `plugins/command-shortcuts/`。llama.cpp 的完整源代码位于 `plugins/llama-cpp/`，其宿主清单仍由现有官方清单承接。

Kafka、NTP Server、FRP 和 OpenSearch 当前由 `src/plugins/<id>/`、`crates/modules/<id>/` 及 `crates/application/src/plugins/<id>.json` 组成静态宿主适配器。`src/plugins/Registry.tsx` 和 Rust 宿主逐项核对安装身份、来源、启用状态与代次，运行时不加载归档中的任意 Vue、Node 或第三方脚本。直接把这些适配器目录移动到 `plugins/` 会绕过现有注册和权限门禁，因此本轮保持目录与职责分离，并把补齐独立源包列为后续插件工作包。

[目录审查记录](../migration/plugin-host/package-layout.json)

[PH01–14 实测](../evidence/macos/plugin-market.md) 与[后审问题](../reviews/plugin-market-post.md)。原版 Setup/Plugins 迁至同名目录。控制器拥有刷新代次和每个插件的忙状态，关闭页面后不再导航。应用根保有安装队列，相同操作共享在途结果。下载、校验和暂存失败不改清单，发布失败回退移动，回退失败保留恢复目录。仅替换有身份凭据的版本。卸载后目录仍含其他文件时，记录目录设备与 inode，只允许在身份相同且目标空缺时新增版本。

尚无运行时的条目明确显示启用偏好与无法执行。PH15–20 接入前不得在运行时注册未验证的插件。后续按 PH21–25 验证动态工具并与 [AI Memory](ai-memory.md) 联测。

### PH19–20 专属进程接入约定

固定原版 PluginWorkerRegistry、PluginWorkerRuntime、DataRootLease、ForkItem 与 test/plugin-worker-lifecycle.test.ts。macOS 的 fs-native-extensions/src/apple.c 使用 flock。宿主只向受审的内置 Rust 适配器发送结构化请求，不装载包里的 JS。模块与安装代次决定进场资格，真实数据根决定唯一进程所有者。先建门禁再等待关闭，页面卸载不关闭进程。初始化超时、停机失败与已派发结果未知分开处理，确认实际退出前不交接目录。失败回滚只允许原代次重新惰性启动。AI Memory 正常操作按范围排序，维护先排空，关闭后拒绝新工作。用临时数据根、进程竞争、异常退出、旧捕获、拒绝未初始化、输入异常及原版锁互操作测试。

### PH21–25 原生插件接入

[回环实测](../evidence/macos/ai-memory.md)和[后审](../reviews/plugin-mcp-post.md)。目录归应用实例所有，UI 与 HTTP 从同一已验证安装读取原生适配器声明。按需启动 worker，审批前捕获代次，审批后和排队前重验，不向 MCP 暴露桌面方法。旧安装的确认不能替新安装保存授权。插件工具记忆会话诊断上限 200 行，文件审计只保留受限投影。当前真实包与动态工具仅覆盖固定 AI Memory。任意远端 Vue 和 fork 不会被执行。
