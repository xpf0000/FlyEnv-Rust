# RoadRunner 独立后审

审查人 review_runtimes，macOS arm64。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加前审中列明的原有工作区内容。

## 审查依据和边界

按[独立前审](roadrunner-pre.md)、[原版入口与历史](runtimes-original.md)和[差异处置](runtimes-scope.md)核对。另复查[专属补审](runtimes-supplement.md)。逐项复核起点摘要、工作区变更、实现、[正反向摘录](../../evidence/macos/language-runtime/roadrunner/parity.md)和[实窗与回执](../../evidence/macos/language-runtime/roadrunner/checks.md)。签章仅涵盖列出的断言、来源与平台，Windows、Linux 未在这里作实机结论。

从原版 src/render/components/RoadRunner/Index.vue 和 src/fork/module/RoadRunner/index.ts，反查 src/modules/RoadRunner/Module.tsx、App 组合入口、共享模块及 Rust 提供方。文中 L 为 src/components/LanguageProjects，C 为 crates/core/src/language_projects，I 为 crates/modules/interpreters/src。本次核对的专属窗口脚本包括 verify-roadrunner.py、verify-runtime-pickers.py 与 verify-runtime-examples.py。日志名对应本轮隔离运行记录。

原版渲染与 Native 同状态对照含 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色空项目页，另核 1200pt 的服务首开、设置环境后及版本页。Native 有额外的宿主栏、浮动控件及字重差异，最窄表头的省略位置略异。两端只见两条受控行，版本无开关。2025.1.15 的受管与外部路径在专属窗口另测。来源图为 2025.1.15、2025.1.14，仅 Static 和发布链接。仅把同一受控记录逐列比较。

独立核验 test13/cache、api、libs、wire、groups、tray 和 pty。缓存记录为可计数的受控命令。托盘与启动组使用同一监听脚本区分模块身份，真实运行时版本另见项目脚本。系统凭据没有作为复现材料，sudo 以交互入口、终端请求、非交互拒绝和受管 PID 边界为准。Static 的零帧与部分填充来自公共组件受控输入，归档命中不计全量冷下载。

## 前审处置与后审结论

### RR1 RoadRunner 三页入口、菜单和组控

原版 RR 同时留有独立 MCP 服务和项目入口。I/lib.rs 只给 MCP 返回专属 provider，窗口 service() 仍为空。项目仍从侧栏和项目行运行，Service 仅管理版本，8080 不增加窗口启停开关。

core.entry roadrunner.mac.core.entry 首个导航动作进入 RoadRunner Project。专属脚本先等项目添加按钮或已登记行，再切换页签，区别于整窗脚本为截图显式定位项目页。

core.scope roadrunner.mac.core.scope Module.ts 与 src/modules/RoadRunner/Module.tsx 的语言入口、项目组与包源一致。版本行样本来自受控脚本，真实执行另据 RoadRunner 2025.1.15。

ui.frame roadrunner.mac.ui.frame 三组项目整窗均保留搜索、添加和空表。800pt 侧栏固定 45pt，1200、1480pt 折回后仍可访问表头。窄列有省略，未把宿主窗口控件算作模块入口。

EFFECT icon roadrunner.mac.ui.frame 复算 1200pt 选中侧栏行中实际前景，按 2× 密度换算。28pt 框按比例容纳图标，双方前景 18×12pt，尾部与头部均在框内。

ui.extras roadrunner.mac.ui.extras RoadRunner Project 之后是 Service、Version，来源按 Static 出现。逐项排除了未声明的来源和多余的项目页签。

wire.contract roadrunner.mac.wire.contract 核对 roadrunner 注册、公开请求和项目扩展。test13/wire 的 102 个类型与 652 个方法是全表总数，错误枚举和偏移被拒绝。旧客户端与失效代次另据公共层断言。

PARITY module.roadrunner RR1 runtime_scan_review APPROVED d758ae046b8dace6d59ad74791f288e0c8867169e0a92d8106a0146bd1b02021

### RR2 RoadRunner 发现、探测和缓存及服务表

