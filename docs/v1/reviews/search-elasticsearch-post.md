# Elasticsearch 独立迁移后审

审查人 search_post。范围为 macOS arm64，审查通过。3 项行为均在沿用原版流程时保留了项目已有的安全或数据保护。

## 复核方法

相邻原版固定为 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。Rust 起点为 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加已有工作区修改。对照启动时保存的 before、真实增量和当前工作树，逐一校验 42 项冻结记录的起点摘要。按本目标正式入口独立追正反两向，核实既有保护和新增外部动作。范围不含其他平台。

原版 src/render/components/Elasticsearch、src/fork/module/Elasticsearch 与 src/modules/Elasticsearch、crates/modules/elasticsearch 的 UI、发现、服务、文档及发行物互查。另从原版 ASide、Module、ServiceManager、VersionManager、Conf、Log 追入新版控制器。入口、服务、文件和缓存分别看实窗、系统结果与反例。

按 docs/v1/evidence/macos/search-engines/elasticsearch/checks.md 及同级 parity.md 定位证据。直接复核已执行的原始日志、测试代码、Vue 复拍和 App.tsx 截图，未同时另起服务。对照图的合成目录不等同于真实进程证据，单项侧栏也不代替正式导航。标题区、字体、按钮阴影、编辑器着色和悬浮工具沿用原生宿主差异。

本目标的 8 项公共探针共含 26 个通过结果。逐份核对命令、源码摘要、断言结果及适用范围，并将 processes.md 摘录与原始进程输出比对。

## 原版行为与正式实现

S01 至 S06、S13。核查分类顺序、空组、可见性、转页、服务表、目录、备注、别名、操作和生命周期。原 watchShowHide 显示即查、隐藏即停。起点 LazyService 按需初始化，设置隐藏只变更导航，已托管服务仍由原所有者监管。见 docs/v1/modules/module-visibility.md。保留启动归属与数据回滚保护，不把展示偏好视为结束操作。

S07 至 S12。目录请求与本地安装状态分开核验。原版启动时对 Cellar 项尝试强制重新链接，新版继续沿用起点的系统写入限制，不因启动服务而直接改全局链接。核对配置导入只改草稿、立即保存时的原版比较行为、另存和提交分别落盘。日志切换、轮转及清空按文件身份核验。内置 MCP 按指定版本投影文件，重试已安装项不重复覆盖。

- `elasticsearch.installed-development-node`　E01、E03。Index.vue 的六个顶签在模块定义里分别落到页面。三份文档和单日志由同一安装派生，切换安装后旧 revision 不得写入。原 fork 使用 -p 和五秒前台观察。service.rs 的发行模式沿用此分支，未为真实发行版额外要求匿名 HTTP 成功。VersionDocuments.tsx 的 sourceOnly 由三个安装文件传入，缺文件、重试和另存均从各自实例进入。切版后无权把旧 revision 写到新路径。
- `elasticsearch.static-release-archives`　E02。原行名为 Elasticsearch-V，app/elasticsearch/vV/bin/elasticsearch 和 static-elasticsearch-V.tar.gz 与发布器相符。检查解包时只允许 JDK legal 下指定文件指向 java.base 的同名许可，拒绝错层和逃逸。删除复核目录及索引，独立缓存保留。
- `elasticsearch.protected-local-profile`　E03。旧版的同包 Java、引擎和发行配置与本轮之前已存在的显式开发节点分别追查。已登记私有节点优先，身份损坏不切向其他库。发行节点限制外部数据和日志目录，阻止关闭既有认证与 TLS。沿用临时工作区的 launcher.log，不复用原版的两份持久启动输出。停止依赖本次受监管组，孤立 PID 文件不构成接管许可。普通 10 秒在 8.19.27 自然关闭与 MCP 回归中不能稳定等到 JVM 排空。保留起点的 60 秒，9.6.0 的人为暂停超时另作重试证据。

## 正式入口和边界复查

