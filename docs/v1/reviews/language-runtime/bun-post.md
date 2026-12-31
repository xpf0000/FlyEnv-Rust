# Bun 独立后审

审查人 review_runtimes，macOS arm64。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加前审中列明的原有工作区内容。

## 审查依据和边界

按[独立前审](bun-pre.md)、[原版入口与历史](runtimes-original.md)和[差异处置](runtimes-scope.md)核对。逐项复核起点摘要、工作区变更、实现、[正反向摘录](../../evidence/macos/language-runtime/bun/parity.md)和[实窗与回执](../../evidence/macos/language-runtime/bun/checks.md)。签章仅涵盖列出的断言、来源与平台，Windows、Linux 未在这里作实机结论。

从原版 src/render/components/Bun/Index.vue 和 src/fork/module/Bun/index.ts，反查 src/modules/Bun/Module.tsx、App 组合入口、共享模块及 Rust 提供方。文中 L 为 src/components/LanguageProjects，C 为 crates/core/src/language_projects，J 为 crates/modules/js-runtime/src。本次核对的专属窗口脚本包括 verify-bun-deno.py。日志名对应本轮隔离运行记录。

原版渲染与 Native 同状态对照含 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色空项目页，另核 1200pt 的服务首开、设置环境后及版本页。Native 有额外的宿主栏、浮动控件及字重差异，最窄表头的省略位置略异。两端两条受控行，均在 2.10.0 显示环境勾。来源图为 1.2.2、1.2.1，均有发布图标和安装动作。仅把同一受控记录逐列比较。

独立核验 test13/cache、api、libs、wire、groups、tray 和 pty。缓存记录为可计数的受控命令。托盘与启动组使用同一监听脚本区分模块身份，真实运行时版本另见项目脚本。系统凭据没有作为复现材料，sudo 以交互入口、终端请求、非交互拒绝和受管 PID 边界为准。Static 的零帧与部分填充来自公共组件受控输入，归档命中不计全量冷下载。

## 前审处置与后审结论

### BD1 Bun 三页入口、菜单和组控

从 Bun 的 Index.vue、aside.vue 到 Module.tsx 与 languageProjectModule，标题、项目首选、组开关和通用行菜单保留。普通版本表只有运行时操作。服务行和空表没有独立启停、跳转安装或写选择的动作，项目侧栏只取有效服务型登记。

core.entry bun.mac.core.entry 首个导航动作进入 Bun Projects。专属脚本先等项目添加按钮或已登记行，再切换页签，区别于整窗脚本为截图显式定位项目页。

core.scope bun.mac.core.scope Module.ts 与 src/modules/Bun/Module.tsx 的语言入口、项目组与包源一致。版本行样本来自受控脚本，真实执行另据 Bun 1.3.14 和 1.2.23。

ui.frame bun.mac.ui.frame 三组项目整窗均保留搜索、添加和空表。800pt 侧栏固定 45pt，1200、1480pt 折回后仍可访问表头。窄列有省略，未把宿主窗口控件算作模块入口。

EFFECT icon bun.mac.ui.frame 复算 1200pt 选中侧栏行中实际前景，按 2× 密度换算。设计框 25pt，原版前景 22×20pt，Native 23×20pt。头像两侧均完整。

ui.extras bun.mac.ui.extras Bun Projects 之后是 Service、Version，来源按 Static 出现。逐项排除了未声明的来源和多余的项目页签。

wire.contract bun.mac.wire.contract 核对 bun 注册、公开请求和项目扩展。test13/wire 的 102 个类型与 652 个方法是全表总数，错误枚举和偏移被拒绝。旧客户端与失效代次另据公共层断言。

PARITY module.bun BD1 runtime_scan_review APPROVED 30c2d6a0227ac770322d2cd825519b8dcd89f3959bcfffb25a5b42a660c9dbad

### BD2 Bun 发现、探测和缓存及服务表

J/discovery.rs 保留 --version 数字段解析，macOS 使用受限探测环境。同版本两路径不合并，坏程序进 issue，不能被选取。projects.rs 的 both_caches_keep_duplicates_retry_failures_and_invalidate_replaced_bins 对同根新进程、坏行和替换文件有反例。with_owner 在扫描锁内再查目标，冷启并发双绑定由 interpreter_projects.rs 覆盖。

core.failure bun.mac.core.failure 移走第一条受控 bun 后仍从旧行请求环境操作，实际无新链接。恢复该文件再刷新，同一动作才成功。

ui.controls bun.mac.ui.controls 两个受控行的版本均禁用点击。悬停见 PATH、别名，未见另一个打开命令。目录按钮与三点菜单仍归本行，无服务启停列。

