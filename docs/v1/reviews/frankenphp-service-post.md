# FrankenPHP 已安装服务与日志独立后审

审查人 visual，macOS arm64，集成冻结 `e4f831e`、`726d4e7`，原版 `c39c72d`。两套本地引擎在新数据根分别启动并执行 PHP，服务表两组内嵌版本与实际 banner 相符。已安装服务、普通用户本地 PHP 运行、版本化启动日志通过本段审查。[原生四张正常窗口实拍](../evidence/macos/frankenphp-service.md) · [原版重放证据](../evidence/macos/original/frankenphp/frankenphp-renderer.log)

| 真实引擎 | PHP / 内置 Caddy | 本次私有进程与监听 | stdout / stderr 快照 |
| --- | --- | --- | --- |
| 1.10.1 | 8.4.16 / 2.10.2 | 24690 / 50428 | 18 / 949 字节 |
| 1.12.2 | 8.5.5 / 2.11.2 | 24695 / 50435 | 17 / 19 字节 |

从 Git 直接读取原模板，加入私有 vhost 与回环监听，使用同一可执行文件依次 adapt、validate、run。两套真实 PHP SAPI 返回字符串 `frankenphp`、对应 PHP 版本与本次文档根。pidfile 对应本人子进程，退出状态 0，随后监听关闭。两套模板显式 `100mb / 5 / 720h`；适配结果为 96 MiB。原版两个配置文档通过真实 Config.vue/Monaco 逐字核对，各 1590 字节；启动日志则用与 AppKit 验收相同的 PHP stdout/stderr 标记逐字核对。原版直接启动 Caddyfile，当前 Native 启动已适配并验证的 JSON；进程代次、临时路径及 1.10.1 启动诊断行随运行改变。

- **服务表**。原版 1200×800 窗口显示 Service、Version、Configuration、Log，PHP 和 Caddy 各 90px，另有备注、环境、别名和固定操作列。两套选中/运行状态在独立原窗分别重放。新版同宽度显示两组真实组件值、整行高亮、直接切换入口和受管 PID；备注等移到行详情，当前无专门的 Version 页签。[原版 1.10.1](../evidence/macos/original/frankenphp/original-frankenphp-1.10.1-service.png) · [原版 1.12.2](../evidence/macos/original/frankenphp/original-frankenphp-1.12.2-service.png)
- **日志**。原版 Log.vue 在卡片内切换两个版本化文件，底部有打开、刷新、清空。新版保留两个通道、行号和工具，同时使用原生搜索、换行及概览。1.10.1 保留实际启动诊断，1.12.2 误差可精确分离：只写测试标记时对端错误流仅一行加换行。AppKit 截图中高亮来自明确执行的搜索，原版截图未执行搜索。[原版 1.10.1](../evidence/macos/original/frankenphp/original-frankenphp-1.10.1-error.png) · [原版 1.12.2](../evidence/macos/original/frankenphp/original-frankenphp-1.12.2-error.png)
- **Caddy 共存**。复查集成 `journal.rs`、`runtime.rs` 和服务组合。Caddy 的 `1gb/5/720h` 模板与显式主 file writer 省略字段后的 `100 MiB/10/90 天` 保有不同来源；只在 Caddy 路径把主日志交给受管追加/轮转 writer。FrankenPHP 有独立数据根、日志及 worker，启动流追加到自己的版本化文件，结构化全局日志由该引擎写入。现有集成用例核对并行 Caddy 原 PID/HTTP、两版独立 PHP SAPI/启动日志、失败切换后原 PID、关停回收；本次独立复跑的是原版模板及 Electron，未占用主线原生构建目标。[Caddy 显式 writer 实测](../evidence/macos/caddy-journal.md)

复现先运行 `python3 tests/parity/verify-original-frankenphp.py --original ../FlyEnv --renderer-fixtures OUTPUT BIN_1_10_1 BIN_1_12_2`，再运行 `python3 tests/parity/verify-original-renderer.py --views frankenphp --original-checkout ../FlyEnv --frankenphp-fixtures OUTPUT --screenshots-dir SHOTS`。全程未使用系统授权。Windows ini、受托低端口、静态/tap 安装、独立 Host/TLS/worker 与托盘仍按原前审保留。[适用范围](frankenphp-service-pre.md)

## macOS arm64 单目标独立后审

