# Zig 独立后审 · review_special

按 macOS arm64 审查。以固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 和 Rust a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加任务开始时的工作区为基线。已核对前审来源、相关起始文件摘要、实际变更、候选证据与逐项指纹。下列签收仅对应列出的行为和观察范围。

对照正式窗口和固定原版渲染，区分受控程序、真实发行和共享测试。证据见[行为记录](../../evidence/macos/language-runtime/zig/parity.md)、[场景](../../evidence/macos/language-runtime/zig/checks.md)及[前审](zig-pre.md)。不把文件类型校验、共享探针或截图本身作为真实操作成功的替代。

## ZIG1

前审处置核可。Zig/Module.tsx 与固定原版均是项目、服务和版本。核中英文窗口、侧栏双项目与隐藏主窗下的托盘监听夹具，不出现 Rustup 或单安装启停。

core.entry zig.mac.core.entry 检查启动模块注册、侧栏动作与页签渲染，默认进入项目，通过正式 App.tsx 窗口核对可见状态。

core.scope zig.mac.core.scope 顺着原版模块配置到消费者核查入口，安装候选用可控目录，专属业务另有独立实例，未把公共插槽当成功证据。

ui.frame zig.mac.ui.frame 三组整窗分别核 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色的空项目表。保留宿主工具栏和窗口按钮差异，表中的系统发现另计。

EFFECT icon zig.mac.ui.frame 用 1200 英文浅色整图分别复核 SHA-256 与双倍密度图槽，按背景色差计算可见墨迹。原版 19×17pt，Native 19×17pt，均无裁切。

ui.extras zig.mac.ui.extras 核固定渲染器来源按钮与 Native 实际次序为 Zig Projects、Service、Version、Static、Homebrew、MacPorts。未把来源按钮计入顶层页签。

wire.contract zig.mac.wire.contract 核模块定义、公开方法与本次 wire 结果，102 个 DTO 或枚举、652 个模块方法为总数。错误类型的拒绝来自反例，未当成成功调用。

逐项核对固定原版、模块配置和页面入口，以下分组在此消费者不适用。

tool N/A Zig 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A Zig 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A Zig 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A Zig 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

sql N/A Zig 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A Zig 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

PARITY module.zig ZIG1 runtime_scan_review APPROVED 0f3ef9a209f7348f646d8c997b4e973f871e07e040435004ef4da12758823f88

## zig.runtime-installations

前审处置核可。版本为文本，稳定版和开发版分行，备注 Esc 退出保持原字节。检查失联首选保留、环境写入重试、行菜单和路径按钮。

core.failure zig.mac.core.failure 从已显示的受控候选移走可执行文件，环境操作未生成链接。恢复同一文件并手动刷新后重试，验证确已落盘。

ui.controls zig.mac.ui.controls 对照安装表首末可见测试行与独立的菜单、备注及打开路径处理，取消后无配置提交，版本本身没有切换操作。

interaction.nested zig.mac.interaction.nested 实窗输入 do not persist 后 Esc 退出并比较偏好原字节，目录层关闭后恢复原表。折叠时复核触发控件仍在。

messages.error zig.mac.messages.error 英文和中文各移走一次受控程序，检查顶部提示数为一、旧提示数为零，距顶约 16pt，水平中心误差低于 1.5pt。

messages.lifetime zig.mac.messages.lifetime 英文点击关闭、中文等待消失，各再等 450ms 验无重复，随后可重扫原安装。

installations.first zig.mac.installations.first 检查脚本先布置 1200 无选择、800 有效选择、1480 失联选择，再首次进入。首次默认选择由自动扫描产生，未靠点击补齐。

installations.path zig.mac.installations.path 核实 command-env/env/zig 位于隔离根。移动候选时路径保持不存在，恢复后才允许建立，未改宿主环境。

installations.rows zig.mac.installations.rows 版本、路径、备注、环境、别名和操作次序一致。按 2.10.0 与 2.9.1 两条公共数据核非交互版本与选中环境，不要求本机额外发现的行数相同。

PARITY module.zig zig.runtime-installations runtime_scan_review APPROVED 4beff07983b851f646964c55134afe8bf4b3adf50fd8e54cd8b1bbe4220b3f31

## ZIG2

前审处置核可。对照 zig version 与两份项目回执，0.17.1 及 0.18.0-dev.2034+ae71867f6 未丢构建号。版本排序与安装身份分开，回读了两个独立程序。

installations.coexist zig.mac.installations.coexist 用同一安装表中的两条受控可执行文件核独立枚举和版本倒序。真实解释器或工具另核，目录可见不等于服务已运行。

cache.restart zig.mac.cache.restart 独立进程访问同一数据根的计数依次是 [1,1]、[1,1]、[2,1]。替换首份候选不使另一份失效，记录来自 runtime_versions_across_processes。

PARITY module.zig ZIG2 runtime_scan_review APPROVED e85b9834546c52ff3cda12b8471c678e74f1b626632df9ba9e2a64386aed3dd1

## ZIG3

前审处置核可。核 verify-zig-projects.py 的稳定版和开发版分别执行 zig version。脚本回报工作目录、环境与 PID 后用 exec sleep 保持前台，重启一项未替换另一项。退出回收和冷开侧栏重启通过。实际端口监听证据仅来自分开的组控与托盘夹具。

service.direct zig.mac.service.direct 从项目行启动，回读对应运行标记与进程。停机后再次进入并核实先前的 PID 不被复用作现行状态。

