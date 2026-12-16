# AI Memory 0.1.5 macOS 独立前置遗漏审查

审查人 pod_front_review。未读主清单。相邻 FlyEnv 基准 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，目标仓库起点 15c7a3a932554ae306c8e481da99ea8765fe1663，有在途插件宿主改动。本次仅读仓库源码、历史和测试文本，无插件执行、无用户记忆访问、无系统操作或实测结论。下文相对路径默认 plugins/ai-memory/，H 为原版 src/main/。除标明 REUSE 的宿主已有能力外，协议、磁盘与页面建议 ADAPT，保留原有数据、行为、事件顺序及中文英文文案，使用现有 Rust 监管和 NSH 组件。每项包含待验的正常及异常行为。

## 宿主与持久化

|编号|依据|应核行为与验收输入|
|---|---|---|
|AM01|plugin.json，../registry.json 339–372，render/Module.ts|官方 ai-memory 0.1.5 API 2，ai 分类，侧栏序 6，自有 SVG、动态页面及侧栏，不是服务或托盘项。macOS 在声明内，当前 manifest 和目录无架构限制，README 的 x64 预览表述不能证明 arm64 已实测。固定目录 artifact.url 为空，按原版应过滤草稿，不伪造下载成功。用隔离获准包验证安装及启停。|
|AM02|H/plugins/PluginManager.ts 的 getForkSnapshot，H/core/PluginWorkerRegistry.ts，fork/index.ts，MemoryWorkspace.ts|REUSE。独占进程只在首次调用启动，UI 和 MCP 同引擎。数据根为 Server.BaseDir 父目录的 plugin-data/ai-memory，按真实路径持有 .flyenv-owner.lock，与安装版本及项目工作树隔离。初始化只一次，未就绪和未知方法分别失败。停用、升级、退出排空并等待实际退出，卸载保数据，重启后可读。|
|AM03|plugin.json tools，fork/index.ts，fork/MemoryEngine.ts 30–44，H/core/PluginMCPRegistry.ts|REUSE。只公布 flyenv_memory_search/get/store/update/forget 五个带完整前缀的独立工具。前二只读，其余 risky，初始关闭，写默认确认。捕获、审批后和派发前核验权限及代次。管理专用 runtimeInfo、universe、universeForProject、listProjects、callForProject、relinkProject、inspectRecovery、backup、restoreBackup、maintenanceResult、installRules 不可作为外部工具。保留机器字段，success、already_deleted 和有数据的 partial search 非错误，partial forget 为错误。|
|AM04|fork/ProjectRegistry.ts 37–99,125–224,418–560|global 与 projects/项目 UUID 分离，projects.json 映射版本 1/2，4 MiB 上限，保存 projects.previous.json 后才改主文件。真实绝对目录规范化，链接别名合一，同名独立目录、worktree 分开。未登记搜索不创建，候选祖先最长优先，仅供选择。无候选首次 store 可建档，有候选独立子项目须 create_project=true。坏表、缺主表却有历史或孤儿目录不能当空库，不猜测绑定，保留恢复检查。|
|AM05|shared.ts，core/validation.ts，core/limits.ts，plugin.json|五工具显式 scope。global 禁带 project_path 或 include_global，project 要绝对路径，只有项目搜索可 include_global，create_project 仅项目 store。拒额外字段、非正安全整数、无效 UUID、NUL、未配对代理和非法 UTC 时间。type 为 preference/fact/event/procedure/project_state/decision/observation/note。topic 160、title 120、summary 600、tags 12×64，标签 NFKC 小写去重。source.kind 为 user_statement/tool_result/document/agent_inference，agent 120、description 600 必需，uri 2048、session_id 128 可选。正文不裁剪，UTF-8 16 KiB，保留 BOM。|
|AM06|fork/RecordStore.ts 26–54,213–246,315–336，core/schema.ts|store 要 type、topic、title、summary、tags、content、source 和 request_id，初始 active、未置顶、revision 1、initial，可设 occurred_at、expires_at。scope key 与请求 UUID 按原命名空间 SHA256 派生稳定 ID，规范排序参数摘要剔除 scope 和 project_path。records/ID.json 含 schema_version、current、history，关联 bodies/ID/随机 UUID.md、字节数、SHA256 及回执。正文先不可变提交再原子替换 JSON，任一步失败不推进旧版。|
|AM07|fork/RecordStore.ts 140–208,248–313,378 起，RegularFile.ts，AtomicFile.ts|get 使用命中项自身 scope、id，可指定 revision，完整返回来源、正文和变更原因。拒绝越界引用、链接、打开前后文件身份不符、坏哈希、缺正文或未知格式。update 要 id、expected_revision、非空 changes、reason ≤600 和新请求 UUID，禁止改身份，保留全部历史。并发同版只一方成功。回执先于版本检查，原请求重放确认原结果，同 UUID 改参拒绝，冲突须重读。|
|AM08|fork/Deletion.ts 49–135,186–265，MemoryEngine.ts 221–239|forget 单 id、expected_revision 和 request_id。先原子提交无内容 pending 墓碑，再清当前、历史、孤立 Markdown 和所属临时文件，最后 complete。初次提交失败保正文，不确定时冻结写入。清理或终态落盘失败报 partial，同参重试继续，其他请求不能替换回执。逻辑删除后旧写不能复活，已完成的旧读可迟到，新读应显示已删。首次访问流式恢复本范围，不因坏兄弟记录阻止其他项。提示不覆盖外部副本、既往回复或 SSD 安全擦除。|
|AM09|fork/ScopeCoordinator.ts，ScopeCache.ts，MemoryEngine.ts，core/limits.ts|同范围串行，跨范围独立，禁止过期租约和递归死锁。未知落盘在读回回执前冻结范围，丢回复或提交后缓存发布失败不得重复写。搜索只读当前元数据，合并并发加载，最多四路读，单 JSON 连历史 256 KiB、每范围总量 8 MiB、缓存 4 MiB，按插入顺序回收闲置缓存。坏或超限单项可警告跳过，聚合超限 capacity_exceeded，不返回片面结果，不剪历史。直接 get/forget 和待删清理独立于搜索容量。|
|AM10|core/search.ts，core/validation.ts 198 起，fork/MemoryEngine.ts|search 最多 8 个查询各 240 字符。默认 active、排过期，可切 archived、含过期、按类型、规范化主题和全部标签过滤。只匹配元数据，NFKC 小写、英文停词、汉字长串及双字切分。每词标题/主题/标签最高 8、摘要 1，命中覆盖每词加 2。无词浏览置顶优先，查询时置顶不能制造匹配，依次按分数、更新时间倒序及 id 升序。|
|AM11|core/search.ts searchPage，tests/search-pagination.test.ts，tests/memory-api.test.ts|默认 8 条、最多 20，游标 ≤4096，绑定过滤条件和所有相关范围代次，失效须重查。全响应含警告和游标默认 8 KiB，上限 32 KiB。超大摘要显式 metadata_omitted，用 get 取完整字段。多坏记录不挤掉合法结果，不产生重复空游标。内部 universe 用同样过滤和范围，返回全部命中元数据，不含正文，不被协议分页截断。|

