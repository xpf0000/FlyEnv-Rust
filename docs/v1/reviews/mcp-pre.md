# FlyEnv MCP Server 独立前审

审查人 mcp_pre_v1。macOS，原版 FlyEnv 固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，master 干净。新仓库起始 6cb1edb05c5bd721ccde728fc7d3a9330acb102f，main 有 Podman 集成中的改动。独立提取前未读取主清单。只读源码、历史 diff 和回归断言，未联网、启服、调用 MCP 工具或执行测试。下列验收项均待实现后实测。R 指 src/render/components/MCP，M 指 src/main/core，S 指 src/shared。所有路径相对原版。

## 入口、所有权和界面

| 编号 | 归属和依据 | 决策与正负验收 |
| --- | --- | --- |
| MCP1 | src/render/core/AppModules.ts，R/Module.ts、aside.vue、ASide.ts，components/Aside/Index.vue 199、556–603 | REUSE。ai 组 mcp，asideIndex 106，FlyEnv MCP Server，mcp.svg 28px 内距 3，服务与托盘。showItem 显式 false 隐藏，左侧 run、loading、disabled 同步。点击开关不导航，点击行转 /mcp。托盘 show、run、running、disabled 与总运行图标同源。 |
| MCP2 | R/ASide.ts 53–81，components/Aside/groupService.ts，M/MCPRuntime.ts，src/main/Application.ts 852–907、1280–1304 | ADAPT。autoStart 管应用启动，independentService 排除旧版组启停及组运行聚合，二者互不改写，独立模式仍计入总托盘图标。区分启动组可见且有默认组时的专用路由。手动、托盘、组启停均不修改启动偏好。冷启动关闭自动时 listTools、status、stopLoaded、退出均不得实例化监听器。并发启动同一个运行时，出错可重试，退出由应用 drain 并独立回收。 |
| MCP3 | R/Index.vue、setup.ts，src/render/core/Module.ts，style/index.scss 244、2656 | REUSE。soft-index-panel + main-right-panel、mt-3 分段、main-block，按服务、客户端配置、工具、审计日志依次挂载单一页，主 tab 由 AppModuleSetup 保留。侧栏 init 触发 tools、config、status、bridgePath，切页保留共享状态。工具列表取最后一次结果，30 秒清监听，进度 code 200 不是终态。状态/配置/启停走敏感通道，旧响应不得覆盖较新保存。 |
| MCP4 | R/Service.vue、setup.ts 123–212，M/IPCHandler.ts 724–787、1241、1371–1457 | REUSE。version-manager 卡片左标题和圆状态标签，右启动主按钮或停止危险按钮。加载中单飞，启动原版 90 秒超时。停止失败保留实际状态。p-5、说明、顶标表单，依次主机、1024–65535 数值框右控件、只读令牌及重生成、来源标签与提示、自动启动、独立服务、远程复选及橙字。运行时禁主机、端口、远程，来源仅加载时禁用。开启远程要警告确认，取消恢复 false。失败回读实际配置，超时后重查真实状态。 |
| MCP5 | M/MCPConfigManager.ts，R/setup.ts | ADAPT。独立 mcp.json，初始 127.0.0.1、7682，transport.http=true、stdio=false，autoStart、independentService、allowRemote、maskSecrets=false，allowedOrigins=[]，令牌缺失由安全随机生成 32 字符。原版可在运行中重生成，原令牌立即失效。配置按字段合并，approval 逐工具合并，未知/无效补丁不得破坏其他项。私有文件原子更新，拒绝链接越界，敏感值不进通用日志/截图。页面没有 maskSecrets、transport 和 reset 控件。 |
| MCP6 | R/ClientConfig.vue、S/mcpClientConfig.ts、S/aiCliMcp.ts | REUSE。右上小 HTTP/stdio 分段，重挂默认 HTTP + Claude Code。HTTP 依次 Claude Code、Antigravity CLI、Codex、GitHub Copilot CLI、OpenCode、Kimi，小分段、深色等宽可滚动片段和右上复制、分隔线、提示与六个独立写入按钮。URL 无 /mcp 后缀，远程关闭或空、0.0.0.0、::、[::] 用 127.0.0.1。空令牌不生成空 Bearer。Claude 为 http/url，Antigravity 用 serverUrl，Codex TOML features.rmcp_client 与 mcp_servers.flyenv.http_headers，Copilot tools=[*]、type=http、source=user，OpenCode mcp.flyenv remote，Kimi 省略 type。剪贴板只在实际成功后提示。 |
| MCP7 | R/clientConfig.ts、setup.ts 258–274，src/fork/util/MCPClientConfig.ts 和六 CLI 的 addMcp | ADAPT。点击对应按钮不依赖当前片段选择，敏感调用 app-fork:<client>.addMcp，名称 flyenv，OpenCode 为 remote，其余 http，URL 和 token 取保存值。复用每个客户端既有实现和文件归属，保留同级 server、现有配置，失败不误报，60 秒超时或异常为 unknown，禁止自动重复写。用临时 HOME 校验六种实际格式、合并、坏配置和写入失败。 |
| MCP8 | R/ClientConfig.vue、S/mcpClientConfig.ts，M/MCPBridgeManager.ts，configs/plugs.build.ts 60–76，static/mcp/flyenv-mcp-stdio.mjs | ADAPT。stdio 仅展示说明和复制，node + 外置脚本 + FLYENV_MCP_URL、FLYENV_MCP_TOKEN。生产构建将 SDK 打包为单文件，确保 userData/mcp 下真实可执行路径，内容变化更新，不能只复制带裸包导入的源码。桥连接现有 HTTP，转发 tools/list、tools/call、resources/list、resources/read。无令牌/连接失败退出非零且 stderr 不泄密，stdin 结束关两端。在无仓库 node_modules 的干净环境验包。 |
| MCP9 | R/Tools.vue、toolGroups.ts，S/mcpToolCatalog.ts、mcpRuntimeCatalog.ts | REUSE。重挂 fetchTools，内置组即使空也首位，插件按首次顺序和 pluginId 分组、显示名回退 ID，计数随目录更新，选中消失回内置。换行小分段，内容 20px 纵滚，启用区风险/刷新提示、等宽名称、风险标签、说明、开关。下方审批区仅 risky 或非只读，auto/confirm 小分段，缺省内置回退 auto、插件 confirm。内置说明取中英文词典，插件 UI 按 locale、英语、原说明回退，协议英文说明保持稳定。 |
| MCP10 | M/IPCHandler.ts 724–779、R/setup.ts，src/render/core/Plugin.ts，plugins/ai-memory/render/connect-manager.ts | ADAPT。界面列全部可用工具，包括未启用。setToolsEnabled 先校验非空数组、布尔和当前目录中所有名称，再按集合增删，保留其他模块的开关，失败不能部分更新。AI Memory 共用该状态、启动、配置、片段和诊断，connect-service.ts 先按需批量启用，再按需启用 HTTP 和启动，最后并行重读配置与运行态验证，不能覆盖兄弟工具。五个 flyenv_memory_{search,get,store,update,forget} 来自独立插件注册，不能硬编码为第 19–23 个内置。 |
| MCP11 | R/Audit.vue，components/Log/index.vue、setup.ts、tool.vue，M/IPCHandler.ts 1434–1457 | REUSE。module-config 卡片挂载请求 getAuditLogFile，复用公共日志视图和页脚打开、刷新、清空。文件不存在占位和禁用、首次追加、滚动、监听释放、清空后重读。另有 getAuditLog 读取文本的兼容路由。审计仅操作已绑定私有日志，不引入额外系统授权。 |