从搜索引擎分类和服务开关反查 ASide、ServiceSwitch、ModuleInstalledItem 与 StartupGroupRuntime。冷进按现有选择决定标签，已打开的页不会因后台扫描被扭转。相同版本不同路径、重叠的应用和自定义根、首个 which 命中及替换失效分别有反例。无版本行的路径弹层保留原错误，辅助功能描述仍含命令和换行。样式按 #f56c6c 复读，备注以空版本与实际路径隔离。启动组可保存空版本路径，执行时保留原版的失败与后续成员继续条件。受管身份保护阻止失效项接管服务或改写有效选择。

重新进入页面、点工具、停止失败和配置重启分别沿实际控制器追踪。原版 Conf 的保存以写入完成后 800 毫秒为界。两个编辑相距 200 毫秒时，若仍在停止则等待同一停止，若新代已进入启动则只在成功后再停。状态迟到、失效、普通失败和没有错误码的投递异常分别复核。旧定时器不会重启用户手动切换的进程。

复查按需扫描和隐藏后仍受管的例外。实窗以设置页的独立开关启动，再隐藏、恢复、隐藏分类，核对 showItem、进程与退出清理。顶部和折叠提示以原版 DOM 为准，实测中英文各八项，早期未显示和最终文字分别检查。原版另有忙、加载和未选三项，未将它们计入这十六组。名称按下与开关按下的目标不同。

配置和日志均复查定位、选择、快捷键、另存、只读范围及清空。沿原版实参复核词法颜色，另用相邻原版 Monaco 0.55.1 的四主题比较 322 行 YAML、379 行 INI，非空白字符颜色未见新增差异。配对括号着色另测，未将离线主题比较当作四套主题实窗。原生字体、概览、阴影和长路径换行存在记录在案的差别。本模块源码与日志按原版 INI 调用。真实进程运行图与原版模拟状态图分别核查。原版对照用 9.4.4，真实启动为 9.6.0，不把版本文字作为几何依据。

既有保护的授权来自任务起点的 AGENTS.md 以及各处已存在的文件、进程和凭据限制。逐项对照固定前审的实际效果，额外请求、写入及阻断条件从真实消费者反查。测试限定 macOS arm64。其他平台、未操作的系统 Homebrew 和完整个人环境不在此结论内。

## 逐项断言

core.entry elasticsearch.core.entry 正式窗口切换两个发行目录。与只改静态表状态的情形分开，检查了三个源码页的安装身份、JVM 与索引重开结果。

EFFECT init elasticsearch.core.entry 首次配置页与磁盘 app/elasticsearch/v8.19.27/config/elasticsearch.yml 均能读到 Elasticsearch Configuration。查看前没有通过测试写入配置，读取稳定后无新增错误。

core.failure elasticsearch.core.failure 识别校验将启动器、随包 JDK 和 JAR 绑定在一起。替换一项即使路径不变也失效，开发节点候选失败后的原索引仍可读。

core.scope elasticsearch.core.scope 核对启动时已有文件摘要与本次变更。版本行用目录夹具，进程另用 8.19.27 发行程序和独立数据根。结论限 macOS arm64。

ui.frame elasticsearch.ui.frame 对照 24 对同态整窗和其余菜单、错误行。800 中文深色及 1200、1480 浅色覆盖展开和折叠。280 点侧栏的首行 y143，45 点深色折叠为 y199。

EFFECT icon elasticsearch.ui.frame 复核两份 2× 原图摘要，裁取展开侧栏无文字区，按实际墨迹测得原版 16.5 × 18 点、新版 17 × 18 点。环带开口和外廓完整，横向差一物理像素，未见裁切。

ui.controls elasticsearch.ui.controls 两行与空表对读。版本文字不触发手动选择，路径及备注与本行绑定，菜单、目录和折叠开关均可单独使用。

ui.extras elasticsearch.ui.extras 额外检查六个顶签里三份源码各有自己的编辑器，常用、恢复默认、服务网页及系统包源均未露出。缺失整个配置目录才出现起点已有的私有节点确认。

EFFECT menu elasticsearch.ui.extras 对照空表及首个已安装行。空表没有可展开的行菜单。已安装行展开后按顺序只有 Add To PATH 和 Set Alias。用系统命令查询、别名取消以及错误行禁用分支另验实际操作。