interaction.nested bun.mac.interaction.nested 在备注输入 do not persist 后按 Esc，文本消失且偏好文件未改。再进路径对话框关闭返回，同一版本仍可操作。

messages.error bun.mac.messages.error 失联时英文与中文各自匹配提示标签。notice-error 一条，旧 message-error 为零，顶部距 16pt，水平中心差小于 1.5pt。

messages.lifetime bun.mac.messages.lifetime 1200pt 英文手动关闭、1480pt 中文自动关闭后又观察 450ms，均未重弹。恢复文件再刷新后允许重试。

installations.first bun.mac.installations.first 1200pt 未预选也未点行，首次自动选择已有合格程序。800pt 保留有效旧选项，1480pt 旧路径失效时不覆盖旧偏好。first 图没有新设蓝勾。

installations.coexist bun.mac.installations.coexist 2.10.0、2.9.1 是两个受控版本。Bun 与 Deno 的 macOS 探测清除继承环境，保留版本参数。故意输出 invalid 的 bun 只进入 issue。真程序另据 Bun 1.3.14 和 1.2.23。

installations.path bun.mac.installations.path 操作失效后检查隔离根 command-env/env/bun 仍不存在，恢复并重扫才建链接。系统 PATH 与应用写入的状态分开核实。

installations.rows bun.mac.installations.rows Version、Path、Remark、Env、Alias、Action 六列与表头对应。两端两条受控行，均在 2.10.0 显示环境勾。

cache.restart bun.mac.cache.restart test13/cache.log 的 bun 在三个独立进程各枚举两条受控记录，冷、暖、替换后累计调用依次为 [1,1]、[1,1]、[2,1]。

PARITY module.bun BD2 runtime_scan_review APPROVED 50e387789e737775b2c9ae18ca2dda6e687584ef22b0ffdd0ab2854bd78ac2ee

### BD3 Bun 版本来源、下载和受管清理

原版 6431b2da 的补全失败非致命。J/releases.rs、static_packages.rs 与公共下载器保留 OneEnv 的 app/os/arch、macOS 资产及缓存目录校验。压缩包进入私有树，运行 bun completions 的工作目录在可执行文件旁，HOME 和配置目录隔离，生成的 bunx 仅能是指向该副本的受管链接。test12/modules-js-2 的外网取消与缓存安装分开核，坏缓存不发布。test13/local 的 only_bun_prepares_completions 和 only_the_receipted_relative_link_can_leave_with_bun 补足非零退出、链接替换和删除边界。

补核 crates/modules/js-runtime/tests/static_packages.rs 与 test15/js-xattr.log。Bun 1.3.14 由指定 ZIP 的临时缓存副本安装，仅该副本预置 com.apple.quarantine。重开后扫描命中指定版本和目录，缓存仍有该属性，发布的 bun 未继承。另核 bunx 指向 bun 并可离线执行本地命令。过期删除凭据和附加用户文件均阻止清理，确认移除后 ZIP 仍在。

versions.catalog bun.mac.versions.catalog oven-sh/bun 的资产与 release 标记分开验证。只显示 Static，未发 Brew、Port 查询。同状态来源图显示 1.2.2、1.2.1，均有发布图标和安装动作。

versions.change bun.mac.versions.change 1.3.14 缓存安装可执行，正常窗口二次确认后目录消失，原二进制和归档仍在。bunx 被替换时拒绝删除。

static.initial bun.mac.static.initial 同一 Static 进度组件在总量未知时，零字节和已收到 1 KiB 两帧均为 0/179pt，未显示完成。

static.partial bun.mac.static.partial test13/progress.log 可控输入在 25% 时量得 44.5/179pt，100% 为 179/179pt。另核分段下载的业务比例，不把截图当实时网速。

static.cancel bun.mac.static.cancel 共享 managed_zip 的坏缓存仅重取一次，取消不发布。实机 .NET 重挂解压、Zig 取消保留归档分别验证。Bun 本身的安装范围见 versions.change。

tasks.partial bun.mac.tasks.partial 补全只作用于已取到的 Bun，非零退出不撤销可用安装。错误收据拒绝删除，不重放补全。公共控制器在退出后刷新失败时保留已完成步骤。

PARITY module.bun BD3 runtime_scan_review APPROVED b8e7aa843ad90d2e0adc1571bd8646f6b38426a7ab8c991fbe150f1909b39de1

### BD4 Bun 普通项目、启动、终端和环境