## 协议、审批和审计

| 编号 | 归属和依据 | 决策与正负验收 |
| --- | --- | --- |
| MCP12 | M/MCPServer.ts 758–940、MCPRuntime.ts，test/mcp-http-stop.test.ts | ADAPT。Rust 运行时拥有监听器、请求传输和未决审批，HTTP Streamable 无会话 ID，每请求独立。默认强制回环，明确 allowRemote 后才用配置 host，绑定成功才报 running。重复启停、端口占用恢复、请求中断、SSE 长连接停止和同端口重开。原用例 300ms 内关闭活动响应并调 close。停止期间禁止迟到批准触发业务。 |
| MCP13 | M/MCPConfigManager.ts 90–116、MCPServer.ts 60–72、777–901，ca535f46 | REUSE。来源必须是无凭据、无路径/query/hash、无通配符的 HTTP(S) origin，规范化去重，非法整批拒绝并本地化错误。先校验远程地址和 Origin，同端口 localhost/127.0.0.1 的 http/https、已允许远程 host 及显式来源可用。无 Origin 的 CLI 仍需非空精确 Bearer。受信浏览器预检按 GET/POST/DELETE 与六个允许头校验返回 204。错误来源或预检 403，错令牌 401 + WWW-Authenticate，按请求回传 Vary、允许来源和暴露响应头，不用通配。 |
| MCP14 | M/MCPServer.ts 134–735，M/mcpToolMetadata.ts，S/mcpToolCatalog.ts、mcpResourcePolicy.ts | REUSE。initialize 的 flyenv 1.0.0 支持 tools/resources，生产根 URL 和既有 /mcp 客户端都测。界面 18 项按共享目录，协议按 buildToolDefs 顺序过滤，两者顺序不同。默认启用 16 项，delete_site、install_service 默认关闭，7 个风险工具默认 confirm。动态白名单同时约束 list 与 call，未知或禁用无副作用，返回 text content + isError。资源 flyenv://services 与 flyenv://sites 分别绑定 list_services/list_sites，禁用后禁止读，成功 application/json。前者显式查询全量可查询模块，空参数工具只读缓存。 |
| MCP15 | M/MCPServer.ts 650–779、MCPConfigManager.ts，src/main/Application.ts 878–891，src/render/util/MCP.ts，7d14d5db | ADAPT。风险工具需原生三选一警告，显示名称、参数与永久策略提示。默认/ESC 取消，允许一次不改设置，始终允许只合并该工具 auto 并通知界面。保存失败不得伪报已记住，本次原版仍允许。弹窗失败拒绝。审批期间关闭服务、撤销权限、换代或目标变化后复核再派发，不将旧授权复用于新资源。 |
| MCP16 | src/main/plugins/PluginManager.ts 671–683，M/PluginMCPRegistry.ts，S/plugin/PluginMCP.ts，M/PluginMCPAudit.ts，src/main/Application.ts 864–891、1064 | ADAPT。目录替换前校验 metadata-volatile、1–32 项、名称/方法/语言及对象 schema，拒绝跨插件和内置重名，失败保留原目录。协议附 readOnlyHint、destructiveHint、openWorldHint=false。校验输入，捕获安装代次和 worker 身份，审批后及实际 dispatch 再查启用、代次、归属，目录无变化不使原调用过期。区分 invalid、disabled、cancelled、unknown、partial 等结果与 isError，不重放变更。 |
| MCP17 | M/MCPAudit.ts、PluginMCPAudit.ts、PluginMCPRegistry.ts，d2fb77f6、cb4b6a7a | ADAPT。内置工具和资源成功/失败均追加 BaseDir/mcp/audit.log 单行 JSON，时间、名称、参数、成功、错误，原版顶层字符串超过 500 截断。审计失败不改变业务结果。避免令牌或敏感正文写盘。插件文件日志仅受限元数据、UUID、修订、耗时及 self-reported 客户端，args 为空，不录请求、响应或自由错误文本。未知和卸载工具沿私有处理，不落入普通参数审计。plugin:diagnostics 内存记录按插件过滤，所有插件共享 200 条上限，重启清空，搜索摘要与变更内容分别按测试投影。 |

