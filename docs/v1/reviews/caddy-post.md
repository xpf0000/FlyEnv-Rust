# module.caddy 独立后审 · macOS arm64

高风险。独立 reviewer /root/post 核对原版 ../FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c、[C1–C7 前审](caddy-pre.md)、caddy.foreground-service、caddy-sites、[本次范围](../modules/caddy-service.md)和 1fc8ff05..7c7c98dd 的实际改动。只读复核主 Agent 的命令产物、截图和失败记录，未自行重跑。未将同工作区 Homebrew 等既存改动作为 Caddy 新增行为。

## 实现与反例

- C1、C2。原版 src/render/components/Caddy/Index.vue 四段、checkVersion、ServiceManager 和版本页静态源对应 Module.tsx、serviceInstallationTable、versionTabs。selectFirst、bindRowStop 保留精确运行路径和首选的区分。discovery.rs 直接用探测时的 fingerprint，末次 permit 校验后发布。MacPorts 限定 caddy 加可选数字，目录穿越、缺失、替换和非零退出见 live_port_probe_only_runs_caddy_and_never_reuses_old_results，临时脚本只证明探测策略。PATH 注入用于选择两个真实二进制，不能证明系统登录环境。
- C3。原版 src/fork/module/Caddy/index.ts 的 tar.gz 经 managedArchiveSource 和 Packages 持有，按标签、架构、完整 URL 和唯一文件名核对发布清单，校验 SHA-512 后解包，限制 192 MiB，校验内容、Mach-O 和隔离 version。SHA-256 是收据对缓存的核对值，SHA-512 分支不比对归档的 GitHub SHA-256 字段。github_release 公共 SHA-256 分支保留原有匹配和重复拒绝，caddygh 两项通过。caddyrelease 的错平台 URL、非法头和夹带用户文件均为局部反例，不能计为实机坏包下载。卸载在 operation 内检查身份，只停止目标目录内的运行实例。caddystaticlog2 因 rebuilt App.tsx 作废。
- C4、C5。原版 run --config --watch 改用受管 JSON 快照。连续两次一致才尝试外部重载，执行前复核代次、bin 和文本，错误候选保留旧 HTTP，稳定坏文本不循环重启。编辑器写入由 ConfigRestarts 持有 800 ms 合并和 busy 重试。caddyapp2 四项、caddyapp3 选择性三项复核外改、冲突、迟绑定回滚、停止覆盖及轮转。caddymcp 隔离应用连接真实二进制，核路径、两次不同 PID、HTTP 200 和停止断连。group 选择 2.8.4、页面保留 2.11.2，lsof 与 ps 对应 PID 44480，侧栏停止后端口释放。verify-caddy.py 初次使用过期 log-tools 失败，改 Cmd+F 后 window 0，两个真实版本分别验证 404 记入日志、查找、保存后 PID 变化与响应正文，跨窗口保留选择和配置。
- C6。日志清空传 cursor.id 至运行 writer 或静态文件路径，caddyclear 检查换 inode 拒绝且保留替换内容，再用新身份清空。caddyapp2 的双引擎轮转、清空后继续写和非法 writer 回归覆盖共享风险。旧调用仍可走 clear，身份保护只对传入确认 ID 的路径生效。
- C7。截至 18338d5f 未改站点渲染、ID 文件、证书和首站策略。按 caddy-sites 及既有验收的范围复用，MCP 普通服务与运行代次结果不扩展为本轮站点、真实 Homebrew/MacPorts 变更或其他平台实测。

## 实窗复核

初轮 service 1、tray 1 在 no_service_footer 处失败。原版无底栏，新版停止显示 Stopped，运行显示 Running 和 PID。group 0 不能替代托盘。初次从 800 放大保留折叠栏，原版 1200 展开。原版 renderer 注入两行和五个静态版本，具备 Caddy 入口和图标，不能证明完整应用的所有侧栏邻项。初次原版短日志与新版请求日志内容、编辑器颜色不同，不能作为同状态通过。

