# Go 独立后审 · review_special

按 macOS arm64 审查。以固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 和 Rust a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加任务开始时的工作区为基线。已核对前审来源、相关起始文件摘要、实际变更、候选证据与逐项指纹。下列签收仅对应列出的行为和观察范围。

对照正式窗口和固定原版渲染，区分受控程序、真实发行和共享测试。证据见[行为记录](../../evidence/macos/language-runtime/golang/parity.md)、[场景](../../evidence/macos/language-runtime/golang/checks.md)及[前审](golang-pre.md)。不把文件类型校验、共享探针或截图本身作为真实操作成功的替代。

## golang.runtime-entry

前审处置核可。核语言顺序 19 与项目、服务、版本、新建、GVM 次序。GoLand 在公共编辑器后，Module.tsx 中 catalogHomepage 和 archiveHomepage 均为 go.dev/dl/。托盘分派只针对 Go 项目。

core.entry golang.mac.core.entry 检查启动模块注册、侧栏动作与页签渲染，默认进入项目，通过正式 App.tsx 窗口核对可见状态。

core.scope golang.mac.core.scope 顺着原版模块配置到消费者核查入口，安装候选用可控目录，专属业务另有独立实例，未把公共插槽当成功证据。

ui.frame golang.mac.ui.frame 三组整窗分别核 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色的空项目表。保留宿主工具栏和窗口按钮差异，表中的系统发现另计。

EFFECT icon golang.mac.ui.frame 用 1200 英文浅色整图分别复核 SHA-256 与双倍密度图槽，按背景色差计算可见墨迹。原版 28.5×10.5pt，Native 28.5×11pt，均无裁切。

ui.extras golang.mac.ui.extras 核固定渲染器来源按钮与 Native 实际次序为 Go Projects、Service、Version、New Project、GVM、Static、Homebrew、MacPorts。未把来源按钮计入顶层页签。

wire.contract golang.mac.wire.contract 核模块定义、公开方法与本次 wire 结果，102 个 DTO 或枚举、652 个模块方法为总数。错误类型的拒绝来自反例，未当成成功调用。

逐项核对固定原版、模块配置和页面入口，以下分组在此消费者不适用。

tool N/A Go 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A Go 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A Go 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A Go 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

sql N/A Go 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A Go 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

PARITY module.golang golang.runtime-entry runtime_scan_review APPROVED ece048c0748596463ed92a0a87380ff350336d114628b10a746495c3c044ae5d

## golang.runtime-installations

前审处置核可。核两档环境状态和窄窗横滚，蓝色选择对应受管环境，独立于自动选择的运行时。真实 go1.26.2、go1.26.5 分别有项目报告。缺 gofmt 不进入有效表，改动候选后探测按文件独立失效。

core.failure golang.mac.core.failure 从已显示的受控候选移走可执行文件，环境操作未生成链接。恢复同一文件并手动刷新后重试，验证确已落盘。

ui.controls golang.mac.ui.controls 对照安装表首末可见测试行与独立的菜单、备注及打开路径处理，取消后无配置提交，版本本身没有切换操作。

interaction.nested golang.mac.interaction.nested 实窗输入 do not persist 后 Esc 退出并比较偏好原字节，目录层关闭后恢复原表。折叠时复核触发控件仍在。

messages.error golang.mac.messages.error 英文和中文各移走一次受控程序，检查顶部提示数为一、旧提示数为零，距顶约 16pt，水平中心误差低于 1.5pt。

messages.lifetime golang.mac.messages.lifetime 英文点击关闭、中文等待消失，各再等 450ms 验无重复，随后可重扫原安装。

installations.first golang.mac.installations.first 检查脚本先布置 1200 无选择、800 有效选择、1480 失联选择，再首次进入。首次默认选择由自动扫描产生，未靠点击补齐。

installations.path golang.mac.installations.path 核实 command-env/env/golang 位于隔离根。移动候选时路径保持不存在，恢复后才允许建立，未改宿主环境。

