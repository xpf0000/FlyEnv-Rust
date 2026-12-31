# Flutter 独立后审 · review_special

按 macOS arm64 审查。以固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 和 Rust a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加任务开始时的工作区为基线。已核对前审来源、相关起始文件摘要、实际变更、候选证据与逐项指纹。下列签收仅对应列出的行为和观察范围。

对照正式窗口和固定原版渲染，区分受控程序、真实发行和共享测试。证据见[行为记录](../../evidence/macos/language-runtime/flutter/parity.md)、[场景](../../evidence/macos/language-runtime/flutter/checks.md)及[前审](flutter-pre.md)。不把文件类型校验、共享探针或截图本身作为真实操作成功的替代。

## FLT1

前审处置核可。核 Module.tsx 顺序 20、Flutter 图形和 General 首开。项目、服务、版本、Android 依序存在，项目菜单的专属编辑替换公共编辑，没有额外管理器页。

core.entry flutter.mac.core.entry 检查启动模块注册、侧栏动作与页签渲染，默认进入General，通过正式 App.tsx 窗口核对可见状态。

core.scope flutter.mac.core.scope 顺着原版模块配置到消费者核查入口，安装候选用可控目录，专属业务另有独立实例，未把公共插槽当成功证据。

ui.frame flutter.mac.ui.frame 三组整窗分别核 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色的空项目表。保留宿主工具栏和窗口按钮差异，表中的系统发现另计。

EFFECT icon flutter.mac.ui.frame 用 1200 英文浅色整图分别复核 SHA-256 与双倍密度图槽，按背景色差计算可见墨迹。原版 13×17pt，Native 13×17pt，均无裁切。

ui.extras flutter.mac.ui.extras 核固定渲染器来源按钮与 Native 实际次序为 General、Flutter Projects、Service、Version、Android、Static、Stable、Beta。未把来源按钮计入顶层页签。

wire.contract flutter.mac.wire.contract 核模块定义、公开方法与本次 wire 结果，102 个 DTO 或枚举、652 个模块方法为总数。错误类型的拒绝来自反例，未当成成功调用。

逐项核对固定原版、模块配置和页面入口，以下分组在此消费者不适用。

tool N/A Flutter 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A Flutter 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A Flutter 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A Flutter 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

packages N/A Flutter 原入口未提供 Homebrew 或 MacPorts 软件包目录，使用专属静态来源。

upgrade N/A Flutter 无 Homebrew 升级预览入口，不使用通用配方 revision 及链接冲突操作。

sql N/A Flutter 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A Flutter 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

PARITY module.flutter FLT1 runtime_scan_review APPROVED 610d2ee2a72ea43eb8c1bd777d0f47b9c582139202c4023fb4b9ee875e5e5c5b

## flutter.runtime-installations

前审处置核可。核两条 SDK 夹具行的环境前后、纯文本版本、备注取消和别名入口。真实 SDK 的绑定及恢复自动另在项目页验。失联偏好不会因新行出现就改绑。受管环境、服务表首选和项目绑定分开判断。

core.failure flutter.mac.core.failure 从已显示的受控候选移走可执行文件，环境操作未生成链接。恢复同一文件并手动刷新后重试，验证确已落盘。

interaction.nested flutter.mac.interaction.nested 实窗输入 do not persist 后 Esc 退出并比较偏好原字节，目录层关闭后恢复原表。折叠时复核触发控件仍在。

messages.error flutter.mac.messages.error 英文和中文各移走一次受控程序，检查顶部提示数为一、旧提示数为零，距顶约 16pt，水平中心误差低于 1.5pt。

messages.lifetime flutter.mac.messages.lifetime 英文点击关闭、中文等待消失，各再等 450ms 验无重复，随后可重扫原安装。

installations.first flutter.mac.installations.first 检查脚本先布置 1200 无选择、800 有效选择、1480 失联选择，再首次进入。首次默认选择由自动扫描产生，未靠点击补齐。

installations.path flutter.mac.installations.path 核实 command-env/env/flutter 位于隔离根。移动候选时路径保持不存在，恢复后才允许建立，未改宿主环境。

