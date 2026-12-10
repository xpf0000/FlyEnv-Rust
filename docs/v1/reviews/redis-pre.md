# Redis 正式模块独立前置调查

独立 reviewer ui_pre 先从原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的注册、界面、fork、运行时、消费端和历史断言调查，再对照新版现有实现。本记录列出可分别实施及验收的行为。调查阶段未修改 Redis 的生产文件。

| 工作包 | 原版入口与实际行为 | 正式入口验收 |
| --- | --- | --- |
| 注册、版本选择与服务 | `src/render/components/Redis/{Module.ts,aside.vue,Index.vue}` 在 cacheAndQueue 排序 11，提供侧栏、托盘与组控，正文依次 Service、Version、Configuration、Log。服务页可选择已发现版本，栏开关与页面导航独立；启用 Commander 使用实际运行版本。 | 正常启动即可进入已完成的 Redis 功能；手动切版本、单实例启停/重启、托盘/组动作与进程状态一致。切走页面不会终止任务，退出只处理自有进程。正式版本发现复用 A8 缓存、用户配置目录、选定可执行路径和备注。 |
| 发现、平台版本源 | `src/fork/module/Redis/index.ts` 的 allInstalledVersions 探测 redis-server 或 redis-server.exe，按探测结果去重、报错、排序。Redis 未开启 hasStatic；公共 `VersionManager/index.vue` 在 macOS 提供 Homebrew 与 MacPorts，Linux 提供 Homebrew，Windows 强制显示静态表。macOS/Windows 官网入口指向 redis-windows releases。Homebrew 包含 redis 及版本公式，MacPorts 按 redis 数字后缀及描述过滤。Windows ZIP 与真正的 redis-server.exe 分别决定已下载、已安装。 | 使用真实 source/provider 的目录、安装、卸载、进度与终端。平台没有对应工具时给出真实缺失状态。Windows 核对归档的实际目录布局、目标身份与受管卸载。真实原版证据支持各自平台的来源，不能给 Redis 套用 Nginx 的 macOS 静态源。 |
| 配置、默认值与历史数据 | `Redis/Config.vue`、fork 的 getConfigFiles、initConf/_initConf 和 `static/tmpl/{macOS,Linux,Windows}/redis.conf`。主版本 N 对应 redis-N.conf、redis-N-default.conf、db-N/、redis-N.log；模块 pid 文件为 redis.pid。首次准备生成当前及默认配置和数据库目录。原版模板默认 6379，RDB 保存条件 900/1、300/10、60/10000，dbfilename 为 dump.rdb，appendonly no。缺少当前版本时配置路径为空。原版页面补初始化发送仅 version，fork 校验 bin；须覆盖“只打开配置、尚未启动过”的真实入口。 | 根据当前版本打开相同 major 的文档和独立默认副本；切换 major 不串草稿。同一 major 的小版本切换按原版共享配置。已有配置和用户数据副本不得因初始化/卸载覆盖。用独立根、临时端口验证写入、保存、关停、重启后读取同一键，其他 major 的数据隔离。 |
| 公共 Conf/Log | `Redis/Config.vue` 的字段依次为 port=6379、timeout=0、maxclients=10000、databases=16、requirepass 为空、maxmemory=0；草稿开关、说明及工具条复用公共 Conf。日志页 `Redis/Logs.vue` 直接显示选中 major 的服务日志；fork.getLogFiles 另外向工具消费者提供 Commander stdout/stderr。 | 编辑成功与失败、立即保存、外部冲突、含空格/引号的值与注释、取消重载；验收日志空/缺失、追加、清空、版本切换与定位。密码配置只在隔离用例中使用，证据避免包含凭证。 |
| 服务生命周期及权限 | 原版 Unix 使用所选 bin 与该 major 的配置启动；Windows 将配置副本放在 bin 旁，以相对文件名启动，对 daemonize 后父进程提前退出有真实进程确认。同一服务停止合并已确认的 Redis 和 Commander PID，companionOnly 分支只回收面板；清理失败传播。Helper 固定契约与 Darwin 测试限制通用 chown/停止方法，源码存在不能代替平台准入。 | 现有前台监管保留已验证的归属检查；如适配旧 daemonize 配置，需说明过程与数据等价性，不能只看父进程、端口占用或任意同名 PID。占用、迟到回调、停止/退出失败及共享终端隔离分别断言。 |
| Redis Commander | `Redis/Index.vue` 仅在有运行的 Redis 时显示入口。`RedisCommanderPanel.ts` 强制刷新 Node 安装列表，要求所选 Node，查当前运行 Redis，避免重复打开；`RedisCommanderRequest.ts` 只传 Node bin 和 Redis 版本。fork 的 `RedisCommander.ts` 管私有安装、首次提示、回环连接、读取实际端口/认证配置、健康探测、短时自动登录、单飞打开与停止、失败回收、残留状态恢复。 | 单独工作包依赖 Node 发现及运行时、受控安装、外部浏览器和模块退出协议。覆盖无 Node、扫描失败、没有运行 Redis、首次安装、复用、并发打开、打开中停止、错误凭证、端口占用、非自有进程和退出清理；日志和通知不暴露票据。 |
| 外部消费者 | `src/main/core/{MCPTools,MCPContextResolver,mcpToolMetadata}.ts` 的安装/服务/数据库上下文使用版本、配置、日志和 db-major 实际目录；可用时提示同目录 redis-cli。`src/render/components/Podman/compose-build/{Redis.vue,Form/Redis.ts}` 是容器 compose 入口。 | 正常受控模块接口提供真实资源身份和状态。CLI 和 Commander 的独立运行条件分别验收。MCP 元数据、Podman 生成配置各自归属相应工作包，保持可追溯，不作为 Redis 桌面服务已完成的证据。 |

