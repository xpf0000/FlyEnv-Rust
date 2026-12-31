# Deno 独立后审

审查人 review_runtimes，macOS arm64。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加前审中列明的原有工作区内容。

## 审查依据和边界

按[独立前审](deno-pre.md)、[原版入口与历史](runtimes-original.md)和[差异处置](runtimes-scope.md)核对。逐项复核起点摘要、工作区变更、实现、[正反向摘录](../../evidence/macos/language-runtime/deno/parity.md)和[实窗与回执](../../evidence/macos/language-runtime/deno/checks.md)。签章仅涵盖列出的断言、来源与平台，Windows、Linux 未在这里作实机结论。

从原版 src/render/components/Deno/Index.vue 和 src/fork/module/Deno/index.ts，反查 src/modules/Deno/Module.tsx、App 组合入口、共享模块及 Rust 提供方。文中 L 为 src/components/LanguageProjects，C 为 crates/core/src/language_projects，J 为 crates/modules/js-runtime/src。本次核对的专属窗口脚本包括 verify-bun-deno.py。日志名对应本轮隔离运行记录。

原版渲染与 Native 同状态对照含 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色空项目页，另核 1200pt 的服务首开、设置环境后及版本页。Native 有额外的宿主栏、浮动控件及字重差异，最窄表头的省略位置略异。Native 在两个受控版本间另列宿主 2.9.9，三个可执行路径分开。2.10.0 勾选位置与原版对应。来源图为 2.1.7、2.1.6。Static 后是 Homebrew，没有 Port。仅把同一受控记录逐列比较。

独立核验 test13/cache、api、libs、wire、groups、tray 和 pty。缓存记录为可计数的受控命令。托盘与启动组使用同一监听脚本区分模块身份，真实运行时版本另见项目脚本。系统凭据没有作为复现材料，sudo 以交互入口、终端请求、非交互拒绝和受管 PID 边界为准。管理器写操作以隔离命令和共享 PTY 核验，宿主软件未据此认定有变更。Static 的零帧与部分填充来自公共组件受控输入，归档命中不计全量冷下载。

## 前审处置与后审结论

### DENO1 Deno 三页入口、菜单和组控

Deno/Index.vue 的三个页签由 languageProjectModule 依次提供，独立侧栏与行内项目菜单对应 Deno 自己的登记。桌面服务表只维护安装，空态不引出补全、扩展包或版本级启动。

core.entry deno.mac.core.entry 首个导航动作进入 Deno Projects。专属脚本先等项目添加按钮或已登记行，再切换页签，区别于整窗脚本为截图显式定位项目页。

core.scope deno.mac.core.scope Module.ts 与 src/modules/Deno/Module.tsx 的语言入口、项目组与包源一致。版本行样本来自受控脚本，真实执行另据 Deno 2.9.9 和 2.4.5。

ui.frame deno.mac.ui.frame 三组项目整窗均保留搜索、添加和空表。800pt 侧栏固定 45pt，1200、1480pt 折回后仍可访问表头。窄列有省略，未把宿主窗口控件算作模块入口。

EFFECT icon deno.mac.ui.frame 复算 1200pt 选中侧栏行中实际前景，按 2× 密度换算。两侧前景 23×21pt，设计框 23pt，轮廓和缺口均可见。

ui.extras deno.mac.ui.extras Deno Projects 之后是 Service、Version，来源按 Static、Homebrew 出现。逐项排除了未声明的来源和多余的项目页签。

wire.contract deno.mac.wire.contract 核对 deno 注册、公开请求和项目扩展。test13/wire 的 102 个类型与 652 个方法是全表总数，错误枚举和偏移被拒绝。旧客户端与失效代次另据公共层断言。

PARITY module.deno DENO1 runtime_scan_review APPROVED ee63c65631a60c5c5b703f35c60cf14129438e905cc7fcbbc0a9af17ece27f63

### DENO2 Deno 发现、探测和缓存及服务表

J/discovery.rs 只从 deno 行取首个版本词。projects.rs 混合 V8、TypeScript 和 deno 的夹具成功，去掉 deno 行则报告失败，不能据其它数字保存选择。test13/local 同根多程序、替换和隔离 HOME 通过，test13/api 的两个并发绑定确认慢扫描未相互作废。

core.failure deno.mac.core.failure 移走第一条受控 deno 后仍从旧行请求环境操作，实际无新链接。恢复该文件再刷新，同一动作才成功。

ui.controls deno.mac.ui.controls 两个受控行的版本均禁用点击。悬停见 PATH、别名，未见另一个打开命令。目录按钮与三点菜单仍归本行，无服务启停列。