## 内置工具与跨模块调用

| 编号 | 归属和依据 | 决策与正负验收 |
| --- | --- | --- |
| MCP18 | M/mcpToolMetadata.ts 1–152，M/MCPServer.ts 134–609，M/MCPTools.ts 283–323 | REUSE。分别照录 queryable 51、installable 49、lifecycle 34、database 7 的有序枚举和用途，协议 schema 和执行端都校验。node、pure-ftpd 可查不可安装，bun 可安装不可启停，dns、ftp-srv 不可作生命周期目标，mcp 不能安装自己。不可根据新版模块总数扩大面。 |
| MCP19 | M/MCPTools.ts 85–110、325–402，M/ServiceVersionManager.ts 78–148 | ADAPT。list_services 省略 flags 或 [] 仅已缓存可查项，无扫描；显式列表先验证全部标志，批量补缺，空数组也是命中，单模块慢不阻塞其他模块。service_status 取 flag，原版兼容数组首项。返回 running、runningVersions、versions 和状态中的 installed 数，按 bin 与服务监管快照对齐。版本保留 typeFlag、version、bin、path、enable、run、num、note、错误、可选 phpBin/phpConfig/rootPassword。maskSecrets 时省 password。复用新版指纹缓存和失效机制，勿让 MCP 衍生第二套版本真值。 |
| MCP20 | M/MCPTools.ts 707–747，ba4cb5c2 | ADAPT。list_config_files、list_log_files 由目标模块各自给出路径和存在状态，不能提供任意文件读取。显式版本优先，原版未找到时用 version/typeFlag 作提示，缺省优先首个运行 bin、启用项、首项。无列表返回 []。文件名含版本和路径不得越出模块管理范围。 |
| MCP21 | M/MCPTools.ts 765–799，M/MCPServer.ts 334–348、592–607 | ADAPT。list_online_versions 投影 version、mVersion、url、bin、installed、downloaded。install_service 须启用并通过审批，重新取在线表精确匹配版本，拒绝空表和外部任意 URL。沿目标模块 installSoft 的原版分发方式，保留已有下载/包管理集成，不额外构建软件。成功刷新该 flag 并发送 service-installed-need-update，返回 installed、result、versions，不自动启动。安装已落盘后刷新失败应保留结果，重试只补刷新。 |
| MCP22 | M/MCPTools.ts 19–32、506–627、689–705，M/ServiceLifecycle.ts，M/ServiceProcess.ts | ADAPT。start_service、restart_service 依 flag 与可选版本选已装且启用项，缺省首个启用项，缺装/禁用不给自动安装。选择和操作都进入同一服务准入和实例串行。重启固定同一对象，停失败禁启动。单实例 nginx/apache/caddy/mysql/mariadb/postgresql/clickhouse/redis/memcached/mongodb 先停其他普通 bin，失败保留旧登记，成功更新 current 去除 note；不误停独立 MySQL 组。保留 OwnedProcess/OwnedService 监管、停止快照、伴随进程、登记代次及过期结果拒绝。 |
| MCP23 | M/MCPTools.ts 628–688、M/MCPServer.ts 370–409 | ADAPT。stop_service 指定版本只停对应实例，缺省处理所有在册实例，无登记尝试首个启用版本的模块安全停止。部分失败返回 isError=true 和 flag/stopped/failed，已停实例清理，失败项仍在状态。禁止按进程名广泛结束。复现 PHP 两版本之一失败、换代旧 PID、数据库伴随进程。 |
| MCP24 | src/main/Application.ts 852–907，src/render/util/{GlobalIPCOn,MCP,mcpServiceStatus}.ts，e24f90b6、f84aed13 | ADAPT。MCP、托盘、UI 共用状态通知，按 flag+bin 和 revision 去旧，前台生命周期已有在途时跳过空快照且不推进 revision，busy 项不覆盖。只有单实例唯一匹配且没有在途行才更新 current。MySQL 按配置路径的组单独同步。另有安装项、站点列表、审批策略三个通知，切页重进仍反映实际状态。 |
| MCP25 | M/MCPTools.ts 111–136、148–258、403–424、480–503、748–763，M/MCPServer.ts 425–590 | ADAPT。list_sites 读 hostList，返回站点身份、路径、别名、类型、PHP、SSL、URL、项目、端口及 envFile 等，maskSecrets 隐去 ssl.key。create_site 必填 name/root，PHP 站点默认 useSSL、autoSSL 开启，五种 Web 端口 80/443，URL 默认 http，支持别名、证书、PHP、重写、反代。update_site 用旧 siteName 精确定位，重命名提取 hostname，按允许字段补丁合并 ssl/port/nginx，保留 mark/bookmark/envFile、phpVersionFull、项目参数等，其他字段不动。delete_site 精确匹配，三者复用站点模块 handleHost，目标缺失无副作用。 |
| MCP26 | M/MCPTools.ts 425–479，src/render/util/MCP.ts | ADAPT。增改删成功后对运行中的 apache/nginx/caddy/tomcat 重启，未运行且首次新增唯一站点时尝试首个已安装 caddy/nginx/apache，再按 num 启动匹配 PHP。按 setup.hosts.write、ipv6 写 hosts，再广播 host-list-changed。保留原版必要和附加步骤顺序，明确已写站点但重载/hosts/通知失败的部分成功，独立后续继续。系统 hosts、SSL、Helper、项目命令均沿原版及新版既有授权边界，在隔离替身验证，不得直接操作用户机器。 |
| MCP27 | M/MCPContextResolver.ts 273–381、546–567、752–834 | REUSE。get_service_exec_info 与 get_database_connection_info 显式版本须已装，缺省按在运行 bin、启用项、首项，空表拒绝。返回 flag、版本、running、bin/path、模块配置/日志；exec 增 phpBin、phpConfig、rootPassword、execHints、warnings。数据库另有 host、port、socket、user、password、notes、warnings、sourceHints。MySQL/MariaDB 密码来自所选版本，缺省 root，其他为 null，maskSecrets 时有值改为六个星号。凭据仅用于明确授权的原有返回，测试用合成值，不进入日志。 |
| MCP28 | M/MCPContextResolver.ts 30–45、211–263、382–432、752–834，8b24415a、445c7173 | ADAPT。首个存在的配置文件优先。MySQL/MariaDB 先 mariadbd 再 mysqld，缺省均 3306 和 /tmp/mysql.sock。PostgreSQL 识别注释、引号、单复数 socket 目录，首目录拼 .s.PGSQL.<port>，默认 5432。Redis 识别 port、dir、unixsocket，默认 6379。MongoDB 27017、Memcached 11211。ClickHouse 在七项枚举内，但该提交缺取端口分支，实际保留 0，必须记录差异，勿凭空推端口；若复用模块真实配置修正，单列原因及断言。 |
| MCP29 | M/MCPContextResolver.ts 180–209、568–715，S/siteRuntime.ts | REUSE。resolve_site_urls、resolve_site_runtime 按 siteName 匹配。换行别名修剪去空，主机名去重。Node/Go/Python/Java Spring Boot 直接项目有 projectPort 时回环 HTTP，SSL 警告；Tomcat/Java other 特殊端口；普通站点 caddy/nginx/apache/frankenphp/tomcat 优先运行、再安装、再默认 Caddy。FrankenPHP 回退 Caddy 端口，默认端口省略，ssl.keyMasked 永远掩码。运行时包含 PHP num 匹配及缺失警告、首选 Web、项目可选字段、管理文件。 |
| MCP30 | M/MCPContextResolver.ts 98–137、382–544、716–750，S/mcpContext.ts | ADAPT。get_managed_file_map 必须有 scope，site 需要 name，service 需要 flag 和可选版本。返回 identity、warnings 和 env/config/log/cert/runtime/data 去重路径、名称与存在标志。站点覆盖 vhost、rewrite、Tomcat server.xml、日志、证书路径、根及项目目录。服务覆盖模块配置/日志、运行 bin/path/PHP、pid、socket 和实际数据目录。所有路径由新版资源所有者给出，不能为凑数创建原版目录。 |
| MCP31 | R 全组件、src/lang/{en,zh}/mcp.json，src/render/style/index.scss，test/mcp-tool-groups.test.ts | ADAPT。需先用原版 Vue、真实祖先和语言 provider 复拍，再对照 TSX 同状态验证。覆盖英语浅色 1200、中文深色 900 及原版最小宽度 800 以上，切换与滚动、键盘/输入法、来源增删、端口边界、确认取消、运行禁用、六客户端片段和 stdio、空目录/切插件/审批、日志无文件及追加。使用合成凭据。macOS 之外、第三方软件构建及未注册的工具不适用。 |

