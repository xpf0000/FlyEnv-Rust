# Ruby 独立后审

审查人 review_runtimes，macOS arm64。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加前审中列明的原有工作区内容。

## 审查依据和边界

按[独立前审](ruby-pre.md)、[原版入口与历史](runtimes-original.md)和[差异处置](runtimes-scope.md)核对。逐项复核起点摘要、工作区变更、实现、[正反向摘录](../../evidence/macos/language-runtime/ruby/parity.md)和[实窗与回执](../../evidence/macos/language-runtime/ruby/checks.md)。签章仅涵盖列出的断言、来源与平台，Windows、Linux 未在这里作实机结论。

从原版 src/render/components/Ruby/Index.vue 和 src/fork/module/Ruby/index.ts，反查 src/modules/Ruby/Module.tsx、App 组合入口、共享模块及 Rust 提供方。文中 L 为 src/components/LanguageProjects，C 为 crates/core/src/language_projects，I 为 crates/modules/interpreters/src。本次核对的专属窗口脚本包括 verify-ruby-perl.py、verify-erlang-catalog.py 与独立别名检查。日志名对应本轮隔离运行记录。

原版渲染与 Native 同状态对照含 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色空项目页，另核 1200pt 的服务首开、设置环境后及版本页。Native 有额外的宿主栏、浮动控件及字重差异，最窄表头的省略位置略异。受控版本前后分别另有 /opt/local 的 3.3.5 与 /usr 的 2.6.10。2.10.0 的蓝色勾与系统 PATH 标记分开。来源图为 Homebrew 默认 ruby 3.4.5，MacPorts 后有发布入口。仅把同一受控记录逐列比较。

独立核验 test13/cache、api、libs、wire、groups、tray 和 pty。缓存记录为可计数的受控命令。托盘与启动组使用同一监听脚本区分模块身份，真实运行时版本另见项目脚本。系统凭据没有作为复现材料，sudo 以交互入口、终端请求、非交互拒绝和受管 PID 边界为准。管理器写操作以隔离命令和共享 PTY 核验，宿主软件未据此认定有变更。

## 前审处置与后审结论

### R1 Ruby 入口、独有菜单和普通项目

Ruby/Module.tsx 与 I/lib.rs 保留 Sublime 后的 RubyMine。verify-ruby-perl 的 Ruby 部分有双版本项目、独立重启、日志、退出清理和重开。普通项目允许受管 PID 与显式 sudo，后台不能主动申请系统终端，版本表不提供第二套进程控制。

core.entry ruby.mac.core.entry 首个导航动作进入 Ruby Projects。专属脚本先等项目添加按钮或已登记行，再切换页签，区别于整窗脚本为截图显式定位项目页。

core.scope ruby.mac.core.scope Module.ts 与 src/modules/Ruby/Module.tsx 的语言入口、项目组与包源一致。版本行样本来自受控脚本，真实执行另据 Ruby 3.3.5 和 2.6.10。

ui.frame ruby.mac.ui.frame 三组项目整窗均保留搜索、添加和空表。800pt 侧栏固定 45pt，1200、1480pt 折回后仍可访问表头。窄列有省略，未把宿主窗口控件算作模块入口。

EFFECT icon ruby.mac.ui.frame 复算 1200pt 选中侧栏行中实际前景，按 2× 密度换算。17pt 图标框，原版前景 16×15pt，Native 16×15.5pt，底边半点差距未遮住宝石。

ui.extras ruby.mac.ui.extras Ruby Projects 之后是 Service、Version，来源按 Homebrew、MacPorts 出现。逐项排除了未声明的来源和多余的项目页签。

service.direct ruby.mac.service.direct verify-ruby-perl.py 的 Ruby 段实跑 3.3.5 与 2.6.10。首条重启获得新 PID，另一端口返回原对象。

service.transition ruby.mac.service.transition 同项重复派发和晚到状态由 ProjectRuns 与公共回归覆盖。Ruby 的具名组检查先启动后停止，失效 ID、移动目录及取消服务标记均不能代启。

service.consumers ruby.mac.service.consumers test13/tray 和 groups 从隐藏窗口托盘及具名组启动 ruby。同一受控监听器按目录、模块标记、端口和 PID 核实分派，停止后确认回收。

