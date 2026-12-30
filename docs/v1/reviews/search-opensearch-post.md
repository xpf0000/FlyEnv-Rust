# OpenSearch 独立迁移后审

审查人 search_post。范围为 macOS arm64，审查通过。原版行为一致 20 项，保留已有安全或数据保护 7 项。

## 复核方法

相邻原版固定为 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。Rust 起点为 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加已有工作区修改。对照启动时保存的 before、真实增量和当前工作树，逐一校验 42 项冻结记录的起点摘要。按本目标正式入口独立追正反两向，核实既有保护和新增外部动作。范围不含其他平台。

原版 plugins/opensearch 的 plugin.json、render、fork/OpenSearch 与 src/plugins/OpenSearch、crates/modules/opensearch、宿主官方路由互查。另从原版 ASide、Module、ServiceManager、VersionManager、Conf、Log 追入新版控制器。入口、服务、文件和缓存分别看实窗、系统结果与反例。

按 docs/v1/evidence/macos/search-engines/opensearch/checks.md 及同级 parity.md 定位证据。直接复核已执行的原始日志、测试代码、Vue 复拍和 App.tsx 截图，未同时另起服务。对照图的合成目录不等同于真实进程证据，单项侧栏也不代替正式导航。标题区、字体、按钮阴影、编辑器着色和悬浮工具沿用原生宿主差异。

本目标的 9 项公共探针共含 30 个通过结果。逐份核对命令、源码摘要、断言结果及适用范围，并将 processes.md 摘录与原始进程输出比对。

## 原版行为与正式实现

S01 至 S06、S13。核查分类顺序、空组、可见性、转页、服务表、目录、备注、别名、操作和生命周期。原 watchShowHide 显示即查、隐藏即停。起点 LazyService 按需初始化，设置隐藏只变更导航，已托管服务仍由原所有者监管。见 docs/v1/modules/module-visibility.md。保留启动归属与数据回滚保护，不把展示偏好视为结束操作。

S07 至 S12。目录请求与本地安装状态分开核验。原版启动时对 Cellar 项尝试强制重新链接，新版继续沿用起点的系统写入限制，不因启动服务而直接改全局链接。核对配置导入只改草稿、立即保存时的原版比较行为、另存和提交分别落盘。日志切换、轮转及清空按文件身份核验。插件的界面入口与内置 MCP 清单分开。

