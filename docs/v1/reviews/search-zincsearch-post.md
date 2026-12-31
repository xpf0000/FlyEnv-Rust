# ZincSearch 独立迁移后审

审查人 search_post。范围为 macOS arm64，审查通过。原版行为一致 1 项，保留已有安全或数据保护 5 项。

## 复核方法

相邻原版固定为 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。Rust 起点为 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加已有工作区修改。对照启动时保存的 before、真实增量和当前工作树，逐一校验 42 项冻结记录的起点摘要。按本目标正式入口独立追正反两向，核实既有保护和新增外部动作。范围不含其他平台。

原版 src/render/components/ZincSearch、src/fork/module/ZincSearch 与 src/modules/ZincSearch、crates/modules/zincsearch 的 UI、发现、服务、文档及发行物互查。另从原版 ASide、Module、ServiceManager、VersionManager、Conf、Log 追入新版控制器。入口、服务、文件和缓存分别看实窗、系统结果与反例。

按 docs/v1/evidence/macos/search-engines/zincsearch/checks.md 及同级 parity.md 定位证据。直接复核已执行的原始日志、测试代码、Vue 复拍和 App.tsx 截图，未同时另起服务。对照图的合成目录不等同于真实进程证据，单项侧栏也不代替正式导航。标题区、字体、按钮阴影、编辑器着色和悬浮工具沿用原生宿主差异。

本目标的 8 项公共探针共含 26 个通过结果。逐份核对命令、源码摘要、断言结果及适用范围，并将 processes.md 摘录与原始进程输出比对。

## 原版行为与正式实现

S01 至 S06、S13。核查分类顺序、空组、可见性、转页、服务表、目录、备注、别名、操作和生命周期。原 watchShowHide 显示即查、隐藏即停。起点 LazyService 按需初始化，设置隐藏只变更导航，已托管服务仍由原所有者监管。见 docs/v1/modules/module-visibility.md。保留启动归属与数据回滚保护，不把展示偏好视为结束操作。

S07 至 S12。目录请求与本地安装状态分开核验。原版启动时对 Cellar 项尝试强制重新链接，新版继续沿用起点的系统写入限制，不因启动服务而直接改全局链接。核对配置导入只改草稿、立即保存时的原版比较行为、另存和提交分别落盘。日志切换、轮转及清空按文件身份核验。内置 MCP 按指定版本投影文件，重试已安装项不重复覆盖。

- `ZNS1`　Z01。追到五个顶签、独立开关、当前行控制、目录和命令。实际版本选择来自发现和启动，版本文字自身不改变选中。按七列复核常规及折叠布局。探测失败行只在既有组的历史路径匹配，新建组不列作候选。真实启动链核对拒绝、继续运行以及保留旧选择。
- `ZNS2`　Z02。缓存名沿 URL 文件名，目录 zincsearch/V 下发布同名程序。原版扫描会在安装旁建 .env 和 data，起点已有保护让探测在私有临时目录进行，不给任意安装目录写凭据。保留 beta 后缀以区分发行物、运行和日志。以两个真实版本的发布收据、摘要与静态目录核验，保留安装外数据及共享配置。
- `ZNS3`　Z03。启动前与编辑前共用首次初始化。按六个变量和文档注释检查主文件与默认文件，已有主文件不补默认。配置与另存使用用户原文，启动失败诊断再过滤敏感键和值。
- `ZNS4`　Z01、Z03。解析忽略空行和注释，首个等号后保留内容，后值覆盖。沿用预存的环境变量筛选、缺地址时回环、私有 cwd 与监听归属校验。原版只回填用户、密码、数据、端口。两秒后核真实监听，分别读当前版本 stdout 和 stderr。
- `ZNS5`　Z01。追查 running 到点击再到 web_url。0.0.0.0 和 :: 均走回环，重读端点后再比对运行快照及监听进程。起点只允许已核验本地目标，未把批准范围扩大到外部主机。两版均实测根路径跳转。
- `ZNS6`　S06、S08、S12。具名组、侧栏和托盘持同一服务所有者。MCP 的指定版本、安装重试和文件投影另查。静态发布不接管索引，取消删除和确认后保留数据各自复核。

## 正式入口和边界复查

从搜索引擎分类和服务开关反查 ASide、ServiceSwitch、ModuleInstalledItem 与 StartupGroupRuntime。冷进按现有选择决定标签，已打开的页不会因后台扫描被扭转。相同版本不同路径、重叠的应用和自定义根、首个 which 命中及替换失效分别有反例。无版本行的路径弹层保留原错误，辅助功能描述仍含命令和换行。样式按 #f56c6c 复读，备注以空版本与实际路径隔离。新增候选排除空版本，已保存的同一路径仍匹配并按版本缺失失败。受管身份保护阻止失效项接管服务或改写有效选择。