installations.rows flutter.mac.installations.rows 版本、路径、备注、环境、别名和操作次序一致。按 2.10.0 与 2.9.1 两条公共数据核非交互版本与选中环境，不要求本机额外发现的行数相同。

PARITY module.flutter flutter.runtime-installations runtime_scan_review APPROVED c448834e9e27bbf5a788cf164096a5b9e6c1a1e588a05202d8223b6fd1943ce1

## FLT2

前审处置核可。核 PATH 先取有效程序，再查 SDK 根、默认路径、自定义与受管目录。flutter_probe 覆盖机器输出、文本回退和启动器未替换时 SDK 元数据变化。另跑 16 秒冷锁的结果能读到版本，延长预算限定 Flutter。实机 SDK 为 3.50.4。

installations.coexist flutter.mac.installations.coexist 用同一安装表中的两条受控可执行文件核独立枚举和版本倒序。真实解释器或工具另核，目录可见不等于服务已运行。

cache.restart flutter.mac.cache.restart 独立进程访问同一数据根的计数依次是 [1,1]、[1,1]、[2,1]。替换首份候选不使另一份失效，记录来自 runtime_versions_across_processes。

PARITY module.flutter FLT2 runtime_scan_review APPROVED 1f79cdf84a2d3ba1b3f02e82473d5b1ec2e53806671ba7db7dda93b900e80609

## FLT3

前审处置核可。Google macOS 目录有 277 项，实窗 Stable、Beta 可切回，架构、路径和频道另核反例。3.41.9-stable 由缓存的官方 arm64 zip 解包，核 bin/flutter、git 和凭据移除，进度记录网络字节为零。保留受管目录、对象和删除保护，未新增摘要门槛。

versions.catalog flutter.mac.versions.catalog 对照来源切换与默认来源，核本条的实际候选及控制器边界。受控目录和联网发行分开记录。

versions.change flutter.mac.versions.change 核对版本变更前后目标身份与操作结果，检查可用行或实际程序。受控包管理器的参数记录不等于宿主安装。

static.initial flutter.mac.static.initial 查看四帧进度读数。初始和已收部分字节但总数未知时填充均为 0pt，未出现整条进度。

static.partial flutter.mac.static.partial 25% 读数对应 44.5/179pt，完成后才满 179pt。分段测试另验 1/4 的字节比例，未用完成截图代替中间帧。

static.cancel flutter.mac.static.cancel 公共归档控制器核取消、失败重试与跨页恢复。Zig 真实解包中止后缓存保留，坏缓存仅重取一次。此项只外推共用阶段，模块本体另验。

tasks.partial flutter.mac.tasks.partial 确认列表重查与已经提交的操作分别处理。共享测试在重查失败后仅重读，不重复安装或删除。

PARITY module.flutter FLT3 runtime_scan_review APPROVED 11d28d0722fad8434ec91942bfcc46585eb3bd86aacd3ff50b55285c4b93d8e8

## FLT4

前审处置核可。核 GeneralState.mount 中四路立即派发。flutter-general.mjs 挂住 SDK 时 doctor 已回 ready，切频道成功后旧 SDK 回来未覆盖新值。真实窗口另核 SDK 详情、doctor 和来源清单，失败隔离按分路回调核。

PARITY module.flutter FLT4 runtime_scan_review APPROVED cc6c0fe2701be81fa679bb3da115be2b04dd062341035a1ea398f7af7af034b8

## flutter.general-commands

前审处置核可。核正式窗口实际执行 channel-list 和清空输出。flutter_commands 集成夹具在隔离 SDK 逐项记录 16 个动作的程序、argv 和工作目录，format 使用 dart。缺 pubspec 或非法频道无调用，非零退出保留 stderr，含中文的长输出恰取末 120000 字。SDK 变更成功才重查，不代替真实升级。

PARITY module.flutter flutter.general-commands runtime_scan_review APPROVED be53c43588c354f94c999af47abcbc9b0dfcf64922980bdc2f0b559436c977a3

## FLT5

前审处置核可。核 Android 实窗七行、末行 Gradle 的表内边界、缺 SDK 时目录按钮和设备缺省，以及 doctor 原文、复制入口与快捷操作。手动时钟修前显式重试仍只有一个请求，修后 45 秒超时本身不重发，手动重试产生第二个。无重试可接纳迟到值，旧请求不会替换新值或移除新映射。受控剪贴板核多行原文。