- `OSP01`　S01、S12。检查官方包身份、启用时的动态注册、分类内排序和停用后的反向调用。没有将插件列进内置 MCP 白名单。
- `OSP02`　S02。独立检查导航与开关，实窗折叠时保留图标。受控 wrapper 各做组到侧栏、侧栏到托盘，真实运行依据另取正式宿主。
- `OSP03`　O01。服务、版本、配置和日志四个顶签，冷进时按是否已有可用选择分流。配置内三份文件不占三个顶签。旧偏好只留 path 和 version 的 2.18.0，以及实际导入 3.9.0 的独立分支均已核。
- `OSP04`　S03 至 S06。检查真实路径去重、七列、按 bin 和目录保存的备注、组目标及同模块排他。启动、停止和替换不能以版本文本点击代替。失效版本命令只展示原始诊断，工具仍禁用。目录可定位、备注可持久化。版本恢复前不会覆盖当前工作实例。
- `OSP05`　O01。macOS 只走 brew 的 opensearch。缺少管理器时显示原安装引导，未向 GitHub tags 或静态发行目录发请求。
- `OSP06`　O01、S05。优先保留外层启动脚本，--version 只取 Version 后的版本，忽略 JVM 与构建字段。对比四次启动的探测增量，替换目标才失效。
- `OSP07`　O01、O02。按 libexec/bin/opensearch 判后端 home，分别检查安装根与 libexec 下的配置。切换链接目标或替换 engine 后拒绝旧写入。将 libexec 下有配置而无启动器的目录作为反例，分别追到每份文件的实际解析和失效检查。
- `OSP08`　O03。核实外层脚本、cwd、OPENSEARCH_HOME、OPENSEARCH_PATH_CONF 和 -p。保留起点使用每次启动私有 PID 文件和受监管进程树的保护。
- `OSP09`　O03。检查本次启动树中的 PID、bootstrap 主类、home 和 conf 参数、本次新增 Node started 事件。不能凭短暂存活、旧日志或名字相似的 JVM 登记。
- `OSP10`　O03。游标按设备、inode、长度判断轮转或截断，跳过初始内容，限最新 64 KiB。查分块文本、JSON 和 startedLater 等反例。
- `OSP11`　O09。stop_engine 与 panel.stop 分别执行，结果按成功及部分失败聚合。实际只停 Node 后 JVM 仍可访问，再次打开并联停时复查所有端口。
- `OSP12`　O02。配置页按 yml、jvm.options、log4j2.properties 分段。只给 yml 显示常用，另两页均为源码。文件修订绑定安装和 inode，无默认恢复。
- `OSP13`　O04。显示偏好按规范路径隔离，实际值从安全配置读取。切换版本、进入常用与签发后都查回读，未让单独的显示缓存直接写配置。原版成功后切文件再进才能看到新内容。保留宿主已有草稿保护，未改动的代码视图主动重读，避免覆盖新设置。
- `OSP14`　O04。只还原 flyenv-dev-mode 所标记的安全项。落盘后给出提醒，再按当前进程状态要求重启确认。取消和确认分别核验启动次数及 PID。
- `OSP15`　O02。日志入口只展示集群主日志，按 path.logs 和 cluster.name 派生。缺内容时回退 logs 与 opensearch，受控文件追加、换 inode 和清空分开验证。
- `OSP16`　O05。CA 证书和私钥为独立输入，默认路径与手动选择分开。缺值、运行中或任务在途禁止签发，开关和签发使用不同条件。桌面默认 CA 来自 server/CA。保留顶层面板切换时重置输入、切二级文件时沿用、结果按路径归属的差别。四窗各取六个控件，检查两行的 y 坐标、边框色和回读值。
- `OSP17`　O05。选定输入快照和单一任务。客户端 120 秒退订及迟到结果由反例复核。后端与启动互斥，成功刷新配置、备份和证书目录，不代用户启动。
- `OSP18`　O05。检查签发资格、有效期、签名用途和密钥配对。分别验节点与管理员身份、localhost、主机名和两种回环地址。发布的五份文件无 CA 私钥。原版 forge 读取 RSA 私钥并核对 n 和 e，宿主也只接受与 CA 配对的未加密 RSA 私钥。拒绝后无备份及证书目录，已发布的 CA 文件不包含根私钥。
- `OSP19`　O05。按代新建 0700 目录，文件 0600。核对原权限备份、提交前再读和原子替换。改写输出或配置的反例保留原文，清理仅及本次可证归属的对象。
- `OSP20`　O07。复查 Cellar 精确版和 CLI，缺包才按 stable 决定强制 bottle，拒绝现有 securityDashboards。包内 Node 优先，外部只认 use_node 的 v22，版本检查失败与缺公式分开报。
- `OSP21`　O06。地球绑定实际运行行和有效 PID。双击共用操作，浏览器参数限定回环 HTTP，浏览器失败不重新安装或启动。
- `OSP22`　O06。准备和打开两阶段都绑定快照，允许空字符串代次。检查 120 秒空闲、16 分钟与 6.5 分钟上限和清理轮询。迟到成功不得再开浏览器。原版到期后取消计时和订阅，并报告超时。沿用起点受管子进程保护，在到期时重新核对 bin、PID 和代次，仍是同一服务时只请求停止受管面板一次。两阶段分别测换代后的空闲超时、总超时、轮询及组件销毁。取掉 same 检查的副本误请求停止，正式分支不发旧请求，也不打开迟到响应的地址。
- `OSP23`　O07。按平铺或嵌套 YAML 取端口和 TLS 模式。准备及打开都验服务版本，拒绝认证、跳转及 TLS，不将连接失败当成包缺失。成功响应中缺版本、类型不对、HTTP 认证或重定向，以及替身进程分别核对。验证实际监听所有者沿用受管进程保护。
- `OSP24`　O07、O08。按版本锁定软件准备，打开另取生命周期锁。停止增加代次并阻止新请求，旧代即使等到锁释放也不能启动。
- `OSP25`　O08。实例摘要按版本、安装目录、bin 前 20 位，进程重开不改变实例名。保留无关 YAML，5601 已占时选择 5602。端口探测上界为 5680。
- `OSP26`　O08。复用先核 PID、入口、配置、实际命令、监听及 /api/status 的版本。实际 Node 重复打开没有二次启动。取消和失败只回收本次宿主管理的进程。
- `OSP27`　O09。按宿主停止、联停、停用和迟到回调追查。原 stopAll 还会查磁盘实例记录。Rust 起点按当前拥有的子进程和进程组清理，孤立记录不构成接管或发信号的授权。

