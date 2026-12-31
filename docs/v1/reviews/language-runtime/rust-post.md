# Rust 独立后审 · review_special

按 macOS arm64 审查。以固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 和 Rust a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加任务开始时的工作区为基线。已核对前审来源、相关起始文件摘要、实际变更、候选证据与逐项指纹。下列签收仅对应列出的行为和观察范围。

对照正式窗口和固定原版渲染，区分受控程序、真实发行和共享测试。证据见[行为记录](../../evidence/macos/language-runtime/rust/parity.md)、[场景](../../evidence/macos/language-runtime/rust/checks.md)及[前审](rust-pre.md)。不把文件类型校验、共享探针或截图本身作为真实操作成功的替代。

## RST1

前审处置核可。核语言顺序 19、项目、服务、版本、Rustup 与控制器各自所有权。实窗项目跨页后仍绑定原先两个 rustc。仅进入 Rustup 不启动安装。

core.entry rust.mac.core.entry 检查启动模块注册、侧栏动作与页签渲染，默认进入项目，通过正式 App.tsx 窗口核对可见状态。

core.scope rust.mac.core.scope 顺着原版模块配置到消费者核查入口，安装候选用可控目录，专属业务另有独立实例，未把公共插槽当成功证据。

ui.frame rust.mac.ui.frame 三组整窗分别核 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色的空项目表。保留宿主工具栏和窗口按钮差异，表中的系统发现另计。

EFFECT icon rust.mac.ui.frame 用 1200 英文浅色整图分别复核 SHA-256 与双倍密度图槽，按背景色差计算可见墨迹。原版 17×17pt，Native 17×17pt，均无裁切。

ui.extras rust.mac.ui.extras 核固定渲染器来源按钮与 Native 实际次序为 Rust Projects、Service、Version、Rustup、Static、Homebrew。未把来源按钮计入顶层页签。

wire.contract rust.mac.wire.contract 核模块定义、公开方法与本次 wire 结果，102 个 DTO 或枚举、652 个模块方法为总数。错误类型的拒绝来自反例，未当成成功调用。

逐项核对固定原版、模块配置和页面入口，以下分组在此消费者不适用。

tool N/A Rust 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A Rust 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A Rust 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A Rust 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

sql N/A Rust 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A Rust 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

PARITY module.rust RST1 runtime_scan_review APPROVED ee18ae20e1f109230e9135394fc89540fb524735e9d5982ba0a453c79077b036

## rust.runtime-installations

前审处置核可。核服务表的受管 PATH 解析至第一工具链根，运行已建 rustctest 别名得到同一版本。诊断行无绑定权限，修改一份文件的缓存结果不外溢到另一路径。

core.failure rust.mac.core.failure 从已显示的受控候选移走可执行文件，环境操作未生成链接。恢复同一文件并手动刷新后重试，验证确已落盘。

ui.controls rust.mac.ui.controls 对照安装表首末可见测试行与独立的菜单、备注及打开路径处理，取消后无配置提交，版本本身没有切换操作。

interaction.nested rust.mac.interaction.nested 实窗输入 do not persist 后 Esc 退出并比较偏好原字节，目录层关闭后恢复原表。折叠时复核触发控件仍在。

messages.error rust.mac.messages.error 英文和中文各移走一次受控程序，检查顶部提示数为一、旧提示数为零，距顶约 16pt，水平中心误差低于 1.5pt。

messages.lifetime rust.mac.messages.lifetime 英文点击关闭、中文等待消失，各再等 450ms 验无重复，随后可重扫原安装。

installations.first rust.mac.installations.first 检查脚本先布置 1200 无选择、800 有效选择、1480 失联选择，再首次进入。首次默认选择由自动扫描产生，未靠点击补齐。

installations.path rust.mac.installations.path 核实 command-env/env/rust 位于隔离根。移动候选时路径保持不存在，恢复后才允许建立，未改宿主环境。

installations.rows rust.mac.installations.rows 版本、路径、备注、环境、别名和操作次序一致。按 2.10.0 与 2.9.1 两条公共数据核非交互版本与选中环境，不要求本机额外发现的行数相同。

PARITY module.rust rust.runtime-installations runtime_scan_review APPROVED a6c172c3e42f89d34a4ac2e609f9c83a8d2d99b36665d861ff27dd441ba8768e

## RST2

