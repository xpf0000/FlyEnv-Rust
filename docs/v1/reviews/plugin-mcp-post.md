# 插件 MCP 工具与双通道审计后审

独立审查人 mcp_generation_review，2026-12-16，macOS arm64。基于原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 和本仓库 43b2582f8b402441440243af364804f44d0a474a 之后的工作树，含新增 runtime、audit 和 licensing/market_flow/mcp_flow.rs。对应[插件前审](plugin-host-pre.md) PH21–25 及 [MCP 前审](mcp-pre.md) MCP16、17。初审结论 RECHECK_PENDING。

## 需要复核

1. **PH23 旧审批跨代保存策略。** 已独立实机复现。启用本地正式来源的合成安装，开启 flyenv_memory_store，发出带全新请求 ID 的有效全局写入。停在 pendingApproval 时先将插件关闭再打开。对原弹窗回答 always，answerApproval 返回 true，HTTP 返回 plugin_stale_generation，本次记录未提交。但 getConfig 返回同名工具策略 auto。原因是 crates/modules/mcp/src/approval.rs 的 approve 在 crates/application/src/plugins/runtime/tools.rs 的 dispatch_tool 核对 active 前持久化。原版 MCPServer.ts 的 confirmTool 也先保存策略。建议对代次授权做明确修正，陈旧确认不得替新安装保存自动放行。保留同一安装上始终允许及保存失败仍放行本次的原版语义。新增回环测试须检查磁盘或重载配置与下一请求仍弹窗，不能只断言本次没有写入。
2. **PH21–22 刷新失败清空工具组。** 将独立目录中已启用、已加载的 plugins.json 暂时替换为无效 JSON，mcp.ext.listTools 成功返回仅内置工具。原先的 AI Memory 组消失，HTTP 对原工具返回 tool_unavailable。恢复原文件后再次列出可见。Catalog::tools 用 is_ok_and 合并了读取失败和真实停用，State.tools 只会保留异常或非数组时的上一次结果。建议读取失败时向 UI 传递失败并保留原目录，协议调用仍需实时拒绝无有效授权的工具。原版 PluginMCPRegistry.replace 在候选全部校验通过后才替换，setup.ts 只接受成功且数组有效的结果。
3. **性能观察。** 同一调试宿主内保留 0、4、12 个历史版清单，另有一个启用版。每组预热一次后取 8 次串行请求中位数。listTools 分别约 1.19、2.65、5.79 毫秒，空库全局 search 回环约 3.72、8.64、18.05 毫秒。此为单机观察，无发行构建或持续负载结论。invoke_tool 取目录、capture 及最终授权各扫描完整树，enable 还对五个名称分别查询目录。可以先合并一次设置请求内的重复扫描，保留最终授权和根身份复核。

## 逐项依据

- PH21 与 MCP16。原版 Application.ts、PluginMCPRegistry.ts、PluginManager.ts 和共享声明链。新实现由 AppContext 和 MCP Adapter 共享同一 Catalog，插件工具可在监听前列出。宿主只接受已校验的正式 AI Memory 0.1.5 及固定声明，未执行归档脚本。可用性随本地启停改变，旧名审计归属保留。已覆盖五工具，不能据此确认任意 API 2 动态插件。
- PH22。对照原版 Tools.vue、setup.ts、toolGroups.ts 和本版 src/modules/MCP 的同名 TSX、State、toolGroups、Module 及 src/app/Composition.ts。内置组在先，插件按 ID 分组，所选组失效回退，风险标签与读写策略独立，缺省确认。五工具英文描述均与原始协议描述相等，中文只作用于界面。tools/list 按实时 enabledTools 过滤，协议带三类注解且不暴露内部方法。已有内置工具截图不能作为 AI Memory 插件组中英文同状态截图。本审查未启动 NSH，真实插件组切换、启停、风险审批和工具个数还需实窗验收。
- PH23–24。校验入口限定当前五份 schema，先校验再捕获进程，审批后复查权限及安装。workers::Registry::dispatch 在同一临界区比较进程描述符并核验后发送。普通 once 遇停用重启返回旧代次失败。审核到的实现已区分无效输入、禁用、取消和不确定结果。worker 显式 isError 优先，搜索有数据的 partial 与变更的 partial 处理不同，符合原版 MemoryEngine.ts。退出先停止接收并取消等待，再注销或回收进程。
- PH25 与 MCP17。原版 cb4b6a7a、21b039f3、d2fb77f6、8a718e02 的私有诊断、分组、文件审计和项目未登记错误码。对应 plugins/audit.rs、runtime/tools.rs、modules/mcp/src/audit.rs。会话保留按工具选择的字段，递归排除 content，游标改为存在标记。按归属过滤，共用 200 条上限，行号递增。文件单独投影，空 args，过滤回执、修订及错误码。未注册名不进入内置工具普通审计。当前真实调用传 client 为 None。原版 HTTP 每请求创建无状态 server，当前传输亦将 initialize 与普通请求隔离。身份映射单测通过，未验证真实携带客户端身份的传输。