## 历史回归与查漏

- 调查命令包括两仓库 git status、git rev-parse HEAD，原版 git log --all --diff-filter=D --name-only -- '*[mM][cC][pP]*'，git log --all -S 'getCachedFlags'、'setToolsEnabled'、'confirmTool' 和按文件日志，git show 043533fa:scripts/<文件>，检查固定提交实际调用者、历史差异与断言。89a7013d 延迟加载，5e0463d9 缓存查询，ba4cb5c2 模块持有文件清单，82c19959、26cd81b5 伴随进程与陈旧登记，f84aed13 准入和迟到保护，8b24415a 统一旧数据库回退，04feb44b 共用工具开关，21b039f3 工具分组，ca535f46 浏览器验证，7d14d5db 原生审批及增量合并。
- 当前 test/mcp-http-stop.test.ts、mcp-tool-metadata.test.ts、mcp-tool-groups.test.ts，test/plugin-mcp-{registry,audit}.test.ts、plugins/tests/plugin-mcp-manifest.test.ts、test/fixtures/plugin-mcp-runtime-smoke-host.ts、scripts/{renderer-operation-boundaries-test,plugin-mcp-runtime-smoke}.ts。重点回放活动 SSE、旗标边界、空组和语言回退、插件代次、等待审批时禁用/卸载、实际派发二次复核、诊断失败不改变结果、双层审计、浏览器来源/认证组合及始终允许后修改另一项。部分旧夹具仍引用 .mcp-tool-tabs，固定版 Tools.vue 已使用 .mcp-tool-groups 单选组，以实际组件为准。
- 885e2c2b 删除的 14 项脚本最后存在于 043533fa。以下均在 scripts/ 下，除注明外加 .ts。mcp-group-service-test、mcp-lazy-runtime-test、mcp-lifecycle-preferences-test、mcp-render-status-sync-test 核查独立服务排除、冷启动零加载、启停不改偏好和替换时 current。mcp-list-services-cache-test 核查不传/空数组不刷新、指定仅补缺、已缓存空表命中。mcp-regression-test 涵盖安装刷新通知、第一站点跟随动作、重命名和端口合并、PHP 部分停止后保留失败版本、资源白名单和客户端配置。
- mcp-context-parser-test、mcp-context-regression-test、mcp-context-smoke-test 覆盖服务与站点两种 scope、3307 自定义与旧 MariaDB 3306 回退、掩码、PHP 8.4、运行中 Nginx、别名 URL 和路径存在性。ai-cli-mcp-integration-test 覆盖六客户端、嵌套 transport、共享 scope、源文件及空授权头。mcp-i18n-keys-test.mjs 核对工具、审批和说明词典。mcp-smoke-test、mcp-full-services-test、mcp-all-tools-audit-test 涵盖错误令牌、缓存、git 状态、资源、实际增改删、启停安装与审计。不要在用户真实目录直接复跑旧脚本，迁移断言到隔离环境并以作用范围选择消费者。
- 额外追索 043533fa 脚本中未以 mcp 命名的消费者。ai-coding-group-test.ts 固定 ai 分组，toml-unification-test.ts 断言 rmcp_client 和 Authorization 往返，main-process-lazy-bundle-test.ts 断言关闭时不加载服务 SDK。clickhouse-ch-ui-test.ts、clickhouse-service-lifecycle-test.ts 断言清旧伴随 PID 和 stale bin 后才登记新 PID，php-fastcgi-workers-test.ts 断言复用完整安装对象。部分正则在后续重构已失效，应验证语义而非沿用旧函数名。另 0c72227e 清理 7f510231 的 tmp/mcp-{client-write,files,list-services,quick,service-status}-test.ts，系早期手工探针，不作为现行协议依据。
- 核差待办。主清单须分别说明资源与工具缓存差异、插件/记忆共享目录、stdio 生产包、ClickHouse 端口原版缺项、审批增量以及依赖尚未完成的站点/托盘/插件集成。此前审仅提取范围，未作实现或平台通过结论。

