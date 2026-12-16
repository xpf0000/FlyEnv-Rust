# macOS 插件宿主独立前置遗漏审查

审查人 pod_front_review。未读取主清单。取证基准为相邻 FlyEnv 的 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，目标仓库起点为 97394a973ba82a5c54d69d6bd855e4e699715620，工作区有进行中的 MCP 修改。本次只做静态取证，未执行测试、未访问真实插件目录、未验收新实现。编号供主清单逐项核差。范围为 macOS 宿主、市场及动态 MCP，不含各插件自身业务、其他操作系统或代编第三方软件。策略是前审建议，待核差。

## 发现、状态及安装事务

以下 M 指 src/main/plugins/PluginManager.ts，S 指 src/shared/plugin/。每行同时列出原版事实和建议复验点。

|ID|原版依据|迁移策略与复验|
|---|---|---|
|PH01|S/PluginManifest.ts 1–44,108–176，M 1088–1125|ADAPT。显式 API 1/2，id 和 module.typeFlag 以字母数字起始，余字符允许字母数字、点、下划线、短横线。名称非空、版本含三段数字可附预发布和构建信息。至少一个 render 或 fork，相对路径拒绝绝对路径、反斜线、盘符、空段和点段，实际入口为根内普通文件。校验平台与进程架构，分别验证 darwin arm64/x64 不匹配时不加载。描述可为字符串或语言映射，按完整小写地区、基础语言、en、首个有效值回退。|
|PH02|S/PluginManifest.ts 108–176，S/PluginMCP.ts 16–143，M 1163–1186|ADAPT。runtime 或 mcp 仅 API 2 且有 fork，运行声明限定 dedicated 与 exclusive。每插件 1–32 个工具，名称 1–64 字母数字下划线，方法以字母开头且禁 constructor、prototype、__proto__、init、close。拒绝内置、组内及其他已安装插件重名，含停用者，允许同插件升级。描述非空 ≤4096，翻译映射 1–64 个有效项，risky/readOnly 限布尔。|
|PH03|S/PluginMCP.ts，M 1163–1186|ADAPT。JSON schema 根 object，序列化 ≤64 KiB，深度 ≤32，仅局部 #/ 引用。校验属性、数组项、组合、枚举、类型、数值有限、非负大小和 Unicode 正则，安装与扫描均预编译并解析引用。坏引用、超限或非法工具不能进入可调用目录。|
|PH04|M 174–269,323–349，src/main/Application.ts 149,208–219|ADAPT。Server.BaseDir 上级的 plugins 与 plugins.json 分开，状态含 version、plugins 和 sources。并发读取合并且失败可重试，仅无非隐藏插件目录时允许缺状态。目录未就绪、权限、格式或字段错误保留原文件及桌面可用性。写入独占临时文件、同步再改名，失败恢复最后已保存状态并清理。操作全局串行，同键在途合并，异常后释放。|
|PH05|M 293–315,349–530|ADAPT。首次刷新重试 pendingDelete 三次间隔 150ms，成功移除墓碑，失败保留。扫描直接 plugin.json 及版本子目录，排除隐藏、备份和待删目录。优先 activeVersion，缺失记录诊断，候选仍需有效授权标记。无指定版本按数字优先。重复 typeFlag、坏包或冲突单独诊断，不影响其他插件。FLYENV_PLUGIN_PATH 只加载显式开发路径，强制启用并标识 development。|
|PH06|M 531–623|ADAPT。旧 v1 缺安装标记时需有效许可，全部补齐才升 v2。首次创建 .plugin-install-secret 独占 0600，支持 enc: 安全存储与已有明文。安装标记由密钥、id、版本、原始 manifest 按冒号连接后 SHA256。已有标记却缺密钥、空值或解密失败不重建，不静默重新签名。开发加载不依赖生产密钥。|
|PH07|M 349–530,630–714|ADAPT。已安装列表含停用项，不泄露密钥。启用的 render 返回代码与可选相邻 style.css，启用的 fork 以 typeFlag 提供快照，独占进程另带 plugin-data/id、代次和审计。MCP 条目克隆插件标识、名称、模块及代次。根、声明、启用和 fork 文件 dev/ino/mtimeMs/size 不变时沿用代次，变更时替换。|
|PH08|M 753–818，S/PluginManifest.ts 177–233|ADAPT。官方源默认 https://oss.macphpstudy.com/plugins/registry.json，可用 FLYENV_PLUGIN_REGISTRY_URL 覆盖。自定义 HTTP(S) 去重可移除。走应用代理，单源 60s，坏源跳过。支持单项或 plugins 数组、artifact/package 及 url/downloadUrl，跳过空草稿。API 缺省 1，声明须正整数，摘要如有为 64 位十六进制。平台过滤后同 id 首源优先，保留兼容性、官方标识、来源、已装版本与启用态。|
|PH09|M 20–30,818–922,1062–1087|ADAPT。安装先核许可、API 和 URL，市场包要求摘要，直接 URL 原版允许省略。代理下载超时 120s，拒绝无响应体、非成功、声明或流量超 250 MiB。处理短写，核 SHA256。归档先列清单，拒绝空包、路径逃逸、超过 10000 项或 1 GiB 展开量，解压后复验体积、数量、链接和特殊文件。独占临时包与隐藏 staging 在失败时也回收。|
|PH10|M 922–1035,1126–1145|ADAPT。根或单子目录最多下探两层。校验请求 id/版本、入口、冲突后才停止旧服务。同版本备份，切换 id/version，保留禁用状态、来源及待删记录并写新标记。提交前失败撤销已移动目录，恢复失败保留备份且合并错误，已停旧运行时恢复按需启动。提交后激活失败明确已安装未激活，清理错误单独诊断，保留当前及前版，其余下次冷启清理。更新重新取目录，源内已无该项须报错。|
|PH11|M 714–753,1036–1061|ADAPT。禁用需确认停止再写状态刷新，失败恢复旧实例按需启动。卸载重试五次间隔 200ms，再尝试改名待删并禁用，均失败返回真实错误。成功刷新，保留 plugin-data。核差特别验证升级变更 typeFlag 时按旧所有者停机、待删路径限定根内、不同操作不能误共享成功结果，这些是风险复验点。|