interaction.nested deno.mac.interaction.nested 在备注输入 do not persist 后按 Esc，文本消失且偏好文件未改。再进路径对话框关闭返回，同一版本仍可操作。

messages.error deno.mac.messages.error 失联时英文与中文各自匹配提示标签。notice-error 一条，旧 message-error 为零，顶部距 16pt，水平中心差小于 1.5pt。

messages.lifetime deno.mac.messages.lifetime 1200pt 英文手动关闭、1480pt 中文自动关闭后又观察 450ms，均未重弹。恢复文件再刷新后允许重试。

installations.first deno.mac.installations.first 1200pt 未预选也未点行，首次自动选择已有合格程序。800pt 保留有效旧选项，1480pt 旧路径失效时不覆盖旧偏好。first 图没有新设蓝勾。

installations.coexist deno.mac.installations.coexist 2.10.0、2.9.1 是两个受控版本。仅输出 V8、TypeScript 的同名程序判坏。多行输出选择 deno 行，临时目录隔离不丢禁更新标记。真程序另据 Deno 2.9.9 和 2.4.5。

installations.path deno.mac.installations.path 操作失效后检查隔离根 command-env/env/deno 仍不存在，恢复并重扫才建链接。系统 PATH 与应用写入的状态分开核实。

installations.rows deno.mac.installations.rows Version、Path、Remark、Env、Alias、Action 六列与表头对应。Native 在两个受控版本间另列宿主 2.9.9，三个可执行路径分开。2.10.0 勾选位置与原版对应。

cache.restart deno.mac.cache.restart test13/cache.log 的 deno 在三个独立进程各枚举两条受控记录，冷、暖、替换后累计调用依次为 [1,1]、[1,1]、[2,1]。

PARITY module.deno DENO2 runtime_scan_review APPROVED 35c83294ae7bd794624ff9c9ce23fb6fdae21648fc757d82419265814947630c

### DENO3 Deno 版本来源、下载和受管清理

从 Deno/index.ts 到 J/releases.rs 和包管理目录，macOS 仅 Static 和 Homebrew。zip 目标是 deno，Bun 的补全分支和 bunx 均不适用。verify-bun-deno 的私有 Brew 逐条核验精确搜索、info、安装与卸载。test12/modules-js-2 对真实 Deno 副本及重开清理有独立结果。保留受管目录、来源、文件身份和删除确认。

补核 crates/modules/js-runtime/tests/static_packages.rs 与 test15/js-xattr.log。Deno 2.9.9 使用独立的临时目录和指定版本的 ZIP 副本。仅对缓存副本写入测试用 com.apple.quarantine。重开扫描确认受管路径及版本，缓存仍有该属性，发布的 deno 未继承。清理保留缓存，旧凭据重复提交失败。这里仅验证缓存安装。

versions.catalog deno.mac.versions.catalog 静态入口使用 denoland/deno。受控 Brew 先查 /^deno$/ 再 info deno。无 deno@ 系列或 Port。同状态来源图显示 2.1.7、2.1.6。Static 后是 Homebrew，没有 Port。

versions.change deno.mac.versions.change 2.9.9 归档安装删除后保留缓存。私有 Brew PTY 安装和卸载分别改变 brew-deno 文件和动作名称。

static.initial deno.mac.static.initial 同一 Static 进度组件在总量未知时，零字节和已收到 1 KiB 两帧均为 0/179pt，未显示完成。

static.partial deno.mac.static.partial test13/progress.log 可控输入在 25% 时量得 44.5/179pt，100% 为 179/179pt。另核分段下载的业务比例，不把截图当实时网速。

static.cancel deno.mac.static.cancel 共享 managed_zip 的坏缓存仅重取一次，取消不发布。实机 .NET 重挂解压、Zig 取消保留归档分别验证。Deno 本身的安装范围见 versions.change。

packages.partial deno.mac.packages.partial PackageCatalog 已校验未知装态无安装动作。Rust 的 partial_success_and_missing_names_do_not_discard_verified_rows 保留成功条目，错误行不冒充空列表。

packages.trust deno.mac.packages.trust 公共目录把 tap、单个公式和安装动作分开。私有命令验证选定来源，复制使用公共剪贴板探针。未给宿主新增 tap 授权。

upgrade.preview deno.mac.upgrade.preview 公共 Homebrew 预览覆盖 stable、revision、链接冲突和 PATH 重采样。关闭预览不执行，退出后的刷新失败不得重新提交升级。

tasks.partial deno.mac.tasks.partial Brew 的目标由确切公式绑定，结束后重读动作和标记。Static 独立保留，管理器失败不能改变已装归档。公共控制器在退出后刷新失败时保留已完成步骤。

