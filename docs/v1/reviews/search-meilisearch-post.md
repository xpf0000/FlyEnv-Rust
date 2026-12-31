# Meilisearch 独立迁移后审

审查人 search_post。范围为 macOS arm64，审查通过。3 项行为均在沿用原版流程时保留了项目已有的安全或数据保护。

## 复核方法

相邻原版固定为 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。Rust 起点为 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加已有工作区修改。对照启动时保存的 before、真实增量和当前工作树，逐一校验 42 项冻结记录的起点摘要。按本目标正式入口独立追正反两向，核实既有保护和新增外部动作。范围不含其他平台。

原版 src/render/components/MeiliSearch、src/fork/module/MeiliSearch 与 src/modules/MeiliSearch、crates/modules/meilisearch 的 UI、发现、服务、文档及发行物互查。另从原版 ASide、Module、ServiceManager、VersionManager、Conf、Log 追入新版控制器。入口、服务、文件和缓存分别看实窗、系统结果与反例。

按 docs/v1/evidence/macos/search-engines/meilisearch/checks.md 及同级 parity.md 定位证据。直接复核已执行的原始日志、测试代码、Vue 复拍和 App.tsx 截图，未同时另起服务。对照图的合成目录不等同于真实进程证据，单项侧栏也不代替正式导航。标题区、字体、按钮阴影、编辑器着色和悬浮工具沿用原生宿主差异。

本目标的 10 项公共探针共含 32 个通过结果。逐份核对命令、源码摘要、断言结果及适用范围，并将 processes.md 摘录与原始进程输出比对。

## 原版行为与正式实现

S01 至 S06、S13。核查分类顺序、空组、可见性、转页、服务表、目录、备注、别名、操作和生命周期。原 watchShowHide 显示即查、隐藏即停。起点 LazyService 按需初始化，设置隐藏只变更导航，已托管服务仍由原所有者监管。见 docs/v1/modules/module-visibility.md。保留启动归属与数据回滚保护，不把展示偏好视为结束操作。

S07 至 S12。目录请求与本地安装状态分开核验。原版启动时对 Cellar 项尝试强制重新链接，新版继续沿用起点的系统写入限制，不因启动服务而直接改全局链接。核对配置导入只改草稿、立即保存时的原版比较行为、另存和提交分别落盘。日志切换、轮转及清空按文件身份核验。内置 MCP 按指定版本投影文件，重试已安装项不重复覆盖。

- `meilisearch.installed-service`　M01、M03。目录键取完整 bin，默认目录按头两段版本。确认选择不迁移数据和当前进程，仅下次启动应用。配置、默认和工作目录的首次创建分开检查。启动时使用已校验的 TOML 快照，MCP 路径不套用 UI 的自定义工作目录。两版分别重读索引。
- `ME-UI`　M01、M03、M04。核对六组的字段顺序、布尔选项、帮助、目录或文件控件和输入延迟。先取原文，再对照活动项、停用和立即保存。多等号、注释、相似前缀和未知项使用已有保留原文的约束。地球在点击时重读地址，仍核监听归属，页面只有当前 stderr。根据 Common.tsx 到 CommonFields.tsx 的 insetForm 实际分支核对 Folder.svg。缺少任意一个使用方、只列图标及同扩展名其他文件均被门禁拒绝。无版本时可开选框，选后不写目录绑定。
- `ME-REL`　M02。按原名 MeiliSearch-V、meilisearch-V 缓存和同名目录下的 meilisearch 可执行文件回溯到单文件安装。核验执行位和版本后才发布，保留非全局可写权限。Homebrew 只有 meilisearch，不误加其他 tap 或 MacPorts。Composition.ts 显式传入宿主已有的终端会话。受控 brew 只执行选中公式，等待命令完成后核对重扫及状态。

## 正式入口和边界复查

从搜索引擎分类和服务开关反查 ASide、ServiceSwitch、ModuleInstalledItem 与 StartupGroupRuntime。冷进按现有选择决定标签，已打开的页不会因后台扫描被扭转。相同版本不同路径、重叠的应用和自定义根、首个 which 命中及替换失效分别有反例。无版本行的路径弹层保留原错误，辅助功能描述仍含命令和换行。样式按 #f56c6c 复读，备注以空版本与实际路径隔离。启动组可保存空版本路径，执行时保留原版的失败与后续成员继续条件。受管身份保护阻止失效项接管服务或改写有效选择。