## 历史断言与现有 harness

原版历史 8f6685c0 建立 Commander 运行契约，afddf9c3 联动停止，51108d6d 修残留，8a7d6544 加固生命周期，e9fa30b1 收窄 IPC，fd0461b2 增加自动登录。`scripts/redis-commander-test.ts` 和 `scripts/redis-commander-panel-test.ts` 可在 043533fa 读取，885e2c2b 删除。已读断言包括翻页重入只有一项请求、依赖扫描失败不能复用旧 Node 选择、运行服务缺失、安装提示/监听收尾、取消未终结启动、端口/进程归属和短时票据。本次未执行这些历史测试。

新版正常组合根 `src/app/Composition.ts` 使用 redisNavigation；`crates/application/src/composition.rs` 在 FLYENV_ARCH_REDIS=1 时注册真实模块。隔离 harness 使用 `src/modules/Redis/Module.tsx` 与 `crates/modules/redis/src/{lib,config}.rs`。它验证 A8 发现、单个 redis/instance 下受控前台运行、RESP、版本冲突及日志/终端隔离，默认临时端口，禁用 RDB 与 AOF，额外显示 Terminal 标签。现有证据无法覆盖正式 Version 页、major 数据目录、完整真实配置、持久化和 Commander。本轮处于前置调查阶段；正式注册应等待相应业务及真实回归。

## 首个子包的实施前门槛

与主代理逐项对照后，双方将正式注册、版本渠道、服务和数据持久化、Commander、组控/托盘和 MCP/容器消费者分别跟踪。完整 Redis 暂无前置通过裁定。当前只核对 major 配置、模板、日志与已有 harness 兼容的策略。完整实现前须落实以下可证伪断言。

1. 由 Redis provider 根据选中且已发现的版本解析 major、配置、默认副本、数据目录及日志；不要在 UI 拼接受控路径。首次打开配置、启动服务两条路径均能初始化同一 major，同一 major 的并发请求不能部分覆盖文件。默认值来自指定平台模板，一次初始化后重复打开保留用户修改。分别测未选版本、合法多段版本、两个 major、同 major 两个版本与初始化失败，避免相邻 major 的目录或草稿串用。
2. 在用户授权的临时副本中分辨未初始化、旧版已有内容、已生成的主配置缺默认、正在使用或无归属的目录，禁止因缺少一项就替换整套数据。核实默认副本的实际写入时机及来源；适配 pid、log、db 等私有路径，保留普通配置内容与已有 RDB/AOF 文件。若遇当前监管不支持的旧配置，须在正常入口报告具体限制。保留默认模板恢复后仍须显式保存的语义。
3. 在正常文档路径用独立读取观察保存修订；切版本期间完成的异步加载/导入不能更新新文档。区分“实际无文件”“已有零字节文件”“权限失败”。Redis 的日志页与工具接口读取同一 major 的实际日志，Commander stdout/stderr 由其独立伴随进程工作包衔接。写失败不提前报告服务已应用。
4. 对 A8/架构 harness 保留原有隔离根、受限的临时配置、临时端口、RESP 和退出验证，让旧 harness 继续验证对应安全假设。另建正式 major 业务 fixture；两者均在临时根运行。正式持久化数据的验收归随后的服务与数据子包，不能把禁止持久化的 harness 当作真实数据重启证据。
5. 该子包后审应含模板样本、三种平台分支归属、两个 major 的实际目录/文件与操作前后对照、旧 harness 回归、默认/导入后立即保存、离页迟到、缺失/空日志和失败。未实测平台据实标记。首段证据完成及其余工作包分别通过后，再按主代理的产品准入条件审正式注册。

本次仅做范围及策略审查，W1 对照结束前不改 Redis 生产行为。
