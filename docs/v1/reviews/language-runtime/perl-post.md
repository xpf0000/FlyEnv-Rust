# Perl 独立后审

审查人 review_runtimes，macOS arm64。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加前审中列明的原有工作区内容。

## 审查依据和边界

按[独立前审](perl-pre.md)、[原版入口与历史](runtimes-original.md)和[差异处置](runtimes-scope.md)核对。逐项复核起点摘要、工作区变更、实现、[正反向摘录](../../evidence/macos/language-runtime/perl/parity.md)和[实窗与回执](../../evidence/macos/language-runtime/perl/checks.md)。签章仅涵盖列出的断言、来源与平台，Windows、Linux 未在这里作实机结论。

从原版 src/render/components/Perl/Index.vue 和 src/fork/module/Perl/index.ts，反查 src/modules/Perl/Module.tsx、App 组合入口、共享模块及 Rust 提供方。文中 L 为 src/components/LanguageProjects，C 为 crates/core/src/language_projects，I 为 crates/modules/interpreters/src。本次核对的专属窗口脚本包括 verify-ruby-perl.py 与 verify-erlang-catalog.py。日志名对应本轮隔离运行记录。

原版渲染与 Native 同状态对照含 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色空项目页，另核 1200pt 的服务首开、设置环境后及版本页。Native 有额外的宿主栏、浮动控件及字重差异，最窄表头的省略位置略异。Native 多两条 MacPorts 和一条系统 perl，五行中 2.10.0 勾选，未拿系统 5.34.1 替代用户路径。来源图为 Homebrew 默认 perl 5.42.0，另有 MacPorts 与发布入口。仅把同一受控记录逐列比较。

独立核验 test13/cache、api、libs、wire、groups、tray 和 pty。缓存记录为可计数的受控命令。托盘与启动组使用同一监听脚本区分模块身份，真实运行时版本另见项目脚本。系统凭据没有作为复现材料，sudo 以交互入口、终端请求、非交互拒绝和受管 PID 边界为准。管理器写操作以隔离命令和共享 PTY 核验，宿主软件未据此认定有变更。

## 前审处置与后审结论

### PERL1 Perl 入口、菜单和普通项目

Perl/Module.tsx 挂接普通项目菜单，未继承 RubyMine。verify-ruby-perl 在两个独立服务目录启动 5.38.4 与 5.34.3，启动、日志、单项重启与退出后清理均有记录。组控按 ID 与路径，版本行不接受项目动作。

core.entry perl.mac.core.entry 首个导航动作进入 Perl Projects。专属脚本先等项目添加按钮或已登记行，再切换页签，区别于整窗脚本为截图显式定位项目页。

core.scope perl.mac.core.scope Module.ts 与 src/modules/Perl/Module.tsx 的语言入口、项目组与包源一致。版本行样本来自受控脚本，真实执行另据 Perl 5.38.4 和 5.34.3。

ui.frame perl.mac.ui.frame 三组项目整窗均保留搜索、添加和空表。800pt 侧栏固定 45pt，1200、1480pt 折回后仍可访问表头。窄列有省略，未把宿主窗口控件算作模块入口。

EFFECT icon perl.mac.ui.frame 复算 1200pt 选中侧栏行中实际前景，按 2× 密度换算。29pt 设计框内双方文字前景 23×9pt。Perl 四个字符均可见。

ui.extras perl.mac.ui.extras Perl Projects 之后是 Service、Version，来源按 Homebrew、MacPorts 出现。逐项排除了未声明的来源和多余的项目页签。

service.direct perl.mac.service.direct verify-ruby-perl.py 的 Perl 段在两个端口读出 5.38.4 和 5.34.3。重启一项时另一项保持原 PID。

service.transition perl.mac.service.transition 同项重复派发和晚到状态由 ProjectRuns 与公共回归覆盖。Perl 的具名组检查先启动后停止，失效 ID、移动目录及取消服务标记均不能代启。

service.consumers perl.mac.service.consumers test13/tray 和 groups 从隐藏窗口托盘及具名组启动 perl。同一受控监听器按目录、模块标记、端口和 PID 核实分派，停止后确认回收。

