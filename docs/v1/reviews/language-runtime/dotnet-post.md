# .NET 独立后审

审查人 review_runtimes，macOS arm64。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加前审中列明的原有工作区内容。

## 审查依据和边界

按[独立前审](dotnet-pre.md)、[原版入口与历史](runtimes-original.md)和[差异处置](runtimes-scope.md)核对。逐项复核起点摘要、工作区变更、实现、[正反向摘录](../../evidence/macos/language-runtime/dotnet/parity.md)和[实窗与回执](../../evidence/macos/language-runtime/dotnet/checks.md)。签章仅涵盖列出的断言、来源与平台，Windows、Linux 未在这里作实机结论。

从原版 src/render/components/DotNet/Index.vue 和 src/fork/module/DotNet/index.ts，反查 src/modules/DotNet/Module.tsx、App 组合入口、共享模块及 Rust 提供方。文中 L 为 src/components/LanguageProjects，C 为 crates/core/src/language_projects，I 为 crates/modules/interpreters/src。本次核对的专属窗口脚本包括 verify-dotnet-projects.py、verify-dotnet-static.py。日志名对应本轮隔离运行记录。

原版渲染与 Native 同状态对照含 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色空项目页，另核 1200pt 的服务首开、设置环境后及版本页。Native 有额外的宿主栏、浮动控件及字重差异，最窄表头的省略位置略异。两端显示两条受控记录。无效的 12.0.101-preview 另在专属窗口核验，只有目录标记。来源图为 10.0.405、9.0.101，右侧没有发布页图标。仅把同一受控记录逐列比较。

独立核验 test13/cache、api、libs、wire、groups、tray 和 pty。缓存记录为可计数的受控命令。托盘与启动组使用同一监听脚本区分模块身份，真实运行时版本另见项目脚本。系统凭据没有作为复现材料，sudo 以交互入口、终端请求、非交互拒绝和受管 PID 边界为准。管理器写操作以隔离命令和共享 PTY 核验，宿主软件未据此认定有变更。Static 的零帧与部分填充来自公共组件受控输入，归档命中不计全量冷下载。

## 前审处置与后审结论

### DNT1 .NET 三页入口、菜单和组控

DotNet/Index.vue 的排序前额外 VSCode 由 DotNet/Module.tsx 的 editor 选项保留。verify-dotnet-projects 实窗核对两个 VSCode 位置及空态后进入服务页。版本页未增加发布链接、SDKMAN 或框架管理。

core.entry dotnet.mac.core.entry 首个导航动作进入 .NET Projects。专属脚本先等项目添加按钮或已登记行，再切换页签，区别于整窗脚本为截图显式定位项目页。

core.scope dotnet.mac.core.scope Module.ts 与 src/modules/DotNet/Module.tsx 的语言入口、项目组与包源一致。版本行样本来自受控脚本，真实执行另据 SDK 10.0.405 和 9.0.321。

ui.frame dotnet.mac.ui.frame 三组项目整窗均保留搜索、添加和空表。800pt 侧栏固定 45pt，1200、1480pt 折回后仍可访问表头。窄列有省略，未把宿主窗口控件算作模块入口。

EFFECT icon dotnet.mac.ui.frame 复算 1200pt 选中侧栏行中实际前景，按 2× 密度换算。图标框 28pt，双方文字前景 28×11pt，前导点与末尾 T 均在框内。

ui.extras dotnet.mac.ui.extras .NET Projects 之后是 Service、Version，来源按 Static、Homebrew、MacPorts 出现。逐项排除了未声明的来源和多余的项目页签。

wire.contract dotnet.mac.wire.contract 核对 dotnet 注册、公开请求和项目扩展。test13/wire 的 102 个类型与 652 个方法是全表总数，错误枚举和偏移被拒绝。旧客户端与失效代次另据公共层断言。

PARITY module.dotnet DNT1 runtime_scan_review APPROVED 759438e23f7f54632cae79ffefd33d0961a0cc9a59d93bc0a0c13c57e8845221

### DNT2 .NET 发现、探测和缓存及服务表

原 daa49327 及 885e2c2b 删除前的 dotnet-runtime-version-detection-test 与 test13/local 的 runtime_only_regression_and_sdk_selection、runtime_only_probes_nonzero_info_and_retries_unrecognized_output 交叉核对。先 --version，再在安装目录带英文区域读取 --info，解析 Host 邻接 Version 或单行值，不能从 Usage 和 SDK 枚举猜测。DotNet/Module.tsx 的 issueVersion 仅为错误行提供目录提示，实窗失败样本 12.0.101-preview 无成功选择和 PATH 资格，符合执行身份保护。

core.failure dotnet.mac.core.failure 移走第一条受控 dotnet 后仍从旧行请求环境操作，实际无新链接。恢复该文件再刷新，同一动作才成功。

ui.controls dotnet.mac.ui.controls 两个受控行的版本均禁用点击。悬停见 PATH、别名，未见另一个打开命令。目录按钮与三点菜单仍归本行，无服务启停列。

