# Typesense 独立迁移后审

审查人 search_post。范围为 macOS arm64，审查通过。3 项行为均在沿用原版流程时保留了项目已有的安全或数据保护。

## 复核方法

相邻原版固定为 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。Rust 起点为 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加已有工作区修改。对照启动时保存的 before、真实增量和当前工作树，逐一校验 42 项冻结记录的起点摘要。按本目标正式入口独立追正反两向，核实既有保护和新增外部动作。范围不含其他平台。

原版 src/render/components/Typesense、src/fork/module/Typesense 与 src/modules/Typesense、crates/modules/typesense 的 UI、发现、服务、文档及发行物互查。另从原版 ASide、Module、ServiceManager、VersionManager、Conf、Log 追入新版控制器。入口、服务、文件和缓存分别看实窗、系统结果与反例。

按 docs/v1/evidence/macos/search-engines/typesense/checks.md 及同级 parity.md 定位证据。直接复核已执行的原始日志、测试代码、Vue 复拍和 App.tsx 截图，未同时另起服务。对照图的合成目录不等同于真实进程证据，单项侧栏也不代替正式导航。标题区、字体、按钮阴影、编辑器着色和悬浮工具沿用原生宿主差异。

本目标的 10 项公共探针共含 32 个通过结果。逐份核对命令、源码摘要、断言结果及适用范围，并将 processes.md 摘录与原始进程输出比对。

## 原版行为与正式实现

S01 至 S06、S13。核查分类顺序、空组、可见性、转页、服务表、目录、备注、别名、操作和生命周期。原 watchShowHide 显示即查、隐藏即停。起点 LazyService 按需初始化，设置隐藏只变更导航，已托管服务仍由原所有者监管。见 docs/v1/modules/module-visibility.md。保留启动归属与数据回滚保护，不把展示偏好视为结束操作。

S07 至 S12。目录请求与本地安装状态分开核验。原版启动时对 Cellar 项尝试强制重新链接，新版继续沿用起点的系统写入限制，不因启动服务而直接改全局链接。核对配置导入只改草稿、立即保存时的原版比较行为、另存和提交分别落盘。日志切换、轮转及清空按文件身份核验。内置 MCP 按指定版本投影文件，重试已安装项不重复覆盖。

- `typesense.installed-service`　T01、T03。真实非零退出仍报告版本。带 Typesense 版本横幅的诊断与错误文本分开检查。INI 先读 server 再读根级，先建日志目录。API 和 peer 分别验身份，数据标记防跨版复用，启动失败不能删除已有目录。原版启动输出追加到文件，起点改用私有无名句柄，避免将 INI 中的凭据写入启动诊断。
- `TS-UI`　T01、T03。缺主文件才初始化 INI 及默认，打开配置不提前创建日志或索引。服务表无额外网页，配置是单个源码页，日志不依附当前版本。原默认 xyz 与起点的私密字段遮蔽分开查，原文、另存和重新认证各有结果。沿用随机密钥、回环和默认关 CORS。新配置不写原版弱默认值。导入和导出沿用起点 maskKeys 保护。
- `TS-REL`　T01、T02。tar.gz 上提后定位 typesense-server。Homebrew 区分官方源和完整公式，原版 typesense/homebrew-tap 与规范名 typesense/tap 对应同一源。核对 @ 兄弟版本、首次尝试保存、取消与手动重试。既有系统写入确认及命令白名单保留。单独验证 tap 与公式查询都能先结束，慢请求没有阻塞另一侧。新增 serde 派生只约束 brewInitiated 的 attempted 参数，未向其他提供方开放额外查询。

## 正式入口和边界复查

从搜索引擎分类和服务开关反查 ASide、ServiceSwitch、ModuleInstalledItem 与 StartupGroupRuntime。冷进按现有选择决定标签，已打开的页不会因后台扫描被扭转。相同版本不同路径、重叠的应用和自定义根、首个 which 命中及替换失效分别有反例。无版本行的路径弹层保留原错误，辅助功能描述仍含命令和换行。样式按 #f56c6c 复读，备注以空版本与实际路径隔离。启动组可保存空版本路径，执行时保留原版的失败与后续成员继续条件。受管身份保护阻止失效项接管服务或改写有效选择。

重新进入页面、点工具、停止失败和配置重启分别沿实际控制器追踪。原版 Conf 的保存以写入完成后 800 毫秒为界。两个编辑相距 200 毫秒时，若仍在停止则等待同一停止，若新代已进入启动则只在成功后再停。状态迟到、失效、普通失败和没有错误码的投递异常分别复核。旧定时器不会重启用户手动切换的进程。