installations.rows golang.mac.installations.rows 版本、路径、备注、环境、别名和操作次序一致。按 2.10.0 与 2.9.1 两条公共数据核非交互版本与选中环境，不要求本机额外发现的行数相同。

PARITY module.golang golang.runtime-installations runtime_scan_review APPROVED 01bd060276f92c8d0a80f524db20d9a444ef3eb6278f0c19c5a77a4b10572041

## LCR7

前审处置核可。按 language_create 记录逐一核 10 个 Go 模板，指定路径才前置，系统分支和应用代理另验。生成器先取 go env GOPATH，失败路径不执行后继步骤。

PARITY module.golang LCR7 runtime_scan_review APPROVED 0e99f46ac28779136f14d5d5f396c81f54152d9e4a9b89da148a6824595c8fed

## golang.new-standard-project

前审处置核可。真实 go1.26.5 离线在选定根执行初始化。核 go.mod、main.go 与授权时机，没有 my-module 子目录、go.sum、构建产物或自动项目登记。

PARITY module.golang golang.new-standard-project runtime_scan_review APPROVED d245df2e053ba6aa7889a3fb0daa1a82632467ee32d2dba17ca72e0ee57884ec

## golang.new-web-framework-projects

前审处置核可。以私有命令记录核 Gin、Echo、Fiber、Iris、GoFrame 各自 init 和对应模块，Gin 另核 /ping 源文。失败后无后续文件，未把替身调用视作五套真实依赖安装。

PARITY module.golang golang.new-web-framework-projects runtime_scan_review APPROVED eafbf38da9143004b317ccf6b1f5ee41804df2bc5a5bc4ee900d018a4ef0448b

## golang.new-generator-projects

前审处置核可。核 Go-Zero、Buffalo、Hugo 和 Cobra 的安装、GOPATH 取值及生成器参数。受控环境未落入系统生成器。非法启动与活动任务被拒，不代替成功步骤。

PARITY module.golang golang.new-generator-projects runtime_scan_review APPROVED b377902cc73c51751641c0472007f0460da22ff6aae9438b8be2000e6d7736a2

## golang.scan-gvm-runtime

前审处置核可。核 GVM_ROOT 去空白及 ~/.gvm 回退。私有 gos 内探测临时设 GOROOT，普通目录不继承此值。go_discovery_requires_companion_and_probes_with_the_runtime_environment 另以缺 gofmt 作反例。

installations.coexist golang.mac.installations.coexist 用同一安装表中的两条受控可执行文件核独立枚举和版本倒序。真实解释器或工具另核，目录可见不等于服务已运行。

cache.restart golang.mac.cache.restart 独立进程访问同一数据根的计数依次是 [1,1]、[1,1]、[2,1]。替换首份候选不使另一份失效，记录来自 runtime_versions_across_processes。

PARITY module.golang golang.scan-gvm-runtime runtime_scan_review APPROVED afde1901b5c549fd5d8bde2045a2249655e9d19ecebfe1d867821095bd7540b2

## golang.official-static-archives

前审处置核可。核 distributions.rs 经 one-env 取 golang 和平台行，一小时缓存，允许预发行。原版 static-go-V 在 Native 受管目录为 packages/go-V，保留来源限制、临时目录、旧凭据身份和删除确认。实窗 go1.26.2 安装、重开、移除且编译器与 gofmt 可用。SHA256 是取证对照，生产未增加摘要请求，GVM 的官方目录另计。

versions.catalog golang.mac.versions.catalog 对照来源切换与默认来源，核本条的实际候选及控制器边界。受控目录和联网发行分开记录。

versions.change golang.mac.versions.change 核对版本变更前后目标身份与操作结果，检查可用行或实际程序。受控包管理器的参数记录不等于宿主安装。

