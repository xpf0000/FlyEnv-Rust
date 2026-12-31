# Swoole CLI 独立后审

审查人 review_runtimes，macOS arm64。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加前审中列明的原有工作区内容。

## 审查依据和边界

按[独立前审](swoole-cli-pre.md)、[原版入口与历史](runtimes-original.md)和[差异处置](runtimes-scope.md)核对。另复查[专属补审](runtimes-supplement.md)。逐项复核起点摘要、工作区变更、实现、[正反向摘录](../../evidence/macos/language-runtime/swoole-cli/parity.md)和[实窗与回执](../../evidence/macos/language-runtime/swoole-cli/checks.md)。签章仅涵盖列出的断言、来源与平台，Windows、Linux 未在这里作实机结论。

从原版 src/render/components/SwooleCli/Index.vue 和 src/fork/module/SwooleCli/index.ts，反查 src/modules/SwooleCli/Module.tsx、App 组合入口、共享模块及 Rust 提供方。文中 L 为 src/components/LanguageProjects，C 为 crates/core/src/language_projects，I 为 crates/modules/interpreters/src。本次核对的专属窗口脚本包括 verify-swoole-cli.py、verify-runtime-pickers.py 与 verify-runtime-examples.py。日志名对应本轮隔离运行记录。

原版渲染与 Native 同状态对照含 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色空项目页，另核 1200pt 的服务首开、设置环境后及版本页。Native 有额外的宿主栏、浮动控件及字重差异，最窄表头的省略位置略异。两端均为两行受控版本且只有 2.10.0 勾选。实包 5.1.8 与 .ini 文件改动另验。来源图为 6.2.5、6.1.7，只有 Static 和发布图标。仅把同一受控记录逐列比较。

独立核验 test13/cache、api、libs、wire、groups、tray 和 pty。缓存记录为可计数的受控命令。托盘与启动组使用同一监听脚本区分模块身份，真实运行时版本另见项目脚本。系统凭据没有作为复现材料，sudo 以交互入口、终端请求、非交互拒绝和受管 PID 边界为准。Static 的零帧与部分填充来自公共组件受控输入，归档命中不计全量冷下载。

## 前审处置与后审结论

### SWC1 Swoole CLI 三页入口、菜单和组控

SwooleCli 的原版项目、服务、版本顺序保留。I/lib.rs 没有为 Swoole 注册独立服务。原 MCP 工具元数据虽含生命周期，test13/runtimes-mcp 实际请求返回没有 provider，不能借元数据或版本文件启动 FPM。

core.entry swoole-cli.mac.core.entry 首个导航动作进入 Swoole CLI Project。专属脚本先等项目添加按钮或已登记行，再切换页签，区别于整窗脚本为截图显式定位项目页。

core.scope swoole-cli.mac.core.scope Module.ts 与 src/modules/SwooleCli/Module.tsx 的语言入口、项目组与包源一致。版本行样本来自受控脚本，真实执行另据 Swoole CLI 5.1.8。

ui.frame swoole-cli.mac.ui.frame 三组项目整窗均保留搜索、添加和空表。800pt 侧栏固定 45pt，1200、1480pt 折回后仍可访问表头。窄列有省略，未把宿主窗口控件算作模块入口。

EFFECT icon swoole-cli.mac.ui.frame 复算 1200pt 选中侧栏行中实际前景，按 2× 密度换算。26pt 设计框，双方文字前景 26×11.5pt，宽字标未横向裁剪。

ui.extras swoole-cli.mac.ui.extras Swoole CLI Project 之后是 Service、Version，来源按 Static 出现。逐项排除了未声明的来源和多余的项目页签。

wire.contract swoole-cli.mac.wire.contract 核对 swoole-cli 注册、公开请求和项目扩展。test13/wire 的 102 个类型与 652 个方法是全表总数，错误枚举和偏移被拒绝。旧客户端与失效代次另据公共层断言。

