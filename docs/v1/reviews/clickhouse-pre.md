# ClickHouse 原版独立迁移审查

原版固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`（FlyEnv 4.21.2），macOS arm64。审查依据为原版工作树、Git 历史及官方发行元数据。审查期间未读迁移方主清单，未改任何仓库。第三方二进制仅查询元数据，未下载或执行。

## 页面与公共操作

| 行为 | 原版依据与判定 |
| --- | --- |
| 模块入口 | `src/render/components/ClickHouse/Module.ts` 为数据库组、支持服务和托盘。 `aside.vue` 使用共享侧栏和版本开关。原版另有平台分支，本次只继承 macOS arm64。 |
| Service | `Index.vue` 共四页，依次为 Service、Version Manager、Config、Logs。Service 从共享 `ServiceManager/index.vue` 取已安装表格与启停。只有任一已安装行在运行时显示 `tool-left` CH-UI 按钮，绿 `#01cc74`，图标或旋转状态 20 × 20，左边距 10。 |
| CH-UI 反馈 | `ChUiPanel.ts` 按模块保存 opening 状态，跨换页/组件重挂载，重复点击抑制。IPC 中途的 `code=200` 属进度，不是失败。终态成功且有 URL 才外开浏览器。终态失败展示消息并释放操作与监听。 |
| Version Manager | `Index.vue` 显式启用 Static、关闭 Homebrew 与 MacPorts，SDKMAN 共用默认关闭，右侧原版发布页为 ClickHouse Releases。公共版本页提供加载、刷新和安装状态。原版包管理器发现路径与 UI 安装来源是两条边界。 |
| Config | `Config.vue` 原样层级 `module-config h-full overflow-hidden flex flex-col` → `app-base-el-card flex-1 overflow-hidden` → 文件单选、共享编辑器及共享工具栏。先 fork `initConfig`，默认 `config.xml`，可切换 `users.xml`。编辑器以文件路径为 key，语言 XML，同行 `.default` 供公用恢复，隐藏共用命令区域。 |
| Logs | `Logs.vue` 共享日志编辑器和工具栏，以路径作 key。固定顺序为 `server`、`error`、`start-out`、`start-error`、`ch-ui-start-out`、`ch-ui-start-error`。前四分别是 `log/server.log`、`log/server.err.log`、`log/server.start.out.log`、`log/server.start.err.log`，后两个是 `ch-ui/log/ch-ui.start.out.log` 与 `ch-ui/log/ch-ui.start.err.log`。初始选第一项，原选项无效才回第一项。 |
| 视觉依据 | 直接从以上 Vue、共享组件及类名迁移。截图验收需在原版最小宽度及以上，并以同主题、语言、安装和运行状态比对。此盲审未生成运行截图。 |

## 安装、发现与许可