上述历史批次仅供追溯，**不计入本轮验收**。已移除的旧测试入口不作为复现步骤。审查人 `/root/post`。对照 [前审九项](frankenphp-service-pre.md)、干净的相邻 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，从 Rust `7315700bef3dc359b74c63fcaa6499346855b4d7` 核至 `cf8d25d4399b5a12f29aca62c140a1b9cf310780` 及新增工作区测试。起点规范文件见前审。本次独立读源码、差异、驱动、实测记录与截图，没有另起应用或编译。以下短名对应前审 `frankenphp.*` 的 forward 与 reverse 两个方向，局部观察只支持列明范围。

### 首轮核对

- **entry**。原版 `FrankenPHP/Index.vue`、`VersionActions.vue` 与 `Module.tsx` 都是服务、版本、配置、日志四页。组件列 PHP、Caddy，macOS 行扩展只应打开目录。保留 `check` 接口，已移去配置页的额外检查按钮。`versionTabs.scanned` 首次扫描无选择时转到版本页，主动选页后迟到结果不再切页。原版三张英文亮色服务页均可见选中行图标，800 折叠，1200 固定列覆盖部分 Alias，1440 展开。只覆盖此数据与页面。
- **discovery**。`index.ts::binVersionRaw` 与 `discovery.rs`、`frankenphp.rs` 按真实二进制处理三版本。生产 `frankenphp.scan` 配合脚本夹具，重复目录、非零退出再试、重开命中、同路径替换后重探累计调用 1、2、2、3 次。该测试用 stderr，未独立验证分流、失败行展示、同版不同路径全部消费者。Rust 对三个字段均有文件名字符检查，原版缓存只要求主版本非空。
- **catalog**。发布链接、Static 与 Homebrew、无 Port 和 SDKMAN 见原版 Index 及新版 PackageSources。复查 `src/render/util/Brew.ts::fetchVerion` 后撤回对一小时缓存的疑问，原版手动刷新同样复用目录并重查安装。两端向 one-env 请求 mac/arm。Rust 复用 `github_release`，仅认三段版本和精确资产，单行 URL 或架构不符会拒绝，测试确实拒绝 Linux、错标签与错仓库。原版 Base 请求异常给空列表，Rust 错误会传播。需保留受信来源控制并核清失败表现。实测目录 15 项不足以证明请求次数。
- **static**。真实 provider 选 1.10.1，2742 字节取消未发布，重试 165189032 字节，0755，重扫 PHP 8.4.16 和 Caddy 2.10.2，卸载保留缓存。夹具另验无扩展缓存、仅往新文件复制、过期身份和额外 custom.ini 阻断删除。公共 `managed_zip` 仅当扩展为空改变缓存名，FrankenRelease 不解压。原版 copyFile 后调用 binXattrFix，当前新 inode 仅复制字节，未见带隔离属性的原缓存实测。安装回执、目录身份及未知文件保护保留。缺缓存准备失败后重新下载的专属反例和独立请求计数。
- **brew**。原版 `brewinfo` 查 tap，缺少即添加，首轮 info 失败即止，成功后又发一次 info。Rust Direct 跳过 search，缺 tap 返回 tapMissing，需点击并确认添加。查询没有原版成功后的第二次 info。该调用与步骤差异未签结。真实 brew 拒绝未信任的 dunglas/frankenphp/frankenphp，未执行 trust。隔离 brew 可执行文件配合真实 AppContext、PTY 和 `terminal.catalogOpen` 验了缺 tap、错误 tap、仅一次添加、信任被拒、取消回连、安装、陈旧行拒绝和卸载。未覆盖正式 UI 全链、实包变更及升级。
- **config**。与原版 static/tmpl 的英文和中文模板逐字比较一致。入口延迟创建，现存主文件不补写默认副本，删除旧版 8181 示例。首次配置用例因 settings.save 缺 theme 失败，用完整设置对象复测通过，覆盖中文、旧修订、手改内容、默认副本软链拒绝。MCP 场景有选中引擎，非法配置与冲突均未改原文。`document.rs::save` 对存在的选中 bin 先做 Plan 校验，原版写入和后续重启有独立结果，保留既有保护并单列差异。仍需核导入、另存、取消、恢复与运行时保存。
- **logs**。`Logs.vue` 以当前版本构造 out/error，新版切入日志页重置 out，当前版本为空时不建 LogView，清空带文件身份。MCP 仅断言日志条数至少三条，不证明文件名、全文或旧日志权限处理。原版 initConfig 专门处理 vhost/logs 下 .frankenphp.log，当前引擎私有 logs 目录不能替代旧 root 所属日志回归。
- **foreground-service**。原版 `_startServer` 直接运行 Caddyfile，存活两秒有 PID 即可。Rust 增加两秒下限，沿用先校验候选和预占端口再停旧进程、私有 JSON、双 PID、监听存在时额外就绪请求，六秒等待上限及 worker 限制。均须与原版失败边界区分，不能以引擎成功运行签结。MCP 首轮 Nginx 端口 60591 被占，释放测试预留后重测，启动和重启 PID 89299、89329 均在 60707 返回 frankenphp/8.5.5，停止后连接失败。
- **sites**。原版 `Host.ts::fixVHost` 按 ID 补缺 PHP 或无类型站点文件，使用独立端口和旧 Caddy 回落，增改另处理反代。当前临时配置拼接与落盘管理有差异。首轮发现 `runtime.rs::effective_sites` 只在 storage 为 ssl 时尊重移除 import，FrankenPHP 会在用户删掉导入后仍追加站点。需复测删除导入不监听及旧模板兼容。MCP 通过别名访问独立端口，`caddy_sites_tls` 两对引擎通过指定证书、内部 CA、别名不匹配保留两边 PID 与端口释放。该结果不涵盖自定义模板、反代、旧字段回落和历史文件清理。