## 设置、加载与运行时

下表 R 为 src/render，C 为 src/main/core，F 为 src/fork。设置页面、组件和事件顺序按原版 Vue 逐段迁移，界面由现有 NSH 控件承载。进程及文件归现有 Rust 监管层。REDESIGN 项要求保留宿主契约，需要验证现有插件包能实际运行。

|ID|原版依据|迁移策略与复验|
|---|---|---|
|PH12|R/components/Setup/Index.vue 28,66–76，Setup/Plugins/index.vue 1–147,387–435|ADAPT。设置的关于之后有插件页，侧栏无独立市场。固定标题、介绍、刷新及三个短标签，默认官方，错误与重启提示分开。官方和已装面板填满剩余高度且独立滚动。空目录可重查。卡片按 id 哈希选渐变、名称首字、名称、作者、版本、描述回退、已装和动作分支。对照原版支持宽度、中英文与明暗主题。|
|PH13|同 Vue 147–386,438–536，controller.ts 30–51,144–191|ADAPT。未装为安装，数字三段比较、正式高于预发布、预发布文本比较，新版更新，其余重装。API 不兼容禁用并提示升级 FlyEnv。未授权点锁确认后跳 licenses，取消无副作用。第三方警告和按源会话确认，回车或按钮添加去空白的 URL，成功清空，删除源后强刷。已装显示来源和开关，卸载需以名称确认。取消或关闭不报错，失败显示原因。|
|PH14|controller.ts 52–142,153–244，C/IPCHandler.ts 522–565,1259–1369|ADAPT。控制器持有每 id busy、源操作 busy、读请求合并。挂载与手动刷新并行取市场/已装/来源，单次恢复故障状态并等扫描和发布完成。变更后强刷，旧成功或错误不能覆盖新快照。原版安装、更新、切换、卸载超时十分钟，其余两分钟，忽略进度码，终态或超时释放监听和 busy，不把客户端超时解释为回滚。热同步失败才提示重启，取消仍保留变更，确认才重启。|
|PH15|R/core/Plugin.ts 28–184，PluginStyles.ts，R/core/AppModules.ts 113–121|REDESIGN。既有 render 包消费共享 Vue、Pinia、路由、Element Plus、图标、IPC、MCP、侧栏、模块、语言、App/Brew store、服务/版本/配置/日志组件、VueExtend 桥。需用真实外部包验证等价适配。只解析声明或只画卡片不能证明可用。原版取代码后导入默认导出并补模块与插件身份，五秒超时、失效响应不落缓存、临时 URL 释放，坏插件不阻止桌面挂载。|
|PH16|R/core/AppModules.ts 31–111，R/util/GlobalIPCOn.ts 30–62，src/main/Application.ts 1061–1070|ADAPT。管理变更刷新 fork 与 MCP 快照，广播给子进程和界面。并发同步合并并补跑最后一次。id/版本/代码未变复用组件，CSS 单独更新或撤销，样式在宿主响应式规则之前。内置模块优先。删除、替换时撤路由、当前页回首页、清 BrewStore 记录，重启用修复停用期重建的非插件记录，版本及已安装查询重走插件通道。|
|PH17|F/BaseManager.ts 96–104,749–756，F/PluginLoader.ts，C/ForkManager.ts 504–506|REDESIGN。内置分派后才回退普通 fork，独占通道严分，缺模块、通道错配须报错。按入口、版本与 mtime 缓存导入，快照变化清缓存，导入失败可重试，同版重装生效。隔离到仓库外验证宿主提供运行依赖，不能依靠开发目录依赖或让用户构建插件。|
|PH18|src/main/Application.ts 309–340，M 720,957,1040|REUSE。沿用已有服务监管。按模块生命周期屏障等待先前操作，查原始登记含仅伴随进程，停止所有实例并等全部结算，部分失败或残余 PID 均不能卸代码。无服务 PID 也必须关闭独占进程。已停项保持已停。|
|PH19|C/PluginWorkerRegistry.ts 20–192，F/runtime/DataRootLease.ts|ADAPT。进程所有权以真实 dataRoot 唯一，安装代次只作派发校验。UI 和 MCP 并发首调共享一个进程并等 ready。目录 0700，.flyenv-owner.lock 0600，不跟随链接，核对普通文件和 dev/ino 后加跨进程锁。繁忙拒绝，幂等释放不删锁文件。真实目录别名、换版本均不能抢占。|
|PH20|F/runtime/PluginWorkerRuntime.ts，C/ForkItem.ts 120–157,233–239,518–533,604–606，C/ForkManager.ts 586–660|ADAPT。先锁再加载 initialize/exec/close，按模块限制方法，保留进度。初始化失败清资源，清理失败保锁到进程实际退出。关闭立即阻止新进入含正在解析路径者，等初始化及全部在途结算后 close 再解锁。无请求的 ready 无效。超时不得提前放行替换，强退未完成写返回 unknown，不自动重试。退出等全体，已回滚且确认退出才允许原代次按需重开，旧捕获失效。|