## 正式入口和边界复查

从搜索引擎分类和服务开关反查 ASide、ServiceSwitch、ModuleInstalledItem 与 StartupGroupRuntime。冷进按现有选择决定标签，已打开的页不会因后台扫描被扭转。相同版本不同路径、重叠的应用和自定义根、首个 which 命中及替换失效分别有反例。无版本行的路径弹层保留原错误，辅助功能描述仍含命令和换行。样式按 #f56c6c 复读，备注以空版本与实际路径隔离。启动组可保存空版本路径，执行时保留原版的失败与后续成员继续条件。受管身份保护阻止失效项接管服务或改写有效选择。

重新进入页面、点工具、停止失败和配置重启分别沿实际控制器追踪。原版 Conf 的保存以写入完成后 800 毫秒为界。两个编辑相距 200 毫秒时，若仍在停止则等待同一停止，若新代已进入启动则只在成功后再停。状态迟到、失效、普通失败和没有错误码的投递异常分别复核。旧定时器不会重启用户手动切换的进程。

复查按需扫描和隐藏后仍受管的例外。实窗以设置页的独立开关启动，再隐藏、恢复、隐藏分类，核对 showItem、进程与退出清理。顶部和折叠提示以原版 DOM 为准，实测中英文各八项，早期未显示和最终文字分别检查。原版另有忙、加载和未选三项，未将它们计入这十六组。名称按下与开关按下的目标不同。

配置和日志均复查定位、选择、快捷键、另存、只读范围及清空。沿原版实参复核词法颜色，另用相邻原版 Monaco 0.55.1 的四主题比较 322 行 YAML、379 行 INI，非空白字符颜色未见新增差异。配对括号着色另测，未将离线主题比较当作四套主题实窗。原生字体、概览、阴影和长路径换行存在记录在案的差别。仅 opensearch.yml 采用 YAML。证书表单内卡的外侧保留 8 点。1480 点窗口里备份路径比原版夹具多一行，未截断路径。

既有保护的授权来自任务起点的 AGENTS.md 以及各处已存在的文件、进程和凭据限制。逐项对照固定前审的实际效果，额外请求、写入及阻断条件从真实消费者反查。测试限定 macOS arm64。其他平台、未操作的系统 Homebrew 和完整个人环境不在此结论内。

## 逐项断言

core.entry opensearch.core.entry 按官方 0.1.1 包的安装、启用、停用和再次注册追到服务与面板。对照分类顺序和空组，不将插件当成默认常驻项。

core.failure opensearch.core.failure 运行中点地球时由后端拒绝不支持的 TLS。检查按钮恢复、主服务仍可停止及停止后旧 generation 无法重新打开面板。

core.scope opensearch.core.scope 核对启动时已有文件摘要与本次变更。版本行用目录夹具，进程另用 3.9.0 发行程序和独立数据根。结论限 macOS arm64。