前审处置核可。核 rust_roots.rs 修剪配置并回退用户目录，空 RUSTUP_HOME 不取工作目录。扫描受管与自定义根及 toolchains，读取 rustc --version。同版不同架构保留，默认值另取 Rustup。

installations.coexist rust.mac.installations.coexist 用同一安装表中的两条受控可执行文件核独立枚举和版本倒序。真实解释器或工具另核，目录可见不等于服务已运行。

cache.restart rust.mac.cache.restart 独立进程访问同一数据根的计数依次是 [1,1]、[1,1]、[2,1]。替换首份候选不使另一份失效，记录来自 runtime_versions_across_processes。

PARITY module.rust RST2 runtime_scan_review APPROVED 03d9f9d0050ebd176729ebc343b761aa8d5e243d9cc299ccfd4067a7a25ab295

## RST3

前审处置核可。核 RustRover 菜单与两个真实 rustc --version 输出。前台进程为执行版本读取后的 sleep，回读 PID、目录、标志并核日志及冷开，重启首项未改变次项。端口响应由另一组监听夹具覆盖。

service.direct rust.mac.service.direct 从项目行启动，回读对应运行标记与进程。停机后再次进入并核实先前的 PID 不被复用作现行状态。

service.transition rust.mac.service.transition 按公共 ProjectRuns 实测拒绝并发重复派发，停止失败不会开始新一轮，迟到状态不覆盖新状态，独立项目可继续。

service.consumers rust.mac.service.consumers 隐藏主窗后选择对应托盘项，通过独立 Python 监听夹具查 cwd、环境、PID 和端口。命名组另查正常启动及失效成员，退出后无占用。

project.runtime rust.mac.project.runtime 核绑定程序和项目目录的真实报告，另以分离的监听夹具验证启动组和托盘。二者没有合并为同一程序运行结果。

tasks.owner rust.mac.tasks.owner 核所属模块的任务保留与会话回收，重入读取原任务。受控交错测试核同资源互斥，其他资源可单独完成。

terminal.session rust.mac.terminal.session 复核 TerminalProviders 的双所有者、一个退出和另一个继续、同键复挂。项目的一次性系统终端另按 project_terminal 审查，未视作可复挂后台服务。

PARITY module.rust RST3 runtime_scan_review APPROVED 98211232ccdb3ee45d647bbb7f80d1ef89b85269da1106f69abac5bcd3a9fd7a

## RST4

前审处置核可。核 rust_release.rs 的 one-env 原行、tar.xz 前缀及安装路径。arm64 宿主按原 URL 取得 141285572 字节的 1.100.1，rustc -vV 报 x86_64-apple-darwin，另核 cargo 和卸载。无脚本 1.85.0 夹具修前失败，修后完整包可用。保留发布身份保护，缺任一程序、cargo 不可执行、脚本为目录、链接或执行失败均未发布。

versions.catalog rust.mac.versions.catalog 对照来源切换与默认来源，核本条的实际候选及控制器边界。受控目录和联网发行分开记录。

versions.change rust.mac.versions.change 核对版本变更前后目标身份与操作结果，检查可用行或实际程序。受控包管理器的参数记录不等于宿主安装。

static.initial rust.mac.static.initial 查看四帧进度读数。初始和已收部分字节但总数未知时填充均为 0pt，未出现整条进度。

static.partial rust.mac.static.partial 25% 读数对应 44.5/179pt，完成后才满 179pt。分段测试另验 1/4 的字节比例，未用完成截图代替中间帧。

static.cancel rust.mac.static.cancel 公共归档控制器核取消、失败重试与跨页恢复。Zig 真实解包中止后缓存保留，坏缓存仅重取一次。此项只外推共用阶段，模块本体另验。

PARITY module.rust RST4 runtime_scan_review APPROVED 339c2c1285d7d7a9aff63397e5dd6539c97eaf9eafe24cafa4a5d886262df334

## rust.brew-package-source

前审处置核可。实窗由 Static 进入 Homebrew，核对独立安装包官网与 Rustup 分页。受控 Brew 记录有 info rust，未发 search 或变更请求，也没有额外来源。

packages.partial rust.mac.packages.partial PackageCatalog 共享探针覆盖成功项和独立错误，状态未知的目标不能触发安装。结合本模块的筛选及受控查询核查适用边界。

packages.trust rust.mac.packages.trust 核公共包表对待信任来源与普通失败的区分，取消不提交。各模块在包管理器入口复用此路径，未在宿主执行第三方信任操作。