static.initial golang.mac.static.initial 查看四帧进度读数。初始和已收部分字节但总数未知时填充均为 0pt，未出现整条进度。

static.partial golang.mac.static.partial 25% 读数对应 44.5/179pt，完成后才满 179pt。分段测试另验 1/4 的字节比例，未用完成截图代替中间帧。

static.cancel golang.mac.static.cancel 公共归档控制器核取消、失败重试与跨页恢复。Zig 真实解包中止后缓存保留，坏缓存仅重取一次。此项只外推共用阶段，模块本体另验。

PARITY module.golang golang.official-static-archives runtime_scan_review APPROVED c9b5f02fc1fff6304af5bbe76e8f28304f656cbc56927a86f1cffe976b1706b8

## golang.package-sources

前审处置核可。三尺寸对照 Static、Homebrew、MacPorts 的可见顺序，默认 Static。核 go 的精确匹配与空 Port 列表短路。受控查询与共享失败探针分别覆盖层级，未把按钮出现当作已实机操作所有管理器。

packages.partial golang.mac.packages.partial PackageCatalog 共享探针覆盖成功项和独立错误，状态未知的目标不能触发安装。结合本模块的筛选及受控查询核查适用边界。

packages.trust golang.mac.packages.trust 核公共包表对待信任来源与普通失败的区分，取消不提交。各模块在包管理器入口复用此路径，未在宿主执行第三方信任操作。

upgrade.preview golang.mac.upgrade.preview 公共 Homebrew 测试核 stable、revision、冲突与预览取消，更新结束后重查的逻辑限于该来源。本模块专有匹配另验。

tasks.partial golang.mac.tasks.partial 确认列表重查与已经提交的操作分别处理。共享测试在重查失败后仅重读，不重复安装或删除。

PARITY module.golang golang.package-sources runtime_scan_review APPROVED 5d9cba5db06e366781d9227a062bb041b54bb587b0d22eeca195e2690d478041

## golang.gvm-manager-bootstrap

前审处置核可。核缺 scripts/gvm 时只显示安装入口，用户确认才发起 moovweb 的脚本。go-gvm-manager 在带引号的私有根回放取消、失败、重试与重开，用受控脚本验证，未在宿主家目录安装。

PARITY module.golang golang.gvm-manager-bootstrap runtime_scan_review APPROVED ec745d3441465816c1467e2de2f5c1b26f0b9e1802c1618739589fa51ac8f810

## golang.gvm-catalog

前审处置核可。核 gvm/catalog.rs 中分别 source 后并发 listall 与 list。原版回归和双进程汇合夹具均验证三段稳定版去重、数字倒序、=> 默认，拒绝预发行与异常串。平台目录独立于 Static。

PARITY module.golang golang.gvm-catalog runtime_scan_review APPROVED 275ae47f24b3d13265b6148d6ac5b0b0c5977f28cb216e412552840e955f9960

## golang.gvm-table

前审处置核可。核 Gvm.tsx 的四列、59pt 虚拟行和 name、version 过滤。go-gvm-manager 及 gvm12 实窗观察安装态、默认项和搜索，重开可选 go1.26.2，相似目录保持独立。

PARITY module.golang golang.gvm-table runtime_scan_review APPROVED 8410e9c7ee67c3fd7fc3615913d991c9bb73d801e3f23a3ee87b284ea1da2043

## golang.gvm-release-operations

前审处置核可。核 gvm-operation.sh 的失效 GOROOT 清理、install -B、use --default 及精确卸载。私有真实 GVM 安装 go1.26.2 和 .5 后依次切默认，修复失效目录并仅删除 .5 的默认和安装，留存版本真实 go version 正确。