复查按需扫描和隐藏后仍受管的例外。实窗以设置页的独立开关启动，再隐藏、恢复、隐藏分类，核对 showItem、进程与退出清理。顶部和折叠提示以原版 DOM 为准，实测中英文各八项，早期未显示和最终文字分别检查。原版另有忙、加载和未选三项，未将它们计入这十六组。名称按下与开关按下的目标不同。

配置和日志均复查定位、选择、快捷键、另存、只读范围及清空。沿原版实参复核词法颜色，另用相邻原版 Monaco 0.55.1 的四主题比较 322 行 YAML、379 行 INI，非空白字符颜色未见新增差异。配对括号着色另测，未将离线主题比较当作四套主题实窗。原生字体、概览、阴影和长路径换行存在记录在案的差别。本模块源码与日志按原版 INI 调用。真实进程运行图与原版模拟状态图分别核查。

既有保护的授权来自任务起点的 AGENTS.md 以及各处已存在的文件、进程和凭据限制。逐项对照固定前审的实际效果，额外请求、写入及阻断条件从真实消费者反查。测试限定 macOS arm64。其他平台、未操作的系统 Homebrew 和完整个人环境不在此结论内。

## 逐项断言

core.entry typesense.core.entry 由搜索引擎进入服务表和版本管理，追到服务器 API 与 peer 两个监听，核实换版后数据和工作目录归属。

EFFECT init typesense.core.entry 首次配置页与磁盘 server/typesense/typesense-server.ini 均能读到 api-port = 8108。查看前没有通过测试写入配置，读取稳定后无新增错误。

core.failure typesense.core.failure 追查跨版本目录标记失败和回滚条件，使用已有数据不允许改标。本次新建的空目录和旧索引区别处理。

core.scope typesense.core.scope 核对启动时已有文件摘要与本次变更。版本行用目录夹具，进程另用 30.2 发行程序和独立数据根。结论限 macOS arm64。

ui.frame typesense.ui.frame 对照 21 对同态整窗和其余菜单、错误行。800 中文深色及 1200、1480 浅色覆盖展开和折叠。280 点侧栏的首行 y143，45 点深色折叠为 y199。

EFFECT icon typesense.ui.frame 复核两份 2× 原图摘要，裁取展开侧栏无文字区，按实际墨迹测得原版 21.5 × 20.5 点、新版 21.5 × 20.5 点。圆点和斜向笔画完整，墨迹未撑满标称图框。

ui.controls typesense.ui.controls 两行与空表对读。版本文字不触发手动选择，路径及备注与本行绑定，菜单、目录和折叠开关均可单独使用。

ui.extras typesense.ui.extras 四个顶签。INI 仅源码，日志只有共享主文件。排查了额外常用项、网页、配置外链及 MacPorts，均未注册。

EFFECT menu typesense.ui.extras 对照空表及首个已安装行。空表没有可展开的行菜单。已安装行展开后按顺序只有 Add To PATH 和 Set Alias。用系统命令查询、别名取消以及错误行禁用分支另验实际操作。

interaction.nested typesense.interaction.nested 按更多、别名、取消回到原行。另看备注输入中文、提交、Esc 放弃覆盖、重开仍在和清空后重读。

files.write typesense.files.write 核对 AppKit 另存 apache-custom.conf 在配置目录及 Runtime-Export 的实际原文，导入源和原 typesense-server.ini 均保持旧字节。另存用当前编辑内容。

files.collision typesense.files.collision 原 apache-custom.conf 预置 existing=old。覆盖取消后仍为原文，确认后才成为新草稿，主文件由另一次保存修改。

panels.native typesense.panels.native 逐次核对打开和另存面板各两次取消、隐藏项、各自记住的目录。Finder 选中独立标识目录内的 typesense-server.ini，验完关闭新窗口。

service.direct typesense.service.direct window-typesense 中 30.2 的 17196、17531 和 29.1 的 18060、18421 使用 57958、57959。分别写读、重开并释放 API 和 peer。

service.transition typesense.service.transition 用独立隔离程序核对 1688 的启动、停止、受控超时、返回服务页和重试。命令进行中关闭重复入口，超时后行内和侧栏恢复到原进程。短命程序连续失败两次后，原行仍可启动。

EFFECT lifecycle typesense.service.transition 核对 PID 1688、启动时间 Wed Dec 30 21:45:36 2026 +0800 与监听 54005、54006。超时后离页再进，仍是同一可执行文件、原进程和端点。从侧栏再次请求停止。最后原进程、服务开关占用和端口均释放。