interaction.nested elasticsearch.interaction.nested 按更多、别名、取消回到原行。另看备注输入中文、提交、Esc 放弃覆盖、重开仍在和清空后重读。

files.write elasticsearch.files.write 核对 AppKit 另存 apache-custom.yml 在配置目录及 Runtime-Export 的实际原文，导入源和原 elasticsearch.yml 均保持旧字节。另存用当前编辑内容。

files.collision elasticsearch.files.collision 原 apache-custom.yml 预置 existing=old。覆盖取消后仍为原文，确认后才成为新草稿，主文件由另一次保存修改。

panels.native elasticsearch.panels.native 逐次核对打开和另存面板各两次取消、隐藏项、各自记住的目录。Finder 选中独立标识目录内的 elasticsearch.yml，验完关闭新窗口。

service.direct elasticsearch.service.direct 实窗中两套发行目录分别写入和重开索引，JVM 为 19817、20540、20990、21144。另沿正式服务测试核对 8.19.27 的 JVM 92926 和 93255，9.6.0 的 JVM 93624 和 94268。同版每次重开都更换了进程并找回自己的数据。

service.transition elasticsearch.service.transition 用独立隔离程序核对 3366 的启动、停止、受控超时、返回服务页和重试。命令进行中关闭重复入口，超时后行内和侧栏恢复到原进程。短命程序连续失败两次后，原行仍可启动。

EFFECT lifecycle elasticsearch.service.transition 核对 PID 3366、启动时间 Wed Dec 30 21:47:05 2026 +0800 与监听 54170、54171。超时后离页再进，仍是同一可执行文件、原进程和端点。从侧栏再次请求停止。最后原进程、服务开关占用和端口均释放。

service.consumers elasticsearch.service.consumers 实窗具名组启动后，侧栏停止 27209。侧栏再启动 28191，不改文件按快捷键没有换进程。保存实际改动后进程变为 28466，再由托盘结束。复读首选程序未变。前后监听分别为 56203、56204 和 56293、56204，停后均释放。另查 MCP 的启动及重启 PID 97087、97991，最终停止。

messages.error elasticsearch.messages.error 检查两次短命进程启动的顶部消息区域，各有一个 Operation failed，未把第一次的消息带到第二次。

messages.lifetime elasticsearch.messages.lifetime 对照实窗脚本的 3200 ms 悬停后仍只有一条，关闭后再次触发，再移开直至条数为零。只看最初一帧无法证明释放。

installations.first elasticsearch.installations.first 安装前复查 user.json，未预置目标选择。首次发布后同时复核当前版本、服务选中态和 app/elasticsearch/v8.19.27/bin/elasticsearch，未点击启动或手动换版。并与预装两行冷进的 9.6.0 区别。

EFFECT install elasticsearch.installations.first 安装前未用夹具预置可执行文件。实际安装后 app/elasticsearch/v8.19.27/bin/elasticsearch 的路径、自动选中和受管收据一致。核实启动脚本、环境脚本、Java、同版 JAR 及三个配置，共七个非空文件。

installations.coexist elasticsearch.installations.coexist 实窗同时看到 9.6.0 与 8.19.27 两条程序，核对选中状态、路径及可执行动作。已装标志和运行标志分开。

installations.path elasticsearch.installations.path 旧 user.json 只留 path 和 version 时恢复第二行 8.19.27。移除额外扫描目录后，原目录实体、选择及无关设置均在。

installations.rows elasticsearch.installations.rows 七列按版本、路径、备注、环境变量、别名、服务和操作排列。窄窗保留右侧操作。菜单与备注键按程序区分，实测 Bash、Zsh 添加、重开和移除，Finder 打开隔离安装目录。

versions.catalog elasticsearch.versions.catalog 核对原接口 mac.arm 的 10 个有效版本及缓存二读一致。只提供 Static 和原官网链接。

