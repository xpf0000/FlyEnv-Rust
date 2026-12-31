# Gradle 独立后审 · review_special

按 macOS arm64 审查。以固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 和 Rust a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加任务开始时的工作区为基线。已核对前审来源、相关起始文件摘要、实际变更、候选证据与逐项指纹。下列签收仅对应列出的行为和观察范围。

对照正式窗口和固定原版渲染，区分受控程序、真实发行和共享测试。证据见[行为记录](../../evidence/macos/language-runtime/gradle/parity.md)、[场景](../../evidence/macos/language-runtime/gradle/checks.md)及[前审](gradle-pre.md)。不把文件类型校验、共享探针或截图本身作为真实操作成功的替代。

## GRD1

前审处置核可。原版只有 Service 和 Version。核 Gradle/Module.tsx 注册、三档来源图与共享表头，确认默认服务、SDKMAN 作为来源，未挂项目启动或托盘服务。

core.entry gradle.mac.core.entry 检查启动模块注册、侧栏动作与页签渲染，默认进入服务，通过正式 App.tsx 窗口核对可见状态。

core.scope gradle.mac.core.scope 顺着原版模块配置到消费者核查入口，安装候选用可控目录，专属业务另有独立实例，未把公共插槽当成功证据。

ui.frame gradle.mac.ui.frame 三组整窗分别核 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色的版本页四个来源。保留宿主工具栏和窗口按钮差异，表中的系统发现另计。

EFFECT icon gradle.mac.ui.frame 用 1200 英文浅色整图分别复核 SHA-256 与双倍密度图槽，按背景色差计算可见墨迹。原版 23×17pt，Native 23×17pt，均无裁切。

ui.extras gradle.mac.ui.extras 核固定渲染器来源按钮与 Native 实际次序为 Service、Version、Static、Homebrew、MacPorts、SDKMAN。未把来源按钮计入顶层页签。

wire.contract gradle.mac.wire.contract 核模块定义、公开方法与本次 wire 结果，102 个 DTO 或枚举、652 个模块方法为总数。错误类型的拒绝来自反例，未当成成功调用。

逐项核对固定原版、模块配置和页面入口，以下分组在此消费者不适用。

tool N/A Gradle 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A Gradle 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

files N/A Gradle 只有目录选择与包、环境管理，没有配置文档的导入或同目录、异目录另存。

batch N/A Gradle 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

service N/A Gradle Service 只显示已装工具，原清单不登记为项目服务或后台进程，未提供服务启停入口。

database N/A Gradle 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

sql N/A Gradle 未提供 SQL 连接档案、数据库备份或恢复操作。

project N/A Gradle 该模块没有项目列表、项目登记或按项目绑定解释器的入口。

dependency N/A Gradle 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

drawer N/A Gradle 没有项目详情抽屉。单独核对目录窗口、备注、别名、确认窗和软件包会话。

config N/A Gradle 不提供项目配置文件编辑器。版本偏好和环境写入由安装表测试核对。

logs N/A Gradle 不提供日志抽屉。安装输出属于 SDKMAN 或包管理器终端。

PARITY module.gradle GRD1 runtime_scan_review APPROVED 1d9a421004754e9b782e04a25930ec05b55451fe36f132d98f677f8fd7d682dc

## gradle.runtime-installations

前审处置核可。核 RuntimeService 与实际 9.4.1、8.12 双行。无选择时自动落首份有效值，版本按文本展示。切页、取消备注和移位失败不改已有有效记录。

core.failure gradle.mac.core.failure 从已显示的受控候选移走可执行文件，环境操作未生成链接。恢复同一文件并手动刷新后重试，验证确已落盘。

ui.controls gradle.mac.ui.controls 对照安装表首末可见测试行与独立的菜单、备注及打开路径处理，取消后无配置提交，版本本身没有切换操作。

interaction.nested gradle.mac.interaction.nested 实窗输入 do not persist 后 Esc 退出并比较偏好原字节，目录层关闭后恢复原表。折叠时复核触发控件仍在。

messages.error gradle.mac.messages.error 英文和中文各移走一次受控程序，检查顶部提示数为一、旧提示数为零，距顶约 16pt，水平中心误差低于 1.5pt。