## 原版页面和交互

Vue 路径以 render/ 为基准。取证以实际在用组件为准，区分 MCP 能力与 UI 入口，旧版已删除入口不重新加入。

|编号|依据|应核行为与验收输入|
|---|---|---|
|AM12|aside.vue，navigation.ts，Index.vue 1–24,368–411,545–565|侧栏按 showItem 控制，图标、标题、路由激活，点击进入，无独立 MCP 服务开关。模块级 AppModuleTab 记住 memories、connect、maintenance、calls 四标签及顺序，缺省记忆；切页关闭详情，返回加载。连接客户端选择跨页保留，默认 Codex。|
|AM13|Index.vue 25–205,414–485，controller.ts，directory.ts|工具栏左范围 210、查询弹性、搜索/刷新/新增各 36。全局、已登记名称和路径、输入路径或系统选目录。清空、回车、按钮查询；无效路径禁用打开，选择取消静默。项目打开目录与终端分别捕获路径、去重、独立报错。显示项目列表失败、目录失效、未登记、候选按钮、独立子项目选择及 partial 警告。空态可转接入。已登记即使路径丢失仍能按 ID 管理，callForProject 拒注入 scope/path 或越权方法。|
|AM14|controller.ts，manager.ts，Index.vue 368–411，tests/controller.test.ts|按范围和查询缓存完整与空结果，项目列表同理。普通星图单次调用 universe 或 universeForProject，移除 wire 游标限制；手动刷新绕缓存并等旧列表请求收尾。同查询刷新失败可保留结果，不能跨范围沿用。切换、清空、变更、恢复使旧回包失效。切换未完成路径不保留旧结果。重关联将历史路径偏好升级为 ID，合并选项跟随保留 ID。确认缺项才退回全局，读取异常不得改偏好，偏好写失败独立报告。|
|AM15|MemoryUniverse.vue 1–117,131–410，MemoryBrowser.vue，neural/data.ts|神经星图是实际浏览主视图。含总览开合、节点/枢纽/语义边/置顶数量、覆盖率与连接说明，图例全部及八分类、分类列表和空类提示、返回总览、悬停提示、点选详情、拖动、滚轮、缩放、复位、自动旋转开关、减少动态效果。选择以 scope、projectId、id 联合确定，不能串同 UUID 的详情。|
|AM16|neural/{data,scene,camera,entity-model,entity-scene,outer-arc-model,ribbon,shader-failure}.ts，MemoryUniverse.vue|REDESIGN。原版 WebGL 渲染要按原模型验证三维交互和状态。八类枢纽常驻，稳定布局，只有相同非空主题或规范化标签产生语义关系，完整邻域计数，渲染按节点抽样最多四个邻居，千条不生成全量两两边。装饰核心、分段外弧、纤维、光带分离，投影拾取按半径及深度，禁造伪关联。切后台停帧、卸载回收。局部着色失败隔离，整体图形不可用须有提示及重试，不能用静态图计作交付。|
|AM17|Index.vue 207–336,485–547，markdown.ts，MemoryEditor.vue 1–120,142–254|点选后显示类型、标题、摘要、指标、Markdown、来源、更新时间及技术信息。HTML 按文本显示，图片不加载，链接不可激活。新建默认 note、user_statement、FlyEnv UI、手工说明；必填标题、摘要、正文，编辑另需原因。高级选项含类型、主题、标签、证据类型/代理/说明/URI、过期与发生时间、置顶，主题空回退标题，中英文逗号拆标签，来源失败展开高级项。冲突可重载最新。归档需原因，忘记需确认。|
|AM18|controller.ts 102–145,310–384，MemoryOperation.vue，tests/renderer-ipc.test.ts|控制器跨页面拥有写操作、目标、表单快照及唯一 UUID，双击只一次。监听忽略进度、终态解绑，90s 超时读失败、写 unknown，迟到回复不能覆盖重试，敏感信息持续脱敏。重试面板按提交请求归属，unknown、partial、failed、busy 使用原参原 UUID。写成功、部分删除、未知写使缓存失效，逻辑删除后立即移除正文和对应结果、保留回执，其他详情的读取不被误杀。|
|AM19|MemoryCalls.vue，controller.ts 456，H/core/{PluginMCPAudit,MCPAudit}.ts|调用页挂载及手刷 plugin:diagnostics 限 ai-memory，当前会话计数、错误、空态、隐私提示，按新到旧，稳定 call_id，时间、操作、客户端、结果/错误、耗时及命中列，展开请求响应 JSON。内存最近 200 条，重启空，允许查询过滤、摘要和受限回执，递归删除 content，游标只保留存在标识，project_unregistered 保留，任意异常归并。文件审计单独写受限元数据，不写参数正文，日志失败不改变结果。|

