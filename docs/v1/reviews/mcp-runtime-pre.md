# MCP 传输、审批与插件运行

固定原版 `c39c72d` 的入口为 `src/render/components/MCP` 和 `src/main/core/IPCHandler.ts`。`MCPConfigManager` 在独立 `mcp.json` 保存端口、令牌、启用工具、浏览器来源及审批。`MCPRuntime` 可在 HTTP 未启动时从内置目录与已安装插件列工具，只有启动时才构造 `MCPServer`。

| 原版路径 | 行为和恢复 |
| --- | --- |
| `MCPServer.ts`、`httpServerStop.ts` | 默认回环，Streamable HTTP 接受经 Bearer 验证的请求。允许的浏览器来源可完成预检，随后调用仍需令牌。缺失或空令牌拒绝访问；非默认来源需要显式允许。每次请求释放 transport 与 Server，停止关闭活动传输和真实监听。 |
| `MCPConfigManager.ts`、`mcpToolCatalog.ts`、`PluginMCPRegistry.ts` | 运行时目录、启用状态和审批是不同持久选择。设置页的部分审批更新保留其他工具。确认框的默认与取消均为拒绝，允许本次和始终允许用独立结果。异步审批后核对启用、权限和安装代次。 |
| `MCPTools.ts`、`mcpToolMetadata.ts` | 可查询、可安装、可启停与数据库身份分别验证。可启停范围由生命周期注册决定。工具调用进入现有模块 owner 的类型与状态检查。 |
| `PluginMCPRegistry.ts`、`MCPAudit.ts`、插件 worker | 渲染入口和 HTTP 调用使用同一插件 owner。禁用等待已入场任务与实际进程结束，候选工具随代次切换。升级保留插件数据，卸载移除工具。私有插件请求的诊断只记已验证的元数据和结果分类。 |

历史 `cb4b6a7a` 增加插件工具与私有诊断，`ca535f46` 增加浏览器鉴权路径，`7d14d5db` 增加原生审批。固定版六个测试文件共 30 项通过，覆盖真实活动 SSE 的关闭、目录分组及本地化、非法模块/入参拒绝、等待审批期间的权限和代次变化、诊断容量与敏感字段处理。

```sh
./node_modules/.bin/tsx --tsconfig tsconfig.json --test test/mcp-http-stop.test.ts \
  test/mcp-tool-groups.test.ts test/mcp-tool-metadata.test.ts \
  test/plugin-mcp-audit.test.ts test/plugin-mcp-registry.test.ts plugins/tests/plugin-mcp-manifest.test.ts
```

在固定源码归档的隔离副本，用 `scripts/plugin-mcp-runtime-smoke.ts` 实际构建两个版本的 API 2 夹具插件。原版 Electron 后台窗口经 IPC 安装，真实 MCP SDK 通过回环 HTTP 调用同一 worker，渲染和 HTTP 递增共享一个进程。浏览器预检、来源、缺失令牌、暂停服务时等待实际退出、审批后重新确认代次、升级换代和卸载保留数据均通过。`licenseCheck` 与对话框返回值由该原版夹具控制，实测没有操作真实插件或许可。九个检查点通过，夹具退出 0。

```sh
./node_modules/.bin/tsx --tsconfig tsconfig.json scripts/plugin-mcp-runtime-smoke.ts
```

新版本地插件目录已有读取入口。MCP 的监听、配置与工具接入，以及插件安装、升级和实际运行仍待生产迁移。本记录为主 Agent 的原版准备，独立前审待进行。