- `src/fork/module/ClickHouse/index.ts` 与 `src/fork/module/Base/index.ts` 的唯一 ClickHouse 在线版本入口走 FlyEnv 静态版本代理 `POST https://api.one-env.com/api/version/fetch`，macOS arm64 行请求字段为 `{"app":"clickhouse","os":"mac","arch":"arm"}`。共享层用代理设置及 30 秒请求上限。审查实查返回 `code=200` 五行，三个 stable 和两个 lts，全部指向官方 `ClickHouse/ClickHouse` GitHub Release 的 `clickhouse-macos-aarch64` 裸二进制。可重试来源错误，保留上游版本目录名里的 `-stable` / `-lts`。同一行的显示/探测可用短数字版本，不能凭短字符串误归属其他安装。
- 原版缓存 `<Cache>/clickhouse-<version>`，目标 `<AppDir>/clickhouse-<version>/clickhouse`。macOS 复制裸资产，加 0755，用真实 `clickhouse --version` 验证，验证失败清理落位文件。共享 `Base.installSoft` 尝试复用缓存、推送下载进度、最终按目标是否有效收束。源码分支包含 Linux 归档处理，与本次无关。发行验证应检查架构和官方供给的完整性元数据，实际执行版本验证应位于已验证资产之后。
- `versionLocalFetch` 搜索用户配置目录、应用版本目录、默认常见根及其 bin、Homebrew Cellar 路径（缓存子目录）、MacPorts `/opt/local` 路径与解析过的 `which clickhouse`。经实路径及共用去重，逐一从 `--version` 的数字版本识别并排序。探测失败的候选可显示错误但不予启用。外部已装版本可运行，两个包管理器的在线安装页和全局 package service 均非 ClickHouse 模块功能。
- ClickHouse 官方源码许可证为 Apache-2.0，随实际捆绑的发行件检查 LICENSE / NOTICE；原版 FlyEnv 的顶层 LICENSE 为 BSD-3-Clause，而 package.json 元数据写 MIT，迁移源码需保留顶层许可证及相关作者声明并记录冲突。CH-UI v2.35.0 Community 为 Apache-2.0，Pro 文件为 BSL-1.1。BSL 原文分别规定再分发权与须醒目展示许可证、生产环境使用 Pro 须许可，不能将有 Pro 的官方预编译整体当作 Apache-2.0。沿用官网按需取件可保持原版产品边界，FlyEnv 发行候选需列出组件出处、所选版本及许可证。 [ClickHouse LICENSE](https://github.com/ClickHouse/ClickHouse/blob/master/LICENSE) [CH-UI v2.35.0 许可布局](https://github.com/caioricciuti/ch-ui/blob/v2.35.0/LICENSING.md) [CH-UI v2.35.0 BSL](https://github.com/caioricciuti/ch-ui/blob/v2.35.0/LICENSE.BSL)

## ClickHouse 身份、配置与工具

- `ServerPath.ts` 用 `<runpath>/server/clickhouse`；同一模块的版本共用配置、数据和日志。版本身份独立用于管理当前实例。原版正常启动先最佳努力链接选中版本，停止已有实例及 CH-UI，初始化配置，再以所选裸二进制执行 `server --config-file=<config.xml>`。设置语言环境、记录启动两路输出，等待约 3 秒并识别实际工作进程或受管 watchdog 根，随后才登记运行状态。
- 首次创建私有目录、`data/`、`log/`、`config.xml`、`users.xml` 及各自 `.default`。配置默认 HTTP 8123、native TCP 9000、127.0.0.1、日志 information、10M × 3 轮转。data、tmp、user_files、用户 XML 有明确目录。默认用户 `default` 初始空密码，用户 XML 以 `::/0` 为用户允许网段，服务的默认实际监听约束来自 `listen_host`。默认 profile、quota 均存在。原版的 CH-UI 只有连接地址和名称，没有替用户设密码或开启 XML 用户 `access_management`。
- `initConfig` 在现有文件上只修复 trim 后完全等于旧 FlyEnv 无 profiles/quotas 模板的 `users.xml` 与 `users.xml.default`，两个文件分别判断。现有 config 一律保留，现有自定义用户 XML 即使缺 profile 也不应猜测修复。读取失败与写入失败传递为实际配置/启动异常。
- 原版 fork `lifecycle.ts` 的每版本 PID 文件为 `<BaseDir>/pid/clickhouse-<MD5(bin 路径)>.pid`。原版按该文件、旧通用记录与当前登记的候选来判定。进程快照的一个确切目标二进制或可证明指向它的 `clickhouse-watchdog` 为真实根，确认后纳入其完整子树。renderer PID 只给候选，PID 复用后仅匹配某个孩子不足以授权。只向已归属根发 SIGINT，等待所包含的进程实际退出，上限 10 秒。不可读/不匹配的活候选保留记录，停不掉不能把文件当作成功删除或继续启动。空记录和确认不存在的记录可清理。旧登记确已不存在时，通过 `APP-Service-Stale-Bins` 按 bin 清掉快照登记，普通界面和 MCP 都完成替换前清理，避免用 PID 清掉新登记。版本切换会先尝试停伴随工具，失败阻断后续。精确单版本停止以及模块退出的停止入口各有所有权和记录清理路径。
- 通用 MCP 允许 ClickHouse 服务查询、启停/重启、线上版本与安装、日志及配置列表。 `MCPContextResolver.getDatabaseConnectionInfo` 的原版允许名单含 ClickHouse，实际没有 ClickHouse 分支；所以返回默认 `host=127.0.0.1, port=0, user=null, password=null`，有配置和日志信息但不解析 ClickHouse 身份。ClickHouse 浏览器 SQL、安全权限与初始认证属于上游 CH-UI，通过它本身的 UI。原版没有 FlyEnv 专属 ClickHouse SQL MCP 工具，不能根据新版 CH-UI 自带的 MCP 扩大本模块范围。

## CH-UI 伴随进程

- `chUI.ts` 选择官方 `releases/latest/download/ch-ui-darwin-arm64`。初次下载缓存 `<Cache>/ch-ui-darwin-arm64`，复制 `<AppDir>/ch-ui/ch-ui`，0755，调用 `ch-ui version`，验证失败删除落位文件。原版重复使用已落位文件。实查官方 latest 元数据为 v2.35.0，提供该文件 SHA-256 `5e89fd020c744afd39f7ef6b6ad5ac060e6210f72412ac73d4bd88f504f33c6e`，应绑定所选 tag、asset 与 digest，不能把动态 latest 标识与一个常量散列混用。 [CH-UI v2.35.0 Releases](https://github.com/caioricciuti/ch-ui/releases/tag/v2.35.0) [官方 API 元数据](https://api.github.com/repos/caioricciuti/ch-ui/releases/tags/v2.35.0)
- 配套私有工作目录 `<ClickHouseDir>/ch-ui`，PID `ch-ui.pid`、YAML `server.yaml`、SQLite `data/ch-ui.db`。YAML 首次生成并保留现有内容。模块每次启动从当前 ClickHouse XML 第一处字面 `<http_port>` 读取 1–65535 间的整数，默认 8123。YAML 有 3488、回环应用 URL、SQLite 路径、数据库 URL 和名称 `FlyEnv ClickHouse`；命令通过参数传新 URL 和名称，覆盖 YAML 旧连接地址。
- 原版后台命令为 `ch-ui server --config <server.yaml> --port 3488 --clickhouse-url <loopback DB URL> --connection-name 'FlyEnv ClickHouse'`，保留伴随 stdout/stderr。独立 PID 归属确认后复用，启动走相同管理机制，稳定等待约两秒。成功打开 `http://127.0.0.1:3488`。退出或数据库停止时清理准确的独立 CH-UI 根及完整子树。应用退出有仅做 CH-UI 清理的 `uiOnly` 参数，不把它登记成数据库行；即使 DB 候选已不在也要独立清理伴随子树。错误传播并保留可重试 PID。
- 上游 v2.35.0 `server` 明确绑定全部接口，`app_url` 只是外部生成 URL，原版浏览器用回环地址不能证明监听限制。同版本 `desktop` 可指定 `--host 127.0.0.1 --no-browser --port 3488` 并复用私有配置、连接参数与数据文件，有意收紧监听时需用实际宿主测身份、端口、前台进程收尾及外开浏览器。CH-UI 登录使用 ClickHouse 用户与密码，首个管理账户流程由 CH-UI 处理，FlyEnv 不会预填密码。此审查未测试默认空密码是否可直接完成新版 CH-UI 登录，更不应自动启用其他认证方式或扩展开关。 [CH-UI v2.35.0 启动与认证文档](https://github.com/caioricciuti/ch-ui/blob/v2.35.0/README.md) [CH-UI v2.35.0 监听实现](https://github.com/caioricciuti/ch-ui/blob/v2.35.0/internal/server/server.go)

## 已查历史断言与迁移验收证据

| 证据 | 应保留覆盖 |
| --- | --- |
| `37781ee9`、`5a950451`、`c56699c4`、`28d067b7` | 静态裸资产验证与异常删除。文件初始化先于 Config 页面进入编辑；切换 XML 不带入前一文件缓冲。精确旧模板升级，保留手工内容。 |
| `a9ce81ed`、`82c19959`、`e86faa0f`、`bf931f98`、`559fdd56` | CH-UI 正确发布名/版本命令、动态 HTTP 端口与回环路径、独立停止、进度与最终码、跨换页运行状态，以及失败重试。 |
| `4040a7a1`、`7292e3a1`、`7e488b1c`、`dc0a5996`、`26cd81b5` | 模拟两版本进程、watchdog 孙子、同名第三方、复用 PID 和完全消失根。证明停止只授权目标树，确认已退出再清理本版本，按 bin 退休失效登记后再确认 UI 和 MCP 的新记录。 |
| `16daecf5`、`e583eb43` | 日志六路有序，切换按路径重新加载，空日志与已存在日志使用公共日志行为。 |
| `885e2c2b^` 历史树中的 `scripts/clickhouse-config-page-test.ts`、`scripts/clickhouse-ch-ui-test.ts`、`scripts/clickhouse-service-lifecycle-test.ts` | 读取过的原回归包含临时目录配置初始化、源结构匹配和模拟快照，部分测试在之后清除。它们为行为合同提供历史证据，未在本次盲审执行，不能代替真实进程验证。 |

实际验收建议使用无宿主业务的 macOS arm64 隔离数据目录。先记录发行件版本与官方资产散列，再从正常前端执行发现、安装、启动和停止。通过宿主进程树与监听项、回环 `/ping`、裸二进制 `client` 执行 `SELECT 1` 核对两类 ClickHouse 端口；再验证自定义 HTTP 端口、配置保留、CH-UI 首次浏览与重复打开、登录时正确/错误凭据、CH-UI 停止后监听和 SQLite 的预期情况。另测被占端口启动失败、失效安装缓存、临时 XML 写失败、不匹配 PID、停止失败维持记录、同安装不同路径与可复用状态。在正常桌面入口验证中英四页与选择日志的同态截图。固定版本上游只读资料和原版行为已核，候选包签名、真实监听、浏览器登录、宿主进程清理、视觉等须由后续验收提供实际证据。

独立 reviewer `rustup_page` 在交付盲审后与 [CH1–6](../modules/clickhouse.md) 核对，允许进入实现。补入初次未选版本落到 Version、七列服务表、CH-UI 精确复用和失败阻断切换。两组 [30 张原版图及 DOM 度量](../evidence/macos/original/clickhouse/README.md) 已实跑。

## 单目标增量前审

独立 reviewer `/root/pre` 先从固定原版提取 CH1、CH2、CH3、CH4、CH5、CH6，再核实本页与模块清单。确认 2–5 段本地横幅、仅静态发布、错误行、用户模板、按进程身份清退、面板等待及 MCP 空凭据语义。历史 26cd81b5 先清理旧状态再登记，e86faa0f 区分进度与完成。对照 885e2c2b^ 的三个已删脚本，保留业务断言，旧 ProcessKill 名称不作为实现约束。切换晚期失败由用户修正重试，原版没有自动数据回退。允许进入生产实现。

补审确认同一模块生命周期内对已使用路径校验设备与 inode，移走后打开编辑器不自动重建。允许明确更改 XML 路径及首次接入独立副本。通过后实现于 873289da。

## 静态表探针刷新后的历史消费影响复核

独立复核人 pre-static-consumer-independent。公共探针修改后，门禁按本目标验收记录识别出以下历史依赖。本节此时补记复核计划，不追溯认定为本轮实现前已审。以 acbbfddc 为本轮起点，相关文件起点无未提交修改。固定原版及原审范围不变。

tests/ui/StaticVersions.test.tsx 对无删除授权的 External 行改验不显示 Unmanaged 且卸载禁用。此次复核不授予旧目录删除权，不扩展本模块业务。正向沿用原验收的功能观察，反向核对取消、失败或其他独立边界。下列断言均取自 3cca3746 冻结的本目标 checks。引用原证据只说明原场景，不能替代新探针或作为本次重跑的声明。

PARITY {"target":"module.clickhouse","behavior":"CH1","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["UI","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/ClickHouse/Index.vue","expected":"首次打开服务页显示已装版本，页面沿用公共入口且不提前创建数据库目录","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 CH1 冻结业务观察","forward":"CH1.core.entry","reverse":"CH1.core.scope","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}
PARITY {"target":"module.clickhouse","behavior":"CH2","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["UI","NETWORK","FILESYSTEM","CACHE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/ClickHouse/index.ts","expected":"下载校验后发布，取消不发布，卸载保留配置、缓存和数据","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 CH2 冻结业务观察","forward":"CH2.versions.change","reverse":"CH2.static.cancel","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}
PARITY {"target":"module.clickhouse","behavior":"CH3","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["CONFIG","FILESYSTEM","DATA"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/ClickHouse/Config.vue","expected":"配置保存保留定制内容，轮转后清空只作用于重新确认的日志","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 CH3 冻结业务观察","forward":"CH3.config.persist","reverse":"CH3.logs.rotate","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}
PARITY {"target":"module.clickhouse","behavior":"CH4","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["PROCESS","LIFECYCLE","DATA","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/ClickHouse/lifecycle.ts","expected":"启动已有数据库副本并正常释放端口，目录替换或链接不能触发重建和越界写入","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 CH4 冻结业务观察","forward":"CH4.service.direct","reverse":"CH4.database.guard","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}
PARITY {"target":"module.clickhouse","behavior":"CH5","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["UI","LIFECYCLE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/ClickHouse/ChUiPanel.ts","expected":"面板跨页保留操作结果，失败可重试，退出消息关闭后不重放","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 CH5 冻结业务观察","forward":"CH5.tasks.owner","reverse":"CH5.messages.lifetime","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}
PARITY {"target":"module.clickhouse","behavior":"CH6","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["WORKFLOW","PROCESS","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/ClickHouse/index.ts","expected":"组启动指定版不改偏好，托盘及 MCP 反映实际服务状态，拒绝非法参数","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 CH6 冻结业务观察","forward":"CH6.service.consumers","reverse":"CH6.wire.contract","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}