## 客户端接入

|编号|依据|应核行为与验收输入|
|---|---|---|
|AM20|render/MemoryConnect.vue 1–148,299–385，connect-controller.ts，connect-manager.ts|挂载只读服务状态和项目。按实际选择器顺序提供 Claude Code、Antigravity CLI、Codex、GitHub Copilot CLI、OpenCode、Kimi 和其他客户端。服务就绪、客户端图标、全局连接、三步进度与部分完成、错误、存储说明和折叠高级项。只在显式连接后准备服务、写客户端、装全局规则。操作跨页合并，迟到读取不可复原旧选择或覆盖新就绪状态。|
|AM21|render/connect-service.ts，connect-manager.ts，原版 src/render/components/MCP/clientConfig.ts|REUSE。读取配置，增量启用缺失的五工具并启用 HTTP，保留无关工具、审批、远程与传输配置。未运行时启动，90s，重读状态与配置确认后更新共享 MCPSetup。服务失败阻断写客户端。按客户端 addMcp 注册 flyenv，OpenCode 为 remote，其余 http，敏感请求 60s 后 unknown 并解绑。保留 JSONC、其他条目及自定义目录，损坏不可覆盖。未确认客户端成功不写规则，规则失败保留已写客户端，原设置重试跳过已成功项，地址或令牌变化需重写。|
|AM22|render/MemoryConnect.vue 153–278，connect-controller.ts，原版 src/shared/mcpClientConfig.ts|通用客户端默认 HTTP，展示可复制 HTTP 或 stdio 片段与规则。独立读取设置和 bridge 路径，stdio 慢或失败不阻塞 HTTP，读失败清旧内容，复制失败单列，不自动启动服务或改配置。支持已登记项目或选目录另装项目规则，通用模式复制。连接成功不等于已验证真实调用，保留客户端重连、保持 FlyEnv 运行和手工验证说明。|
|AM23|fork/rules-installer.ts 1–122，fork/index.ts，assets/memory-rules{,.zh}.md|按语言选择中英文。Claude 用 CLAUDE_CONFIG_DIR 或 ~/.claude 下 CLAUDE.md，Antigravity 用 GEMINI_HOME 或 ~/.gemini 下 GEMINI.md，Codex 用 CODEX_HOME 或 ~/.codex 下优先已存在 AGENTS.override.md 否则 AGENTS.md，Copilot 用 COPILOT_HOME、COPILOT_CONFIG_DIR 或 ~/.copilot 下 copilot-instructions.md，OpenCode 用 OPENCODE_CONFIG_DIR 或 XDG_CONFIG_HOME/opencode 缺省 ~/.config/opencode，Kimi 用 KIMI_CODE_HOME 或 ~/.kimi-code，后两者为 AGENTS.md。项目规则在明确选择的真实目录，Copilot 在 .github。这里仅指规则文件。|
|AM24|fork/rules-installer.ts，tests/rules-install.test.ts|按目标路径串行，追加 flyenv-ai-memory:start/end 标记块并同步，已存在单一合法块保持原字节，不重写。拒绝坏标记、非 UTF-8、软链、无效客户端及目录、超限。规则 16 KiB，Codex 文件 32 KiB，其余 1 MiB，新文件 0600。客户端配置、规则和记忆数据根分离，隔离临时 HOME 才能复验，禁用实际账户做写入试验。|