service.transition zig.mac.service.transition 按公共 ProjectRuns 实测拒绝并发重复派发，停止失败不会开始新一轮，迟到状态不覆盖新状态，独立项目可继续。

service.consumers zig.mac.service.consumers 隐藏主窗后选择对应托盘项，通过独立 Python 监听夹具查 cwd、环境、PID 和端口。命名组另查正常启动及失效成员，退出后无占用。

project.runtime zig.mac.project.runtime 核绑定程序和项目目录的真实报告，另以分离的监听夹具验证启动组和托盘。二者没有合并为同一程序运行结果。

tasks.owner zig.mac.tasks.owner 核所属模块的任务保留与会话回收，重入读取原任务。受控交错测试核同资源互斥，其他资源可单独完成。

terminal.session zig.mac.terminal.session 复核 TerminalProviders 的双所有者、一个退出和另一个继续、同键复挂。项目的一次性系统终端另按 project_terminal 审查，未视作可复挂后台服务。

PARITY module.zig ZIG3 runtime_scan_review APPROVED 603f0599a2647a17ba2c1f56089671309da961a2ccdb079b3566d27868a51d2c

## ZIG4

前审处置核可。核 Zig 归档发布路径及同源 URL。真实 0.17.1 与开发归档各自装卸、再次从缓存零字节安装。解包中取消保留缓存，取消卸载不删除。保留链接与收据校验，窗口摘要用于验收。

versions.catalog zig.mac.versions.catalog 对照来源切换与默认来源，核本条的实际候选及控制器边界。受控目录和联网发行分开记录。

versions.change zig.mac.versions.change 核对版本变更前后目标身份与操作结果，检查可用行或实际程序。受控包管理器的参数记录不等于宿主安装。

static.initial zig.mac.static.initial 查看四帧进度读数。初始和已收部分字节但总数未知时填充均为 0pt，未出现整条进度。

static.partial zig.mac.static.partial 25% 读数对应 44.5/179pt，完成后才满 179pt。分段测试另验 1/4 的字节比例，未用完成截图代替中间帧。

static.cancel zig.mac.static.cancel 公共归档控制器核取消、失败重试与跨页恢复。Zig 真实解包中止后缓存保留，坏缓存仅重取一次。此项只外推共用阶段，模块本体另验。

PARITY module.zig ZIG4 runtime_scan_review APPROVED ecc8df9b54e4a4f40f5cf2d645d8730cbcf388d404d715f154b363bbdf4e0644

## ZIG5

前审处置核可。核 Static、Homebrew、MacPorts 和官网绑定。受控 Zig 目录查裸名及版本化公式，Port 只收精确 zig，未把相近名或其他来源转为可安装版本。

packages.partial zig.mac.packages.partial PackageCatalog 共享探针覆盖成功项和独立错误，状态未知的目标不能触发安装。结合本模块的筛选及受控查询核查适用边界。

packages.trust zig.mac.packages.trust 核公共包表对待信任来源与普通失败的区分，取消不提交。各模块在包管理器入口复用此路径，未在宿主执行第三方信任操作。

upgrade.preview zig.mac.upgrade.preview 公共 Homebrew 测试核 stable、revision、冲突与预览取消，更新结束后重查的逻辑限于该来源。本模块专有匹配另验。

tasks.partial zig.mac.tasks.partial 确认列表重查与已经提交的操作分别处理。共享测试在重查失败后仅重读，不重复安装或删除。

PARITY module.zig ZIG5 runtime_scan_review APPROVED da5dcf7775ad162b154eab96c74cae917cb1426ffd04d6ee563ad2efd221b1a1

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `zig.runtime-installations`、`ZIG1`、`ZIG2`、`ZIG3`、`ZIG4`、`ZIG5`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

核对 `Zig/index.ts` 的 `zig version` 与 `interpreters/src/discovery.rs`。`app/zig/<版本>/zig` 两份未加入 PATH 的程序都可见，开发后缀及构建标识须完整保留。项目组控仍逐项目使用所选运行时。复核静态包地址、散列与安装归属检查，Brew 与 Port 的匹配条件分别保留，旧环境命中不产生卸载权限。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 6 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`ZIG1`、`ZIG4`、`ZIG5`、`zig.runtime-installations`、`ZIG2` 的登记实现涉及共享改动。Zig 保留完整开发版标识，已装表仍按原版本键处理备注和失联首选。核过稳定版与 0.18.0-dev.2034+ae71867f6 的目录及进程回读、私有缓存、取消和坏包恢复。Homebrew 仅查 zig 和编号公式，MacPorts 精确匹配，未新增 tap。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

`ZIG3` 仅因公共探针回执变化而重算摘要。两个项目按各自运行身份操作，组控仍按项目而非服务版本派发。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

扫描和候选版本、Static 与包源、项目启动和停止继续以实际绑定为准。重读项目配置不触发安装、卸载或组控。项目文件另见 shared-files-2。

仅因共享文件探针回执变化而复核的记录为 `ZIG1`、`ZIG2`、`ZIG3`、`ZIG4`、`ZIG5`。原实现和双向观察均未变。

`zig.runtime-installations` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`ZIG1`、`ZIG2`、`ZIG4`、`ZIG5`、`zig.runtime-installations`。开发版后缀和完整下载身份仍区分于稳定版。安装列、备注、Brew 数字版本和精确 Port 过滤保留。详见[公共改动增量后审](../governance-shared-post.md)。