## 动态 MCP

|ID|原版依据|迁移策略与复验|
|---|---|---|
|PH21|C/MCPRuntime.ts 26，C/PluginMCPRegistry.ts 18–58，src/main/Application.ts 864–891,1061–1070|ADAPT。目录归宿主，未起 HTTP 仍能列工具，列出不等于授权。克隆声明，独立验证器避免跨插件 schema id 污染，构造全部成功再替换，重复或非法声明保留旧目录。停用移除工具但保留审计归属。|
|PH22|R/components/MCP/{setup.ts,toolGroups.ts,Tools.vue}，C/MCPServer.ts 618–650|ADAPT。界面初始化请求 mcp:listTools，内置优先，按 pluginId 分组并显示名称或 id 与数量，失效选组回退，显示风险、刷新提示、本地化描述及独立开关。插件审批缺省 confirm。协议每次 tools/list 从当前目录筛 enabledTools，给原文、输入 schema、readOnlyHint、destructiveHint 和 openWorldHint=false。复验已连客户端热更新。|
|PH23|C/PluginMCPRegistry.ts 59–142，C/MCPServer.ts 653–672,754–793|ADAPT。克隆并校验入参，捕获启用工具与安装代次。risky 或非只读且策略非 auto 时显示工具和参数，默认取消，可单次或始终允许，后者尝试持久化并通知界面，写失败本次仍允许。审批取消、异常或无效输入不执行。等待审批后及实际发给进程前复检启用、身份及代次，禁用、移除、升级、惰性启动期间撤权均要拒绝，未变化刷新不应误拒绝。|
|PH24|S/PluginMCP.ts，C/PluginMCPRegistry.ts 79–142，C/MCPServer.ts 653–672|ADAPT。只调声明方法并以单个参数对象传递。非零区分 failed 和 unknown，异常限已知错误码，取消单列。协议错误标识优先显式 isError，缺 outcome 或 success、partial、deleted、already_deleted 缺省不报错。保留部分结果，不能把未知当作可重复的失败。|
|PH25|C/PluginMCPAudit.ts 107–192，C/MCPAudit.ts 62 起，C/ForkItem.ts 503–507|ADAPT。每个结果走内存诊断，稳定唯一行号，按归属过滤，上限 200、重启清空。仅规定投影保留查询等细节，排除内容、原始异常、游标。持久日志另走精简元数据，空 args、校验 UUID 等回执、结果和错误码白名单。停用、移除、未知工具不得回落到普通全量日志，独占进程错误不泄漏到 fork.error.txt。诊断失败不改变操作结果。|