重新进入页面、点工具、停止失败和配置重启分别沿实际控制器追踪。原版 Conf 的保存以写入完成后 800 毫秒为界。两个编辑相距 200 毫秒时，若仍在停止则等待同一停止，若新代已进入启动则只在成功后再停。状态迟到、失效、普通失败和没有错误码的投递异常分别复核。旧定时器不会重启用户手动切换的进程。

复查按需扫描和隐藏后仍受管的例外。实窗以设置页的独立开关启动，再隐藏、恢复、隐藏分类，核对 showItem、进程与退出清理。顶部和折叠提示以原版 DOM 为准，实测中英文各八项，早期未显示和最终文字分别检查。原版另有忙、加载和未选三项，未将它们计入这十六组。名称按下与开关按下的目标不同。

配置和日志均复查定位、选择、快捷键、另存、只读范围及清空。沿原版实参复核词法颜色，另用相邻原版 Monaco 0.55.1 的四主题比较 322 行 YAML、379 行 INI，非空白字符颜色未见新增差异。配对括号着色另测，未将离线主题比较当作四套主题实窗。原生字体、概览、阴影和长路径换行存在记录在案的差别。本模块源码与日志按原版 INI 调用。真实进程运行图与原版模拟状态图分别核查。

既有保护的授权来自任务起点的 AGENTS.md 以及各处已存在的文件、进程和凭据限制。逐项对照固定前审的实际效果，额外请求、写入及阻断条件从真实消费者反查。测试限定 macOS arm64。其他平台、未操作的系统 Homebrew 和完整个人环境不在此结论内。

## 逐项断言

core.entry meilisearch.core.entry 除入口及页签外，追到服务工具行目录按钮、按 bin 持久化及下次启动的 cwd。进程和数据库分别核对。

EFFECT init meilisearch.core.entry 首次配置页与磁盘 server/meilisearch/meilisearch.toml 均能读到 localhost:7700。查看前没有通过测试写入配置，读取稳定后无新增错误。

core.failure meilisearch.core.failure 以 data.ms/VERSION 不兼容和目录身份改变为反例，确认失败发生在复用数据前，恢复已登记位置后原文档仍可读。

core.scope meilisearch.core.scope 核对启动时已有文件摘要与本次变更。版本行用目录夹具，进程另用 1.24.0 发行程序和独立数据根。结论限 macOS arm64。

ui.frame meilisearch.ui.frame 对照 24 对同态整窗和其余菜单、错误行。800 中文深色及 1200、1480 浅色覆盖展开和折叠。280 点侧栏的首行 y143，45 点深色折叠为 y199。

EFFECT icon meilisearch.ui.frame 复核两份 2× 原图摘要，裁取展开侧栏无文字区，按实际墨迹测得原版 18 × 10 点、新版 18 × 10 点。三道斜条高低和两侧留白一致，最短一条未被裁掉。

ui.controls meilisearch.ui.controls 两行与空表对读。版本文字不触发手动选择，路径及备注与本行绑定，菜单、目录和折叠开关均可单独使用。

ui.extras meilisearch.ui.extras 四个顶签。运行地球、工作目录和编辑笔同属标题区。源码和常用在底栏切换，文档仍指向旧地址。日志页仅 stderr。

EFFECT menu meilisearch.ui.extras 对照空表及首个已安装行。空表没有可展开的行菜单。已安装行展开后按顺序只有 Add To PATH 和 Set Alias。用系统命令查询、别名取消以及错误行禁用分支另验实际操作。

interaction.nested meilisearch.interaction.nested 复查六组 28 个字段与中英文 56 条提示，各断点两侧为 2、3、4、5 列。实窗检查末项及立即保存，另核 100 MB 逐字输入、中间停顿、前后空格、来源回读和禁用再启用。

files.write meilisearch.files.write 核对 AppKit 另存 apache-custom.conf 在配置目录及 Runtime-Export 的实际原文，导入源和原 meilisearch.toml 均保持旧字节。另存用当前编辑内容。

files.collision meilisearch.files.collision 原 apache-custom.conf 预置 existing=old。覆盖取消后仍为原文，确认后才成为新草稿，主文件由另一次保存修改。