versions.change elasticsearch.versions.change 检查 8.19.27 的原包缓存与在线实际下载。重扫对已接纳行核验本地状态，移动并还原安装后未重取目录。两次取消和错误大小写均不删除，输入 Force Delete 后释放安装，保留缓存与用户数据。

static.initial elasticsearch.static.initial 用生产 StaticTable 的受控传输样本区分无数据和已收到 1024 字节但总量未知两种状态。两者都显示 0%，轨道均未填色。

static.partial elasticsearch.static.partial 核对 281 点轨道上约 70.5 点的 25% 填充。完成后回到卸载操作，无残留填充。数值来自受控事件。

static.cancel elasticsearch.static.cancel 实窗离页再进保留任务。发布层另核中途取消、同版互斥和另一行成功，重试可发布。没有添加原版表格不存在的取消按钮。

config.persist elasticsearch.config.persist 三个安装级文件分别绑定 revision。普通保存的认证和 TLS 降级同时查点号和嵌套键。移走 config 后取消初始化，profiles 为空，明确确认才生成私有模板。另查刚导入即保存时原文件未变。

config.effective elasticsearch.config.effective 比较发行目录、ES_HOME、ES_PATH_CONF、-p 和 JDK 位置。8.19.27 的认证 HTTPS 与 transport 为 60504、60505，9.6.0 为 60619、60620。两套分别拒绝匿名请求，带凭据写入并在同一索引上重读。

logs.rotate elasticsearch.logs.rotate 比对 elasticsearch.log 的追加和同名替换。取消清空保留文本，确认只清当前文件并保留旧文件。另与 LogReader 的缺文件和禁用工具交叉核对。

tasks.owner elasticsearch.tasks.owner 核对传输行的 URL、版本与执行文件身份，慢行未结束时离开并返回，刷新后仍能接回。发布层拒绝同版并发，不阻断其他版本。

tasks.partial elasticsearch.tasks.partial 慢行取消不影响另一版已发布的程序。另核 MCP 重试后程序未被改写，清理仍复核安装身份。

cache.restart elasticsearch.cache.restart 两条程序在四次独立进程中均可见，按次复查探测增量 [1,1]、[0,0]、[0,1]、[0,0]。替换第二条后只重验该程序，失败的空版本不被缓存成可用项。

wire.contract elasticsearch.wire.contract 核对路由登记、版本进度与取消序列化及旧单行入口。MCP 指定 8.19.27 安装再重试，原二进制未改，投影 3 份配置和 4 份日志。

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

本页复核 3 条和 31 个既有场景键。另核 ConfigActionsReview 两例、ConfigScrollbar 一例和 LogReader 六例的更新回执。[工具栏实窗](../evidence/macos/file-tools-and-panels.md)和[启动验证](../evidence/macos/search-startup.md)区分公共探针与目标实际操作。平台限 macOS arm64 开发宿主。

- elasticsearch.installed-development-node。三个源码配置及当前安装的日志均出现唯一的右侧查找和刷新组。未选版本时仍禁用。外改 elasticsearch.yml 后实点刷新右缘能重读，未误开工具或助手。切版本依旧按 bin、版本和文档身份隔离。运行服务的失败按 S3 处理，无新增网页面板。
- elasticsearch.protected-local-profile。查找不会恢复默认或创建缺失文件，保留脏稿确认、旧修订拒写和开发节点保护。9.4.4 在带空格的临时路径下实测认证、HTTPS、写入、停机和重开查询。没有套用 OpenSearch 的 JVM 适配。
- elasticsearch.static-release-archives。F 仅关联共享探针回执。S3 改动位于服务专用分支，安装表及此处的目录、缓存、JDK 许可链接、归属和删除规则保持原行为。

## 2026-12-31 Linux 归档增量

search_post 独立补审通过，仅覆盖 `elasticsearch.static-release-archives`。核对[本次前审](search-linux-archive-pre.md)、原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 和 Rust 干净起点 `f5d163d0f1827661e7b18fb748efb83af014d992`。保留原冻结计划、两向观察和七个场景。复算旧摘要与起点相同，26 个文件输入中仅 `releases.rs` 的说明和测试导入有变。另逐行查阅未计入摘要的共享归档开关及新增 `releases/tests.rs`。

