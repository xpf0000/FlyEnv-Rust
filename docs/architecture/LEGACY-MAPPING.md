# 原版 FlyEnv 的业务链路与迁移边界

Gate A0 对照原版 `../FlyEnv` 的 `master`，提交为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，检查时工作树干净。目标 PoC 的比较基线为 `679d43e76334b5a41e18682ae73b8e6fc83e3aa7`。下文未特别标注的代码路径均相对于原版。此页记录本地源码追踪结果。设备实测结论沿用目标仓库单独保存的证据。[固定版本原版源码](https://github.com/xpf0000/FlyEnv/tree/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c) · [PoC 功能映射](../FEATURE-MAPPING.md) · [平台实测范围](../PLATFORM-COMPATIBILITY.md)

## 模块发现与界面组装

| 原版代码与符号 | 观察到的行为 | 本轮承接位置与边界 |
| --- | --- | --- |
| `src/render/core/type.ts::AppModuleItem`、`components/Nginx/Module.ts`（位于 `src/render/`） | Nginx 的 `typeFlag=nginx`、`moduleType=webServer`、`asideIndex=2`、`isService/isTray`、图标、异步页面及专属侧栏在一个定义中。 | 前端模块定义保留稳定 ID、顺序、平台与能力。导航占位项只声明可呈现的数据，已接入的功能才注册后台能力。 |
| `src/render/core/AppModules.ts::AppModules/syncRendererPluginModules`、`src/render/router/{index,route-component}.ts` | Vite 搜集内置 `Module.ts`，列表按侧栏顺序排序。插件同步合并并发请求，内置 ID 优先；移除插件撤销路由与旧模块记录，正在访问时回首页。 | NSH 只需一个可测试的组装入口。侧栏、路由与页内容消费同一清单，用模块 ID 定位。动态加载是原版能力与未来契约。 |
| `src/render/core/Module.ts::AppModuleSetup`、`src/render/core/ASide.ts::AsideSetup`、`src/render/components/Aside/ServiceSwitch.vue` | Tab 按模块保存，Nginx 无当前版本时跳至版本管理。侧栏按配置中 path/version 找到已安装对象，从版本加载、忙碌、已选择和运行状态计算显示与操作，分组启动传递是否交互。 | 公共页面布局和侧栏开关使用模块声明、域状态及服务操作；保持 PoC 已公开的 Tab、路由和控件 testID。 |
| `src/render/components/Nginx/{Index,aside,Config,Logs}.vue` | 五页依次为服务、版本管理、配置、错误日志、访问日志。服务/版本委托给公共组件，配置项解析、平台相关的路径与两种日志由 Nginx 提供。 | Nginx 页负责说明自己的能力、配置字段和日志种类。列表、版本管理、编辑器和日志视图适合被其他模块直接复用。 |

### 服务与非服务对照

- **Redis** 注册为 `cacheAndQueue/redis`，顺序 11，使用同一 `ServiceManager`、`VersionManager`、`ServiceSwitch`、`Conf` 和 `Log`。其 `Config.vue/Logs.vue` 按 Redis 主版本选文件。后台 `src/fork/module/Redis/index.ts::_initConf/_startServer/allInstalledVersions` 处理 redis-server、版本配置、数据目录与 daemon 行为；`companionStopArgs` 及模块的停止路径负责 Redis Commander。Redis 页上的控制面板与 Node 前置检查属于模块扩展。本轮第二切片只继承任务约定的最小能力，完整控制面板和伴随进程没有因登记 Redis 而迁移。[Redis 页面](https://github.com/xpf0000/FlyEnv/tree/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Redis)
- **NodeJS** 注册类型为 `language/node`，顺序 17。`Nodejs/Module.ts` 明确设置 `isService=true`、`isTray=true`、`isOnlyRunOne=false`。`Index.vue` 包含项目、已装版本、版本来源、配置与创建项目，`aside.vue` 使用 `LanguageProjectASide`，`List.vue` 按条件显示 fnm、nvm 或默认提供者。语言分类、项目启停和常驻守护进程是不同能力，不能从分类推导后台生命周期。[NodeJS 页面](https://github.com/xpf0000/FlyEnv/tree/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs)
- **Git** 是明确的非服务对照。`Git/Module.ts` 设置 `isService=false`、`isTray=false`，`Git/Index.vue` 仍使用 `AppModuleSetup('git')`，挂载 `General.vue`。只提供导航、页面或版本工具的模块可省略启停、PID、日志及对应按钮。[Git 页面](https://github.com/xpf0000/FlyEnv/tree/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Git)

## 六条业务链路

### 1. 服务启停、切换与退出

1. `components/ServiceManager/index.vue`、`setup.ts` 展示版本并调用版本项动作。另一入口 `Nginx/aside.vue → ServiceSwitch → ASide.ts::switchChange/groupDo → BrewStore.module(flag).start/stop` 到达同一生命周期。
2. `src/render/core/Module/ModuleInstalledItem.ts::start/stop/restart` 管理本实例在途请求。`Module.ts::startSingleFlight/onItemStart` 对独占服务串行接纳版本切换，旧版本必要停止成功后选择目标。多实例服务保留各实例的在途请求。超时使原请求失效，过期回调不能覆盖新启动；重启在停止失败时结束。模块提供 `startExtParam/stopExtParam`。
3. `forkTerminalRequest` 根据交互意图选普通或后台 fork 通道。`main/core/{IPCHandler,ForkManager,ServiceLifecycle}.ts` 接纳生命周期请求并协调关门、超时、排队和取消。`fork/BaseManager.ts::exec` 按模块和动作懒加载，`fork/module/Base/index.ts::startService` 调用模块的 `_startServer`。Nginx 私有配置与启动参数交给 `Nginx/index.ts::#spawnAndVerify`，共用 `fork/util/ServiceStart.ts::serviceStartSpawn`。Nginx 的轮询在可用进程表上核对 bin 归属；连续取不到进程表时原版沿用 spawn 存活窗口结果，迁移不能据此放宽 PoC 的进程身份要求。
4. Fork 的进度经 `ForkPromise.on` 转发。成功终态携带 `APP-Service-Start-PID`；`ForkManager` 登记 PID，`ServiceProcess.ts::addPid/getStatus` 维护带 revision 的快照。已安装项需收到成功终态和有效正 PID 才标为运行。停止按已登记快照、身份和退出结果收尾，失败保留可继续核实的运行状态。`shared/Process.ts`、`ServiceProcessIdentity.ts::verifyServiceProcessIdentity`、`ServiceStop.ts::waitForServiceProcessExit/cleanupStoppedServicePidFiles` 分别承担候选查找、身份与退出边界。
5. `main/Application.ts` 退出时关闭新生命周期入口、等待已接纳请求，再由 `main/core/ServerManager.ts::stopServer` 转入 `ServiceProcess.stop`，另行处理 hosts 等原版副作用。目标组合根统一释放本应用拥有的资源。进程身份、隔离端口、退出清理延续 `crates/nginx/src/service.rs` 的基线，原版系统 hosts 操作在本轮范围之外。[PoC 服务验证](../GATE-2.md)

### 2. 静态版本查询、下载、解包与安装

1. `VersionManager/static/setup.ts` 调用模块获取版本，`Nginx/index.ts::fetchAllOnlineVersion` 基于平台把线上版本映射为 URL、缓存文件、安装目录和目标 bin。该模块的 `allInstalledVersions` 搜索本地和配置路径，去重后交给 `TaskQueue.run(versionBinVersion,…)` 探测并排序。`fork/module/Version/index.ts::allInstalledVersions` 汇总多个模块。登记源与已安装事实来自不同查询。
2. `src/render/core/Module/ModuleStaticItem.ts::runCommand` 判断已安装或正在下载状态，保存请求快照到 IPC，登记 `Module.staticDowing`。后台 `Base.installSoft` 尝试缓存，必要时使用代理流式下载并发进度，调用 `_installSoftHandle` 解包。Nginx 在 Unix 展平一层打包目录。UI 收到 `code=200` 合并进度，终态才解绑监听、从活动列表移除。
3. 原版存在历史差异：`Base.installSoft` 可在缺少目标 bin 时 `resolve(false)`，而旧 UI 的 `code=0` 分支直接设置 `installed=true`。迁移应由下载/安装执行器确认产物后发布状态，通过重新扫描暴露安装版本。保留当前 Rust 对受控目录、归档条目、大小、校验、取消与暂存发布的检查。原版的 `row.appDir` 或流结束事件不构成写路径授权及安装成功依据。
4. 原版已安装行可进入删除流程。`ServiceManager/VersionDeleteController.ts`、`VersionDeleteOperation.ts` 保存目标并复核、需要时先停服务，`main/core/ManagedVersionDirectory.ts::inspectManagedVersionDirectory/removeManagedVersionDirectory` 限制可删除位置；后续刷新汇总独立结果。目标端沿用自身的卸载确认和受管目录限制。[PoC 版本工作流](../GATE-3.md) · [原版删除回归](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/scripts/version-delete-test.ts)

### 3. Homebrew 安装、卸载与任务终态

`VersionManager/brew/index.vue/setup.ts → ModuleHomebrewItem.runCommand → Controller.ts::homebrewUpgrade → UpgradeController.ts::package → packageOperation`。包操作控制器保存 formula、模块及当前操作，拒绝冲突的在途变更，接收终端 ID 与进度。Main 的 `ForkManager` 接 `HomebrewOperationCoordinator.mutate`，通过实际 `NodePTY.execAndWait` 获取退出结果。Fork 的 `Brew/index.ts::getUpgradeCatalog/inspectUpgrade/packageSnapshot` 提供清单和 formula 状态。控制器完成操作后刷新已安装列表和 Brew 信息，刷新或后处理失败单独呈现，结果未知阻止盲目重试。原版另有升级预览、按快照停止受影响服务、保留旧版本/cleanup，相关入口是 `prepareUpgrade/beginUpgrade/execute`。安装、升级与清理各有自己的接纳条件。

PoC 承接安装与卸载前确认、真实 PTY、退出码、跨页恢复和完成刷新；只读 `brew --version` 有设备证据。升级器、自动停其他服务、清理历史版本及整套 MacPorts/SDKMAN 业务都没有加入本轮验收。模型仍要区分来源：`ModuleHomebrewItem` 通过控制器执行，`ModuleMacportsItem` 有自己的命令和终端执行，`ModuleSdkmanItem` 在所查文件中仅承载 vendor、identifier 等数据。[原版包任务回归](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/scripts/homebrew-upgrade-controller-test.ts) · [PoC 终端证据](../TERMINAL-FEASIBILITY.md)

### 4. 配置保存

`Nginx/Config.vue` 决定配置和默认文件，Windows 为 `conf/nginx.conf`，Unix 为 `common/conf/nginx.conf`；字段解析与回写格式归 Nginx。`Conf/{index,conf,tool}.vue` 复用编辑器、表单、恢复默认、保存入口。`Conf/setup.ts::ConfSetup/saveConfig` 比较编辑文本，实际写入成功才更新原文和脏状态，随后按模块运行状态调度延迟重启。原版的默认文件与写入后的服务重启均有单独条件。

Rust PoC `src/Files.tsx::saveFile` 把 text 和读取时的 revision 交给 `nginx.configSave`；后端文件层处理冲突、编码和路径归属，独立按钮运行配置检查。公共编辑器负责编辑会话，文件策略归模块。不能把原版保存后重启变成 PoC 保存的隐含副作用。[配置与日志验收](../GATE-4.md)

### 5. 错误及访问日志

`Nginx/Logs.vue` 选取 error/access 及平台目录，`Log/index.vue → Log/setup.ts::LogSetup`。原版先读文件，建立 `FileWatcher`，变动时重读以更新只读 Monaco，页面卸载关闭 watcher 和 editor。`logDo` 提供定位、刷新、清空；读失败有工具通道回退，清空也有平台分支。目标继续采用 `nginx.logs/logClear` 与有界游标、轮转/截断重置和确认，页面移除释放自己的轮询。模块提供日志种类和路径，公共读取器不接受任意文件位置。原版整文件读取及权限回退不能作为授权扩大范围的依据。[PoC 文件行为](../GATE-4.md)

### 6. 隐藏、恢复与销毁终端

`VersionManager/brew/PackageTerminal.vue` 在挂载时连接 `BrewSetup.xterm`，监听尺寸，卸载时仅断开自己的 DOM 与 ResizeObserver。命令所有权在控制器及 `main/core/NodePTY.ts`。`src/render/util/XTerm.ts::mount/unmounted/stop` 区分附着、离开和结束；`NodePTY` 按 key 管理 PTY、输入、resize、等待与退出。另一入口 `XTermExecDialog/index.vue` 打开时若 `execing || execEnd` 会挂回现有 `XTermExec`，仅新任务执行命令，关闭是否取消由 `exitOnClose` 决定。

基线 `src/Terminal.tsx` 使用 NSH Terminal，`crates/terminal` 持有 PTY、会话 key、增量输出和退出码。保留隐藏后继续运行、恢复历史、已结束会话不重发命令、按会话显式清理及应用退出回收。安装确认与选定 formula 归包操作控制器；通用 PTY 不应替任一软件决定命令。[真实 PTY、恢复与交互验证](../TERMINAL-FEASIBILITY.md)

## 所有权、持久化与后台扩展

| 领域及可定位依据 | 原版行为与适用范围 |
| --- | --- |
| 页面、模块、应用状态 | `src/render/store/{app,brew}.ts` 保存已有共享设置及模块实例。`src/render/core/Module/Module.ts::fetchInstalled/applyInstalledVersions/resetCurrentVersion` 对齐扫描结果、当前选择及源列表。弹窗、输入、显示过滤归挂载页，跨页领域状态归模块，运行进度、订阅、终态及重入由控制器持有，PID、退出及回收由后台持有。 |
| 存储、主题、多语言 | `src/render/util/Storage.ts::StorageGetAsync/StorageSetAsync` 以独立 key 用 localForage 保存数据和可选过期时间。`Theme.ts::ThemeInit` 观察共享设置及系统主题。`src/lang/{catalog,index,runtime}.ts` 负责内置 locale、回退与翻译入口。迁移采用 NSH 主题、词典与模块命名空间，并保持 PoC 的设置格式和数据根。 |
| 公共后台 | `src/fork/BaseManager.ts::exec` 惰性派发并分别转进度、成功、失败。`src/shared/ForkPromise.ts` 承载多次进度和一次终态。`src/fork/TaskQueue.ts` 对并行探测限流，`src/shared/TaskQueue.ts` 另有批次进度和结束语义。`fork/util/{Version,Zip,ServiceStart,ListenPorts}.ts` 分担探测、归档、启动、端口解析。移植这些职责，无须保留 Electron IPC、继承大 Base 或把所有模块写入中央 switch。 |
| 插件 | `plugins/{kafka,llamacpp}/plugin.json` 均为 API v1，各自声明模块、平台及 render/fork 入口。Kafka 为需要 Java 的 KRaft 服务，llama.cpp 有独立推理运行时及模型领域。`shared/plugin/{PluginManifest,PluginRuntime,PluginMCP}.ts` 区分 manifest、执行描述与工具。`main/plugins/PluginManager.ts` 检查来源、解包树、兼容性及名称冲突；`fork/PluginLoader.ts` 按描述加载；`main/core/PluginWorkerRegistry.ts` 管理专属 worker 的实例与关闭。Rust/NSH 本轮只记录扩展契约、能力和授权边界。没有 Vue、Node 或第三方代码执行环境。[插件可行性](../PLUGIN-FEASIBILITY.md) |
| 特权 Helper | `src/helper-go/contract/helper-contract.json` 给出 module、function、args、platform、privileged 等逐方法约束。`src/fork/Helper.ts` 校验调用并区分需要安装的错误，Go 的平台 dispatcher 进一步限制允许动作。Darwin 已关闭通用 root 命令；Linux 低端口行为、只读端口查询和 Windows 管理员动作各有独立约束。合同修改须同步 TypeScript、Go 及静态契约检查。仅设计未来最小 client 边界，本轮保持普通用户、独立路径与非特权端口。[Helper 原版合同](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/helper-go/contract/README.md) |

## 最新工程规范如何适用

1. 以原版 `AGENTS.md` 的 **Module Boundaries and Operation Ownership / New Module Constraints** 及模块边界技能为准。旧 NodeJS 已使用 Pinia 的事实，只能说明该模块历史。新模块默认使用模块局部 owner、独立持久化 key、共享安装版本生命周期与模块扩展参数；模块专属字段不进入公共类型。Rust/NSH 继承所有权与生命周期语义，无须复刻 Vue 的 `reactiveBind`。[模块边界技能](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/.codex/skills/flyenv-module-boundaries/SKILL.md)
2. 每个长任务都需记录 owner、启动前置条件、请求快照、进度与终态、重复调用、页面离开/返回、服务与伴随进程的互动和最后释放的资源。对等待超时、无可验证进程身份、停止失败和取消的结果保留区别；不可从 renderer 的 loading 或“进度 100%”推断 OS 已完成。[原版控制器边界回归](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/scripts/renderer-operation-boundaries-test.ts)
3. 按用户的完成条件区分必要依赖、独立单项及附加动作。停旧进程失败会阻止依赖它的版本切换；一个候选身份不符需记录并跳过，其他独立候选仍可处理；包安装成功但刷新失败应保留安装终态。退出清理、诊断或通知不能重放已完成副作用。原版某些分支吞错或返回空集合的历史行为需逐项审视，PoC 已验证的安全边界及错误语义继续生效。[失败边界技能](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/docs/skills/flyenv-failure-boundaries/SKILL.md)
