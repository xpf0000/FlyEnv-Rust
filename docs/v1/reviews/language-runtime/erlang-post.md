# Erlang 独立后审

审查人 review_runtimes，macOS arm64。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加前审中列明的原有工作区内容。

## 审查依据和边界

按[独立前审](erlang-pre.md)、[原版入口与历史](runtimes-original.md)和[差异处置](runtimes-scope.md)核对。逐项复核起点摘要、工作区变更、实现、[正反向摘录](../../evidence/macos/language-runtime/erlang/parity.md)和[实窗与回执](../../evidence/macos/language-runtime/erlang/checks.md)。签章仅涵盖列出的断言、来源与平台，Windows、Linux 未在这里作实机结论。

从原版 src/render/components/Erlang/Index.vue 和 src/fork/module/Erlang/index.ts，反查 src/modules/Erlang/Module.tsx、App 组合入口、共享模块及 Rust 提供方。文中 L 为 src/components/LanguageProjects，C 为 crates/core/src/language_projects，I 为 crates/modules/interpreters/src。本次核对的专属窗口脚本包括 verify-erlang-projects.py、verify-erlang-catalog.py。日志名对应本轮隔离运行记录。

原版渲染与 Native 同状态对照含 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色空项目页，另核 1200pt 的服务首开、设置环境后及版本页。Native 有额外的宿主栏、浮动控件及字重差异，最窄表头的省略位置略异。Native 最前是两行宿主 ERTS，随后为受控 2.10.0 与 2.9.1。环境勾在受控 2.10.0，未移给另一安装。来源图为 Homebrew 默认 erlang 27.3.4，MacPorts 在后，另有发布链接。仅把同一受控记录逐列比较。

独立核验 test13/cache、api、libs、wire、groups、tray 和 pty。缓存记录为可计数的受控命令。托盘与启动组使用同一监听脚本区分模块身份，真实运行时版本另见项目脚本。系统凭据没有作为复现材料，sudo 以交互入口、终端请求、非交互拒绝和受管 PID 边界为准。管理器写操作以隔离命令和共享 PTY 核验，宿主软件未据此认定有变更。

## 前审处置与后审结论

### ERL1 Erlang 三页入口、菜单和组控

Erlang/Index.vue 采用名称拼接的项目标题。Erlang/Module.tsx 和 L/Module.tsx 保留项目组、服务和版本顺序。verify-erlang-projects 的受控登记重开仍走项目侧栏，服务页无单独的 BEAM 开关。

core.entry erlang.mac.core.entry 首个导航动作进入 Erlang Project。专属脚本先等项目添加按钮或已登记行，再切换页签，区别于整窗脚本为截图显式定位项目页。

core.scope erlang.mac.core.scope Module.ts 与 src/modules/Erlang/Module.tsx 的语言入口、项目组与包源一致。版本行样本来自受控脚本，真实执行另据 ERTS 16.4.0.6 和 15.2.5。

ui.frame erlang.mac.ui.frame 三组项目整窗均保留搜索、添加和空表。800pt 侧栏固定 45pt，1200、1480pt 折回后仍可访问表头。窄列有省略，未把宿主窗口控件算作模块入口。

EFFECT icon erlang.mac.ui.frame 复算 1200pt 选中侧栏行中实际前景，按 2× 密度换算。19pt 图标框，双方前景 19×17pt。下方字样仍完整。

ui.extras erlang.mac.ui.extras Erlang Project 之后是 Service、Version，来源按 Homebrew、MacPorts 出现。逐项排除了未声明的来源和多余的项目页签。

wire.contract erlang.mac.wire.contract 核对 erlang 注册、公开请求和项目扩展。test13/wire 的 102 个类型与 652 个方法是全表总数，错误枚举和偏移被拒绝。旧客户端与失效代次另据公共层断言。

PARITY module.erlang ERL1 runtime_scan_review APPROVED 48eb4cf98c476e559116fae046c524a491c24f12dce6a00d86c5af4261102b8d

### ERL2 Erlang 发现、探测和缓存

I/discovery.rs 补充扫描 /opt/local/lib，按 erl -version 的 version 标记读运行时。verify-erlang-projects 核对 ERTS 与各自根目录，和安装包的 OTP 编号分开。test13/local 的 identity_cache_preserves_distinct_paths_and_retries_failures_after_reopening 覆盖同版本多路径和失败重试。

installations.coexist erlang.mac.installations.coexist 2.10.0、2.9.1 是两个受控版本。erl -version 的 ERTS 来自可执行输出。Homebrew 所示 OTP 版本不能代替，旧目录和真实安装由不同路径定位。真程序另据 ERTS 16.4.0.6 和 15.2.5。