## 历史、回归与核差入口

- 用 git -C ../FlyEnv show c39c72d:src/main/plugins/PluginManager.ts 定位当前行为。历史线索覆盖 f3d9232a 初始管理器、62d3ae5e 安装校验及事务、b7129508 停服务、71e243f2 控制器、dc9c81e0 架构约束。c3afd872 的 controller.ts diff 增加强制刷新及序号防旧响应，8e484337 的管理器 diff 避免开发模式读另一签名的密钥。ee0910ed 扩展运行声明，9cd4d920 引入独占注册和退出，cb4b6a7a 引入动态工具，9082a1d4 明确回滚后按需恢复运行时且原变更仍失败。21b039f3 分组，d2fb77f6 双审计，8a718e02 收紧诊断。
- 已删用例通过 git -C ../FlyEnv show 885e2c2b^:scripts/plugin-manager-test.ts 回看 249–552 行。覆盖仅 render 无 fork、停机失败维持已启用和旧版、复制状态到另一安装不能激活、空扫描不触发钥匙串、明文重启和按需加解密、相同开关请求合并、越界链接和未登记目录隔离、恢复、源和卸载。相同提交父版 scripts/plugin-market-ui-test.ts 13–80 验证设置标签顺序、三个滚动区、填满剩余高度、无固定 420 高、三个变更入口仅热同步失败才重启、变更后刷新不会被旧响应覆盖。plugin-proxy-test.ts 49–56 覆盖代理与直连。plugin-system-test.ts 47–80,167–170,252 约束共享组件桥、外部目录运行依赖、路由移除、快照热更、空草稿过滤。构建脚本自身的输出断言不扩展为产品内构建功能。
- 仍在原版的 plugins/tests/plugin-startup.test.ts 118–680 重点核对先读持久许可再迁移、v2 无新许可重启、状态损坏或不可读不许改写或先停机、写失败无脏记录泄漏、初始读竞态、窗口独立初始化、市场并发恢复、提交前后故障、备份保留、数据目录不可用。并查 plugin-manager-dev-mode.test.ts、plugin-mcp-manifest.test.ts、plugin-styles.test.ts 的开发密钥隔离、未来 API 及无效引用、启停不破坏原宿主响应式列数。
- test/plugin-worker-lifecycle.test.ts 28–427 复核双首调、真实锁、规范化期间关停、真实退出、失败保锁及待决结果。test/plugin-mcp-registry.test.ts 67–231 复核目录原子更新、审批和发送边界、相同代次、部分结果、语言。test/plugin-mcp-audit.test.ts 12–217 复核 201 条淘汰、重启清空、撤销后防泄漏、嵌套回执及日志写失败。
- 集成复验以 scripts/plugin-runtime-smoke.ts 和 src/main/Application.ts 342–661 的真实路由、启停间污染缓存后恢复为依据。scripts/plugin-mcp-runtime-smoke.ts 与 test/fixtures/plugin-mcp-runtime-smoke-host.ts 127–245 验证隔离计数夹具，先无授权列表为空，UI 读 0，HTTP 加 2 同 PID，界面加 1 得 3，延迟写同时停用先完成到 4 再确认已退出，旧工具不可用。重启用后审批中停用阻断派发，升级代次变更仍读 4，卸载后列表为空且数据保留。原有 MCP 认证与来源限制同样适用。