I/roadrunner_probe.rs 的 original_banners_and_bare_versions 及 fallback_uses_binary_directory_caches_success_and_retries_failure 覆盖成功前缀、裸版本、stderr、工作目录与第二命令。两次不识别的候选进入报告错误行，不得用于授权，新输出可再次检测。

core.failure roadrunner.mac.core.failure 移走第一条受控 rr 后仍从旧行请求环境操作，实际无新链接。恢复该文件再刷新，同一动作才成功。

ui.controls roadrunner.mac.ui.controls 两个受控行的版本均禁用点击。悬停见 PATH、别名，未见另一个打开命令。目录按钮与三点菜单仍归本行，无服务启停列。

interaction.nested roadrunner.mac.interaction.nested 在备注输入 do not persist 后按 Esc，文本消失且偏好文件未改。再进路径对话框关闭返回，同一版本仍可操作。

messages.error roadrunner.mac.messages.error 失联时英文与中文各自匹配提示标签。notice-error 一条，旧 message-error 为零，顶部距 16pt，水平中心差小于 1.5pt。

messages.lifetime roadrunner.mac.messages.lifetime 1200pt 英文手动关闭、1480pt 中文自动关闭后又观察 450ms，均未重弹。恢复文件再刷新后允许重试。

installations.first roadrunner.mac.installations.first 1200pt 未预选也未点行，首次自动选择已有合格程序。800pt 保留有效旧选项，1480pt 旧路径失效时不覆盖旧偏好。first 图没有新设蓝勾。

installations.coexist roadrunner.mac.installations.coexist 2.10.0、2.9.1 是两个受控版本。优先在 bin 父目录执行 --version，失败再 version。读取成功的 stderr，失败行仍保留并允许重试。真程序另据 RoadRunner 2025.1.15。

installations.path roadrunner.mac.installations.path 操作失效后检查隔离根 command-env/env/roadrunner 仍不存在，恢复并重扫才建链接。系统 PATH 与应用写入的状态分开核实。

installations.rows roadrunner.mac.installations.rows Version、Path、Remark、Env、Alias、Action 六列与表头对应。两端只见两条受控行，版本无开关。2025.1.15 的受管与外部路径在专属窗口另测。

cache.restart roadrunner.mac.cache.restart test13/cache.log 的 roadrunner 在三个独立进程各枚举两条受控记录，冷、暖、替换后累计调用依次为 [1,1]、[1,1]、[2,1]。

PARITY module.roadrunner RR2 runtime_scan_review APPROVED 30fdbe16f066fccaa431dbff32d7867b7feab086e89db1188ab1a9e3974d44ba

### RR3 RoadRunner 版本来源、下载和受管清理

I/roadrunner_release.rs 验证 OneEnv 资产平台和发布号。官方 2025.1.15 在 verify-roadrunner 的归档路径完成安装，同屏取消移除和再次确认，重开后另一份 rr 仍能提供原项目响应。test13/libs 的 one_env_must_match_the_macos_asset_and_release 拒绝错架构及版本，沿用私有树、收据和删除确认。

versions.catalog roadrunner.mac.versions.catalog 按 roadrunner-server/roadrunner 的 macOS 架构、发行号和资产名取 Static，不查 Homebrew。同状态来源图显示 2025.1.15、2025.1.14，仅 Static 和发布链接。

versions.change roadrunner.mac.versions.change 实窗确认后发布 2025.1.15，首次取消移除保留 rr，输入 Force Delete 后只消失受管副本。

static.initial roadrunner.mac.static.initial 同一 Static 进度组件在总量未知时，零字节和已收到 1 KiB 两帧均为 0/179pt，未显示完成。

static.partial roadrunner.mac.static.partial test13/progress.log 可控输入在 25% 时量得 44.5/179pt，100% 为 179/179pt。另核分段下载的业务比例，不把截图当实时网速。

static.cancel roadrunner.mac.static.cancel 共享 managed_zip 的坏缓存仅重取一次，取消不发布。实机 .NET 重挂解压、Zig 取消保留归档分别验证。RoadRunner 本身的安装范围见 versions.change。