重新进入页面、点工具、停止失败和配置重启分别沿实际控制器追踪。原版 Conf 的保存以写入完成后 800 毫秒为界。两个编辑相距 200 毫秒时，若仍在停止则等待同一停止，若新代已进入启动则只在成功后再停。状态迟到、失效、普通失败和没有错误码的投递异常分别复核。旧定时器不会重启用户手动切换的进程。

复查按需扫描和隐藏后仍受管的例外。实窗以设置页的独立开关启动，再隐藏、恢复、隐藏分类，核对 showItem、进程与退出清理。顶部和折叠提示以原版 DOM 为准，实测中英文各八项，早期未显示和最终文字分别检查。原版另有忙、加载和未选三项，未将它们计入这十六组。名称按下与开关按下的目标不同。

配置和日志均复查定位、选择、快捷键、另存、只读范围及清空。沿原版实参复核词法颜色，另用相邻原版 Monaco 0.55.1 的四主题比较 322 行 YAML、379 行 INI，非空白字符颜色未见新增差异。配对括号着色另测，未将离线主题比较当作四套主题实窗。原生字体、概览、阴影和长路径换行存在记录在案的差别。本模块源码与日志按原版 INI 调用。真实进程运行图与原版模拟状态图分别核查。

既有保护的授权来自任务起点的 AGENTS.md 以及各处已存在的文件、进程和凭据限制。逐项对照固定前审的实际效果，额外请求、写入及阻断条件从真实消费者反查。测试限定 macOS arm64。其他平台、未操作的系统 Homebrew 和完整个人环境不在此结论内。

## 逐项断言

core.entry zincsearch.core.entry 在五个标签中分别核对运行地球、源码和两路输出，再对照真实登录、建索引、查询及浏览器跳转结果。

EFFECT init zincsearch.core.entry 首次配置页与磁盘 server/zincsearch/zincsearch.env 均能读到 ZINC_SERVER_PORT=4080。查看前没有通过测试写入配置，读取稳定后无新增错误。

core.failure zincsearch.core.failure 沿 reserve_http_listener 追查活跃监听和已关闭连接的区别。浏览器曾连接的端口能重开，抢占在用端口失败后旧服务仍可访问。

core.scope zincsearch.core.scope 核对启动时已有文件摘要与本次变更。版本行用目录夹具，进程另用 0.4.10 发行程序和独立数据根。结论限 macOS arm64。

ui.frame zincsearch.ui.frame 对照 21 对同态整窗和其余菜单、错误行。800 中文深色及 1200、1480 浅色覆盖展开和折叠。280 点侧栏的首行 y143，45 点深色折叠为 y199。

EFFECT icon zincsearch.ui.frame 复核两份 2× 原图摘要，裁取展开侧栏无文字区，按实际墨迹测得原版 20 × 16 点、新版 20 × 16 点。Z 形两端、斜向镂空和上下留白完整。

ui.controls zincsearch.ui.controls 两行与空表对读。版本文字不触发手动选择，路径及备注与本行绑定，菜单、目录和折叠开关均可单独使用。

ui.extras zincsearch.ui.extras 五个顶签中区分日志和错误日志。服务网页随运行状态出现，版本管理只显示 Static。配置有默认和文档，无常用。

EFFECT menu zincsearch.ui.extras 对照空表及首个已安装行。空表没有可展开的行菜单。已安装行展开后按顺序只有 Add To PATH 和 Set Alias。用系统命令查询、别名取消以及错误行禁用分支另验实际操作。

interaction.nested zincsearch.interaction.nested 按更多、别名、取消回到原行。另看备注输入中文、提交、Esc 放弃覆盖、重开仍在和清空后重读。

files.write zincsearch.files.write 核对 AppKit 另存 apache-custom.env 在配置目录及 Runtime-Export 的实际原文，导入源和原 zincsearch.env 均保持旧字节。另存用当前编辑内容。

files.collision zincsearch.files.collision 原 apache-custom.env 预置 existing=old。覆盖取消后仍为原文，确认后才成为新草稿，主文件由另一次保存修改。

panels.native zincsearch.panels.native 逐次核对打开和另存面板各两次取消、隐藏项、各自记住的目录。Finder 选中独立标识目录内的 zincsearch.env，验完关闭新窗口。

service.direct zincsearch.service.direct window-zincsearch 用 0.4.10 和 1.0.0-beta3 各自启服务、认证、写读再停止。60021 和 60430 的根路径真实重定向至 ./ui/。

service.transition zincsearch.service.transition 用独立隔离程序核对 2251 的启动、停止、受控超时、返回服务页和重试。命令进行中关闭重复入口，超时后行内和侧栏恢复到原进程。短命程序连续失败两次后，原行仍可启动。