正向核对原版 Base 的 Linux 系统及架构参数、Elasticsearch 的非 Windows 包名和顶层目录展开，历史分别见 `bd3e0ca7`、`8fc3e88e`、`860e354e`。正式入口由 Unix 注册的 ElasticsearchModule 经每版本独立的 Packages 调用 Release。桌面布局仍为 `app/elasticsearch/vV/bin/elasticsearch` 与 `static-elasticsearch-V.tar.gz`。Linux arm64 使用 `linux-aarch64` 和 `jdk/bin/java`，macOS arm64 使用 `darwin-aarch64` 和 `jdk.app/Contents/Home/bin/java`。

反向核对 `shared/src/archive.rs` 中的实现和导出从 macOS 对齐到 Unix。原有解包器先在私有树中写常规项，保留 2 GiB 上限和取消检查。发布器只为 JDK legal 下允许的同名文件恢复指向相邻 java.base 的相对链接，再核启动器、Java 和同版 JAR。未改变缓存失败重试、发布收据、删除前归属和非空 data 保护。Java 的 vendors 仍限 macOS，未新增 Windows 入口、请求、写入或用户步骤。

核对起点 Linux arm64 导入失败 E0432、修复后工作区全目标交叉检查和 Debian arm64 来宾 UID 1000 的执行记录。Elasticsearch 5 项、共享库 11 项通过，需官方 Go 包的 1 项跳过。9.4.4 合成包实走 Transfer、提取、校验和发布，核对相对链接、内容和执行位。异名、缺源和硬链接均失败，目标和暂存树均未留下。另验错层、越界、重复项及取消。macOS arm64 的 Elasticsearch 6 项、共享库 12 项通过，另有 1 项跳过。合成包未经过在线目录和下载，也未启动 Linux 桌面或 JVM。V1 全流程验收范围仍限 macOS arm64。

旁查同次构建修复。worker 仅以 i128 无损比较私有时间戳的纳秒，设备、inode、大小和文件身份复核不变。PHP 仅增加测试依赖，command_env 只在 Linux 单元测试编入。来宾补齐动态库后对应的 49、5、8 项分别通过。桥接样本按 composition 中的实际平台注册，macOS 自检匹配 104 个类型和 666 个方法。首次运行到 Linux 桥接用例时，既有 hosts 样本请求未注册的 `ext.siteQr` 失败，本次归档结论不据此认定 Linux 桥接通过。

## 双向核对摘要

PARITY module.elasticsearch elasticsearch.installed-development-node search_post APPROVED 1cb7fad18c5053f2ea43f6537efe3821e309fe91fca1af2e7101f798064394f2

PARITY module.elasticsearch elasticsearch.static-release-archives search_post APPROVED 217e4d4c64141b3109143ddbd83fb7c6bb5f8653ff82f21e97f3a3e4c8bea73a

PARITY module.elasticsearch elasticsearch.protected-local-profile search_post APPROVED 102c0144cb95ee64c51e367a6d0cbc4c8388a13d8dc32fbd506352dd600cb210

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `search_post`。适用项为`elasticsearch.installed-development-node`、`elasticsearch.protected-local-profile`、`elasticsearch.static-release-archives`。六页仍绑定所选发行版。配置无默认恢复，日志按版本取文件，版本页仅 Static，保留 JDK、TLS 和数据保护。详见[公共改动增量后审](governance-shared-post.md)。

## 2026-12-31 共享编辑器和服务入口增量后审

本轮由 `governance_platform_pre` 独立复核 macOS arm64，沿用原登记键 `search_post`。直接引用编辑器的记录为 `elasticsearch.installed-development-node`、`elasticsearch.protected-local-profile`。三份配置与单日志继续使用所选版本。缩略宽度和加载占位没有改变私有目录、认证、TLS 或启动路径。另核公共服务入口涉及的 `elasticsearch.installed-development-node`，现有服务未启用该启动清理入口。本次其余更新只涉及共享测试回执。详见[共享编辑器增量后审](governance-shared-editor-post.md)。