### cccd8ee6fdd3e2cf4f100303cc3d9dc18681541e 增量

- **catalog**。FrankenRelease 将 network 和 catalog 错误转为空行，保留身份、元数据和文件错误。补查了调用端错误码，未注入真实断网。
- **sites、foreground-service**。Plan 与 apply_sites 都传入原文。无 import 时仅匹配旧原生 storage 私有路径块才继续隐式注入，匹配依赖空白和换行。MCP 去导入首测 139，系统诊断 PID 92559 为 SIGSEGV。复测端口 61166 两代真实 PHP 成功，停止后删导入再启动连接被拒，默认副本未变。此反例通过。默认空站点 AppKit 首次同样出现 [139](../evidence/macos/franken-native/empty-exit139.png)。隔离脚本两版本的 Caddyfile、JSON 都在 2.3 秒时有 PID，脚本删导入且加 admin off，无法解释实窗故障。反代补查 `host_sites::caddy_and_frankenphp_serve_their_registered_sites_and_retain_the_other_owner`，同时验证 Caddy 的静态、FPM 和 FrankenPHP 的内嵌解释器，两个 /backend?keep=1 均返回 owned proxy。两引擎按 ID 分目录写 alias.test，另一端口冲突不夺走 FrankenPHP。
- **logs、权限**。补核原版 ServiceStart.ts 与新版 prepare_site_logs、prepare_log。启动输出和错误按版本分别处理，站点只筛 .frankenphp.log 且排除 .previous-。无 sudo、chmod、chown。原版写权限检查与 Rust 非阻塞追加打开方式不同，Rust 保留拒绝链接与多硬链保护，备份后新建 0600。真实普通用户 0400 目标阻断首次配置，改成 0600 后成功，目标、备份和 Caddy 文本保持。未实际制造 uid 0 不可写日志，不能签结改名和新建失败边界。
- **entry、ui.frame**。逐张对照三组 1.12.2、1.10.1 停止态。1200 和 1440 两组组件值、四页、表头工具和固定操作列位置接近，原版首行版本、路径为蓝色，原生 PHP 与 Caddy 值也着色。原生表头较矮，侧栏选中图标有轮廓但缺少原版深色细节。原版夹具只挂目标侧栏项，无法比较邻居排序。800 两端均折叠，原版显示 PHP 与部分 Caddy，原生只见 Env、Alias，查到 ServiceManager 的 showComponents 阈值未随 keepColumns 生效，已反馈。运行和日志截图显示当前行对应的暂停、重启以及 out/error 高亮，冲突通知在顶端并带端口与关闭按钮。
- **公共验证**。`ConfigActionsReview` 宿主在连接前 SIGSEGV，定向复测 1/1 通过。公共探针不覆盖目标原生面板。Registry 首次在 web group order 失败，模拟注册未提供已脱离旧目录的 Http Serve，须与架构检查区分。