project.runtime ruby.mac.project.runtime 项目环境文件、端口、解释器和实际日志分别核对，ruby33 另在 Bash 和 Zsh 中核对原样传参。

tasks.owner ruby.mac.tasks.owner 切页后任务仍归原项目或包管理器。独立项目与资源复用分别核对，原请求退出后旧代不能写回新状态。

terminal.session ruby.mac.terminal.session TerminalProviders 的同号句柄分别绑定 alpha、beta，隐藏的 alpha 退出 17 后仍可恢复状态。同键隔离由 test13/pty 的真实 PTY 分开核对，不推断系统提权已执行。

wire.contract ruby.mac.wire.contract 核对 ruby 注册、公开请求和项目扩展。test13/wire 的 102 个类型与 652 个方法是全表总数，错误枚举和偏移被拒绝。旧客户端与失效代次另据公共层断言。

PARITY module.ruby R1 runtime_scan_review APPROVED 6a79ff48184644ca0c1097dce52c95d6ad4b7eb91e62040c878c72cf45d43233

### R2 Ruby 发现、探测和缓存及服务表

I/discovery.rs 另扫 /opt/local/lib，按 ruby -v 的数字点截断 p 补丁尾。test12/modules-real-2 区分 3.3.5 与系统 2.6.10。test11/alias-new 实窗涵盖坏别名、恢复、重命名和取消后删除，Bash、Zsh 读取受管入口及参数。缓存复测只重跑已替换文件。

core.failure ruby.mac.core.failure 移走第一条受控 ruby 后仍从旧行请求环境操作，实际无新链接。恢复该文件再刷新，同一动作才成功。

ui.controls ruby.mac.ui.controls 两个受控行的版本均禁用点击。悬停见 PATH、别名，未见另一个打开命令。目录按钮与三点菜单仍归本行，无服务启停列。

interaction.nested ruby.mac.interaction.nested 在备注输入 do not persist 后按 Esc，文本消失且偏好文件未改。再进路径对话框关闭返回，同一版本仍可操作。

messages.error ruby.mac.messages.error 失联时英文与中文各自匹配提示标签。notice-error 一条，旧 message-error 为零，顶部距 16pt，水平中心差小于 1.5pt。

messages.lifetime ruby.mac.messages.lifetime 1200pt 英文手动关闭、1480pt 中文自动关闭后又观察 450ms，均未重弹。恢复文件再刷新后允许重试。

installations.first ruby.mac.installations.first 1200pt 未预选也未点行，首次自动选择已有合格程序。800pt 保留有效旧选项，1480pt 旧路径失效时不覆盖旧偏好。first 图没有新设蓝勾。

installations.coexist ruby.mac.installations.coexist 2.10.0、2.9.1 是两个受控版本。ruby -v 仅取数字段，p 后缀不进版本。系统与 Port 路径在同次枚举中分开。真程序另据 Ruby 3.3.5 和 2.6.10。

installations.path ruby.mac.installations.path 操作失效后检查隔离根 command-env/env/ruby 仍不存在，恢复并重扫才建链接。系统 PATH 与应用写入的状态分开核实。

installations.rows ruby.mac.installations.rows Version、Path、Remark、Env、Alias、Action 六列与表头对应。受控版本前后分别另有 /opt/local 的 3.3.5 与 /usr 的 2.6.10。2.10.0 的蓝色勾与系统 PATH 标记分开。

cache.restart ruby.mac.cache.restart test13/cache.log 的 ruby 在三个独立进程各枚举两条受控记录，冷、暖、替换后累计调用依次为 [1,1]、[1,1]、[2,1]。

PARITY module.ruby R2 runtime_scan_review APPROVED d4cc62d8734dfb6c23b1f2da46a4a2f57b0037e838558af3a392e55ab66893b7

### R3 Ruby 包管理菜单、装态和执行动作

I/lib.rs 和 package_manager/catalog/port.rs 保留起点已有的按端口登记查装态。原版读取与 Ruby 无关的 /opt/local/lib/ruby/bin/erl，这里保留防止错误卸载的既有差异，不套用 Perl 的路径判断。runtime_port_sources 以相同条件给出两条可用项，一次 installed ruby32 ruby33 中仅 ruby33 活跃。另核 verify-erlang-catalog.py 中 ruby32 描述不匹配的场景，实窗只见 ruby33 活跃版本 3.3.5_0。私有命令要求非 root 和真实 PTY，重试实际记录 clean、clean、uninstall --follow-dependents，未改写宿主 Port 数据。