service.consumers typesense.service.consumers 实窗具名组启动后，侧栏停止 29059。侧栏再启动 29352，不改文件按快捷键没有换进程。保存实际改动后进程变为 29591，再由托盘结束。复读首选程序未变。前后监听分别为 56322、56323 和 56424、56323，停后均释放。另查 MCP 的启动及重启 PID 96556、96746，最终停止。

messages.error typesense.messages.error 检查两次短命进程启动的顶部消息区域，各有一个 Operation failed，未把第一次的消息带到第二次。

messages.lifetime typesense.messages.lifetime 对照实窗脚本的 3200 ms 悬停后仍只有一条，关闭后再次触发，再移开直至条数为零。只看最初一帧无法证明释放。

installations.first typesense.installations.first 安装前复查 user.json，未预置目标选择。首次发布后同时复核当前版本、服务选中态和 app/typesense/30.2/typesense-server，未点击启动或手动换版。并与预装两行冷进的 30.2 区别。

EFFECT install typesense.installations.first 安装前未用夹具预置可执行文件。实际安装后 app/typesense/30.2/typesense-server 的路径、自动选中和受管收据一致。本次解包或复制到位的程序确可探测，后续移出、还原与删除按同一目录核验。

installations.coexist typesense.installations.coexist 实窗同时看到 30.2 与 29.1 两条程序，核对选中状态、路径及可执行动作。已装标志和运行标志分开。另查非零退出带 Typesense 版本横幅的真实探测。

installations.path typesense.installations.path 旧 user.json 只留 path 和 version 时恢复第二行 29.1。移除额外扫描目录后，原目录实体、选择及无关设置均在。

installations.rows typesense.installations.rows 七列按版本、路径、备注、环境变量、别名、服务和操作排列。窄窗保留右侧操作。菜单与备注键按程序区分，实测 Bash、Zsh 添加、重开和移除，Finder 打开隔离安装目录。

versions.catalog typesense.versions.catalog 核对原接口 mac.arm 的 9 个有效版本及缓存二读一致。另有 Homebrew 的 typesense/tap/typesense-server，无 MacPorts。

versions.change typesense.versions.change 检查 30.2 的原包缓存与在线实际下载。重扫对已接纳行核验本地状态，移动并还原安装后未重取目录。两次取消和错误大小写均不删除，输入 Force Delete 后释放安装，保留缓存与用户数据。

static.initial typesense.static.initial 用生产 StaticTable 的受控传输样本区分无数据和已收到 1024 字节但总量未知两种状态。两者都显示 0%，轨道均未填色。

static.partial typesense.static.partial 核对 281 点轨道上约 70.5 点的 25% 填充。完成后回到卸载操作，无残留填充。数值来自受控事件。

static.cancel typesense.static.cancel 实窗离页再进保留任务。发布层另核中途取消、同版互斥和另一行成功，重试可发布。没有添加原版表格不存在的取消按钮。

packages.partial typesense.packages.partial 基础公式、待信任的 @29 和读取失败的 @28 同批核验。外部同名项不进 info，基础行仍可安装。

packages.trust typesense.packages.trust 取消添加后没有 tap 写入，手动确认只添加一次。信任 @29 被拒仍可重试，成功后单独发起安装，@28 仍不可安装。

upgrade.preview typesense.upgrade.preview 复核宿主 PackageCatalogUpgrade 的 11 例与 BrewUpgradeDialog 的 6 例，涉及 revision、未链接版本、链接冲突与退出后重采样。属于共用控制器覆盖。

config.persist typesense.config.persist 已有 INI 不补建默认文件。随机密钥导出只出现 <stored-api-key>，保存回原文保留密钥。区分原桌面与已存在的私有配置。另查刚导入即保存时原文件未变。

config.effective typesense.config.effective 对照 [server] 优先和根级回退、--config 与 --log-dir，正确密钥能认证写读，空或错误凭证拒绝。

logs.rotate typesense.logs.rotate 比对 log/typesense.log 的追加和同名替换。取消清空保留文本，确认只清当前文件并保留旧文件。另与 LogReader 的缺文件和禁用工具交叉核对。

tasks.owner typesense.tasks.owner 核对传输行的 URL、版本与执行文件身份，慢行未结束时离开并返回，刷新后仍能接回。发布层拒绝同版并发，不阻断其他版本。

tasks.partial typesense.tasks.partial 慢行取消不影响另一版已发布的程序。另核 MCP 重试后程序未被改写，清理仍复核安装身份。