J/lib.rs、L/Module.tsx 和 C/run 将显式交互来源、项目 ID、路径与版本绑定到同一请求。verify-bun-deno 的双端点、独立 PID、重开和编辑过的 .flyenv 与 test12/js-real 的真实副本用例相符。备注快编不替换监听者，完整编辑需先核验原实例。保留非交互组不得请求终端、取消不能借外部 PID 接管的边界。

service.direct bun.mac.service.direct verify-bun-deno.py 运行两份 Bun，两个端口回报 1.3.14 和 1.2.23，单独重启只更换目标 PID。

service.transition bun.mac.service.transition 同项重复派发和晚到状态由 ProjectRuns 与公共回归覆盖。Bun 的具名组检查先启动后停止，失效 ID、移动目录及取消服务标记均不能代启。

service.consumers bun.mac.service.consumers test13/tray 和 groups 从隐藏窗口托盘及具名组启动 bun。同一受控监听器按目录、模块标记、端口和 PID 核实分派，停止后确认回收。

project.runtime bun.mac.project.runtime 记录的 bin 和项目目录进入 .flyenv，换回 1.3.14 后保留用户写入的 # edited 行。

tasks.owner bun.mac.tasks.owner 切页后任务仍归原项目或包管理器。独立项目与资源复用分别核对，原请求退出后旧代不能写回新状态。

terminal.session bun.mac.terminal.session TerminalProviders 的同号句柄分别绑定 alpha、beta，隐藏的 alpha 退出 17 后仍可恢复状态。同键隔离由 test13/pty 的真实 PTY 分开核对，不推断系统提权已执行。

PARITY module.bun BD4 runtime_scan_review APPROVED fc412e7e7ab443c2b7cc033183dcb896c258c6c0ffde503b90d1172f1e8f7969

### BD5 Bun 工具、启动组和模块消费者

原 JS/TS 的 Node 优先、缺 Node 再经 bun run 的消费端按 GOAL.md 第 11 行的用户决定从 V1 移出。保留历史盘点，未向项目新增代码执行器。test13/runtimes-mcp 由真实客户端列 Bun、取消安装、批准尝试启动后收到非生命周期错误，状态仍为未运行。托盘与组控选择项目身份，冷启动无需先访问服务页。

PARITY module.bun BD5 runtime_scan_review APPROVED a077eee55b1826941d963582f3aaa1b83f934f3e4623c929adea14eaa295fa4e

## 条件组核对

按原版模块入口与实际能力排除下列条件组。项目中的配置、日志和打开文件仍按相应项目行为独立核验。

tool N/A Bun 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A Bun 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A Bun 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A Bun 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

packages N/A Bun 原入口未提供 Homebrew 或 MacPorts 软件包目录，使用专属静态来源。

upgrade N/A Bun 无 Homebrew 升级预览入口，不使用通用配方 revision 及链接冲突操作。

sql N/A Bun 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A Bun 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `BD1`、`BD2`、`BD3`、`BD4`、`BD5`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

对照 `Bun/index.ts` 的 `bun --version` 和 `js-runtime/src/discovery.rs`，临时 `app/bun/<版本>/bun` 无需 PATH 或自定义目录。真实路径相同的别名合并，同版本不同文件保留。三行窗口另核 1.3.14 同时命中旧环境和 PATH 为蓝勾，1.1.45 仅 PATH 为橙勾，1.2.23 的首选和备注独立恢复。旧链接不取得受管删除权。项目及终端仍绑定对应 bun。私有 ZIP、补全和 bunx 链接校验只用于 Bun，既定 CodePlay 移除范围不变。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 6 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`BD1`、`BD2`、`BD3`、`BD5` 的登记实现涉及共享改动。Bun 仍首开项目。对照服务表两行截图、InstalledRows、InstalledAlias 与 StaticVersions，按版本记备注、失联首选回退、私有 zip 校验和 bunx 链接条件未变。Bun 仍为单任务，无额外包源查询。核对 MCP 精确安装用例，安装后不自动启动。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

`BD4` 仅因公共探针回执变化而重算摘要。Bun 的项目绑定、重开和单独停服仍取决于各自的项目 ID 和已选 bin。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

Bun 项目仍使用已绑定运行时。工具组不涉及 zip 发布、卸载、项目命令、侧栏及启动组。回读项目文件的增量见 shared-files-1。

仅因共享文件探针回执变化而复核的记录为 `BD1`、`BD3`、`BD4`、`BD5`。原实现和双向观察均未变。

`BD2` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`BD1`、`BD2`、`BD3`、`BD5`。项目首开与 MCP 授权沿用原配置。私有 ZIP、补全和 bunx 检查仍只由 Bun 发起，错误行不提供受管环境写入。详见[公共改动增量后审](../governance-shared-post.md)。