ui.frame opensearch.ui.frame 检查 800、900、1200、1480 宽度，每个尺寸 16 个状态，共 64 对。独立组件截图检查插件内部层次，分类位置另用正式窗口。

ui.controls opensearch.ui.controls 逐帧核实安装、停止、启动中及运行，忙时地球不可用。运行后开发模式和签发按钮各用独立条件，清空 CA 时不可提交。

ui.extras opensearch.ui.extras 四个顶签内的配置页再切三份文件。切 JVM 或 log4j2 后隐藏常用和 TLS。无默认、无静态包页，地球仅随运行实例出现。

interaction.nested opensearch.interaction.nested 开发开关先落盘再要求重启，取消与确认分开查启动次数。清空 CA 后不可签发，恢复输入再检查错误与成功提示。

files.write opensearch.files.write 核对 AppKit 另存 apache-custom.yml 在配置目录及 Runtime-Export 的实际原文，导入源和原 opensearch.yml 均保持旧字节。另存用当前编辑内容。

files.collision opensearch.files.collision 原 apache-custom.yml 预置 existing=old。覆盖取消后仍为原文，确认后才成为新草稿，主文件由另一次保存修改。

panels.native opensearch.panels.native 逐次核对打开和另存面板各两次取消、隐藏项、各自记住的目录。Finder 选中独立标识目录内的 opensearch.yml，验完关闭新窗口。

service.direct opensearch.service.direct 安装官方 0.1.1 后导入旧设置及同一路径备注。实际 3.9.0 的 JVM 为 87677，HTTP 和 transport 在 59905、59906。Dashboards 的 Node 87801 使用 5602。独立停面板、再开及联停都核端口与原监听归属，5601 占用者未受影响。

service.transition opensearch.service.transition 用独立隔离程序核对 2844 的启动、停止、受控超时、返回服务页和重试。命令进行中关闭重复入口，超时后行内和侧栏恢复到原进程。包装脚本只在第二次 TERM 后退出，真实进程另测。

service.consumers opensearch.service.consumers 实窗具名组启动后，侧栏停止 31689。侧栏再启动 31797，不改文件按快捷键没有换进程。保存实际改动后进程变为 31878，再由托盘结束。复读首选程序未变。此处为隔离 wrapper。另有官方宿主的真实 JVM 与 Node 测试。

messages.error opensearch.messages.error 核对中英文运行窗口点击不受支持的 TLS 后端，错误仅在顶部出现一次。管理员说明和成功提示另验。

messages.lifetime opensearch.messages.lifetime 对照实窗脚本的 3200 ms 悬停后仍只有一条，关闭后再次触发，再移开直至条数为零。只看最初一帧无法证明释放。

installations.first opensearch.installations.first 隔离包装脚本首次载入只有 Homebrew 源，未手动点击版本文字前已选择 2.19.0。3.9.0 的真实宿主与此夹具分开核验。

installations.coexist opensearch.installations.coexist 实窗同时看到 2.19.0 与 2.18.0 两条程序，核对选中状态、路径及可执行动作。已装标志和运行标志分开。

installations.path opensearch.installations.path 旧 user.json 只留 path 和 version 时恢复第二行 2.18.0。移除额外扫描目录后，原目录实体、选择及无关设置均在。

installations.rows opensearch.installations.rows 七列按版本、路径、备注、环境变量、别名、服务和操作排列。窄窗保留右侧操作。菜单与备注键按程序区分，实测 Bash、Zsh 添加、重开和移除，Finder 打开隔离安装目录。

versions.catalog opensearch.versions.catalog 无 Homebrew 时显示安装入口，受控安装后只读 opensearch。核对 macOS 未见 Static、MacPorts 或静态目录请求。

versions.change opensearch.versions.change 受限 brew 和真实 PTY 下分别取消、确认安装和卸载。核对命令记录和操作后行状态，未改系统 Homebrew。