18338d5f 只对 Caddy ServiceManager 关闭常规状态条，仍保留 missingRunningRow 的停机兜底。确认原版 caddy-original3 与 caddydelta2 的 800 折叠、1200/1440 展开对照，侧栏图标、四段顺序、表头和两行位置、Env 双勾与行操作可见性一致。1440 的路径使用真实安装目录，原版是 env 软链以及带 bin 的目录，按路径身份适配。service 0 重验首选、端口冲突及自动消失、外改与 HTTP、按收据 SIGTERM、手动关闭后不重弹、再启动与退出回收，PID 46504 → 46532 → 46602。tray 0 从侧栏启动，关闭主窗后用系统菜单停 PID 46909，未残留监听。

static 0。对照 1200 原版与 caddy-static3，三个来源、链接和刷新、四列表头、五个版本及顺序相符。冻结 App.tsx 经下载跨页取消未发布，重试 2.11.9 有实际接收进度，缓存 SHA-256 d075afc6…419d3a74 与收据相符，确认页返回取消保留文件，最终 Force Delete 移包且共享配置字节未变。只实装此版本。此轮和 window、group 的通过项早于关闭常规状态条，按未变的独立副作用复用。

[公共探针](../evidence/macos/module.caddy-probes.json) 九项 exitCode 0，ConfigScrollbar 使用 ClickHouse 公共入口。verify-caddy-actions.py 的 commands 0 证明备注、菜单和私有登录 shell 的 caddylocal 执行 2.11.2。brew / upgrade 0 是隔离包管理器，核对内嵌终端离页重连、安装卸载及预览取消零变更。dark 0 仅覆盖新版中文窄窗，未将其记成原版同状态对照。


pair 初次设置仅指定应用外观，新版编辑器仍浅色。补 editorConfig 后，caddyactions2 与 caddy-original3 使用同一 18180 配置和短日志、英文浅色应用与深色编辑器，核对行号、内容、左侧五项配置和三项日志操作。NSH 折叠指示、语法着色和公共配置右侧搜索、检查、刷新入口有差异，后者在基线已存在，作为公共工具补充保留，未改变原操作顺序。logs 0、reveal 0 核轮转后取消不改、确认仅清空新文件，配置与日志均定位到实际路径。

## C7 首站补审 · adb6b1d7

原版 util/Host.ts → util/Service.ts 在新增后的完整列表只有一站、无可重载引擎时优先已安装的 Caddy。新版 Hosts 保存成功后才调用 Caddy provider，限定 macOS、模块可见、新增且未发生 applyError、显式 Caddy HTTP 或已启用 HTTPS 端口至少为 1024。此适配沿用 Hosts/Page.tsx 的可用端口条件，不替用户启动隐藏模块或使用低端口。初始化后走常规 groupControl 启动，无须预先进入 Caddy 页。

Rust firstSiteReady 只读检查已加载的 Nginx、Apache、Caddy、FrankenPHP 和 Tomcat，拒绝有 PID 或处于启动、运行、停止中的实例。only_site_at 在编辑锁内核对修订及含项目行的完整记录，要求唯一记录是 Web 站。核对 wire.rs 的 stale 反例与 caddywire2 的 82 个 DTO/枚举、605 个模块方法。状态预检和实际启动分两次调用，不能由此推断跨引擎原子互斥。只读项目行、并发变更、已有运行引擎与 HTTPS 分支在本次 GUI 两例中未单独触发。

- verify-caddy-first-site.py 成功例（caddyfirst3，exit 0）用隔离配置和自定义目录、空选择，直接从 Site 新增 chosen.test。检查 host.json 端口、带 Host 的实际请求返回 HTTP 200 与 cold site、lsof 和 ps 指向 2.11.2，PID 51052，端口 53129。退出再探测无监听。
- 冲突例（caddyfirstconflict2，exit 0）预占 53186，确认提示 Cannot bind 且保存的站点仍在。释放端口后编辑保存未自动启动，窗口退出后仍无监听。此例验证持久化与后续服务操作可独立失败。