## 维护、关联与故障恢复

|编号|依据|应核行为与验收输入|
|---|---|---|
|AM25|render/MemorySetup.vue，maintenance-controller.ts，maintenance-manager.ts|本地存储、备份、恢复、关联检查、技术信息和数据目录。选目录、取消静默，恢复二次确认，不因点遮罩放行。一个操作持有选择、执行、结果与刷新，跨页去重。显示最近备份时间、可打开路径和安全备份。检查主表、previous、未映射数、警告、项目状态及数据根，读取失败单独展示，不能显示健康。路径打开去重，不自动重试。|
|AM26|fork/MemoryWorkspace.ts 36–170，render/maintenance-controller.ts|维护前排空，后续请求等维护完成，退出等在途。120s 维护响应不确定时只允许用 maintenanceResult 查原操作，不得再执行备份或恢复。工作区按 UUID 缓存并发和已完成回执，超过 100 条淘汰已完成项，查不到报 unknown。成功恢复后清旧缓存、重新查列表与关联，附加刷新失败仍保留安全副本及成功结果。|
|AM27|fork/memory-backup.ts 16–209|选数据根外真实目录，独立 AI-Memory-时间-随机名文件夹，.incomplete 暂存，数据、历史、所有范围、映射、删除回执及空目录，排除锁、客户端配置和项目源码。manifest.json 格式 flyenv-ai-memory v1，含创建时间、目录、路径、大小、SHA256。上限单项 64 MiB、总 2 GiB、10 万项、读清单 16 MiB。兼容改名后跨目录恢复。清单不一致、损坏、越界、嵌套目标、链接或特殊文件不允许替换。|
|AM28|fork/memory-backup.ts 236 起，MemoryWorkspace.ts|先验证恢复暂存，再在根的父目录创建安全备份，保留 .flyenv-owner.lock inode。日志 v2 依次 moving、installing、committed，切换并同步目录。异常或冷启动先恢复日志，未提交回滚，已提交清理失败附加警告，无法恢复则 restore_recovery_required 并阻断后续访问，不能暴露半份数据。|
|AM29|render/MemoryProjectPaths.vue，MemoryProjectConflict.vue，fork/ProjectRegistry.ts 276–415|优先展示失效目录，可展开所有项目更换路径。只变映射不移动项目文件。保留原 ID、历史、删除回执及全局数据，支持恢复后跨机旧路径。捕获项目、expectedPath、选择别名和真实新目录，拒绝过时选择及无效路径。目标有记忆先显示双方，明确同项目合并、不同项目重选或取消。取消无写，未知结果按原目标及 revision 重试，不重复写映射。|
|AM30|fork/ProjectMerge.ts，ProjectRegistry.ts，MemoryEngine.ts，tests/project-merge.test.ts|显式 mergeWith 和 mergeRevision 双重匹配，保留发起项目 ID，合并组扁平化，保留双方原字节、历史和回执，不按内容去重。最多 64 个范围、10 万可路由 ID。重复记录 ID、歧义请求、映射循环、缺成员或过期选择拒绝猜测。核对搜索、旧版读取、更新、遗忘均路由回原成员，组内原请求跨重启和恢复可重放，成员清理警告不吞其他结果。|