PARITY module.swoole-cli SWC1 runtime_scan_review APPROVED feae1ea5d08869f8e13fa206f7322ddd95e26529ed4d3c6854b4a1e574d3cbb2

### SWC2 Swoole CLI 发现、探测和缓存及服务表

I/discovery.rs 在受管路径、租约与所有权检查后、缓存读取前补缺，外部安装只探测。swoole_probe.rs 按邻近 ini、裸参数、--version 的顺序。无 ini 时原本重复的两轮也已恢复，no_ini_retries_both_plain_probes_before_version 在第四次模拟成功。缓存包含 ini 身份。test13/libs 的取消与换目录反例保证未完成拷贝不发布，保存已完成的独立文件。原扫描覆盖已有文件的行为依 AGENTS 数据保护改为只补缺。

core.failure swoole-cli.mac.core.failure 移走第一条受控 swoole-cli 后仍从旧行请求环境操作，实际无新链接。恢复该文件再刷新，同一动作才成功。

ui.controls swoole-cli.mac.ui.controls 两个受控行的版本均禁用点击。悬停见 PATH、别名，未见另一个打开命令。目录按钮与三点菜单仍归本行，无服务启停列。

interaction.nested swoole-cli.mac.interaction.nested 在备注输入 do not persist 后按 Esc，文本消失且偏好文件未改。再进路径对话框关闭返回，同一版本仍可操作。

messages.error swoole-cli.mac.messages.error 失联时英文与中文各自匹配提示标签。notice-error 一条，旧 message-error 为零，顶部距 16pt，水平中心差小于 1.5pt。

messages.lifetime swoole-cli.mac.messages.lifetime 1200pt 英文手动关闭、1480pt 中文自动关闭后又观察 450ms，均未重弹。恢复文件再刷新后允许重试。

installations.first swoole-cli.mac.installations.first 1200pt 未预选也未点行，首次自动选择已有合格程序。800pt 保留有效旧选项，1480pt 旧路径失效时不覆盖旧偏好。first 图没有新设蓝勾。

installations.coexist swoole-cli.mac.installations.coexist 2.10.0、2.9.1 是两个受控版本。同一 bin 的邻接 php.ini 变化使已有命中失效。无 ini 时的重复命令及失败后重试另有计数。真程序另据 Swoole CLI 5.1.8。

installations.path swoole-cli.mac.installations.path 操作失效后检查隔离根 command-env/env/swoole-cli 仍不存在，恢复并重扫才建链接。系统 PATH 与应用写入的状态分开核实。

installations.rows swoole-cli.mac.installations.rows Version、Path、Remark、Env、Alias、Action 六列与表头对应。两端均为两行受控版本且只有 2.10.0 勾选。实包 5.1.8 与 .ini 文件改动另验。

cache.restart swoole-cli.mac.cache.restart test13/cache.log 的 swoole-cli 在三个独立进程各枚举两条受控记录，冷、暖、替换后累计调用依次为 [1,1]、[1,1]、[2,1]。

PARITY module.swoole-cli SWC2 runtime_scan_review APPROVED c0614e955b376864d7c374b07b1b46f2aaf8e89c5515c89268fcfa7b152a6308

### SWC3 Swoole CLI 版本来源、下载和受管清理

核对原版 initRuntimeFiles 和 I/swoole_release.rs。test13/companions 的七组回环请求实际经 prepare_companions 计数。两项都存在时零请求，缺一只取一，全缺先 Composer 后 CA，首项 503 仍尝试另一项，单项或双项错误分别归并，成功内容保留。安装使用原有 getcomposer.org 与 curl.se，managed_zip 保留附属项警告并继续验证主程序和收据。原先漏掉的 Composer 权限在私有解包树核对打开句柄后设为 0755。已发布目录扫描不因此联网或重新 chmod。取消、链接、换目录、嵌套歧义都有独立反例。test13/swoole-live 从 18 个候选选出 macOS arm64 的 v5.1.8.0，官方 5.1.8 安装、探测和移除通过。终态 bytes 为 0、sha256 为空，仅作为安装结果。冷请求、取消、缓存和进度按受控矩阵及公共归档测试分别判定。