## e857368d 增量与行为签署

- **caddy.static（C3）独立通过，macOS arm64。** 前述冻结实窗覆盖 2.11.9 下载取消、重新安装、返回保留和确认移除。caddycorrupt2 通过应用接口在隔离根放置截断的 tar.gz，实际下载修复后启动安装目录内的二进制并读到 HTTP 正文。即使确认短语正确，过期 removalIdentity 仍被拒绝，完整运行状态和 PID 52397 不变。使用当前身份卸载后安装目录消失、53290 断连，共享配置文本保持。归档损坏与运行中卸载由应用接口实测，未误计为界面点击。
- **caddy.consumers（C7）独立通过，macOS arm64。** 结合上述首站两例和 MCP 证据，caddyidlog 再核首站修订和完整计数。加入只读 Node 项目后 UI 列表仍为一站，当前与旧修订都不能触发首站。渲染测试覆盖改名保持 ID 日志、同名换 ID 使用新路径。清理两次只移除 first.log，保留 second.log 和旧名称日志的字节。registry.loaded 从 macOS 放宽编译至 Unix，未扩大本轮实测平台。verify-caddy-sites.py 增加已有项目并按 ID 找站点，区分手动启动和首站场景。未将脚本改动记作双引擎 HTTP/HTTPS 本轮复跑。
- **caddy.foreground-service 在 e857368d 尚缺面板结果，ef97e8eb 已补齐。** 原版 portinfo 的 www 分类已恢复。caddyport3 和 caddyactions9/port.png 为实窗加隔离 MacPorts，精确搜索仅展示 2.991.27，排除错误类别和错误描述，取消无安装命令。caddypartial 六项通过，覆盖来源部分失败、独立成功行、版本探测和 revision。caddydraft 经真实文件验证中文草稿导入导出、5 MiB 加一字节拒绝、拒绝导出覆盖受管 Caddyfile 及原配置不变。该测试绕过原生面板。e857368d 增加锁屏预检，只能提前识别环境限制。

## ef97e8eb 原生面板复测与独立签署

原生文件面板首轮拒绝驱动参数，后续出现公共 Swift 分支匹配断言失败和未找到取消面板。caddy-files-log6 中 cancel-open-panel 驱动返回 5。AXWindows 返回两个 AXApplication，frontmost false，同期 CGSSessionScreenIsLocked=1。该轮锁屏阻塞已解除。

桌面已解锁，主 Agent 在 ef97e8eb 运行 `python3 -u tests/ui/verify-caddy-actions.py files /tmp/caddy-panel-recheck`。独立核对该提交的 files、packaged-application.swift、/tmp/caddy-panel7.log 和 /tmp/caddy-panel7.exit，退出 0。窗口步骤连接同一 60496 会话，无重载标记。驱动以临时目录、宿主 PID 和进程名限定目标，检查原生目录按钮与覆盖提示中的文件名后执行 AXPress。Open 和 Save 各连续取消两次，确认后分别重开于 caddy-ui-dwdwcfow 和 Caddy-Export。初次导出只有 Caddyfile-custom.conf，内容与导入草稿一致。预置 protected 后取消覆盖，再关闭保存面板，字节保持。替换后导出内容等于草稿。以上操作未改受管配置，点击配置保存后才写入导入内容。

**caddy.foreground-service 独立通过，macOS arm64。** Reviewer /root/post 对三个行为的本轮审查范围签署通过，原生面板与同名覆盖两项已关闭。签署仅适用于上述平台及证据层级，目标严格门禁另行执行。

## 逐条复核