tasks.partial roadrunner.mac.tasks.partial 移除取消后文件和状态仍在。再次确认时只清对应受管目录，外部 rr 在重开的项目中仍可启动。公共控制器在退出后刷新失败时保留已完成步骤。

PARITY module.roadrunner RR3 runtime_scan_review APPROVED 789e710b12870325980526b3d12a06c4cbc2a7076a2b184054b70a7d2adf9c8b

### RR4 RoadRunner 预设、文件选择和命令

从 600pt 专属 ProjectEdit 到 L/ProjectEditor.tsx、RoadRunner/Project.ts，Worker 默认，切换 Existing、Octane、Fileserver、Custom 显隐 PHP 与配置。选择配置保留原目录，其它配置不会因同名而丢失。RoadRunnerPresets 三例覆盖换目录与手选、PHP 命令引用、旧绑定和 Windows 路径文本。实机运行核对 Fileserver，Octane 只核控件与生成命令。

service.direct roadrunner.mac.service.direct verify-roadrunner.py 对实际 Fileserver 回读 private-fileserver。换端口后检查原端口关闭，最终停止且可重开。

service.transition roadrunner.mac.service.transition 同项重复派发和晚到状态由 ProjectRuns 与公共回归覆盖。RoadRunner 的具名组检查先启动后停止，失效 ID、移动目录及取消服务标记均不能代启。

service.consumers roadrunner.mac.service.consumers test13/tray 和 groups 从隐藏窗口托盘及具名组启动 roadrunner。同一受控监听器按目录、模块标记、端口和 PID 核实分派，停止后确认回收。

project.runtime roadrunner.mac.project.runtime 项目命令使用 rr serve -c .rr.yaml -w .，配置路径和启动目录来自同一登记，无独立服务 PID 混用。

tasks.owner roadrunner.mac.tasks.owner 切页后任务仍归原项目或包管理器。独立项目与资源复用分别核对，原请求退出后旧代不能写回新状态。

terminal.session roadrunner.mac.terminal.session TerminalProviders 的同号句柄分别绑定 alpha、beta，隐藏的 alpha 退出 17 后仍可恢复状态。同键隔离由 test13/pty 的真实 PTY 分开核对，不推断系统提权已执行。

PARITY module.roadrunner RR4 runtime_scan_review APPROVED 518ee7f87380c3e347302c1b67ade51cf69109a4b1f7af232b7c5ea2c2cae311

### RR5 RoadRunner 配置、快编、启动和进程回收

原版加号即时生成与保存同步由 I/roadrunner_project.rs 和专属编辑器承接。模板、首个地址、只改托管 Worker 的 command、未改不重写、手改冲突及无关字段有正反例。test13/api 在不换版本时删除 .flyenv，快编后 RR 重建而 Ruby 不重建。先核验归属、旧内容与停止结果，冲突时保留外改，这是原版直接改文件与受保护写入的差别。verify-runtime-examples.py 从正式窗口保存、启动、停止，test13/examples 中 3000 的 /health.json、3001 的 /health 与 /json 均返回 200，检查了正文、两个进程槽、pipes 和 max_jobs 64。样例来自相邻仓库本地忽略的 test/roadrunner 与 test/roadrunner-php。固定原版提交不含它们，复核副本输入文件摘要、私有 PHP CLI 和既有 vendor 后，仅用作运行验证，未据此要求 PHP 模块变更。

PARITY module.roadrunner RR5 runtime_scan_review APPROVED 1b5b26fbe0f6974e1d12ece524a81915e0fac50ffdbc2ca983954e3278cea1c6

### RR6 RoadRunner 独立 MCP 和文件消费者