## 主清单核差

mcp_pre_v1 在独立提取后读取[主清单](../modules/mcp.md)，比对固定原版 c39c72d。主清单明确将本页 MCP1–31 逐条纳入验收，前述核差待办按以下口径关闭。

- MCP1–11、MCP31 对应入口、配置与界面。主清单的自启指 FlyEnv 应用启动时按偏好拉起 MCP，不新增系统登录项。令牌在服务表单只读且可重生成，复制按钮对应客户端片段。工具组单选切换目录，组内逐项开关，批量启用由共享接口及记忆插件使用。六种客户端已有配置和刷新由对应适配器重读验证。保留 stdio 独立生产包验证。
- MCP12–17 对应传输、权限和生命周期。默认拒绝指确认框的默认按钮和取消路径。允许一次不持久，始终允许增量合并并回填，不能覆盖其他工具。确认后再次检查权限和代次。插件诊断与文件审计分开验收，记忆插件与内置模块共用目录和启用状态。
- MCP18–24 对应工具和资源。按 51、49、34、7 四组旗标分别验收，区分缓存空表、缺项刷新、完整资源查询。保留安装后刷新、部分停止、替换时登记与旧回调防护，沿用现有版本缓存和进程监管。
- MCP25–30 对应站点和运行时解析。首站点跟随动作、Hosts 和站点刷新、ClickHouse 原版返回端口 0 的缺项均已明确。托盘、组启停、站点及插件若尚未接入，后审须逐项保留未验状态，不能凭页面或模拟调用结案。

前置范围审查结论 APPROVED。此结论仅覆盖迁移范围和差异处置。实际实现、协议调用、原生窗口、历史回归和发行包证据待后审。