按[单目标验收](../acceptance/module.caddy.json)和[证据](../evidence/macos/caddy-delta.md)签署以下 34 项观测。

```text
core.entry CAD.core.entry 两种语言实窗走 nav-caddy。英文能往返各页，中文窄窗见 dark-service 等截图。
core.failure CAD.core.failure 迟绑定失败同时核回滚后原服务的正文和新停止意图，外部坏配置未接管端口。
core.scope CAD.core.scope 已核 #700 改名、域名复用、只清理退休 ID 的两个 Rust 测试，旧名称文件不随删。
ui.frame CAD.ui.frame 三宽度的选中行、侧栏图标和列布局对应，短配置与日志另以相同内容和深色编辑器核对。
ui.controls CAD.ui.controls 备注、行菜单、下载取消由正式窗口验证，空行、目录异常和焦点沿用公共控件探针。
ui.extras CAD.ui.extras 限四个主页签与服务行，顺序相同、无额外主入口，运行时底栏已移除。配置页公共附加操作见上文。
files.write CAD.files.write 限快照接口。9f22e93a 的 caddydraft2 复验同目录与 other folder 异目录导出，中文草稿读回一致，源文件字节不变。过大输入和受管目标均被拒，原配置未变。
files.collision CAD.files.collision 实际同名覆盖提示中 Cancel 保留 protected，Replace 写入草稿，两次操作均保持原 Caddyfile 字节。
panels.native CAD.panels.native 限定宿主和临时根，打开与另存各连续取消两次，实际导入导出后重开目录匹配。Finder 选中配置及日志另由 reveal 和 logs 实测。
service.direct CAD.service.direct 首开不选行启动后，PID 46504 与 2.11.2 路径及回环正文一致。
service.transition CAD.service.transition 端口 52577 的持有者未被抢占，释放后可启动。进度仅在目标行的断言来自 InstalledRows。
service.consumers CAD.service.consumers 启动组与页面首选分离，托盘释放监听，MCP 重启换 PID，新增首站实得 chosen.test 正文。
messages.error CAD.messages.error 英文实窗冲突只显示一个顶部消息，检查 y=16、水平居中及端口，旧通知无副本。
messages.lifetime CAD.messages.lifetime 自动消失与手动关闭分别验证，终止收据匹配进程后重试为 PID 46602。
installations.first CAD.installations.first 未点击即选首个可用版本，失效偏好可回退，重开还原上次有效选择。
installations.coexist CAD.installations.coexist 两个真实版本独立启停、查询日志、切换并复用同一份配置，未按版本号替代路径。
installations.path CAD.installations.path defaults 恢复宿主 PATH 并核命中行，另在私有登录环境核命令与别名。前例也有自定义目录，不证明仅靠 PATH 发现。
installations.rows CAD.installations.rows 备注写盘，菜单路径项在别名前，执行 caddylocal 命中 2.11.2，公共编辑测试补同版本行隔离。
versions.catalog CAD.versions.catalog Static 真实五行，隔离 port 只留 www 且描述正确的一行，brew 精确查询 caddy。
versions.change CAD.versions.change 2.11.9 缓存与收据核对通过，卸载返回保留包，确认后包消失且配置字节不变。
static.initial CAD.static.initial 首帧 0 B 与无填充轨道对应，复核 starting.png 及第 470 行的记录。
static.partial CAD.static.partial receiving.png 显示 3%，记录的 11/412 像素与该进度相符，后续已安装。
static.cancel CAD.static.cancel 切页返回可取消，取消后未发布，重试成功。截断缓存另在应用接口实测修复。
packages.partial CAD.packages.partial 公共六项反例确认部分失败可保留已核行。PackageCatalogProbe 对安装状态不明的行拒绝生成命令。
packages.trust CAD.packages.trust 隔离 core 配方安装和卸载命令指向 caddy，取消卸载和 port 安装没有对应变更。未作第三方 tap 授权推断。
upgrade.preview CAD.upgrade.preview 实窗预览取消无 mutation，公共升级 11 项含仅 revision 改变和多 keg，核心测试核同版已装优先。
config.persist CAD.config.persist defaults 对比纳秒修改时间，恢复默认仍保留原磁盘字节，保存后与默认副本相同，独立窗口核持久化。
config.effective CAD.config.effective 两版编辑器保存均以新 PID 和 HTTP 正文验证，另核稳定外改与错误候选的边界。
logs.rotate CAD.logs.rotate 核查真实 404 搜索、日志更换后旧确认被拒、取消不变、仅清空当前日志、写入继续。
tasks.owner CAD.tasks.owner 切页未丢失下载，过期卸载身份未改变运行状态，正确身份移除同一受管包并释放端口。
tasks.partial CAD.tasks.partial 端口 53186 被占时保存仍成立，界面报告启动失败，编辑已存记录不重试首次启动。
terminal.session CAD.terminal.session 隔离 brew 页重连并完成安装，同 key 跨 provider 的真实 shell 隔离按 minio-delta 8467e2d6 限定复用。
cache.restart CAD.cache.restart caddyapp1 的独立进程累计探测为 [1,1]、[1,1]、[2,1]，仅替换项重新执行。
wire.contract CAD.wire.contract caddywire2 匹配 82 类型及 605 方法，核多余 bin 和过期 revision 反例。
```