### f808b42f、5f5a4b7f44ffc447895936422fa77e5e71a98817 及工作区驱动

- **entry、discovery**。补齐 RegistryProbe 的同组模拟注册后，目标改用真实 createFrankenPhpModule，四序位、托盘、服务、启动组、versions 与 packageCatalog 断言通过。仅该模块设置 componentColumns。窄窗先保留两列，首修出现环境勾选穿透固定列，后修按可见宽度裁切。对照 [初态](../evidence/macos/franken-native/service-800-missing-columns.png)、[首修](../evidence/macos/franken-native/service-800-overlay.png)、[复测](../evidence/macos/franken-native/service-800.png) 和 [横滚](../evidence/macos/franken-native/scrolled.png) 后确认两项修复，Alias 移动超过 20，两个固定表头偏移均小于 2。窄窗驱动曾忘记释放自己的占位端口，修正后退出断言通过。中文暗色 800 可见服务、模板和空日志，缺原版同状态对照。
- **entry 菜单**。原版 `ServiceManager/EXT/index.vue` 先放 VersionActions 的 Open，再显示公共 PATH 与 Alias。该修订的 command 菜单仅后两项，按下打开详情，已反馈。悬浮备注并回车写入 Local，私有登录环境中原命令及别名指向 1.10.1，返回 PHP 8.4.16、Caddy 2.10.2。驱动使用隔离 PATH 与 ZDOTDIR，未证明真实用户登录环境。
- **foreground-service、logs**。AppKit 首次另有宿主 SIGSEGV，保留失败。显式配置场景中冲突端口 61421 保留原监听，通知自动消退，两版实际运行 PID 95398、95520，重开后 96019。逐版搜索 out/error 标记，1.10.1 输出换档后取消清空保留 rotated-日志，确认后空文件，旧档字节未变。未同时断言另一通道字节。启动组首轮折叠时侧栏开关不可达，展开后选中 1.12.2 而组启动 1.10.1，PID 97461、61567 实际解释 PHP，侧栏停止后端口释放。补查隔离空站点对照，原版完整模板 1.12.2 直接运行一次 -11，JSON 存活，1.10.1 两种均存活。说明原模板也可触发早退，仍无证据确定两端根因相同。
- **static**。真实 165189032 字节文件加 com.apple.quarantine 后创建硬链接，安装拒绝且发布目录为空、代次未变。解除链接后零下载字节、0755，只有缓存仍带该属性。实窗缓存 1.12.2 首测驱动误用绝对路径选择器，失败快照已有两个同版本路径。改用受管行 poc- 及路径双断言，取消删除保留回执，再确认只删受管副本。在线 1.14.2 逐张核对 0 B 空条、离页后取消与重试、1% 短条、完成勾选，重扫 PHP 8.6.1 与 Caddy 2.11.9，卸载后回到 Install。上述测试校验文件摘要相等，未独立记录全部出站请求。
- **brew、任务**。AppKit 切换到 Homebrew，隔离管理器提供 1.991.27，未出现 Port。内嵌安装离页重连、结束确认、取消卸载零执行、再确认卸载及重读通过。TerminalProviders 验证相同数值句柄和隐藏退出互不干扰。真实系统包仍受信任状态阻断，升级预览、失败后恢复和真实变更未闭合。
- **config**。补查 AppKit 面板，打开和另存各取消两次，导入 Input.conf 后异目录导出 Caddyfile-custom.conf，重开分别定位输入与导出目录。覆盖选择 Cancel 与 Replace，驱动核对取消保留 protected、替换后与导入文本相同，主动保存前主文件不变。仍缺同目录冲突、失败清理等分支。

### a826c4f088fae00b55623ef2935ae1f993636a95 复核与结论