versions.catalog ruby.mac.versions.catalog 查询 ruby 与 ruby@数字点。Port 只收名称、类别和描述匹配者，ruby34 错类别被筛掉。同状态来源图显示 Homebrew 默认 ruby 3.4.5，MacPorts 后有发布入口。

versions.change ruby.mac.versions.change test13/catalog2-ruby 在私有 Cellar 装入 ruby@3.3，服务多一条 3.3.5，取消卸载时命令记录未变，确认后仅私有行消失。Port 先清理，返回 23 时无卸载，显式重试成功。

packages.partial ruby.mac.packages.partial PackageCatalog 已校验未知装态无安装动作。Rust 的 partial_success_and_missing_names_do_not_discard_verified_rows 保留成功条目，错误行不冒充空列表。

packages.trust ruby.mac.packages.trust 公共目录把 tap、单个公式和安装动作分开。私有命令验证选定来源，复制使用公共剪贴板探针。未给宿主新增 tap 授权。

upgrade.preview ruby.mac.upgrade.preview 公共 Homebrew 预览覆盖 stable、revision、链接冲突和 PATH 重采样。关闭预览不执行，退出后的刷新失败不得重新提交升级。

tasks.partial ruby.mac.tasks.partial 私有端口查询一次拿到两个可用名称的登记结果，未知行不能沿用另一个包的授权。公共控制器在退出后刷新失败时保留已完成步骤。

PARITY module.ruby R3 runtime_scan_review APPROVED 07e0f09398b684dafb0c2650c8a289433b448200c116dd034ef70135911f3212

### R4 Ruby 工具、启动组和模块消费者

原 CodePlay 的带空格 Ruby 源文件执行按 GOAL.md 第 11 行的用户决定撤出，保留项目目录与真实命令调用。test13/runtimes-mcp 查到 Ruby 版本，取消安装后不授予启动能力。拒绝作为服务启动和托盘按项目启动是两个入口。

PARITY module.ruby R4 runtime_scan_review APPROVED 1979e25502c68b60efdd4c57dee2f4e4f72aaeaf525d35cc4dff5cdc9be6eb6d

## 条件组核对

按原版模块入口与实际能力排除下列条件组。项目中的配置、日志和打开文件仍按相应项目行为独立核验。

tool N/A Ruby 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A Ruby 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A Ruby 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A Ruby 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

static N/A Ruby 原版版本页没有 Static 本体归档来源，仅显示对应包管理器。

sql N/A Ruby 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A Ruby 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `R1`、`R2`、`R3`、`R4`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

对照 `Ruby/index.ts` 与 `interpreters/src/discovery.rs`，保留 `/opt/local/lib`，`ruby -v` 取数字版本，排除 p 补丁标记。应用目录的两份 Ruby 与额外系统安装按实际路径核对。RubyMine 仍在 Sublime 后，Port 的 ruby32 与 ruby33 分开标记。核对双项目冷启、命令权限和既定 CodePlay 移除范围，旧环境命中不取得安装管理权限。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 6 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`R1`、`R2`、`R3`、`R4` 的登记实现涉及共享改动。RubyMine 仍在项目菜单内。InstalledAlias 的 Ruby 操作、失败草稿和取消均已核对。Homebrew 保留 ruby 和编号公式，MacPorts 分开识别 ruby32 与 ruby33。沿用隔离 Shell 与管理器回读，未新增 tap 或 MCP 独立服务。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

Ruby 的项目控制、RubyMine 菜单和版本来源没有改动。文件工具不合并不同发行版本的安装状态。项目文件另见 shared-files-2。

仅因共享文件探针回执变化而复核的记录为 `R1`、`R3`、`R4`。原实现和双向观察均未变。

`R2` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`R2`、`R3`、`R4`。版本解析和别名转发仍取实际 Ruby，Port 依各自安装身份判断，项目不成为独立守护进程。详见[公共改动增量后审](../governance-shared-post.md)。