[实窗复制复测](../../evidence/macos/language-runtime/flutter/doctor.md)首轮在等待 SDK 版号时超出测试脚本的 20 秒。改为分段等待后，Flutter 3.50.4 英文浅色与中文深色窗口各点击一次复制。两次用 pbpaste 读到的多行原文均与诊断框全文相同，本次各 2107 字符。45 秒超时及重试顺序仍由受控时钟验证。

PARITY module.flutter FLT5 runtime_scan_review APPROVED 4840aeb058ea80ef591f2d45f6bf81091a5e82eed8aedfd31a436fe17656b0a4

## flutter.adb-device-actions

前审处置核可。核 Android 先取 SDK 的 platform-tools/adb，另置失败的 PATH 版本。受控 devices -l 返回四种状态，目标留在进程内，对 fixture 的 get-state、shell getprop、disconnect 各有对应结果，空设备被拒。未连接实体设备。

PARITY module.flutter flutter.adb-device-actions runtime_scan_review APPROVED b414febb88368b5f5f7e74b84bbb1e55d1d2199975f18339df79788d5ba25df2

## flutter.android-quick-actions

前审处置核可。核正式接口的 quickAction 与 General 的 APK debug 分开。隔离 SDK 记录未选设备和两种设备下各三条命令。只有 run 对选定设备附 -d，build apk、build appbundle 均无设备参数。实查带空格目录，缺 pubspec 三条均拒绝，无真实构建。

PARITY module.flutter flutter.android-quick-actions runtime_scan_review APPROVED 76fde4399fd468eb16920a75c2616a3bcd056423975d64c9218772df305bc69a

## flutter.android-shell-fix

前审处置核可。核实窗和 flutter_android 的隔离配置。首次缺 platform-tools 时仅 SDK 两行成功，创建后补 PATH，再次执行字节相同。落点是应用隔离根的 command-env/profiles/.zshrc，未写同级 .bashrc 或临时 HOME 直下的 .zshrc。

PARITY module.flutter flutter.android-shell-fix runtime_scan_review APPROVED fd5a7eda385e76a5b4d9a94096c4a6e509c3d3fda1a6769f1527d2fc4483495a

## FLT6

前审处置核可。核抽屉五种模板与默认 com.example。实窗从 App 切 Plugin 再返回，用原生目录面板选定位置。Native-Demo 变为 native_demo，等待冷扫后选 SDK，真实生成 pubspec 与 lib/main.dart 后才登记非服务项。既有目录由受控反例验证，未实建五份项目。

PARITY module.flutter FLT6 runtime_scan_review APPROVED 3073c51d7d32684d098ac372395c1a115876f59983b8f74ff50a55d1556566f1

## flutter.edit-project

前审处置核可。核专属编辑默认自动取 SDK，KTS 优先及 Apple、Web 配置。实窗取消与预览不改原文件，提交 native_updated 后保留原 id 和路径，再次自动保存清空三个绑定字段。读取过期建议失败不阻断配置，旧修订保护与陈旧应答另验。

ui.controls flutter.mac.ui.controls 核 path 行初始 accessibility.checked 为 false，点同一开关后为 true，关闭后逐字核 pubspec 和项目登记。预览与提交分开验证。

EFFECT labels flutter.mac.ui.controls 对照中英文浅深窗口，path、any、prod、dev、移除和保存时查更新都能定位，选中颜色和滑块同步变化。核 App 和 Plugin 两态均列出 App、Package、Plugin、Module、Skeleton。

PARITY module.flutter flutter.edit-project runtime_scan_review APPROVED 09ce522a0fcc441fbf94585f109d2f9dc19b0fdd8704fffe947ffabae00ec181

## flutter.pub-search

前审处置核可。核 flutter_pub.rs 在 macOS 对首 25 个详情并发、按原顺序返回，失败保留名字，版本上限 80。live_catalog 实际 pub.dev 通过。空查询、非法路径、迟到响应、同名普通和开发依赖分别核对。

PARITY module.flutter flutter.pub-search runtime_scan_review APPROVED e04083bc9bf4894876e9b6adafc35f86bad6064aa5b770eea2a0d2a8894fb294