cache.restart erlang.mac.cache.restart test13/cache.log 的 erlang 在三个独立进程各枚举两条受控记录，冷、暖、替换后累计调用依次为 [1,1]、[1,1]、[2,1]。

PARITY module.erlang ERL2 runtime_scan_review APPROVED 5c50d78b96f2a44db10fbf2038d2f05a0b83ce9891ceffb0f9b9329a83ca3b6d

### ERL3 Erlang 普通项目、启动、终端和环境

verify-erlang-projects 检查两条登记的 BEAM、根目录、端口及独立重启。项目未开启分布式节点。原 CodePlay 先编译 main 再用 erl -noshell 的行为仅保留历史登记，GOAL.md 第 11 行明确移出该工具。test13/runtimes-mcp 对 erlang 状态查询返回不支持。

service.direct erlang.mac.service.direct verify-erlang-projects.py 核实两个 erl 启动的 BEAM、各自 ERTS 和回环监听。重启一条后另一端口保持可读。

service.transition erlang.mac.service.transition 同项重复派发和晚到状态由 ProjectRuns 与公共回归覆盖。Erlang 的具名组检查先启动后停止，失效 ID、移动目录及取消服务标记均不能代启。

service.consumers erlang.mac.service.consumers test13/tray 和 groups 从隐藏窗口托盘及具名组启动 erlang。同一受控监听器按目录、模块标记、端口和 PID 核实分派，停止后确认回收。

project.runtime erlang.mac.project.runtime 请求返回 ERTS、根目录、cwd、项目 ID，lsof 与返回的 PID 对应，切页和重开后仍能按同一项目控制。

tasks.owner erlang.mac.tasks.owner 切页后任务仍归原项目或包管理器。独立项目与资源复用分别核对，原请求退出后旧代不能写回新状态。

terminal.session erlang.mac.terminal.session TerminalProviders 的同号句柄分别绑定 alpha、beta，隐藏的 alpha 退出 17 后仍可恢复状态。同键隔离由 test13/pty 的真实 PTY 分开核对，不推断系统提权已执行。

PARITY module.erlang ERL3 runtime_scan_review APPROVED 53fd855efabed69f5f8db70ed749b7a797553a2f35ad0757f8ab768d84ccfbb4

### ERL4 Erlang 服务表与命令环境

L/RuntimeService.tsx 和 ServiceManager/Index.tsx 保留六列、错误行和自选目录。首次无首选时可以自动选中第一条合格记录，失联旧首选展示退路且保留旧盘值。纯版本文字被禁用，进入空表没有安装捷径，也无独立运行按钮。

core.failure erlang.mac.core.failure 移走第一条受控 erl 后仍从旧行请求环境操作，实际无新链接。恢复该文件再刷新，同一动作才成功。

ui.controls erlang.mac.ui.controls 两个受控行的版本均禁用点击。悬停见 PATH、别名，未见另一个打开命令。目录按钮与三点菜单仍归本行，无服务启停列。

interaction.nested erlang.mac.interaction.nested 在备注输入 do not persist 后按 Esc，文本消失且偏好文件未改。再进路径对话框关闭返回，同一版本仍可操作。

messages.error erlang.mac.messages.error 失联时英文与中文各自匹配提示标签。notice-error 一条，旧 message-error 为零，顶部距 16pt，水平中心差小于 1.5pt。

messages.lifetime erlang.mac.messages.lifetime 1200pt 英文手动关闭、1480pt 中文自动关闭后又观察 450ms，均未重弹。恢复文件再刷新后允许重试。

installations.first erlang.mac.installations.first 1200pt 未预选也未点行，首次自动选择已有合格程序。800pt 保留有效旧选项，1480pt 旧路径失效时不覆盖旧偏好。first 图没有新设蓝勾。

installations.path erlang.mac.installations.path 操作失效后检查隔离根 command-env/env/erlang 仍不存在，恢复并重扫才建链接。系统 PATH 与应用写入的状态分开核实。

installations.rows erlang.mac.installations.rows Version、Path、Remark、Env、Alias、Action 六列与表头对应。Native 最前是两行宿主 ERTS，随后为受控 2.10.0 与 2.9.1。环境勾在受控 2.10.0，未移给另一安装。

PARITY module.erlang ERL4 runtime_scan_review APPROVED 909e674494585bf6a968e40264c058248a0cf50373ba2744ed338c3e008b6c38

### ERL5 Erlang 包管理菜单、装态和执行动作