## 未关闭的核差点

1. M 957 使用新声明的 typeFlag 停机。若同 id 改名，旧进程可能未被停止。建议按旧身份停止并在切换前核冲突，单列适配差异。
2. S/PluginMCP.ts 20 声明未排除 initialize，F/runtime/PluginWorkerRuntime.ts 派发却拒绝。建议在声明层同步拒绝，避免注册永不可执行的工具。
3. 需主清单明确现有 Vue/JS 包实际加载与宿主桥验证入口，以及在隔离 macOS 测试目录验证签名差异、授权、系统锁与真实退出。仅原生内置模块映射不足以证明 PH15、PH17。尚无实跑或同状态视觉结论，按原版最小宽度及以上验收，不测更窄尺寸。
4. 以上为独立发现，未与主清单比对。等待交换后逐项记录覆盖、差异处置和 reviewer 核实，尚未通过前审。


## 主清单交换后复核

审查人 pod_front_review 已核对 [主清单](../modules/plugin-host.md) 的八个范围与合并说明。上节第 4 项的待交换状态至此结束。主清单明确以 PH01–25 为逐项依据，范围导航的简写按下列约束理解。

|主清单|独立发现及处置|范围结论|
|---|---|---|
|1|PH12–14 覆盖设置入口、三页布局、许可及来源确认、刷新竞态、热同步与重启兜底。|纳入，实机同状态视觉留后审。|
|2|PH08 覆盖代理、单源故障、平台、首源优先与兼容提示。|纳入。|
|3–5|PH01–07、PH09–11 覆盖清单、状态、来源身份、密钥、包事务与回收。PH02–03 提前拒绝 initialize，关闭上节第 2 项。范围 5 的每插件串行还须满足 PH04 对共享 plugins.json 的写入串行性。并发变更不同插件和源，不得用旧快照覆盖另一项已提交结果。|纳入，跨 id 持久化竞态保留为验收项。|
|6|PH15–20 明确外部包、宿主桥、样式和缓存撤销、真实目录独占、在途排空和实际退出。PH10、PH18 按已安装身份停旧进程并校验新冲突，关闭上节第 1 项。PH19–20 以规范化目录决定唯一所有权，代次只用来阻断陈旧请求。正常关闭按原版完成清理再解锁，替换仍等实际退出，清理失败保持锁到退出。|纳入。上节第 3 项的验证边界已明确，真实外部包能力仍需举证。仅展示诊断的包不能计作已支持。|
|7–8|PH21–25 覆盖界面分组与协议目录、工具授权和代次三次复检、未知结果、双审计及隐私。归属、200 条上限和持久字段分别核对。|纳入。|

**范围前审通过。** 25 项均已纳入，未发现需在实现前补列的独立行为。此结论仅确认范围和风险处置方向。实际适配清单、真实外部包加载、系统锁与进程退出、授权及密钥、动态调用和同状态视觉仍须由实现及独立后审提供证据。本轮只核对文档，未运行测试、未访问真实插件目录。