packages.partial opensearch.packages.partial 本页只有 opensearch 一项，实窗验可用状态。部分失败与保留成功项由同一 PackageCatalog 及 Rust 混合输入反例覆盖。

packages.trust opensearch.packages.trust 按命令记录核对只操作 opensearch，无自动添加第三方源。取消后未发卸载。

upgrade.preview opensearch.upgrade.preview 复核宿主 PackageCatalogUpgrade 的 11 例与 BrewUpgradeDialog 的 6 例，涉及 revision、未链接版本、链接冲突与退出后重采样。属于共用控制器覆盖。

config.persist opensearch.config.persist 验证三文件切换、开发模式写入和重载，取消重启保留 PID，确认后才切换。成功签发的 YAML 由源码页回读。另查刚导入即保存时原文件未变。

config.effective opensearch.config.effective 复核 JVM 的 home 和 conf 参数、CA 与两套身份，五个签发文件中没有根私钥，备份仍含原文。受控窗口的 TLS 交互与宿主的真实进程分别核实。

logs.rotate opensearch.logs.rotate 按配置定位 local-search.log，核验新增、同名新文件、取消及确认清空后旧文件仍在。缺版本时本地化缺失提示及三个禁用工具仍显示。800 点宽的 started 软折行差异已在 display.md 说明。

tasks.owner opensearch.tasks.owner prepare 只返回代次，open 再核 bin、PID 和代次。相同操作合并，旧代次在停止后失效，进度轮询结束。

tasks.partial opensearch.tasks.partial 无效证书未改原文、未创建新备份，写入中被替换的外部文件不会被清理。面板失败仍可控制服务，独立及联合停止分别核对。

terminal.session opensearch.terminal.session 检查 opensearch 的受限命令和真实 PTY。切服务再回版本页仍是原任务，结束后重读状态。TerminalProviders 另用同号句柄核对隔离。

cache.restart opensearch.cache.restart 两条程序在四次独立进程中均可见，按次复查探测增量 [1,1]、[0,0]、[0,1]、[0,0]。替换第二条后只重验该程序，失败的空版本不被缓存成可用项。

wire.contract opensearch.wire.contract 按启用状态核对模块操作和 terminal.catalogOpen。停用后不再接受旧客户，旧代次无法开启新面板。内置 MCP 白名单无此插件。

## 排除项复核

逐项核对注册能力、可达操作及原版入口，以下范围没有独立功能入口。

tool N/A 入口来自搜索引擎分类，未在工具箱注册独立卡片。

dynamic N/A 无按输入内容尺寸重新计算占位的生成器。普通窗口断点和滚动归入 UI 检查。

batch N/A 无用户多输入批量生成文件功能，版本扫描分项失败另验。

database N/A 原版将搜索服务注册为普通服务，无数据库接管向导。索引及目录保护归服务和配置验收。

static N/A OpenSearch 在 macOS 仅使用 Homebrew，原版无 Static。

sql N/A 原版无 SQL 配置节、导入导出或 SQL 客户端入口。

project N/A 原版无语言工程列表与项目运行入口。

dependency N/A 没有要求先打开其他语言模块才能取得的工程依赖。

drawer N/A 无独立抽屉业务。目录、别名、文件与确认弹窗分别验证。

## 双向核对摘要

PARITY plugin.opensearch OSP01 search_post APPROVED 2703a6ef254adb58edb3c98f6f811bda755221c11e57482a323f4541613d2fed

PARITY plugin.opensearch OSP02 search_post APPROVED 2a426eaff9c9509ffa87eeb1abee696b48553e76dae248420169fb8245e1b31c

PARITY plugin.opensearch OSP03 search_post APPROVED 203c744334c76a129f004a0c958400f9f27b2e3cf26972553f50a93788dd18b1

PARITY plugin.opensearch OSP04 search_post APPROVED d1981d9a85934f64d67e37fd27539c813e77fe7348c1f92836a270230e28ed82