interaction.nested dotnet.mac.interaction.nested 在备注输入 do not persist 后按 Esc，文本消失且偏好文件未改。再进路径对话框关闭返回，同一版本仍可操作。

messages.error dotnet.mac.messages.error 失联时英文与中文各自匹配提示标签。notice-error 一条，旧 message-error 为零，顶部距 16pt，水平中心差小于 1.5pt。

messages.lifetime dotnet.mac.messages.lifetime 1200pt 英文手动关闭、1480pt 中文自动关闭后又观察 450ms，均未重弹。恢复文件再刷新后允许重试。

installations.first dotnet.mac.installations.first 1200pt 未预选也未点行，首次自动选择已有合格程序。800pt 保留有效旧选项，1480pt 旧路径失效时不覆盖旧偏好。first 图没有新设蓝勾。

installations.coexist dotnet.mac.installations.coexist 2.10.0、2.9.1 是两个受控版本。保留 Host 版号回退，与 SDK 列表和纯目录提示分开。受控失败行不能写 PATH 或用作启动授权。真程序另据 SDK 10.0.405 和 9.0.321。

installations.path dotnet.mac.installations.path 操作失效后检查隔离根 command-env/env/dotnet 仍不存在，恢复并重扫才建链接。系统 PATH 与应用写入的状态分开核实。

installations.rows dotnet.mac.installations.rows Version、Path、Remark、Env、Alias、Action 六列与表头对应。两端显示两条受控记录。无效的 12.0.101-preview 另在专属窗口核验，只有目录标记。

cache.restart dotnet.mac.cache.restart test13/cache.log 的 dotnet 在三个独立进程各枚举两条受控记录，冷、暖、替换后累计调用依次为 [1,1]、[1,1]、[2,1]。

PARITY module.dotnet DNT2 runtime_scan_review APPROVED 756d24985a425eb1db3882ad5ac476e19928ca36dd6d0303f1930ae389200dc1

### DNT3 .NET 普通项目、启动、终端和环境

verify-dotnet-projects 的真实进程分别返回两个 SDK 和工作目录。重启第一项时第二项监听 PID 保持。另查 alias 和受管 shell 段，没有额外注入 DOTNET_ROOT。授权、外来 PID 与普通项目完整编辑重启沿用公共 ProjectRuntime 边界。

service.direct dotnet.mac.service.direct verify-dotnet-projects.py 的 api 和 worker 回报 10.0.405 与 9.0.321，首项重启时次项 PID 不变。

service.transition dotnet.mac.service.transition 同项重复派发和晚到状态由 ProjectRuns 与公共回归覆盖。.NET 的具名组检查先启动后停止，失效 ID、移动目录及取消服务标记均不能代启。

service.consumers dotnet.mac.service.consumers test13/tray 和 groups 从隐藏窗口托盘及具名组启动 dotnet。同一受控监听器按目录、模块标记、端口和 PID 核实分派，停止后确认回收。

project.runtime dotnet.mac.project.runtime 项目端点给出实际版本及 cwd，隔离命令链接及 dotnettest 别名可运行，受管启动文件未写入 DOTNET_ROOT。

tasks.owner dotnet.mac.tasks.owner 切页后任务仍归原项目或包管理器。独立项目与资源复用分别核对，原请求退出后旧代不能写回新状态。

terminal.session dotnet.mac.terminal.session TerminalProviders 的同号句柄分别绑定 alpha、beta，隐藏的 alpha 退出 17 后仍可恢复状态。同键隔离由 test13/pty 的真实 PTY 分开核对，不推断系统提权已执行。

PARITY module.dotnet DNT3 runtime_scan_review APPROVED 021f9abc50057b0cd61fc8b8cbebeb3bcb8cbc7b420372fd353a6a4621bd21a8

### DNT4 .NET 版本来源、下载和受管清理

I/dotnet_release.rs 走官方 releases-index 和 builds SDK 资产，跳过空 latest-sdk，按数值段排序。test13/libs 的 preserves_channel_order_and_duplicate_sdk_versions 和正常窗口均保留两个频道同指 1.1.14。test12/modules-real-2 的官方 SDK 运行中拒绝移除，test13/cache-window2 复测缓存安装后离线删除。架构、下载与保留的受管校验分别看待，完成态 0 bytes 不能推断冷网传输。

补核 tests/ui/verify-dotnet-static.py 的 --verified-cache 路径与 test13/cache-attributes.log。实窗安装 10.0.405 的 macOS arm64 SDK，仅给私有缓存副本预置 com.apple.quarantine。安装后缓存仍有该属性，可执行文件未继承。副本内容的 SHA-256 与输入归档一致，收据中的来源和目录、程序身份均匹配。另核切页重挂、重开后离线确认移除、损坏副本失败和恢复副本后取消，取消后无残留暂存目录。

versions.catalog dotnet.mac.versions.catalog 发布索引取各频道 latest-sdk，空值跳过。两条 1.1.14 仍可见，Homebrew 只接受 dotnet，MacPorts 保持空。同状态来源图显示 10.0.405、9.0.101，右侧没有发布页图标。