## flutter.project-files

前审处置核可。核 KTS 与 Groovy、Java 和 Kotlin、Manifest、Apple 工程与 Web 清单的读写。六个 Firebase 目标按模块映射，实测 Android 文件与图标局部失败。保留 SDK 和复杂依赖，图标插件 ^0.14.4。版本冲突、越界和链接写入受保护。

PARITY module.flutter flutter.project-files runtime_scan_review APPROVED 72a6574b5a6d6b193b7989e7e567fae102205dd0cc3a4932c1840d9114912e81

## flutter.post-write-commands

前审处置核可。核模板自带项排除在用户提交计数之外。无命名项不执行 pub get，有选择时注入离线失败，仍读到 latest 2.0。仅 Linux 图标时另捕获生成器警告。未选过期检查时跳过，独立错误未回滚写入。

PARITY module.flutter flutter.post-write-commands runtime_scan_review APPROVED d956a92192cbd0421c878c23d77574642cc9efa9a65e59af853f586ed60376df

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `FLT1`、`FLT2`、`FLT3`、`FLT4`、`FLT5`、`FLT6`、`flutter.runtime-installations`、`flutter.general-commands`、`flutter.adb-device-actions`、`flutter.android-quick-actions`、`flutter.android-shell-fix`、`flutter.edit-project`、`flutter.pub-search`、`flutter.project-files`、`flutter.post-write-commands`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

从 `Flutter/index.ts` 复核 `flutter_probe.rs` 的 PATH 优先、去空白后的 FLUTTER_ROOT、应用目录普通和 `static-flutter-<版本>/flutter` 两种布局。核对机器输出失败后文本回退，旧标记不触发 SDK 修改。General、项目、服务、版本、Android 的顺序与绑定相符。再查 16 项命令、adb 选定设备、仅 run 附 `-d`、环境修复及发布源边界。编辑页按项目目录和 pubspec 校验，检索 25 包及 80 版上限、文件边界和提交后独立告警均有反例。未操作全局 Android SDK。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 6 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`FLT1`、`FLT3`、`flutter.runtime-installations`、`FLT2` 的登记实现涉及共享改动。Flutter 首开 General。机器输出、文本回退、探测预算和无效版本绑定限制保持原状。核过 InstalledRows 的同版编辑与取消，StaticVersions 的坏包回退和私有缓存。原 3.41.9 的频道、架构、解包、git 初始化和移除有各自的运行记录。依赖项 dev 开关仍只设 preference，未启用 elementPlus。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

`FLT4`、`FLT5`、`FLT6`、`flutter.adb-device-actions`、`flutter.android-quick-actions`、`flutter.android-shell-fix`、`flutter.edit-project`、`flutter.general-commands`、`flutter.post-write-commands`、`flutter.project-files`、`flutter.pub-search` 仅因公共探针回执变化而重算摘要。核对 General、Android、创建编辑、依赖和写入后命令。包检索与 Android 路径输入未传 inputClass。对照迁移前后 Field 的 16 组参数，禁用样式、输入原文及提交回调一致。未新增 adb 派发、环境写入、pub 请求或后置命令。保留原真机与命令替身的验证边界。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

核对 SDK 与设备、常用命令、工程修改和 pub.dev 入口。项目文件查看器的查找不会进入 pubspec、应用包或平台工程的写入流程。常规配置及日志抽屉见 shared-files-3。

仅因共享文件探针回执变化而复核的记录为 `FLT1`、`FLT2`、`FLT3`、`FLT4`、`FLT5`、`FLT6`、`flutter.adb-device-actions`、`flutter.android-quick-actions`、`flutter.android-shell-fix`、`flutter.edit-project`、`flutter.general-commands`、`flutter.post-write-commands`、`flutter.project-files`、`flutter.pub-search`。原实现和双向观察均未变。

`flutter.runtime-installations` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`FLT2`、`FLT3`、`flutter.runtime-installations`。PATH、SDK 候选与冷暖探测沿用原入口。机器输出与文本回退互补，Static 仍隔离 Stable 和 Beta，诊断行不能绑定 SDK。详见[公共改动增量后审](../governance-shared-post.md)。