panels.native meilisearch.panels.native 逐次核对打开和另存面板各两次取消、隐藏项、各自记住的目录。Finder 选中独立标识目录内的 meilisearch.toml，验完关闭新窗口。

service.direct meilisearch.service.direct window-meilisearch 的 57859 端口分别由 16631、16682 占用。两份记录按 cwd 分开，重开后复查原索引。

service.transition meilisearch.service.transition 用独立隔离程序核对 1104 的启动、停止、受控超时、返回服务页和重试。命令进行中关闭重复入口，超时后行内和侧栏恢复到原进程。短命程序连续失败两次后，原行仍可启动。

EFFECT lifecycle meilisearch.service.transition 核对 PID 1104、启动时间 Wed Dec 30 21:45:02 2026 +0800 与监听 53896。超时后离页再进，仍是同一可执行文件、原进程和端点。从侧栏再次请求停止。最后原进程、服务开关占用和端口均释放。

service.consumers meilisearch.service.consumers 实窗具名组启动后，侧栏停止 26034。侧栏再启动 26400，不改文件按快捷键没有换进程。保存实际改动后进程变为 26514，再由托盘结束。复读首选程序未变。前后监听分别为 56065 和 56186，停后均释放。选择新目录只在下次启动应用。MCP 指定旧版本时未改变 UI 绑定。

messages.error meilisearch.messages.error 检查两次短命进程启动的顶部消息区域，各有一个 Operation failed，未把第一次的消息带到第二次。

messages.lifetime meilisearch.messages.lifetime 对照实窗脚本的 3200 ms 悬停后仍只有一条，关闭后再次触发，再移开直至条数为零。只看最初一帧无法证明释放。

installations.first meilisearch.installations.first 安装前复查 user.json，未预置目标选择。首次发布后同时复核当前版本、服务选中态和 app/meilisearch-1.24.0/meilisearch，未点击启动或手动换版。并与预装两行冷进的 1.51.0 区别。

EFFECT install meilisearch.installations.first 安装前未用夹具预置可执行文件。实际安装后 app/meilisearch-1.24.0/meilisearch 的路径、自动选中和受管收据一致。本次解包或复制到位的程序确可探测，后续移出、还原与删除按同一目录核验。

installations.coexist meilisearch.installations.coexist 实窗同时看到 1.51.0 与 1.24.0 两条程序，核对选中状态、路径及可执行动作。已装标志和运行标志分开。

installations.path meilisearch.installations.path 旧 user.json 只留 path 和 version 时恢复第二行 1.24.0。移除额外扫描目录后，原目录实体、选择及无关设置均在。

installations.rows meilisearch.installations.rows 七列按版本、路径、备注、环境变量、别名、服务和操作排列。窄窗保留右侧操作。菜单与备注键按程序区分，实测 Bash、Zsh 添加、重开和移除，Finder 打开隔离安装目录。

versions.catalog meilisearch.versions.catalog 核对原接口 mac.arm 的 46 个有效版本及缓存二读一致。另有 Homebrew 的 meilisearch，无 MacPorts。

versions.change meilisearch.versions.change 检查 1.24.0 的原包缓存与在线实际下载。重扫对已接纳行核验本地状态，移动并还原安装后未重取目录。两次取消和错误大小写均不删除，输入 Force Delete 后释放安装，保留缓存与用户数据。

static.initial meilisearch.static.initial 用生产 StaticTable 的受控传输样本区分无数据和已收到 1024 字节但总量未知两种状态。两者都显示 0%，轨道均未填色。

static.partial meilisearch.static.partial 核对 281 点轨道上约 70.5 点的 25% 填充。完成后回到卸载操作，无残留填充。数值来自受控事件。

static.cancel meilisearch.static.cancel 实窗离页再进保留任务。发布层另核中途取消、同版互斥和另一行成功，重试可发布。没有添加原版表格不存在的取消按钮。

packages.partial meilisearch.packages.partial 本页只有 meilisearch 一项，实窗验可用状态。部分失败与保留成功项由同一 PackageCatalog 及 Rust 混合输入反例覆盖。

packages.trust meilisearch.packages.trust 按命令记录核对只操作 meilisearch，无自动添加第三方源。取消后未发卸载。