- **entry、logs**。macOS 使用 rowActions 启用原有 Open 插槽。[修复前](../evidence/macos/franken-native/menu-missing-open.png) 与 [修复后](../evidence/macos/franken-native/menu.png) 对照，窄窗点击不再显示额外详情，Open、Add To PATH、Set Alias 顺序和 Escape 关闭通过，私有登录及别名复测通过。未观察点击 Open 后 Finder 实际目录。无当前安装时正式入口直达 [Static](../evidence/macos/franken-native/empty-initial.png)，[日志空态](../evidence/macos/franken-native/empty-logs.png) 没有日志面板，也未创建 Caddyfile。
- **config、foreground-service**。1.12.2 在 62026 恢复默认草稿时磁盘保持且 PID 2954 仍提供原响应。保存新目录后主文件改变、默认副本不动，3161 返回 restarted- 前缀。此轮与托盘重测均显式设 num_threads 2。托盘初测 PID 1494 在启动过程中 SIGSEGV，尚未到托盘动作。复测侧栏启动 PID 2424，61998 实际解释 PHP，隐藏主窗后由托盘停止并释放。未证明默认线程下稳定。1.10.1 空站点 PID 3546 实测 2.99 秒时无监听，两份 PID 相同，主动终止后单条退出提示关闭、3.3 秒未再出现，改为显式站点后 3680 在 62059 响应。该次为 alternate，无法关闭 1.12.2 间歇崩溃。
- **catalog、brew**。普通配置真实拒绝信任的记录保留。另在临时 XDG_CONFIG_HOME 限定两配方后，实窗只读查询 [dunglas/frankenphp/frankenphp 1.13.6](../evidence/macos/franken-native/brew-live.png) 显示未安装，无 Port。此处 uninstalled 是初始状态。dry-run 预告另装 9 项依赖并升级 11 项已有依赖（含 libpq 18.6 → 19.0）。没有真实安装、升级或卸载，不能把临时信任或夹具结果当作用户系统默认行为。

**后审结论为部分通过，不签结 COMPLETE。** 本轮发现的去掉 import 后继续暴露站点、窄窗隐藏和覆盖、行菜单缺 Open 已针对性复核。保留 [本轮证据](../evidence/macos/frankenphp-native.md) 中的失败与条件。优先解决 1.12.2 间歇崩溃归因和 Homebrew 真实变更的授权范围。缺 tap 的触发条件、重复 info、站点文件及模板、启动与保存失败边界仍有差异。前述权限、交互、异常及同状态对照未覆盖部分继续开放，未签发整项双向通过摘要。任何重验只覆盖受影响路径。

## L2 既有行为的独立影响复核

`/root/post` 复核 `7315700b..a826c4f0`。下表仅处理其他消费者的原有结论，不能用来关闭 FrankenPHP。已逐项比对八份迁移清单引用的实现与差异路径、原后审记录、20 条正反向 proof 的提交与摘录。原证据文件与本轮起点逐字相同，20 条提交都可定位。续签限于已有断言和本次共享文件差异，原审查人及实测版本应保留为历史来源。本轮追加的独立复核由本文负责。

- Rust `application/src/composition.rs` 仅在 FrankenPhp 分支捕获设置目录，语言闭包按需读取。TS `app/Composition.ts` 仅为原位置的该模块传入已有 TerminalSessions。没有调整其他注册次序。Registry 和 TerminalProviders 定向回归已过。
- `ServiceManager/Index.tsx` 两处都以 componentWidth 大于零为适用条件。源码搜索只有 FrankenPHP 注册 componentColumns。该分支由窄窗和横滚实窗验证，公共 ServiceTable 探针另覆盖安装表。Neo4j 已有的 clipTrigger 条件仍独立生效。
- Caddy 与 FrankenPHP 共享引擎代码，逐分支检查了配置、进程、枚举分派和身份保护。补测 `cargo test --locked -p flyenv-application --test caddy_service corrupt_static_cache_and_running_removal -- --ignored --nocapture` 通过，Caddy 2.11.9 截断 tar.gz 恢复，过期身份保留 PID 5009，确认删除释放 62209，配置保留。Caddy 的 `feed_is_architecture_bound_and_removal_refuses_foreign_files` 通过。跨引擎 Host 与 TLS 结果见上文。