messages.lifetime gradle.mac.messages.lifetime 英文点击关闭、中文等待消失，各再等 450ms 验无重复，随后可重扫原安装。

installations.first gradle.mac.installations.first 检查脚本先布置 1200 无选择、800 有效选择、1480 失联选择，再首次进入。首次默认选择由自动扫描产生，未靠点击补齐。

installations.path gradle.mac.installations.path 核实 command-env/env/gradle 位于隔离根。移动候选时路径保持不存在，恢复后才允许建立，未改宿主环境。

installations.rows gradle.mac.installations.rows 版本、路径、备注、环境、别名和操作次序一致。按 2.10.0 与 2.9.1 两条公共数据核非交互版本与选中环境，不要求本机额外发现的行数相同。

PARITY module.gradle gradle.runtime-installations runtime_scan_review APPROVED 85ce3a1969d277bf87d0e920ac641b670b17a8f9213a6bf36168b3a0eab49954

## GRD2

前审处置核可。从 Gradle --version、候选排除 gradle-completion 和 SDKMAN 根追至安装行。复核 AppKit 的两次取消、7.10.1 新增、换 7.9.2、移除路径后不删程序。冷暖与单根失效独立。

installations.coexist gradle.mac.installations.coexist 用同一安装表中的两条受控可执行文件核独立枚举和版本倒序。真实解释器或工具另核，目录可见不等于服务已运行。

cache.restart gradle.mac.cache.restart 独立进程访问同一数据根的计数依次是 [1,1]、[1,1]、[2,1]。替换首份候选不使另一份失效，记录来自 runtime_versions_across_processes。

PARITY module.gradle GRD2 runtime_scan_review APPROVED 5fad2306af39a38e10d946653fa18b792f6ab850c4edcc498df21519fc75acfc

## GRD3

前审处置核可。verify-gradle.py 调用私有 gradletest 确认实际版本，检查两份私有 profile 各只有一个管理段且 GRADLE_HOME 指向所选根。重开不重复写管理段，不涉及真实用户文件。

PARITY module.gradle GRD3 runtime_scan_review APPROVED 3f3c782fa1c609d8faca5ecdd0d95cb4a8d3f057695268cad8b9f08480f4bb2f

## GRD4

前审处置核可。按 distributions.rs 与 Gradle 归档回归核真实 9.4.1 下载 137878901 字节和再装零字节。窗口校验摘要 2ab2958f…e6cb、执行和离线删指定版本。保留 Native 私有布局、来源与身份保护，摘要是验收比对值。

versions.catalog gradle.mac.versions.catalog 对照来源切换与默认来源，核本条的实际候选及控制器边界。受控目录和联网发行分开记录。

versions.change gradle.mac.versions.change 核对版本变更前后目标身份与操作结果，检查可用行或实际程序。受控包管理器的参数记录不等于宿主安装。

static.initial gradle.mac.static.initial 查看四帧进度读数。初始和已收部分字节但总数未知时填充均为 0pt，未出现整条进度。

static.partial gradle.mac.static.partial 25% 读数对应 44.5/179pt，完成后才满 179pt。分段测试另验 1/4 的字节比例，未用完成截图代替中间帧。

static.cancel gradle.mac.static.cancel 公共归档控制器核取消、失败重试与跨页恢复。Zig 真实解包中止后缓存保留，坏缓存仅重取一次。此项只外推共用阶段，模块本体另验。

tasks.owner gradle.mac.tasks.owner 核所属模块的任务保留与会话回收，重入读取原任务。受控交错测试核同资源互斥，其他资源可单独完成。

PARITY module.gradle GRD4 runtime_scan_review APPROVED 6e27ec570843fe80ace9c4cf92d964649d52a3af9281a3eca628c9a6dbb99788

## GRD5

前审处置核可。核默认 Static 后 Brew、Port、SDKMAN 顺序，Brew 的 /^gradle$/ 与 Port 的 ^gradle$ 均由真实窗口调用受控工具留痕，排除相似包。官网检查到绑定 URL，未在宿主安装包管理器。