## 验证证据和复现

原版运行 `cd ../FlyEnv && node --import tsx --test test/plugin-mcp-{registry,audit}.test.ts test/mcp-tool-groups.test.ts`，23 项通过。另核对主实现本轮测试输出，应用 plugins 及 licensing::market_flow 共 56 项通过，MCP 模块 13 项及 admission、MCP 相关应用层 26 项通过。原版首个注册提交 cb4b6a7a，查看了 8a718e02 的诊断差异和当前测试，未将阅读测试计入已运行项。

独立探针用本轮 17:02 的 libflyenv_application-dd73f1fd8504e20c.rlib 链接一次性 Rust 入口，只将逐行请求交给公开 AppContext::request。以 tests/ui/verify-ai-memory.py 的 setup 创建临时数据根，使用同一 debug 适配器、全新临时 HOME、回环动态端口和一次性令牌，全程未操作真实客户端。另见持久回归入口 crates/application/src/licensing/market_flow/mcp_flow.rs。临时探针与目录已清理。

- 五个工具在临时配置中允许自动执行。按顺序 store、search、get、update、旧修订 forget、有效 forget、相同请求 ID 重放、search。读回合成正文，更新后修订为 2。旧修订返回 conflict 和 revision_conflict，isError 为真。重放成功，最终搜索为空。会话行号 1 至 8，无原正文和修改后正文，保留合成标题。磁盘 8 行记录覆盖 5 个工具，均无正文、标题和修改理由。
- 在上述旧审批复现的另一独立根，恢复确认策略，再次等待用户审批时请求 application.shutdown。约 8 毫秒返回，SSE 连接断开，未发现审批等待阻塞退出。此项未覆盖已提交写入中断、长时间维护或系统关机。

## 修正复核

2026-12-16 17:10，工作树仍以 43b2582f 为基线。使用 17:09 生成的 libflyenv_application-9fbb9cf14cb72c1a.rlib 独立回放，上面两项初审缺陷均通过复验。另运行 `cargo build --offline --locked -p flyenv-application` 成功。核对本轮集成输出 56 项通过，持久回归 mcp_flow.rs 已覆盖失效 URL 和令牌、无效目录、旧弹窗 always 和下一次重新审批。

- PH23 的旧代次弹窗回复 always，返回 plugin_stale_generation。getConfig 和临时 mcp.json 均没有新策略，随后请求再次进入待确认队列。正常代次回复 always 后，内存和磁盘策略均为 auto。另将临时 mcp.json 短时替换为空目录模拟不可写，审批后当前请求执行成功，查询可见一条记录，下一请求仍须确认。再测等待审批期间退出，约 8 毫秒完成。此处复验的是审批期间已完成安装切换的情形，未穷举策略持久化与切换同时发生的所有线程交错。
- PH21、PH22 再次将临时 plugins.json 改成无效内容，mcp.ext.listTools 返回错误。State.tools 的异常分支保留 catalog。此时启用工具失败，HTTP 调用返回 tool_unavailable，恢复文件后目录正常列出。实际停用仍移除工具。检查 config.rs 的 enable 已按请求惰性加载一次外部目录，五项共享该结果。单次搜索的多处身份复核仍保留，不据此推断其耗时下降。
- 接入快照的 expectedUrl 和 expectedToken 从 ConnectSettings 传入 MCP 适配器。分别测试过期 URL、过期令牌、仅传 URL、仅传令牌，四种均返回 mcp_config_changed。临时 HOME 内未创建 Codex 配置。沿用无快照的普通客户端调用路径。
- 宿主和接口层的两项返修通过。PH22 真实插件分组及审批视觉验收仍单列，本次按分工未运行 NSH。