| 既有行为 | 证据与本次影响 | 结论 |
| --- | --- | --- |
| caddy.foreground-service | CAD.service.direct、CAD.core.failure（18338d5f、7c7c98dd）。Caddy 仍用 vhost/caddy、ssl 和 caddy.log，去掉导入时 ssl 分支照旧不注入，旧版 storage 分支仍注入。两秒下限、日志准备、PHP 工作目录及无 HTTP 例外均限 FrankenPHP。候选、失败回滚及停机意图未变，当前 HTTP 和冲突保活有交叉实测。 | 同意续签 |
| caddy.static | CAD.versions.change、CAD.static.cancel（7c7c98dd、e857368d）。EnginePackages 的 Caddy 分支仍持有 Packages<CaddyRelease>，扫描归属、代次、取消、确认身份和停机后移除不变。非空 tar.gz 扩展保留缓存名。补测覆盖实际下载到删除，不重报旧跨页取消为本次重跑。 | 同意续签 |
| caddy.consumers | CAD.service.consumers、CAD.core.scope（adb6b1d7、e857368d）。首站检查、组控和托盘绑定未换，MCP 审批读取 flag 的变化限测试。按 ID 改名及退休日志清理路径未改。Host 双引擎反代、日志与失败隔离实测支持继承。 | 同意续签 |
| postgresql.pgadmin-companion | P01、P02（7aff9358）。注册、Python 解析与 pgAdmin 进程复用未进入语言闭包。17/18 凭据保留、SQL 42、外部监听拒绝和退出回收原证据有效。 | 同意续签 |
| postgresql.service-profiles | S03、S01（a478082f）。服务表额外列分支不命中，pg.log 的版本选择、取消保留和清空后单提示未改。 | 同意续签 |
| mysql.entry | E8、E7（c69c75e1）。模块入口未换，表格宽度和触发器条件等价，启动失败恢复按钮、无 PID、抽屉与服务页单提示的消费者未改。 | 同意续签 |
| CH1 | CH1.core.entry、CH1.core.scope（a11ac8c9、873289da）。ClickHouse 的首次扫描、排序和数据目录创建条件未动。七列表没有组件版本附列，首行 26.11.19.9 及不预建目录证据有效。 | 同意续签 |
| NEO1 | NEO1.ui.frame、NEO1.ui.controls（2111be14）。Java 使用 rowColumn、宽 160 且 clipTrigger 为真，两次修改前后裁剪分支相同。原四宽、横滚、Esc 和转入 JDK 安装页结论可继承。 | 同意续签 |
| image-compress.batch | image-compress.batch.forward、reverse（7aff9358）。工具目录和授权闭包未改，压缩批次不调用引擎设置。两图 64×32 至 32×16、损坏项隔离和原件备份证据有效。 | 同意续签 |
| RFS6 | RFS.service.consumers、RFS.wire.contract（fcbf11b2）。RustFS 注册、指定版本组控、托盘、MCP 和专属参数解码未改，原 1.0.7 保留预览选择以及拒绝伪造写入结论有效。 | 同意续签 |

### L2 补充复核 · Neo4j 与 RustFS 控件探针

`/root/post` 对照起点 7315700b 与生产修订 a826c4f0。两套驱动、模块源码、验收索引与行为清单没有改变。逐一查验下列 12 项的 24 条双向摘录，均在原文件中，文件与起点逐字一致。两份探针回执各只变一条 sha256，命令未改，退出码均为 0。migration_parity.py 将目标整份回执计入该目标每项摘要，因而 NEO1 与 RFS6 在上表之外还需连同其他十项复核。后审结论限于增量，下面的业务数据来自旧证据。

- [Neo4jControls](../evidence/macos/module.neo4j-probes.json) 更新为 193f2765…22323。复核 `python3 -E -B tests/ui/verify-neo4j-delta.py frames` 的执行记录和断言。隔离窗口覆盖 1200、800、959、960、1440，检查侧栏宽度、固定区域、Java 箭头展开、Escape、选择及目录滚至末行。Java 专属触发器仍按原 clipTrigger 裁剪。
- [RustFSControls](../evidence/macos/module.rustfs-probes.json) 更新为 69cae0b3…607a7。复核 `python3 -E -B tests/ui/verify-rustfs-delta.py controls`。隔离窗口分别在 1451 和 800 验证 rustfs-web 与 catalog-homepage，四项均为 32×32，图形居中。RustFS 没有组件版本附列，组件宽度为 0，两个变更条件都不改变其结果。