packages.partial gradle.mac.packages.partial PackageCatalog 共享探针覆盖成功项和独立错误，状态未知的目标不能触发安装。结合本模块的筛选及受控查询核查适用边界。

packages.trust gradle.mac.packages.trust 核公共包表对待信任来源与普通失败的区分，取消不提交。各模块在包管理器入口复用此路径，未在宿主执行第三方信任操作。

upgrade.preview gradle.mac.upgrade.preview 公共 Homebrew 测试核 stable、revision、冲突与预览取消，更新结束后重查的逻辑限于该来源。本模块专有匹配另验。

tasks.partial gradle.mac.tasks.partial 确认列表重查与已经提交的操作分别处理。共享测试在重查失败后仅重读，不重复安装或删除。

PARITY module.gradle GRD5 runtime_scan_review APPROVED 16cb2babe1d16e6f87e598a0f988d9ad2b948f4b6984e8b32f9ba77c90a27627

## GRD6

前审处置核可。原版执行 Gradle、复制却误标 Maven。按已有候选限制保留 gradle 复制，核对 Versions.tsx 的候选参数与实际 install、uninstall 记录，未以此宣称原文一致。核私有 SDKMAN 候选仅 9.4.1、current 指向它，另验真实目录读取，受控窗口另验过期、取消、失败后重试和局部刷新。沿用起点的明确确认及候选身份限制，未将其归为原版新增要求。

terminal.session gradle.mac.terminal.session 复核 TerminalProviders 的双所有者、一个退出和另一个继续、同键复挂。项目的一次性系统终端另按 project_terminal 审查，未视作可复挂后台服务。

PARITY module.gradle GRD6 runtime_scan_review APPROVED 22d6a1e57b1c96962adfdfb7cd5b55c081508693757590c3f2889ccd18d7056b

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `GRD1`、`GRD2`、`GRD3`、`GRD4`、`GRD5`、`GRD6`、`gradle.runtime-installations`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

`Gradle/index.ts` 与 `gradle/src/lib.rs` 对照 `app/gradle/<版本>/bin/gradle`、SDKMAN 和自定义目录，排除 gradle-completion。`--version` 的两路输出在缺尾换行时仍有边界，缓存规则已更新。实窗仅服务、版本两页。另核 9.4.1 和 8.12 的重开、备注、别名和四个来源补测日志。保留静态归档校验、SDKMAN 候选复核、取消与失败后重试。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 5 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`GRD1`、`GRD3`、`GRD4`、`GRD5`、`GRD6`、`gradle.runtime-installations`、`GRD2` 的登记实现涉及共享改动。Gradle 仍首开服务页。--version 解析、SDKMAN 候选、额外目录、排除 gradle-completion、版本备注及 PATH 与 GRADLE_HOME 回读保持原状。Static 仍为私有 zip 单任务，已核坏缓存一次回退与 SDKMAN 确认、刷新。搜索页专属 59 pt 标题没有传给 Gradle，原普通和宽松标题下限仍为 58、64 pt。已装菜单保留 13 pt 偏移。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

SearchBrew 用同一 VersionManager 复现 Gradle 夹具从 55 pt 缩至 49 pt，修正后语言行距恢复为 55 pt，搜索行距在 49 到 50 pt 之间。

补跑 Gradle 的 SegmentCorners 通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 普通安装表增量

本轮由 `source_review` 独立核准普通安装表的 S3 影响，`shared_post` 核对范围后登记。保留原审查登记键和历史结论。

Gradle 本轮没有文件工具回执变更。source_review 对照普通安装表和服务表两条路径，确认 Gradle 仍使用 InstallationsController，未引入服务启动、消息过滤或重试。保留原有版本发现与目录隔离的正反向证据。

本次仅更新 `gradle.runtime-installations`。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`GRD1`、`GRD2`、`GRD3`、`GRD4`、`GRD5`、`GRD6`、`gradle.runtime-installations`。首开服务表，版本管理保留 Static、Homebrew、MacPorts、SDKMAN 顺序。紧凑行、回执复核、GRADLE_HOME 和 SDKMAN 失败后重试路径未改。详见[公共改动增量后审](../governance-shared-post.md)。