project.runtime perl.mac.project.runtime 两条路径分开保存环境文件和端口，项目日志回读到自己的启动标记，没有回落到系统 perl。

tasks.owner perl.mac.tasks.owner 切页后任务仍归原项目或包管理器。独立项目与资源复用分别核对，原请求退出后旧代不能写回新状态。

terminal.session perl.mac.terminal.session TerminalProviders 的同号句柄分别绑定 alpha、beta，隐藏的 alpha 退出 17 后仍可恢复状态。同键隔离由 test13/pty 的真实 PTY 分开核对，不推断系统提权已执行。

wire.contract perl.mac.wire.contract 核对 perl 注册、公开请求和项目扩展。test13/wire 的 102 个类型与 652 个方法是全表总数，错误枚举和偏移被拒绝。旧客户端与失效代次另据公共层断言。

PARITY module.perl PERL1 runtime_scan_review APPROVED 3321691645acbba969793c79ec64b329d1173e8ddcc0c6da135fdf920536e8c3

### PERL2 Perl 发现、探测和缓存及服务表

I/discovery.rs 和 discover_with_port_binaries 检查 /opt/local/bin/perl5 系列，--version 取 v 后数字。test12/modules-real-2 实际列出 perl5.34 与 perl5.38，系统 /usr/bin/perl 另算。受控错误与同一路径替换复测仍只使相应安装失效。

core.failure perl.mac.core.failure 移走第一条受控 perl 后仍从旧行请求环境操作，实际无新链接。恢复该文件再刷新，同一动作才成功。

ui.controls perl.mac.ui.controls 两个受控行的版本均禁用点击。悬停见 PATH、别名，未见另一个打开命令。目录按钮与三点菜单仍归本行，无服务启停列。

interaction.nested perl.mac.interaction.nested 在备注输入 do not persist 后按 Esc，文本消失且偏好文件未改。再进路径对话框关闭返回，同一版本仍可操作。

messages.error perl.mac.messages.error 失联时英文与中文各自匹配提示标签。notice-error 一条，旧 message-error 为零，顶部距 16pt，水平中心差小于 1.5pt。

messages.lifetime perl.mac.messages.lifetime 1200pt 英文手动关闭、1480pt 中文自动关闭后又观察 450ms，均未重弹。恢复文件再刷新后允许重试。

installations.first perl.mac.installations.first 1200pt 未预选也未点行，首次自动选择已有合格程序。800pt 保留有效旧选项，1480pt 旧路径失效时不覆盖旧偏好。first 图没有新设蓝勾。

installations.coexist perl.mac.installations.coexist 2.10.0、2.9.1 是两个受控版本。按 --version 返回的 v 后数字，另查 /opt/local/bin/perl5*，同目录两个版本分别列出。真程序另据 Perl 5.38.4 和 5.34.3。

installations.path perl.mac.installations.path 操作失效后检查隔离根 command-env/env/perl 仍不存在，恢复并重扫才建链接。系统 PATH 与应用写入的状态分开核实。

installations.rows perl.mac.installations.rows Version、Path、Remark、Env、Alias、Action 六列与表头对应。Native 多两条 MacPorts 和一条系统 perl，五行中 2.10.0 勾选，未拿系统 5.34.1 替代用户路径。

cache.restart perl.mac.cache.restart test13/cache.log 的 perl 在三个独立进程各枚举两条受控记录，冷、暖、替换后累计调用依次为 [1,1]、[1,1]、[2,1]。

PARITY module.perl PERL2 runtime_scan_review APPROVED b8b46f075b676e9912b462fe627d1a99730905270e1a3213d8e69e0f0aa2dcae

### PERL3 Perl 包管理菜单、装态和执行动作

I/lib.rs 把 Perl 的 MacPorts 装态改回逐名检查 /opt/local/bin/<name>。名称、lang 和长描述同时过滤。runtime_port_sources 的路径装态断言与 test13/catalog2-perl 实窗分开复核，命令没有 port installed 或 brew search。verify-erlang-catalog.py 仅向私有路径提交 clean 与卸载，取消不建终端，失败码 23 后重试。实机 perl5.38 仅作为存在标记，前后设备号、inode、模式、mtime_ns 和内容摘要一致。发布链接为 StrawberryPerl/Perl-Dist-Strawberry。