PARITY plugin.opensearch OSP05 search_post APPROVED 1f9a5aa7835a70d271228d59274e704e4ca38222e2e9125fc53814b91b41f1d8

PARITY plugin.opensearch OSP06 search_post APPROVED e33e182acd9bea21cf71edb5731c614a659caab3a9450d387954f791a3ad4aa9

PARITY plugin.opensearch OSP07 search_post APPROVED 8b461f1741941c77a49123500dd91885b4635f76cb2cfd27d8afae14748c18cd

PARITY plugin.opensearch OSP08 search_post APPROVED dc336dbaf26aa04b22b3f71b13d37a1320c1c38c36e2250d8798098f0f3dc756

PARITY plugin.opensearch OSP09 search_post APPROVED 8432c752e216a354fb987e4040564d6ec950558d3e54d47bfb065b5ef47be91e

PARITY plugin.opensearch OSP10 search_post APPROVED 6a831561255dedf8f2e879f751ff9460375b418700f735123ef2fc2168e616e0

PARITY plugin.opensearch OSP11 search_post APPROVED 5eba79ca46e5bb8807f85ea49328f373aa5d90a0652c2a42e5cb9a597e3c63d6

PARITY plugin.opensearch OSP12 search_post APPROVED e334c07a75a5b3f182580fb4dc4471116d36e235688bb75ade3c263f71071457

PARITY plugin.opensearch OSP13 search_post APPROVED 4a8330ab11931bb5d1e41b47e8a7d8ed07ef7484116e402591c9f46416f2123a

PARITY plugin.opensearch OSP14 search_post APPROVED 73e76756703f518196a03c1fc805502fd14bb85db907fa3bb3b94e0309ab3db4

PARITY plugin.opensearch OSP15 search_post APPROVED 0778316b6709b414a1dc119c80fae1cace1681556d8cfca28c34f1ce7971457e

PARITY plugin.opensearch OSP16 search_post APPROVED 6d218e42b5360f8daa072839f7d20ee8854ddf96542fba91bc987f97e22290bd

PARITY plugin.opensearch OSP17 search_post APPROVED a62afa0ef635b2b01b41ef5512be1a457f2b55106dcafc23f60e5eec89674419

PARITY plugin.opensearch OSP18 search_post APPROVED 74e9fdfd235bbb128fc796b7eb677300b184be15cc8212353678f940918ee465

PARITY plugin.opensearch OSP19 search_post APPROVED 14d33bdc148c41c475f0114c6b55b261d2afb667bf2476877d56d9dcde2e94c0

PARITY plugin.opensearch OSP20 search_post APPROVED 47299ed405a6e896a2185ae0a34ff1ead355ebfde58b02543f6d8214a056b91f

PARITY plugin.opensearch OSP21 search_post APPROVED 3ebb7bcbb66db87ce09df6c77de474563b99a8e78fc8e62181d6844995aea6e3

PARITY plugin.opensearch OSP22 search_post APPROVED 47d236a08da5a90bceba642f97f26e85cc78e0a5a40b6cc1b01f1bafa9e3c9ef

PARITY plugin.opensearch OSP23 search_post APPROVED c1da20acca28d92a990acc38c532eba73fe754b440cd27bbe2f58bbbfc0d027d

PARITY plugin.opensearch OSP24 search_post APPROVED 05bf29d0e6dc97543f9765670a24eec6c8f6bf0af89115bfff23a6fcaac69fe1

PARITY plugin.opensearch OSP25 search_post APPROVED 19f71f153fc71fca01b05f3c9ac1d4f070cf99cd668e1f99b62602c376b91c26

PARITY plugin.opensearch OSP26 search_post APPROVED effa4711cc715186dc4194774d8b9707b1304d19073112c47bf8eccf4f12a781

PARITY plugin.opensearch OSP27 search_post APPROVED 617138752e39107c18ca3a9d67bd29436dab684dd4e2e6123276a754a68a6f3c