## 历史与验收对照

- 原版路径复核可用 git -C ../FlyEnv show c39c72d:plugins/ai-memory/render/Index.vue。53858108 确立协议和检索评估，b7f9eea2 核实独占，1fdef17b 映射恢复，bd29ebda 原子版本与回执，682356aa 删除恢复，487d242f 元数据预算，9bc08553 五工具共享引擎，2dd7cfa9 管理与手工引导，fab08984 和 9082a1d4 跨端及生命周期验收。173b545a 引入工作区维护、重关联与合并及装规则。8a718e02 修改作用域、规则和诊断，用 tests/memory-api.test.ts 组合查询的 global 命中验证项目 get 失败、global get 成功，诊断保留 project_unregistered 且隐藏原始错误。
- 已查 git log --diff-filter=D 及 tests 目录历史删除行。插件目录未见整份用例删除。04feb44b 的侧栏开关与对应三项控制器测试在 21b039f3 删除。保留宿主权限原子更新、撤权不关共享服务和无关权限不被覆盖，不复活独立开关。显式一键接入按当前 connect-service.ts 增量启用五工具，若后续启动失败仍禁止写客户端，不能声称前一步自动回滚。d2fb77f6 的 diagnostics 测试改为调用记录与双审计，3c1c7a22 的恢复清理失败用例仍以多行形式保留。f5b14e21 的神经场取代旧图，保留几何拾取和语义断言。
- 测试锚点均为原版源码断言。tests 下 validation、evaluation、search-pagination、scope-cache、scope-coordinator、record-store、atomic-file、regular-file、deletion、project-registry、memory-api、acceptance 覆盖 AM04–11。专测同一 UUID 在两项目和全局仍隔离、重启后精确重放、并发改同版一成功一冲突、重命名前失败和后未知、previous 写失败不影响全局。警告先限 100 条再按字节缩减，删减超长命中依次 source、summary、tags、topic，无法容纳时报 response_budget_exceeded。测试中文短词、多别名和技术标识符不误匹配前缀。
- controller、renderer-ipc、navigation、directory、markdown、presentation、universe、neural-* 对应 AM12–18，connect、client-config-preservation、rules-install 对应 AM20–24，maintenance、maintenance-controller、project-relocation、project-merge 对应 AM25–30。宿主 test/plugin-mcp-audit.test.ts、plugin-mcp-registry.test.ts、plugin-worker-lifecycle.test.ts 与 scripts/plugin-memory-runtime-probe.ts 核对认证、审批期间撤销、诊断失败和跨进程争锁。
- 原版 test/fixtures/ai-memory-acceptance-host.ts 158–256 贯穿真实五工具目录、MCP 写界面读、并发冲突、拒绝撤权工具、删除后再删、重启换 PID 不换根及旧回执。test/fixtures/ai-memory-app-smoke-host.ts 210–646 涵盖宿主路由、权限并发与落盘失败、验证表单、未知重试、归档与恢复必须填原因、指针拾取、错误删除重试不串记录、导航返回、服务未运行到接入、零命中双审计、中英文明暗界面。该旧夹具的上一页/下一页与 include global 复选框选择器在固定 Index.vue 已无对应控件。保留协议分页、混合范围隔离和详情切换断言，主页面沿用全量星图。详情按状态显示归档或恢复，当前主页面无独立归档筛选，记录可达性差异，勿自行新增筛选页。
- 后审应在支持的 macOS 窗宽、同数据和主题下对照四个标签、星图空/千条/不可用、详情编辑及冲突、通用接入、维护重关联冲突和调用详情。隔离数据根与客户端目录内方可做中断、升级、恢复和权限试验。本轮无截图、运行、签名或真实外部客户端连接结论。