terminal.session typesense.terminal.session 检查 typesense/tap/typesense-server 的受限命令和真实 PTY。切服务再回版本页仍是原任务，结束后重读状态。TerminalProviders 另用同号句柄核对隔离。

cache.restart typesense.cache.restart 两条程序在四次独立进程中均可见，按次复查探测增量 [1,1]、[0,0]、[0,1]、[0,0]。替换第二条后只重验该程序，失败的空版本不被缓存成可用项。

wire.contract typesense.wire.contract 核对路由登记、版本进度与取消序列化及旧单行入口。MCP 指定 30.2 安装再重试，原二进制未改，投影 2 份配置和 1 份日志。

## 排除项复核

逐项核对注册能力、可达操作及原版入口，以下范围没有独立功能入口。

tool N/A 入口来自搜索引擎分类，未在工具箱注册独立卡片。

dynamic N/A 无按输入内容尺寸重新计算占位的生成器。普通窗口断点和滚动归入 UI 检查。

batch N/A 无用户多输入批量生成文件功能，版本扫描分项失败另验。

database N/A 原版将搜索服务注册为普通服务，无数据库接管向导。索引及目录保护归服务和配置验收。

sql N/A 原版无 SQL 配置节、导入导出或 SQL 客户端入口。

project N/A 原版无语言工程列表与项目运行入口。

dependency N/A 没有要求先打开其他语言模块才能取得的工程依赖。

drawer N/A 无独立抽屉业务。目录、别名、文件与确认弹窗分别验证。

## 2026-12-31 文件工具、面板和启动增量

以 Rust 5ec12a2d 加桌面接续改动为起点。shared_post 独立通过 [F1–F3 后审](file-tools-post.md)中 2026-12-31 的文件工具与面板部分，source_review 独立通过 [S1–S4 后审](search-compat-post.md)中的启动与错误部分。此处只合并两份结论。保留 search_post 历史登记键、原意见、排除范围和观察修订。两位审查者均未批准本人前审的部分。

本页复核 3 条和 35 个既有场景键。另核 ConfigActionsReview 两例、ConfigScrollbar 一例和 LogReader 六例的更新回执。[工具栏实窗](../evidence/macos/file-tools-and-panels.md)和[启动验证](../evidence/macos/search-startup.md)区分公共探针与目标实际操作。平台限 macOS arm64 开发宿主。

- typesense.installed-service。两版的同版无标记原库接续按 S1 新增受限分支。只在原版私有目录内，确认最后完整会话和数据、状态归属，启动通过认证、双监听及就绪复核才独占写入发行标记。分离布局须核实后台线程的去空格和加载记录。运行期间替换同名旁目录的四次重启均在停旧进程前被拒。旧 PID、监听和文档仍可用，跨版及未知归属继续拒绝。
- TS-UI。29.1、30.2 两种布局的服务行和侧栏共读回旧文档 8 次，清日志后保存重启另验 4 次。S3 核重启失败能再次操作。单个 INI 源码页及 server 日志有唯一右组，日志仍按文件身份核游标和清空，密钥遮蔽与导入导出保护保留。未添加常用页或网页面板。
- TS-REL。仅引用同一模块和安装表，包安装、tap、公式查询、确认及失败重试不经查找或服务通知。两版本实测没有修改用户原库，真实 30.2 仅检查未标记证据。

## 双向核对摘要

PARITY module.typesense typesense.installed-service search_post APPROVED 1757ecc8d96945110ddfcfe5637d160b3c4db5725a5c760373b242df69b20229

PARITY module.typesense TS-UI search_post APPROVED 348eba6f118aadc58e7b977952880b71a8d53c8dfd946ca29edd55160f27868f

PARITY module.typesense TS-REL search_post APPROVED ae5b2ef49ba62a571c37b830e8b216e8e38b2bc4362132d354393a9cd7234831

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `search_post`。适用项为`TS-REL`、`TS-UI`、`typesense.installed-service`。独立 tap 和公式请求、拒绝后的记录及命名空间仍走 TappedVersions。共享 INI、日志和双监听归属继续沿用原保护。详见[公共改动增量后审](governance-shared-post.md)。

## 2026-12-31 共享编辑器和服务入口增量后审

本轮由 `governance_platform_pre` 独立复核 macOS arm64，沿用原登记键 `search_post`。直接引用编辑器的记录为 `TS-UI`。共享 INI、typesense.log 及文件操作路径不变，缩略宽度不改变日志来源。另核公共服务入口涉及的 `typesense.installed-service`，现有服务未启用该启动清理入口。本次其余更新只涉及共享测试回执。详见[共享编辑器增量后审](governance-shared-editor-post.md)。