PARITY module.golang golang.gvm-release-operations runtime_scan_review APPROVED 27ba1959aad105805ac1654e1d9f9eb7ede9c45ca62efca1910abfcb6551d0ea

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `golang.new-standard-project`、`golang.new-web-framework-projects`、`golang.new-generator-projects`、`golang.official-static-archives`、`golang.gvm-release-operations`、`golang.gvm-manager-bootstrap`、`LCR7`、`golang.runtime-entry`、`golang.runtime-installations`、`golang.scan-gvm-runtime`、`golang.package-sources`、`golang.gvm-catalog`、`golang.gvm-table`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

核对 `GoLang/index.ts` 的 gofmt 旧记录及 Go 探测，`golang/src/lib.rs` 识别同目录 go，保存和项目绑定仍验证可用程序。`go version` 区分两路输出，末尾缺换行也能识别，缓存规则已更新。GVM_ROOT 先去空白，空值回落 `~/.gvm`，只对 gos 下对应安装临时指定 GOROOT。核对两套项目、普通模板、框架和生成器的 PATH 与 GOPATH 次序。官方静态包、Brew、Port 与 GVM 各有来源，目录发现不代替 GVM 候选、默认项与终端授权。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 6 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`golang.runtime-entry`、`golang.runtime-installations`、`golang.official-static-archives`、`golang.package-sources`、`golang.scan-gvm-runtime` 的登记实现涉及共享改动。Go 保留项目首开、按版本备注及 GVM 专属 GOROOT。对照 StaticVersions、PackageCatalog 和原 go1.26.2 的 go、gofmt 回读。归档仍按 go、版本和 tar.gz 取私有缓存，Homebrew 直接查 go，Port 与 GVM 保持各自的来源和会话。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

`LCR7`、`golang.new-standard-project`、`golang.new-web-framework-projects`、`golang.new-generator-projects`、`golang.gvm-catalog`、`golang.gvm-manager-bootstrap`、`golang.gvm-release-operations`、`golang.gvm-table` 仅因公共探针回执变化而重算摘要。新建模板、GOPATH 及 GVM 的初始化、版本表和默认切换仍按原终端和工具链作用域运行，未把包源表格的新选项带入 GVM。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

GVM 目录、默认版本、发布源及模板创建各有自己的控制器。查找或重新读取登记文件不改变命令路径或模板运行环境。项目文档另见 shared-files-1。

仅因共享文件探针回执变化而复核的记录为 `LCR7`、`golang.gvm-catalog`、`golang.gvm-manager-bootstrap`、`golang.gvm-release-operations`、`golang.gvm-table`、`golang.new-generator-projects`、`golang.new-standard-project`、`golang.new-web-framework-projects`、`golang.official-static-archives`、`golang.package-sources`、`golang.runtime-entry`、`golang.scan-gvm-runtime`。原实现和双向观察均未变。

`golang.runtime-installations` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 共享归档条件编译补审

本轮由 `shared_post` 独立复核 `golang.official-static-archives` 通过，保留历史登记键 `runtime_scan_review`。原版 `c39c72df` 的 GoLang/index.ts 仍以 Unix 包内 bin/go 判断安装。对照 Rust 起点 `f5d163d0`，共享 archive.rs 仅将显式文件副本解包器的模块和导出条件改为 Unix。Go 仍调用默认的可取消解包器，使用 512 MiB 展开上限、bin/go 和 bin/gofmt，未接入许可文件副本规则。

macOS 和 Linux arm64 来宾的共享归档测试均核过路径、链接、重复文件与大文件取消。两次需要官方 Go 归档的用例均标为忽略。本轮沿用[原官方包实测](../../evidence/macos/language-runtime/golang/parity.md)的 go1.26.2 校验、重开和卸载，以及无有效选择不下载、旧收据只能用于匹配身份的反例。未重新联机安装。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`golang.official-static-archives`、`golang.package-sources`、`golang.runtime-installations`、`golang.scan-gvm-runtime`。GVM 目录独立传 GOROOT，完整工具链仍要 gofmt。原始归档、精确包源及安装备注不继承新增的服务删除与目录规则。详见[公共改动增量后审](../governance-shared-post.md)。