upgrade.preview rust.mac.upgrade.preview 公共 Homebrew 测试核 stable、revision、冲突与预览取消，更新结束后重查的逻辑限于该来源。本模块专有匹配另验。

tasks.partial rust.mac.tasks.partial 确认列表重查与已经提交的操作分别处理。共享测试在重查失败后仅重读，不重复安装或删除。

PARITY module.rust rust.brew-package-source runtime_scan_review APPROVED 7209577613f7f5fde072a28bdd2cafc77c20f8d12f0296607e6a252c33aca07b

## RST5

前审处置核可。核 CARGO_HOME、Rustup 探测和静态表分别加载，逐个读 cargo、默认标识和目标。原版直接列目标，Native 既有 show active-toolchain 后按 --toolchain 定向查询。移除 1.85.0 主机架构后保留同号 x86_64 和 stable，单个 cargo 缺失不抹掉其他行。

PARITY module.rust RST5 runtime_scan_review APPROVED 7b5a3cd8875d24b3e06b72eb3ec651a9b807af4f43d1a4345de2b6330e7cff96

## rust.rustup-bootstrap

前审处置核可。核缺失时入口和私有命令夹具。应用代理为 3999，手动交互后 bootstrap 仅一次，终端结束与确认后分别读取。重开未重复引导。取消回收另由同一会话的版本安装验证，未改动用户目录。

PARITY module.rust rust.rustup-bootstrap runtime_scan_review APPROVED c21ba6f629f15aa68d6ec26ce8cc4023939c07efb107fb62318588824f3020fa

## RST6

前审处置核可。核 RustupActions.tsx 在退出和确认后两次读取，非 default 才加入应用代理。受控实窗有 1.84.0 完整工具链默认名、1.83.0 装卸和目标增删。保留原有 --toolchain、主机及目录身份保护，防同号跨架构误删。中止收回 PID，退出 23 后重试通过，重开可操作。

PARITY module.rust RST6 runtime_scan_review APPROVED 197e2ddec8d3bbacecf6d9bdd219bfc65d3049ca156bb4bb721473d7e5d2904e

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `rust.runtime-installations`、`rust.brew-package-source`、`rust.rustup-bootstrap`、`RST1`、`RST2`、`RST3`、`RST4`、`RST5`、`RST6`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

对照 `Rust/index.ts` 与 `interpreters/src/discovery.rs`，核实 `app/rust/<版本>/rustc/bin/rustc` 和 `app/rust-<版本>/bin/rustc` 两种布局。专用目录反例不跟随伪造的版本软链，工具链仍按 RUSTUP_HOME 解析，CARGO_HOME 的 rustup 代理不冒充发行。另核双编译器、RustRover、静态包及直接 Homebrew 来源的窗口补测。工具链默认项、目标操作与脚本安装仍各自验证身份和操作许可，扫描未额外发起安装。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 6 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`RST1`、`RST4`、`rust.brew-package-source`、`rust.runtime-installations`、`RST2` 的登记实现涉及共享改动。Rustup 仍独立于普通版本页。复核 rustc 探测与同版不同架构的目录身份。Static 继续按私有 tar.xz 和原工具链规则校验 1.100.1。PackageCatalog 仍直接执行 info rust，未增加 search、tap 或自动安装。rustctest 的别名与 PATH 回读仍适用。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

`RST3`、`RST5`、`RST6`、`rust.rustup-bootstrap` 仅因公共探针回执变化而重算摘要。RustRover、Rustup 首装及目标增删仍走原终端路径。Static 目录与本地 Rustup 选择仍能独立返回。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

rustc 探测、项目工具链、静态归档及 Rustup 目标管理仍按原参数、路径和权限执行。项目文件查看器不设置默认工具链，另见 shared-files-2。

仅因共享文件探针回执变化而复核的记录为 `RST1`、`RST2`、`RST3`、`RST4`、`RST5`、`RST6`、`rust.brew-package-source`、`rust.rustup-bootstrap`。原实现和双向观察均未变。

`rust.runtime-installations` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`RST2`、`RST4`、`rust.brew-package-source`、`rust.runtime-installations`。RUSTUP_HOME、工具链根与架构分别核验。静态来源沿用目录中指定的地址，Brew 继续直接查 rust，无旁系版本搜索。详见[公共改动增量后审](../governance-shared-post.md)。