I/lib.rs 对 Brew 按 erlang 和数字点后缀过滤，对 Port 按 Erlang 描述及原路径判断。verify-erlang-catalog 通过两类私有管理器和实际 PTY 核验命令、取消、失败与重试。runtime_port_sources.rs 反查无 port installed。未从静态包、其它解释器路径或 OTP 名推断运行中版本。

versions.catalog erlang.mac.versions.catalog erlang 及数字版本公式与 OTP 端口分别过滤。Port 的装态取同一个 /opt/local/lib/erlang/bin/erl。同状态来源图显示 Homebrew 默认 erlang 27.3.4，MacPorts 在后，另有发布链接。

versions.change erlang.mac.versions.change test13/catalog2-erlang 在私有真实 PTY 安装和卸载 erlang@26。Port 实测取消、清理失败码 23 和重试，命令记录没有 port installed，宿主 erl 内容摘要、模式、mtime_ns 和文件身份未变。

packages.partial erlang.mac.packages.partial PackageCatalog 已校验未知装态无安装动作。Rust 的 partial_success_and_missing_names_do_not_discard_verified_rows 保留成功条目，错误行不冒充空列表。

packages.trust erlang.mac.packages.trust 公共目录把 tap、单个公式和安装动作分开。私有命令验证选定来源，复制使用公共剪贴板探针。未给宿主新增 tap 授权。

upgrade.preview erlang.mac.upgrade.preview 公共 Homebrew 预览覆盖 stable、revision、链接冲突和 PATH 重采样。关闭预览不执行，退出后的刷新失败不得重新提交升级。

tasks.partial erlang.mac.tasks.partial 受控 MacPorts 首次执行失败后同一端口能重试，已完成的 Brew 命令不随之重做。公共控制器在退出后刷新失败时保留已完成步骤。

PARITY module.erlang ERL5 runtime_scan_review APPROVED 0d4e963eda9fc79493d86889fc25619571743a07cbda8833607ef5c90328fe12

## 条件组核对

按原版模块入口与实际能力排除下列条件组。项目中的配置、日志和打开文件仍按相应项目行为独立核验。

tool N/A Erlang 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A Erlang 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A Erlang 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A Erlang 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

static N/A Erlang 原版版本页没有 Static 本体归档来源，仅显示对应包管理器。

sql N/A Erlang 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A Erlang 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `ERL1`、`ERL2`、`ERL3`、`ERL4`、`ERL5`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

从 `Erlang/index.ts` 到 `interpreters/src/discovery.rs` 核对 `erl -version` 读取 ERTS 版本，保留 `/opt/local/lib`。原版工装只给两套测试输入，Native 还识别本机 16.4.0.6、15.2.5，按实际执行路径核对。补查双项目真实窗口日志，两个工作目录与运行时保持独立，重启和侧栏重开通过。版本管理仅含 Brew、Port，旧错误行、命令许可和既定 CodePlay 移除边界均保留。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 6 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`ERL1`、`ERL3`、`ERL4`、`ERL5`、`ERL2` 的登记实现涉及共享改动。Erlang 仍首开项目。复核 BEAM 报告的 ERTS 16.4.0.6 和 15.2.5，两处安装根未按 OTP 编号合并。原六列服务表、两个私有端口和 MCP 项目控制沿用既有断言。Homebrew 仍查 erlang 及编号公式，MacPorts 仍校验 OTP 路径，未启用额外 tap 查询。独立的 insetBrewLibrary 已隔离搜索页行距。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

已核对 verify-language-runtime 的 1200×800 英文浅色 Erlang 27.3.4 正式窗口。新截图与原语言验收目录的 Native 图中，服务和版本工具栏均为 58 pt，Homebrew 表头和数据行均为 59 与 55 pt。对应原版为 53 与 49.5 pt。保留既有语言差异，本轮未新增偏移。另核对 Erlang 隔离 PTY 的目录与已装刷新、取消、失败和重试通过。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

Erlang 的 erl 探测、MacPorts 附加搜索目录、包源和项目控制均未经过新增工具组。项目文档入口见 shared-files-1。

仅因共享文件探针回执变化而复核的记录为 `ERL1`、`ERL2`、`ERL3`、`ERL5`。原实现和双向观察均未变。

`ERL4` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`ERL1`、`ERL2`、`ERL3`、`ERL4`、`ERL5`。Erlang 项目沿用独立进程。六列安装表仍以 ERTS 识别版本，Brew 与 Port 的匹配规则和失败隔离保留。详见[公共改动增量后审](../governance-shared-post.md)。