upgrade.preview meilisearch.upgrade.preview 复核宿主 PackageCatalogUpgrade 的 11 例与 BrewUpgradeDialog 的 6 例，涉及 revision、未链接版本、链接冲突与退出后重采样。属于共用控制器覆盖。

config.persist meilisearch.config.persist 区分主文件、默认副本和运行快照。常用页在 500 ms 边界前保存能取得新值，按键禁用再启用可恢复，旧编辑不会覆盖另一份文件。另查刚导入即保存时原文件未变。

config.effective meilisearch.config.effective 检查 --config-file-path 指向启动快照及各版本 /version。主密钥、TLS 和双向 TLS 的匿名拒绝和凭证成功分开计算。TOML 导入指令的行为由真实程序决定。

logs.rotate meilisearch.logs.rotate 比对 meilisearch-1.51.0-start-error.log 的追加和同名替换。取消清空保留文本，确认只清当前文件并保留旧文件。另与 LogReader 的缺文件和禁用工具交叉核对。

tasks.owner meilisearch.tasks.owner 核对传输行的 URL、版本与执行文件身份，慢行未结束时离开并返回，刷新后仍能接回。发布层拒绝同版并发，不阻断其他版本。

tasks.partial meilisearch.tasks.partial 慢行取消不影响另一版已发布的程序。另核 MCP 重试后程序未被改写，清理仍复核安装身份。

terminal.session meilisearch.terminal.session 检查 meilisearch 的受限命令和真实 PTY。切服务再回版本页仍是原任务，结束后重读状态。TerminalProviders 另用同号句柄核对隔离。

cache.restart meilisearch.cache.restart 两条程序在四次独立进程中均可见，按次复查探测增量 [1,1]、[0,0]、[0,1]、[0,0]。替换第二条后只重验该程序，失败的空版本不被缓存成可用项。

wire.contract meilisearch.wire.contract 核对路由登记、版本进度与取消序列化及旧单行入口。MCP 指定 1.24.0 安装再重试，原二进制未改，投影 2 份配置和 2 份日志。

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

- ME-UI。常用面板的延迟编辑先经 flushCommon 提交到草稿，查找再切源码，刷新仍需处理未保存修改。核 MeiliSearchCommon 四例及配置、错误日志的实窗右组，保留导入导出、模板和保存后重启的终态。日志按当前安装读取且不允许替换。
- meilisearch.installed-service。保留按 bin 的工作目录、VERSION、运行行与地址复读，仍核 PID 和代次。1.51.0 三种宽度实启并回收。面板槽 32×32，居中图标 20×20，英中浅色 2× 悬停图的 64×64 背景内，绿色墨迹两轴均为 17–46。中文深色 800 另核。服务错误只合并已由窗口提示的当次故障。
- ME-REL。版本页只因同一模块和安装表文件受影响，Static、Brew、终端确认、删除归属均不经新增控件或启停通知。

## 双向核对摘要

PARITY module.meilisearch meilisearch.installed-service search_post APPROVED ab8beee8c0a0e6a87968798778d25c2fc9fb6b09b72a672967da43efb970119c

PARITY module.meilisearch ME-UI search_post APPROVED 808029d1964fa31687bd078945db9f51456fdfdd539f9a8799b18509b9b20980

PARITY module.meilisearch ME-REL search_post APPROVED 0975ceba5705abe6400e9aa7ee104c9c31473c8a764af48b1fe09aa1c36b98ee

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `search_post`。适用项为`ME-REL`、`ME-UI`、`meilisearch.installed-service`。按 bin 的目录、单文件发行、Homebrew 和共享 TOML 保持原样。错误配置不建索引，日志仍取所选版本的 stderr。详见[公共改动增量后审](governance-shared-post.md)。

## 2026-12-31 共享编辑器和服务入口增量后审

本轮由 `governance_platform_pre` 独立复核 macOS arm64，沿用原登记键 `search_post`。直接引用编辑器的记录为 `ME-UI`。配置按原有 TOML 与常用项操作，日志仍只读所选版本的 stderr。另核公共服务入口涉及的 `meilisearch.installed-service`，现有服务未启用该启动清理入口。本次其余更新只涉及共享测试回执。详见[共享编辑器增量后审](governance-shared-editor-post.md)。