排除项按独立模块入口判定。

```text
tool N/A 正式入口是 Web Server 下的独立模块
interaction N/A 没有独立结果编辑器或拖动参数面板，菜单和确认由行操作覆盖
dynamic N/A 无随输入尺寸切换的预览区，窗口断点由 ui.frame 覆盖
batch N/A 每次确认对应单个包或单个配置文件
database N/A HTTP 服务没有数据库接管流程
sql N/A 无 SQL 连接或备份入口
project N/A Site 是直接消费者，Caddy 不提供项目运行时选择器
dependency N/A 无独立依赖配置页，首站冷启动另验
drawer N/A 原版四个页签没有服务详情抽屉
```

## 默认配置 D1–D4 增量后审

Reviewer /root/post 对照 [D1–D4 前审](caddy-pre.md)、固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 和 082c8dd9 后的本轮改动。只读核对实际源码、脚本、主 Agent 的运行记录和截图，未重复启动测试。结论适用于 macOS arm64 的 Caddy 默认配置，取代旧证据中对默认 8180 演示站的假设。

- **D1 初始化通过。** 原版 fork/module/Caddy/index.ts 的 initConfig 以主文件缺失为条件。document.rs 在文件锁内处理首次读取和启动，空主文件也保留，缺副本不修补。cd-red 记录旧行为失败，cd-green 和 cd-run3 核对状态及扫描未创建文件、主副本并发首读、旧副本替换和链接拒绝。用 uchg 固定旧副本后第二次发布失败，调用报错，已写主文件保留。解除标记并重开仍读到旧副本，删除主文件才重新初始化。
- **D2 模板和导入通过。** 对固定提交的 static/tmpl/macOS/Caddyfile 作逐字节比较。cd-window2 用 tests/parity/caddy-default.cjs 执行原版初始化函数片段，模拟文件接口，在同一数据根比对两个实窗文件，各 683 字节。核实 ssl、caddy.log、vhost/caddy 三处替换，保留 CA、日志轮转、PHP 片段和通配导入。初审指出末尾无条件追加会绕过注释。复审确认在运行快照内按导入位置插入受管内容，已有 ID 文件排除同 ID 合成路由。cd-run3 两版在含空格和中文的根目录，以不同 Host 同端口分别读回 imported、managed，已有 ID 文件返回 existing，注释导入后端口可重新绑定。未改写磁盘模板。旧 storage 配置与 FrankenPHP 保留隐式加载的兼容行为。
- **D3 恢复与保存通过。** cd-window1 对照脚本失败未计入。cd-window2 及 cd-ui2 的 first-open、default-draft、missing-copy 图核对首次打开、外部改副本后点击读取新内容、草稿脏态及删副本再进入禁用。未改保存不动 mtime，恢复时主文件不动，保存后仅主文件更新，副本时间戳不变。cd-run3 补验未选版本和偏好指向已消失程序时仍可保存。现存程序继续要求核实身份与配置验证。
- **D4 服务通过。** cd-run 首次因自动 HTTPS 约束失败。改在临时 JSON 内隔离管理端与自动 HTTPS，cd-run3 验证 2.8.4 和 2.11.2 未访问配置页即可启动，engine.pid 与进程相符，PID 96308、96536 均无 TCP 监听。cd-real 的轮转策略冲突单列失败，修复后 cd-rotate 通过，另核 cd-tls、cd-hosts 的站点、证书及相邻引擎结果。首次双窗受热更新影响作废。cd-2windows2 和 cd-2wexit2 记录复测退出 0，显式配置的 64590、64591 均验证 HTTP、保存重启、日志和停止，重开保留配置及选择。ConfigRestarts 的 retryRestart 只由 Caddy 启用，沿用 800 ms 调度和代次检查。主 Agent 报告 config-restarts.mjs 四项通过，复核测试断言绑定失败最多重试一次，取消、关闭及代次失效均不重试。此项为模拟时钟测试，真实回滚和停止另见服务测试。