versions.catalog swoole-cli.mac.versions.catalog swoole/swoole-cli 的发布标记含重打包序号，受管包需能识别唯一目标。没有 Brew 或 Port 面板。同状态来源图显示 6.2.5、6.1.7，只有 Static 和发布图标。

versions.change swoole-cli.mac.versions.change 正式提供方从官方 5.1.8 包安装、探测并移除。嵌套可执行程序的受管路径、权限与收据独立校验。

static.initial swoole-cli.mac.static.initial 同一 Static 进度组件在总量未知时，零字节和已收到 1 KiB 两帧均为 0/179pt，未显示完成。

static.partial swoole-cli.mac.static.partial test13/progress.log 可控输入在 25% 时量得 44.5/179pt，100% 为 179/179pt。另核分段下载的业务比例，不把截图当实时网速。

static.cancel swoole-cli.mac.static.cancel 共享 managed_zip 的坏缓存仅重取一次，取消不发布。实机 .NET 重挂解压、Zig 取消保留归档分别验证。Swoole CLI 本身的安装范围见 versions.change。

tasks.partial swoole-cli.mac.tasks.partial 补缺拷贝被取消时丢弃未发布临时文件，已完整写入的同目录文件仍在。损坏项目列表不拖住版本枚举。公共控制器在退出后刷新失败时保留已完成步骤。

PARITY module.swoole-cli SWC3 runtime_scan_review APPROVED ee5d129c812b96d9499e5336da5e607779caf7a00c9ab6364a65582c22a8e99f

### SWC4 Swoole CLI 六种预设、配置、快编和项目运行

I/swoole_project.rs 查找 bin/hyperf.php、artisan、easyswoole、server.php 的次序与原版相同。L/ProjectEditor.tsx 初始检查已有预设，SwooleCli/Project.ts 按路径追加已存在的配置，重复检查不覆盖手改。SwoolePresets 的三例核对六种命令、旧命令推断、编辑保留及 Windows 分隔符文本。test13/api 验证隐藏端口原值保留与快编重建 .flyenv。verify-swoole-cli 在窗口从 Hyperf 切回 Native，test13/examples 的 5.1.8 执行 server.php，3000 的 /health 返回 200 和指定 JSON，停止后释放端口。相邻仓库的 test/swoole-cli-native 受 .gitignore 排除，已对 server.php 摘要，只作为本地运行夹具。其它框架按命令和预设验证，未推断每个框架都已部署。

PARITY module.swoole-cli SWC4 runtime_scan_review APPROVED d13e04abeef18aabb31e737eaa3915c23759b4092cec29f8249a4c581c8d09fe

### SWC5 Swoole CLI 版本配置与日志、启动和工具消费者

I/lib.rs 将 php.ini、php-fpm.conf、log/php-fpm.log、log/www.log.slow 定位到已核实程序目录。managed_files_roadrunner_and_swoole_only_use_bound_paths 覆盖无绑定、未验证 bin、配置和日志定位，不新建日志目录。C/run/variables.rs 与 terminal.rs 经相同入口读取已选版本，I/swoole_project.rs 只在相邻文件存在且对应值缺失或为空时补齐。test13/companions 以四种文件组合和八种显式值组合验证三项互不覆盖，父目录同名文件不被使用。verify-swoole-cli 从实窗 HTTP 回读 PHPRC、CURL_CA_BUNDLE、SSL_CERT_FILE。托盘实测模块身份、目录、监听及回收，终端核对共享命令生成和会话隔离，未把它们计为三变量再次实测。test13/runtimes-mcp 证明服务能力与原元数据分开，未因列举文件或发起服务查询启动独立 FPM。