versions.change dotnet.mac.versions.change 实包 10.0.405 安装后重开仍能枚举。运行中删除被拦，停服后离线移除，缓存与其它 SDK 不受影响。

static.initial dotnet.mac.static.initial 同一 Static 进度组件在总量未知时，零字节和已收到 1 KiB 两帧均为 0/179pt，未显示完成。

static.partial dotnet.mac.static.partial test13/progress.log 可控输入在 25% 时量得 44.5/179pt，100% 为 179/179pt。另核分段下载的业务比例，不把截图当实时网速。

static.cancel dotnet.mac.static.cancel 共享 managed_zip 的坏缓存仅重取一次，取消不发布。实机 .NET 重挂解压、Zig 取消保留归档分别验证。.NET 本身的安装范围见 versions.change。

PARITY module.dotnet DNT4 runtime_scan_review APPROVED b04ad666b2c6023d97fa31acaeeb8923aab0fd2e3c629c333838906a955d4129

### DNT5 .NET 包管理菜单、装态和执行动作

原 DotNet/index.ts 的 MacPorts 对外是空映射，test13/api 的 runtime_port_rows_do_not_issue_unrelated_installed_queries 和实窗均无该源的无关命令。原 Brew 查询字符串少尾斜线，Version.ts 不会修补它。Rust 起点已使用 /^dotnet$/，本次保留仅查询 dotnet 的目标和入口。verify-dotnet-projects 检查确切 argv、失败保留上次结果与刷新恢复。记录这处存量命令拼写差异，不推断旧字符串在各个 Brew 版本都等价。

packages.partial dotnet.mac.packages.partial PackageCatalog 已校验未知装态无安装动作。Rust 的 partial_success_and_missing_names_do_not_discard_verified_rows 保留成功条目，错误行不冒充空列表。

packages.trust dotnet.mac.packages.trust 公共目录把 tap、单个公式和安装动作分开。私有命令验证选定来源，复制使用公共剪贴板探针。未给宿主新增 tap 授权。

upgrade.preview dotnet.mac.upgrade.preview 公共 Homebrew 预览覆盖 stable、revision、链接冲突和 PATH 重采样。关闭预览不执行，退出后的刷新失败不得重新提交升级。

tasks.partial dotnet.mac.tasks.partial 私有 Brew 被设为失败后显示上次结果。Static 行还在，清除故障重新搜索成功，未触发 Port 安装。公共控制器在退出后刷新失败时保留已完成步骤。

PARITY module.dotnet DNT5 runtime_scan_review APPROVED ec7138e3fd73c06146bb01c56b565203bf818a034e71205b4ceb610490b5d043

## 条件组核对

按原版模块入口与实际能力排除下列条件组。项目中的配置、日志和打开文件仍按相应项目行为独立核验。

tool N/A .NET 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A .NET 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A .NET 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A .NET 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

sql N/A .NET 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A .NET 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `DNT1`、`DNT2`、`DNT3`、`DNT4`、`DNT5`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

对照 `DotNet/version.ts`、`DotNet/index.ts` 和 `interpreters/src/dotnet_probe.rs`，先读 `dotnet --version`，失败再查英文 `--info` 的 Host。核对仅有运行时、仅出现 SDK 清单与错误回退的断言。两套 `app/dotnet/<版本>/dotnet` 可分辨，频道表保留多个频道指向相同 SDK 的情形。项目绑定仍由 PATH 定位 dotnet，未额外注入 DOTNET_ROOT。VSCode 菜单、静态包收据和 Brew、Port 来源范围沿用原记录。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 6 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`DNT1`、`DNT2`、`DNT4`、`DNT5` 的登记实现涉及共享改动。按原 .NET 的 SDK 优先、Host 回退检查双 SDK 身份、私有 tar.gz、缓存、离页返回与失败图。Homebrew 仍精确查 dotnet，旧 MacPorts 请求继续返回空行和空告警。增量审查曾复现空映射绕过 part 校验。核过修正后的正式路由，.NET Port、Erlang Brew、Typesense Port 各拒绝 tap 与 formulae 两种非法组合。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

`DNT3` 仅因公共探针回执变化而重算摘要。双 SDK 的绑定、工作目录和进程回收未转入搜索服务路径，未新增 DOTNET_ROOT 写入。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

.NET 的 SDK 频道、归档命中与重复候选规则均不读取文件工具组状态。项目执行、Homebrew 和 MacPorts 入口保留原检查。项目文件另在 shared-files-1 复核。

仅因共享文件探针回执变化而复核的记录为 `DNT1`、`DNT3`、`DNT4`、`DNT5`。原实现和双向观察均未变。

`DNT2` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`DNT1`、`DNT2`、`DNT4`、`DNT5`。SDK 优先、Host 回退及目录诊断行不变。多频道同一 SDK 仍分行，MacPorts 空映射不会扩成无关安装查询。详见[公共改动增量后审](../governance-shared-post.md)。