| 行为 | 原断言与本次影响 | 结论 |
| --- | --- | --- |
| NEO1 | 2111be14 的多宽布局、Java 横滚选择与取消。此次 frames 补验触发器和固定列，旧完整窗口对照仍有效。 | 同意续签 |
| NEO2 | 72a217ea 的 74 行版本排序、a22d786d 的重开探测计数。Neo4j 仍用 tar.gz，公共空扩展分支不命中，排序与重探逻辑未变。 | 同意续签 |
| NEO3 | 2111be14 冷启自动选 Java 21、a22d786d 拒绝未知 bin 与额外 port。控件选择已补验，绑定策略和协议没变。 | 同意续签 |
| NEO4 | 87253859 的双安装配置、旧修订与覆盖取消保留 protected。配置与文件路径均未经过服务表新条件。 | 同意续签 |
| NEO5 | a22d786d 的 JVM 48621、HTTP 和 Bolt 可读、占端口失败后重试。进程参数、端口和失败处理未改。 | 同意续签 |
| NEO6 | a22d786d 的组控和托盘关停，以及 2914ef44 卸载 5.26.35 后保留数据。版本身份、进程回收及删除范围未改。 | 同意续签 |
| RFS1 | a1e579b2 的 Common 配置分栏与 fcbf11b2 的横滚固定列。Common 和表格布局分支未变，追加控件实测只覆盖两种图标。 | 同意续签 |
| RFS2 | fcbf11b2 发布及确认移除 1.0.7，替换后仅预览版重探。RustFS 仍使用非空 zip 扩展，缓存与扫描身份不受影响。 | 同意续签 |
| RFS3 | fcbf11b2 的草稿导出、取消保留 protected 和替换目标。文件写入与冲突处理未改。 | 同意续签 |
| RFS4 | fcbf11b2 两次取消后按 dev/inode 选卷、a666d213 拒绝替换卷。面板及卷身份判断未改。 | 同意续签 |
| RFS5 | fcbf11b2 的 79009 双端口、认证访问及 bad:port 切换保留旧服务。监听与切换路径未改。 | 同意续签 |
| RFS6 | fcbf11b2 的组控、侧栏、托盘、MCP 和专属协议，注册增量见上表。控件回执更新不触及这些接口。 | 同意续签 |

### L2 补充复核 · Nginx 缓存与备注

`/root/post` 对照 7315700b 至 a826c4f0，核实 module.nginx 子目录的 versions.json、service.json、原后审与四条正反引文。两份证据文件与起点逐字一致，Nginx 专属代码未变。以下仅续签共享影响，不新增 Nginx 业务实测。

| 行为 | 原证据与实际调用路径 | 结论 |
| --- | --- | --- |
| nginx.goal.cache-retry | [540dac20 的 retry.md](../evidence/macos/module.nginx/retry.md) 记录坏缓存仅抓一次、短响应无残件，替换文件或父目录均零抓取。macOS 的 download.rs 自行组成 static-nginx-{version}.tar.xz，仅借用未改的 cached_archive 与 directory_entry_matches。ZIP 另行抓取解包。两者均不调用本轮改动的 managed_zip::install_with，且非空扩展的公共拼名规则也保持。公共 invalid_cache_is_replaced_after_install_check_fails 和 Caddy 截断包回归通过。 | 同意续签 |
| nginx.goal.notes | [a6faa02d 的 selection.md](../evidence/macos/module.nginx/selection.md) 记录临时 Finder 标题、双击失焦、同版异路径的 Enter 与 Esc 以及重开保留。installedProvider 按 bin 读写备注，未设 componentColumns，故宽度为零，新显隐与裁剪分支均不命中。Note、路径打开和偏好未改。InstalledRows 已过同版备注隔离、提交、取消、清空以及失焦切换，ServiceTable 已过目录错误等三例。保留原审仅按 Finder 标题核对的边界。 | 同意续签 |

## 续审 · 969b7f0c 至 5bb47c5a3abdbc7522ed2ea2d8b4bc14e78c7fe9

`/root/post` 复核生产差异、测试与本次 macOS 记录。以下新结论取代前文同一缺口的旧状态。另核了该提交后工作区的 franken_catalog.rs 导出用例，未把它算入该 SHA。

