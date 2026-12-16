# FlyEnv MCP Server（macOS）

基准为 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。下列范围和[独立前审 MCP1–31](../reviews/mcp-pre.md)逐条共同验收。已有正式应用入口，逐项证据见[macOS 记录](../evidence/macos/mcp.md)，[后审](../reviews/mcp-post.md)未关闭。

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

## 当前实际边界

- 51 个查询标志中 Git 原版返回空数组，其他 50 个已注册安装查询。无 flags 时只看有效缓存，指定 flags 时走既有查询接口。49 个在线标志中 27 个通用版本提供者、Git 空表、n8n 的专属 npm 查询。n8n 安装目前须经现有 npm 页面完成，不将打开终端当作安装成功。
- 尚缺 20 个通用静态版本接口。原版有非 Windows 目标的为 caddy、perl、rabbitmq、tomcat、elasticsearch、frankenphp、java、mailpit、meilisearch、minio、typesense。apache、mongodb、postgresql、python、redis、ruby、mariadb、memcached、mysql 的原版检查只发现 Windows 目标，待核实 macOS 实际目录响应。保持包管理器原有职责，不在本项目为这些软件增加编译逻辑。只返回确有来源的 mVersion、bin、downloaded。
- 服务与项目服务分开。RoadRunner、Swoole CLI 的项目绑定，数据库多实例，托盘入口、应用退出及站点系统写入仍需真实联验。插件目录和 AI Memory 工具的完整路径取决于 PH01–25。现有 18 个内置定义不代表 18 种调用的所有分支均已完成。

### MCP16–17 增量

[原生插件接入](plugin-host.md)已通过 AI Memory 五工具目录、启停撤销、真实回环、安装代次、会话与文件日志分离。控制台使用同一 MCP 实例刷新工具目录，获取失败保持上一次 UI 列表，协议端不能执行失效工具。oneClick 的可选 expectedUrl 与 expectedToken 用于保证准备和写入使用同一配置。此前未传这两个字段的调用保持原行为。