versions.catalog perl.mac.versions.catalog 直接请求 info perl。Port 名可含数字、点，逐名检查 /opt/local/bin 下的执行入口。同状态来源图显示 Homebrew 默认 perl 5.42.0，另有 MacPorts 与发布入口。

versions.change perl.mac.versions.change test13/catalog2-perl 在私有 Cellar 增删 5.42.0，取消卸载不执行，确认后服务恢复原三行。Port 清理失败时只记 clean，重试才执行 perl5.38 的卸载夹具。

packages.partial perl.mac.packages.partial PackageCatalog 已校验未知装态无安装动作。Rust 的 partial_success_and_missing_names_do_not_discard_verified_rows 保留成功条目，错误行不冒充空列表。

packages.trust perl.mac.packages.trust 公共目录把 tap、单个公式和安装动作分开。私有命令验证选定来源，复制使用公共剪贴板探针。未给宿主新增 tap 授权。

upgrade.preview perl.mac.upgrade.preview 公共 Homebrew 预览覆盖 stable、revision、链接冲突和 PATH 重采样。关闭预览不执行，退出后的刷新失败不得重新提交升级。

tasks.partial perl.mac.tasks.partial Perl 逐名取启动程序的存在性，读取某一库的状态不要求先刷新底层所有已安装端口。公共控制器在退出后刷新失败时保留已完成步骤。

PARITY module.perl PERL3 runtime_scan_review APPROVED ac17378b853a2d3181e18dc09bae3eda1edaedcd12832a9cc1253448db697e5d

### PERL4 Perl 工具、启动组和模块消费者

GOAL.md 第 11 行撤去 CodePlay。原 perl 的文件执行与引号规则仍为盘点事实，不另注册执行工具。test13/runtimes-mcp 逐个确认可查询 Perl、安装必须获准、批准的独立服务调用仍被拒绝。冷启和组控只针对有效项目。

PARITY module.perl PERL4 runtime_scan_review APPROVED 459065ffeda96a27e21f94daec9991987ef95234324159f0b59bbce4402f389c

## 条件组核对

按原版模块入口与实际能力排除下列条件组。项目中的配置、日志和打开文件仍按相应项目行为独立核验。

tool N/A Perl 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A Perl 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A Perl 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A Perl 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

static N/A Perl 原版版本页没有 Static 本体归档来源，仅显示对应包管理器。

sql N/A Perl 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A Perl 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `PERL1`、`PERL2`、`PERL3`、`PERL4`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

从 `Perl/index.ts` 到 `interpreters/src/discovery.rs` 核对 `perl --version` 的 v 版本及 `/opt/local/bin/perl5*` 额外入口。按路径区分应用目录的多份 Perl，系统附加行与工装输入分开，失败不能作为可执行选择。保留普通项目菜单与各自进程归属，Brew 和 Port 使用 Perl 自己的匹配条件。复查冷启动及 MCP 拒绝安装断言，既定 CodePlay 移除范围不变。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 6 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`PERL1`、`PERL2`、`PERL3`、`PERL4` 的登记实现涉及共享改动。Perl 按原项目身份进入，沿用 perl5 探测和版本备注。核对 PackageCatalog 直接查 perl 及 MacPorts 逐项识别 perl5 路径的条件，未新增 tap、Static 或独立服务。双项目、私有 PTY 与取消回读仍适用。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

Perl 项目继续按绑定的路径和运行时启动。版本来源、Homebrew 和 MacPorts 行及项目组控均不经文件工具。项目文件另见 shared-files-2。

仅因共享文件探针回执变化而复核的记录为 `PERL1`、`PERL3`、`PERL4`。原实现和双向观察均未变。

`PERL2` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`PERL2`、`PERL3`、`PERL4`。Perl 保留 perl5 候选、直接查询公式、按端口判定和项目服务权限，未加入必选 tap 或独立守护服务。详见[公共改动增量后审](../governance-shared-post.md)。