上述四项初审缺口均有对应处置。保留私有 CA、运行快照、回环监听限制和进程监管。原版行为对照脚本只证明初始化结果，未将其计为原版整窗实测。未扩展至其他平台或系统信任安装。


## 9b6fae8d 共享静态表探针复核

post-static-consumer-independent 依据补记的影响计划，逐项比对 c39c72df、acbbfddc 起点和 3cca3746 冻结的双向断言。登记实现未改，CLOSED 证据引用、版本及文件内容与冻结记录一致，仅沿用下述已测路径。

caddy.foreground-service 核对行启动 2.11.2 的 PID、HTTP 与坏配置未接替旧监听。caddy.static 核对 2.11.9 的发布、返回取消、确认仅删目标、离页取消和重试。过期身份保留进程的结论取自旧实测。本次未验证原版 static-caddy-版本 目录接管。

本模块仍由 Packages::catalog 读取私有收据。installed 为真须有受管快照，卸载继续按原路径和身份核验。原版目录兼容分支未对本模块启用。核实本模块 StaticVersions 两例通过及回执摘要，外部行不再显示 Unmanaged 且卸载禁用。该探针不代表本轮重跑模块业务。

PARITY module.caddy caddy.foreground-service post-static-consumer-independent APPROVED 9a055d78823f2125ea1d16e2b2cba6a6d4c4c7c8ebb58b2dc41b5014b9908070

PARITY module.caddy caddy.static post-static-consumer-independent APPROVED 0b58939e6ff44dae2338c62c2e244214abb92df2ca20dd075d032e2bdd59ab8d

## FrankenPHP 共享实现增量复核

7315700b 至 a826c4f0 的[独立影响审查](frankenphp-service-post.md)由 `/root/post` 完成。仅更新该表列明的既有行为摘要，保留原审查角色和证据。没有对这些目标重新迁移或扩大验收范围。

5bb47c5a 仅调整 FrankenPHP 探测拼接和缓存键。依据 [/root/post 续审](frankenphp-service-post.md)，仅更新 caddy.static 摘要，Caddy 探测及静态安装路径未变。

9c0602a5 依据 [/root/post 增量复核](frankenphp-service-post.md)续签 caddy.foreground-service。Caddy 仍执行 ensure_config，定向 caddy_defaults 通过。

公共工具条变更与摘要复核见 [独立增量后审](file-tools-post.md)（/root/post）。