EFFECT lifecycle zincsearch.service.transition 核对 PID 2251、启动时间 Wed Dec 30 21:46:07 2026 +0800 与监听 54079。超时后离页再进，仍是同一可执行文件、原进程和端点。恢复测试程序后从行内再次停止。最后原进程、服务开关占用和端口均释放。

service.consumers zincsearch.service.consumers 实窗具名组启动后，侧栏停止 30965。侧栏再启动 31078，不改文件按快捷键没有换进程。保存实际改动后进程变为 31153，再由托盘结束。复读首选程序未变。前后监听分别为 56596 和 56644，停后均释放。另查 MCP 的启动及重启 PID 96932、96951，最终停止。

messages.error zincsearch.messages.error 检查两次短命进程启动的顶部消息区域，各有一个 Operation failed，未把第一次的消息带到第二次。

messages.lifetime zincsearch.messages.lifetime 对照实窗脚本的 3200 ms 悬停后仍只有一条，关闭后再次触发，再移开直至条数为零。只看最初一帧无法证明释放。

installations.first zincsearch.installations.first 安装前复查 user.json，未预置目标选择。首次发布后同时复核当前版本、服务选中态和 app/zincsearch/0.4.10/zincsearch，未点击启动或手动换版。并与预装两行冷进的 0.4.10 区别。

EFFECT install zincsearch.installations.first 安装前未用夹具预置可执行文件。实际安装后 app/zincsearch/0.4.10/zincsearch 的路径、自动选中和受管收据一致。本次解包或复制到位的程序确可探测，后续移出、还原与删除按同一目录核验。

installations.coexist zincsearch.installations.coexist 实窗同时看到 0.4.10 与 0.4.5 两条程序，核对选中状态、路径及可执行动作。已装标志和运行标志分开。

installations.path zincsearch.installations.path 旧 user.json 只留 path 和 version 时恢复第二行 0.4.5。移除额外扫描目录后，原目录实体、选择及无关设置均在。

installations.rows zincsearch.installations.rows 七列按版本、路径、备注、环境变量、别名、服务和操作排列。窄窗保留右侧操作。菜单与备注键按程序区分，实测 Bash、Zsh 添加、重开和移除，Finder 打开隔离安装目录。

versions.catalog zincsearch.versions.catalog 核对原接口 mac.arm 的 14 个有效版本及缓存二读一致。只提供 Static 和原官网链接。

versions.change zincsearch.versions.change 检查 0.4.10 的原包缓存与在线实际下载。重扫对已接纳行核验本地状态，移动并还原安装后未重取目录。两次取消和错误大小写均不删除，输入 Force Delete 后释放安装，保留缓存与用户数据。

static.initial zincsearch.static.initial 用生产 StaticTable 的受控传输样本区分无数据和已收到 1024 字节但总量未知两种状态。两者都显示 0%，轨道均未填色。

static.partial zincsearch.static.partial 核对 281 点轨道上约 70.5 点的 25% 填充。完成后回到卸载操作，无残留填充。数值来自受控事件。

static.cancel zincsearch.static.cancel 实窗离页再进保留任务。发布层另核中途取消、同版互斥和另一行成功，重试可发布。没有添加原版表格不存在的取消按钮。

config.persist zincsearch.config.persist 缺主文件才生成环境模板。核首个等号之后的值、重名键和主文件及默认副本。配置读写保留原始内容，启动失败诊断单独处理敏感字段。另查刚导入即保存时原文件未变。

config.effective zincsearch.config.effective 核对传给真实服务的环境与认证查询，打开网页重读当前端口，再校验仍属于受管实例。外部同号监听不能替代。

logs.rotate zincsearch.logs.rotate 比对 0.4.10 的 start-out 及 start-error 的追加和同名替换。取消清空保留文本，确认只清当前文件并保留旧文件。另与 LogReader 的缺文件和禁用工具交叉核对。

tasks.owner zincsearch.tasks.owner 核对传输行的 URL、版本与执行文件身份，慢行未结束时离开并返回，刷新后仍能接回。发布层拒绝同版并发，不阻断其他版本。

tasks.partial zincsearch.tasks.partial 慢行取消不影响另一版已发布的程序。另核 MCP 重试后程序未被改写，清理仍复核安装身份。

cache.restart zincsearch.cache.restart 两条程序在四次独立进程中均可见，按次复查探测增量 [1,1]、[0,0]、[0,1]、[0,0]。替换第二条后只重验该程序，失败的空版本不被缓存成可用项。

wire.contract zincsearch.wire.contract 核对路由登记、版本进度与取消序列化及旧单行入口。MCP 指定 0.4.10 安装再重试，原二进制未改，投影 2 份配置和 2 份日志。