依 mcpToolMetadata.ts、MCPTools.ts、RoadRunner/index.ts 和 Base，以实际 MCP 审批入口核对。I/lib.rs 仅给 macOS RoadRunner 注册 mcp_service，普通行及 Swoole 无此操作。I/roadrunner.yaml 与原文件内容相同。受管 public/index.html 单独作为 -w，保护同一根目录下的项目登记和环境数据。I/roadrunner_service.rs 经租约、程序身份复查及配置只补缺后，从程序父目录执行 serve -c，观察两秒。test13/rr-approval 真实客户端拒绝启动时未写配置及 PID，放行后 127.0.0.1 的 8080 端口返回默认页，拒绝停止仍见原 PID，重启换 PID，停止后两处标记和监听都消失。test13/rr-mcp 另测实际 rr，projects.json、.rr.yaml、roadrunner.pid 均未对外返回。test13/libs 受控两版本可并存，同一路径再启先停，手改配置保留，外来链接不动。显式停止只对核实的子进程发 SIGINT，10 秒超时仍登记，重试再发。宿主退出单独收组。初审中的信号误判、截断丢失和 PID 发布失败已分别按原始退出状态、本次错误日志尾部最多 8192 字节容错读取和非致命记录处理。实际区分 143 与 SIGTERM，版本日志以追加方式保留前次内容。保留已有审批与所有者保护，不按外来标记杀进程，不借启动隐式改动宿主 Brew 链接。

补核 scripts/check-migration.py 和 scripts/test-check-migration.py。I/roadrunner_service.rs 第 27 行直接嵌入 I/roadrunner.yaml，RR6 实现清单同时列入这两个文件，内容均参与指纹计算。仅当 RR6 列有该消费者时，门禁才接受此模板路径。test13/embedded-red 记录先前误拒，embedded-green 中配对通过，只有模板、替换为同目录其他 YAML 或换行为编号仍被拒绝。final14/module.roadrunner 的 55 项自检与迁移记录检查通过。

PARITY module.roadrunner RR6 runtime_scan_review APPROVED 4a72c067968183269fc39d2971f238853d5b466838e748c893f911db534c1649

## 条件组核对

按原版模块入口与实际能力排除下列条件组。项目中的配置、日志和打开文件仍按相应项目行为独立核验。

tool N/A RoadRunner 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A RoadRunner 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A RoadRunner 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A RoadRunner 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

packages N/A RoadRunner 原入口未提供 Homebrew 或 MacPorts 软件包目录，使用专属静态来源。

upgrade N/A RoadRunner 无 Homebrew 升级预览入口，不使用通用配方 revision 及链接冲突操作。

sql N/A RoadRunner 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A RoadRunner 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `RR1`、`RR2`、`RR3`、`RR4`、`RR5`、`RR6`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

`RoadRunner/index.ts` 与 `roadrunner_probe.rs` 从可执行文件目录依次查 `rr --version`、`version`，核对标准错误和标头回退。不同安装按实际程序区分，独立服务开关不进入语言表。核对静态包收据、五种项目预设和已有 `.rr.yaml` 首项更新的正反例，扫描未引入配置写入。独立默认站点仍受 MCP 显式许可、子进程归属和停止超时保护。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 6 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`RR1`、`RR2`、`RR3`、`RR6` 的登记实现涉及共享改动。项目入口未增加独立的 8080 开关。Static 保留单任务和私有归档，核过 2025.1.15 移除和取消。MCP 启动仍调用原版本控制。版本级启停与日志、退出码与信号区分、INT 超时保留原子进程并显式重试的三项回归通过。未启用新的 stop_timeout 分支。真实 8080 回环测试本轮为 ignored，保留原实测边界。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

`RR4`、`RR5` 仅因公共探针回执变化而重算摘要。项目预设及显式加号生成配置仍受项目修订约束，未转入 MCP 默认站点的配置链。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

RoadRunner 的运行时探测、安装包、项目模板、启动与停止仍按原身份处理。项目配置查看器新增按钮，不调用生成或更新 .rr.yaml 的逻辑。首文件及磁盘保护的本轮实窗见 shared-files-2。

仅因共享文件探针回执变化而复核的记录为 `RR1`、`RR3`、`RR4`、`RR5`、`RR6`。原实现和双向观察均未变。

`RR2` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`RR2`、`RR3`、`RR6`。版本命令回退与 Static 目录按既定规则处理。另核独立 MCP 服务的前台进程组、停止和宿主退出回收，保持独立服务与项目权限隔离。详见[公共改动增量后审](../governance-shared-post.md)。