service.direct swoole-cli.mac.service.direct verify-swoole-cli.py 从 Native 项目运行 5.1.8，HTTP 返回项目工作目录、ini 目录和两项证书变量。停止后端口可回收。

service.transition swoole-cli.mac.service.transition 同项重复派发和晚到状态由 ProjectRuns 与公共回归覆盖。Swoole CLI 的具名组检查先启动后停止，失效 ID、移动目录及取消服务标记均不能代启。

service.consumers swoole-cli.mac.service.consumers test13/tray 和 groups 从隐藏窗口托盘及具名组启动 swoole-cli。同一受控监听器按目录、模块标记、端口和 PID 核实分派，停止后确认回收。

project.runtime swoole-cli.mac.project.runtime 服务行配置取版本根，项目使用绑定的 swoole-cli 和 server.php。HTTP 看到的工作目录与版本归属分别核对。

tasks.owner swoole-cli.mac.tasks.owner 切页后任务仍归原项目或包管理器。独立项目与资源复用分别核对，原请求退出后旧代不能写回新状态。

terminal.session swoole-cli.mac.terminal.session TerminalProviders 的同号句柄分别绑定 alpha、beta，隐藏的 alpha 退出 17 后仍可恢复状态。同键隔离由 test13/pty 的真实 PTY 分开核对，不推断系统提权已执行。

PARITY module.swoole-cli SWC5 runtime_scan_review APPROVED ec8f312d0f5a8098521e1310ca4dabf971d148dbca41c4d90fba577d1d7ccd45

## 条件组核对

按原版模块入口与实际能力排除下列条件组。项目中的配置、日志和打开文件仍按相应项目行为独立核验。

tool N/A Swoole CLI 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A Swoole CLI 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A Swoole CLI 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A Swoole CLI 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

packages N/A Swoole CLI 原入口未提供 Homebrew 或 MacPorts 软件包目录，使用专属静态来源。

upgrade N/A Swoole CLI 无 Homebrew 升级预览入口，不使用通用配方 revision 及链接冲突操作。

sql N/A Swoole CLI 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A Swoole CLI 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `SWC1`、`SWC2`、`SWC3`、`SWC4`、`SWC5`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

从 `SwooleCli/index.ts` 核到 `swoole_probe.rs`，相邻 php.ini 改动会失效。无配置时两轮 `--ri swoole`、`-v` 后才尝试 `--version`。核对同目录配置、证书及日志关联，重复扫描不应重写已有配置。私有解包校验与受管补缺仍受归属限制，项目各预设保留所选程序及环境。这里只涉及 Swoole CLI，未增加独立 PHP 或 FPM 控制。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 6 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`SWC1`、`SWC2`、`SWC3` 的登记实现涉及共享改动。Swoole CLI 仍依次提供项目、服务和版本。版本页只有 Static，沿用私有缓存、单任务及原 php.ini 探测和修复顺序。核过缓存命中与失效回退，未新增 Composer 或 CA 请求。原 5.1.8 运行和链接拒绝反例仍适用。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

`SWC4`、`SWC5` 仅因公共探针回执变化而重算摘要。六种项目预设与邻近 ini、证书补齐路径仍服从原项目绑定及用户显式环境。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

专用模板、快编、私有安装目录和启动时 ini 与证书的选择未变。文件工具不创建 Composer，也不据此重写 FPM 文件。项目文件另见 shared-files-3。

仅因共享文件探针回执变化而复核的记录为 `SWC1`、`SWC3`、`SWC4`、`SWC5`。原实现和双向观察均未变。

`SWC2` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`SWC2`、`SWC3`。相邻 php.ini 仍参与缓存失效。探测回退、压缩包唯一程序和私有补文件的检查没有改用服务探测或放开外部写入。详见[公共改动增量后审](../governance-shared-post.md)。