## 排除项复核

逐项核对注册能力、可达操作及原版入口，以下范围没有独立功能入口。

tool N/A 入口来自搜索引擎分类，未在工具箱注册独立卡片。

dynamic N/A 无按输入内容尺寸重新计算占位的生成器。普通窗口断点和滚动归入 UI 检查。

batch N/A 无用户多输入批量生成文件功能，版本扫描分项失败另验。

database N/A 原版将搜索服务注册为普通服务，无数据库接管向导。索引及目录保护归服务和配置验收。

packages N/A 该模块 macOS 仅有 Static，原版页面未启用包管理器。

upgrade N/A 仅 Static，原版无 Homebrew 升级预览。

sql N/A 原版无 SQL 配置节、导入导出或 SQL 客户端入口。

project N/A 原版无语言工程列表与项目运行入口。

dependency N/A 没有要求先打开其他语言模块才能取得的工程依赖。

drawer N/A 无独立抽屉业务。目录、别名、文件与确认弹窗分别验证。

terminal N/A 仅 Static，原版无包管理器终端。

## 2026-12-31 文件工具、面板和启动增量

以 Rust 5ec12a2d 加桌面接续改动为起点。shared_post 独立通过 [F1–F3 后审](file-tools-post.md)中 2026-12-31 的文件工具与面板部分，source_review 独立通过 [S1–S4 后审](search-compat-post.md)中的启动与错误部分。此处只合并两份结论。保留 search_post 历史登记键、原意见、排除范围和观察修订。两位审查者均未批准本人前审的部分。

本页复核 6 条和 31 个既有场景键。另核 ConfigActionsReview 两例、ConfigScrollbar 一例和 LogReader 六例的更新回执。[工具栏实窗](../evidence/macos/file-tools-and-panels.md)和[启动验证](../evidence/macos/search-startup.md)区分公共探针与目标实际操作。平台限 macOS arm64 开发宿主。

- ZNS1、ZNS2。工具按当前目标挂载，不改变目录发现、行选择、发行包下载解压或删除。安装表无新增服务操作。
- ZNS3、ZNS4。配置查找进入实际源码，刷新保留旧修订与确认保护。服务、错误两种日志按 kind、bin 和版本分别验证，右侧只读查找和刷新，原轮转与确认清空仍生效。服务终态处理沿用 S3。环境变量解析、ZINC_DATA_PATH 和启动观察期不变。
- ZNS5、ZNS6。保留运行行、PID、bin、代次及 webUrl 复读和底部提示。0.4.10 三种宽度实启并释放 PID，32×32 面板槽内图标 20×20。英中浅色 2× 悬停图在 64×64 背景内两轴墨迹均为 17–46，另核 800 中文深色。没有添加侧栏、组、托盘或 MCP 操作。

## 双向核对摘要

PARITY module.zincsearch ZNS1 search_post APPROVED 9f9e62723ed101a6d57993dc0a18f5319af994aee5e4da8aa66edff11cbb03ef

PARITY module.zincsearch ZNS2 search_post APPROVED 2592b7e0e5d018c53b2e1ad1db908d260ad3be8e274cd2701bcfea0212aa31e3

PARITY module.zincsearch ZNS3 search_post APPROVED 530028dad7254e5256940d56e7ae63333fb132d86878c74f2b25688ed294fda5

PARITY module.zincsearch ZNS4 search_post APPROVED 6c0205065ff090938880afc8d51459c0229a285ecf71461a689298de48e9990a

PARITY module.zincsearch ZNS5 search_post APPROVED 4bcfa9577271f2d2e1841905388620f63e75994876db37926abba8fc9b61d3ed

PARITY module.zincsearch ZNS6 search_post APPROVED 170cf8efec0b85d66354fb426693c0a7c6782e4ef7a52ea732ac90ec1b3e9726

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `search_post`。适用项为`ZNS1`、`ZNS2`、`ZNS3`、`ZNS4`、`ZNS5`、`ZNS6`。五页仍只提供 Static，原版目录按回执绑定。共享环境文件、双日志、运行中地球按钮与 MCP 按原入口分别执行。详见[公共改动增量后审](governance-shared-post.md)。

## 2026-12-31 共享编辑器和服务入口增量后审

本轮由 `governance_platform_pre` 独立复核 macOS arm64，沿用原登记键 `search_post`。直接引用编辑器的记录为 `ZNS1`、`ZNS3`、`ZNS5`。共享环境配置与双日志的目标身份不变。五个页签、地球入口和运行判断保持原样。另核公共服务入口涉及的 `ZNS4`，现有服务未启用该启动清理入口。本次其余更新只涉及共享测试回执。详见[共享编辑器增量后审](governance-shared-editor-post.md)。