PARITY module.deno DENO3 runtime_scan_review APPROVED ae34be40ef309bd2c026c5be7c61c8fcb82d5deda70f18d9c12c973ea72c9e6c

### DENO4 Deno 普通项目、启动、终端和环境

两份绑定进入独立目录和端口，verify-bun-deno 核验项目环境、PID、重启、单独结束以及换版后仍保留人工编辑的头部。test12/js-real 对真实副本及项目换版复核。交互授权只由用户操作提供，后台启动不能借上次会话授权。

service.direct deno.mac.service.direct verify-bun-deno.py 的两个 deno 进程分别报告 2.9.9、2.4.5。只停一条后，另一 PID 仍在监听。

service.transition deno.mac.service.transition 同项重复派发和晚到状态由 ProjectRuns 与公共回归覆盖。Deno 的具名组检查先启动后停止，失效 ID、移动目录及取消服务标记均不能代启。

service.consumers deno.mac.service.consumers test13/tray 和 groups 从隐藏窗口托盘及具名组启动 deno。同一受控监听器按目录、模块标记、端口和 PID 核实分派，停止后确认回收。

project.runtime deno.mac.project.runtime deno run 在绑定目录执行，命令中限制联网和环境键。项目换版后自定义环境头仍在。

tasks.owner deno.mac.tasks.owner 切页后任务仍归原项目或包管理器。独立项目与资源复用分别核对，原请求退出后旧代不能写回新状态。

terminal.session deno.mac.terminal.session TerminalProviders 的同号句柄分别绑定 alpha、beta，隐藏的 alpha 退出 17 后仍可恢复状态。同键隔离由 test13/pty 的真实 PTY 分开核对，不推断系统提权已执行。

PARITY module.deno DENO4 runtime_scan_review APPROVED 4795dd89d6c90e01ce95b31aa61dd8c8ea1ddd65afe076f5b8708e3e5ab37610

### DENO5 Deno 工具、启动组和模块消费者

原 JS/TS 只在同时没有 Node 和 Bun 时选择 deno run。GOAL.md 第 11 行已明确撤去 CodePlay，保留版本查询、审批和项目组。test13/runtimes-mcp 对 Deno 的安装先取消再批准独立启动尝试，后者拒绝，查询仍未运行。项目启动组和托盘的服务登记不会变成守护进程权限。

PARITY module.deno DENO5 runtime_scan_review APPROVED d6c6ec01b1149b451c6cd78376c45bd85f403f25cf63b99dee518915010c2239

## 条件组核对

按原版模块入口与实际能力排除下列条件组。项目中的配置、日志和打开文件仍按相应项目行为独立核验。

tool N/A Deno 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A Deno 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A Deno 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A Deno 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

sql N/A Deno 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A Deno 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `DENO1`、`DENO2`、`DENO3`、`DENO4`、`DENO5`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

`Deno/index.ts` 对应 `js-runtime/src/discovery.rs`。`deno --version` 读 deno 标头，不拿 V8 或 TypeScript 的数字，探测失败保留错误行且能再试。应用目录两份安装可单独登记。原版工装只有两份输入，Native 另有本机 2.9.9，按路径核对后没有重复计算。静态包及 Brew 沿原入口，未套用 Bun 的补全步骤。复查项目、冷开启动组和 MCP 许可断言，既定 CodePlay 移除范围不变。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 6 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`DENO1`、`DENO2`、`DENO3`、`DENO5` 的登记实现涉及共享改动。Deno 保留原项目入口、版本备注与私有 zip 校验。对照 StaticVersions 的重试、取消、复制和 PackageCatalog 的精确查询反例，Deno 仍用 ExactSearch，沿用原隔离 PTY 两次装卸刷新记录。MCP 的审批、进度仍交由原模块处理。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

`DENO4` 仅因公共探针回执变化而重算摘要。Deno 的两个项目仍按登记目录、所选 bin 和本地环境分别启动及回收。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

核过 Deno 的项目、服务与版本入口。归档解压、删除、运行时绑定和启动组仍由各自控制器处理。抽屉实际使用的共享文件入口见 shared-files-1。

仅因共享文件探针回执变化而复核的记录为 `DENO1`、`DENO3`、`DENO4`、`DENO5`。原实现和双向观察均未变。

`DENO2` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`DENO1`、`DENO2`、`DENO3`、`DENO5`。安装行仍按 deno 版本输出识别。Static 和精确 Homebrew 搜索未取得 MacPorts、tap、Bun 补全或额外后台服务。详见[公共改动增量后审](../governance-shared-post.md)。
