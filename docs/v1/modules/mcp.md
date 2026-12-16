# FlyEnv MCP Server（macOS）

基准为 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。下列范围和[独立前审 MCP1–31](../reviews/mcp-pre.md)逐条共同验收。暂未计入已接入数量。

## 入口、配置与界面

- 从 src/render/components/MCP 的 Module.ts、ASide.ts、aside.vue、Index.vue、setup.ts 转写。ai 分组 106，服务和托盘入口，模块显示偏好、组启动和运行态聚合、登录后自启与独立服务分别处理。侧栏、服务页与实际监听器同步，冷启动不提前创建服务、执行工具或扫描版本。
- 按 Service.vue、ClientConfig.vue、Tools.vue、Audit.vue 逐页保留控件、文案、初始化与事件顺序。服务启停单飞、实际地址、端口、令牌更新和复制、远程确认与来源列表。独立 mcp.json 保护写入，默认 127.0.0.1 端口 7682，首次生成随机令牌。沿用浏览器来源限制和可选的输出掩码。
- 默认 HTTP，Claude Code 在先。对照 shared/mcpClientConfig.ts 与 fork/util/MCPClientConfig.ts 复用六个 CLI 的注册逻辑，区分未安装、无效文件、已有其他服务、刷新和已配置状态。手工配置片段、真实写入与客户端重读分别验收。stdio 按 MCPBridgeManager.ts 和正式构建产物验证可用性，不能依赖原版源码树或开发机的 node_modules。
- 工具组、风险提示、审批策略、组开关及失败回滚对齐共享目录和 IPCHandler，动态目录兼容插件/记忆注册变化。公共日志页支持缺失、刷新、定位和清空。原版真实 Vue 同状态双语复拍用于 AppKit 验收。

## 传输、权限和生命周期

MCPRuntime、MCPConfigManager、MCPServer、MCPLifecycle、MCPAudit 和 PluginMCPRegistry 是主依据。服务归应用持有，模块只持有页面会话。停服、应用退出、异常启动和监听失败都应停止接纳并释放监听、传输、审批及订阅。再次启动可用，过期回调不能覆盖新状态。保持现有监督方式。按无状态 Streamable HTTP 处理根地址和原测试的 /mcp，验证 initialize、工具与资源发现、调用、读取、断开与重开。按 ca535f46 保留回环默认限制、来源精确匹配、预检方法及请求头范围、Bearer 和错误状态。审批继承 7d14d5db，默认拒绝、单次允许与永久允许，执行前再次检查所属注册和可用性。插件代次、隐私和审计按 cb4b6a7a，记忆服务及双审计按 9bc08553、d2fb77f6。不得将真实令牌和用户机密写进记录、诊断或截图。

## 工具和资源

- 对照 MCPServer.buildToolDefs、mcpToolMetadata、mcpToolCatalog、mcpResourcePolicy，验证 UI 与协议两种顺序、18 个内置工具、16 个默认启用和 7 个风险审批默认值。查版本、可安装、生命周期、数据库分别沿用原枚举，不能从注册数量推导。
- MCPTools 与 ServiceVersionManager 的空 list_services 仅查缓存，指定旗标批量查询和 flyenv://services 的完整资源查询分开测。service_status、配置和日志列表、在线版本、安装、启停、重启及停止全部沿用实际版本身份、包管理器与现有监管。保留稳定缓存、失败传播、跳过条件、部分结果和跨页状态同步。
- 站点列表、创建、更新、删除按 MCPTools 及 src/render/util/MCP.ts 验证首增、域名与别名、配置生成、Hosts 和对应服务器刷新。MCPContextResolver 负责数据库连接、服务执行环境、站点运行时和 URL、受管文件映射。保留原版 ClickHouse 端口缺项的可追踪差异。对照托管边界逐项验证，测试使用临时数据与隔离回环。
- 回归来源包括 885e2c2b 删除前的相关脚本、现存 test/mcp-http-stop.test.ts、原插件与 AI 客户端回归，详见前审。协议和 GUI 的一键配置必须实际请求模块或客户适配器。服务的审批、审计、工具失败和资源映射均需独立复核。