- **L2 caddy.static 同意续签**。本次唯一生产差异在 discovery.rs。仅 FrankenPhp 更改缓存规则和拼接两路输出，Caddy 仍用 caddy/version/2、version 和 parse_version。原 CAD.versions.change、CAD.static.cancel 及上文截断缓存实测仍可继承，未改变缓存扩展名、目录归属、取消和卸载。
- **discovery.forward、reverse 通过**。固定原版 binVersionRaw 直接连接两路文本。本次红测得到截断的 2.10，改为直接拼接并将缓存键从 components/1 改为 components/2 后得到 2.10.2。预置旧错误缓存，再扫两次仅执行一次探测。重复目录、非零退出与替换重测通过。另起三个独立进程 21621、21646、21662，探测计数 [1,1]、[1,1]、[1,2]，仅重探由 1.10.2 替换为 1.10.3 的程序。[实窗](../evidence/macos/franken-native/split-and-invalid.png) 中分流行可启动，退出 9 的行保留错误路径且无启动入口。对非标准版本字符的原有严格检查仍保留，未声称接受全部异常格式。
- **entry.forward、reverse**。沿用四页、默认选择及菜单顺序。此次点击 Open，Finder 新窗口匹配隔离安装目录后关闭。驱动接受目录 URL、唯一标题或见证文件之一，未限定必须读取 AXDocument。此前该动作的缺口关闭，完整焦点链与图标差异仍独立记录。
- **catalog.reverse 通过**。隔离代理只回 503。冷启一次 CONNECT，空态无错误通知。植入未过期目录后刷新和重进无新增连接，过期 3601 秒后刷新再次连接，旧缓存原文保留且未创建主配置。合计两次均到 api.one-env.com:443。只证明本次失败与缓存路径，不代表成功下载全过程请求数。
- **static**。可复制但不含完整版本的缓存零下载发布，探测报 version，不可选为命令目标。按回执卸载后保留缓存。与原版按复制成功判断安装相符。该例与受保护硬链接都不能替代普通复制失败后重下的反例。
- **logs.reverse 通过**。生产 LogProvider 无选择或错误版本时拒绝，当前文件缺失可区分。长中文尾部无替换字符，分段追加的“尾”读全后仅出现一次，截断重置。轮转后旧身份清空被拒，新身份确认仅清空 1.10.1 的 out，旧档、stderr、1.12.2 的 out 字节保持。此结论不含 root 所有不可写日志的改名与失败恢复。
- **config**。导入含中文的草稿，在导入源同目录与另一个目录创建并重复导出，分别核对内容。软链和过长文件名失败后目录条目数不变，主文件与默认副本拒绝覆盖，导入源不变。结合先前面板的取消和替换实测，支持另存保护。保存前校验顺序差异仍开放。
- **brew 实包已验证部分**。主审确认已获用户对预演变更的授权。实窗安装 1.13.6，检查收据、实际 PHP 8.6.0、Caddy 2.11.9 与服务行。取消卸载保留程序，确认后移除程序和入口。实际清单差异为新增 9 项依赖，curl、icu4c@78、libpq、net-snmp、openldap 五项增加版本。预演的 11 项升级不能当作实际升级数。[卸载完成](../evidence/macos/franken-native/real-uninstall-done.png) 明示刷新失败，[旧行](../evidence/macos/franken-native/real-uninstall-refresh.png) 遇到信任错误。另一个隔离根先拒绝展示安装操作，再由测试外部信任单配方并刷新，确认回到未安装。不能算原卸载任务自动恢复。缺 tap 触发条件、重复 info 和真实升级路径仍开放。
- **稳定性**。调试矩阵四次均观察到进程存活，随后 SIGTERM。该结果不能排除既有 1.12.2 间歇 SIGSEGV。单项实测不改变整体验收未关闭的结论。

## 日志页增量 · e8b51260

主审据 /root/post 独立只读复核记录。切换栏尺寸、两路显示、轮转清空及未选两路禁用通过。未选保留编辑器，更新 entry.forward 的旧观察。零字节不证明读取失败，不用其他版本或主日志替代。浅色应用配深色编辑器时首行号对比度偏低。离线实窗不代表重跑实包。

## 真实启动日志增量

主审记录 /root/pre 核实原版和新模板都没有固定线程数，既有配置必须保留。/root/post 复核 1.12.2 真实进程与 AppKit 隔离对照，确认两线程空白和默认 4096 字节各与对应文件一致，两种提示可见。本机观察不推广为线程与警告的必然关系，不混用主日志。

## 默认配置 · 9c0602a5

主审记录 /root/post 独立复核。两项默认配置测试及四张实窗截图验证首读、干净重进、脏草稿、点击重读、缺副本禁用和外删主文件后仅读。Caddy 分支锁和初始化未变，only_missing_main 通过，允许续签 caddy.foreground-service。一次性本机调整由主审核实，未纳入独立结论。[证据](../evidence/macos/frankenphp-defaults.md)