**待交换核差。** 未读取主清单，AM01–30 仅为独立发现。重点核明真实 0.1.5 包来源与架构、原格式回执兼容、神经场实现、客户端配置保护及合并恢复。尚未通过范围或实现验收。

## 交换后核差

已对照 [主清单初稿](../modules/ai-memory.md) 七个范围及其引用的 [原版回归入口](plugin-ai-memory-pre.md)。后者记录的是原版基准结果，真实客户端已跳过，不能代替新实现的接入和可见界面验证。以下为需在主清单补齐或明确引用的项目。可将 AM01–30 整体列为验收依据，无须重复展开每个阈值。

|主清单范围|对应项|核差处置要求|
|---|---|---|
|安装与进程|AM01–03、AM26|**修正行为冲突。** 初稿将“恢复中不接受新调用”与关闭并列。fork/MemoryWorkspace.ts 44–55,59–119 的正常维护和重关联需先排空，再让后到请求等待 barrier 完成后进入新引擎。关闭、未就绪或恢复失败无法继续时才拒绝。验收排队读写不能丢失或读到半切换数据。另注明固定目录空 URL、真实包来源及架构证据、稳定数据根、同一引擎和管理调用隔离，禁止将管理方法扩为 MCP 工具。|
|范围与项目|AM04–05、AM29–30|候选祖先不是自动绑定。未登记搜索可按显式 include_global 带回全局命中，仍需按命中范围 get。缺失路径可按 ID 管理。明确 previous 写失败阻断映射切换、歧义选择及合并代次失效须拒绝，重复请求不能重复改表。保留双边原文件，组内按原身份路由，不猜测去重。|
|写入与回执|AM06–09|保留原版历史和正文引用的字节兼容，核对旧库重启前后请求 ID、摘要、回执与内容。删除初始失败、提交未知、逻辑删除已成而清理 partial 须各测。只有原请求可续清。partial forget 标记错误，有有效数据的 partial search 则不标错误，already_deleted 也不标错误。|
|检索与资源|AM09–11|分清单项异常和总量越界，后者不报残缺成功，直接 ID 操作和待删恢复仍可用。游标绑定全部范围代次，线端分页和警告省略不影响内部一次性星图完整元数据。|
|页面|AM12–18|加列 MemoryBrowser.vue、navigation.ts、aside.vue、directory.ts，覆盖四标签持久状态、目录与终端动作、偏好修复、星图真实交互与失败释放、详情安全 Markdown、归档或恢复的原因、精确请求重试和迟到响应。旧夹具分页与 include global 选择器不复活，协议断言保留。|
|连接与调用|AM19–24|分别核实只读状态、显式开启五工具和 HTTP、启动复查、写配置、追加规则。失败不能伪造后续成功，已成功配置可在重试规则时复用。通用片段无写副作用。全局与项目路径、完整标记块保护、六客户端和双语言需有夹具。明确会话允许受限查询与摘要，文件审计不含参数，双方均排除正文和任意错误。|
|维护|AM25–30|补安全副本、校验清单与上限、锁 inode 不替换、分阶段日志和冷启回滚、提交后清理警告。未知操作只查原结果，不重新恢复。恢复后使在途旧列表和详情失效，后续刷新失败不抹除安全副本或已完成结果。|

**本轮状态为待主清单回填复核。** 七个范围已有对应入口，主清单需纠正正常维护期间的排队语义，并纳入逐项约束。未检查新实现或执行测试。


### 交换修订后复核

已重读主清单修订版，上一节待复核状态已关闭。安装与进程行及 AM25–30 补充条款已将正常维护和重关联期间的请求改为排队，符合 MemoryWorkspace.ts。主清单明确整体纳入 AM01–30，补齐空下载地址与隔离包、管理方法权限、部分结果分类和原版回执双向兼容、当前星图与历史选择器差异、双审计、接入依赖和合并代次复检。接入顺序以 AM21 为准，先核实服务和工具，再写客户端及装规则。

**范围前审通过。** 尚无新实现、旧库双向兼容、真实包、系统进程、可见界面或外部客户端验收结论。此次只核对原版与文档，没有运行测试或访问用户配置和记忆。
