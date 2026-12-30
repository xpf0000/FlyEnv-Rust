# Windows 语言项目与安装行路由独立后审

**部分覆盖，未关闭验收。** 上轮缺少的 12 个语言项目工作区现均能从 Windows 条件注册追到 Rust 的项目和安装接口。配合既有 Go、Java、Node、Python，16 个原版入口均有源码落点。此处只表示入口接通，不能推断每个模块的项目保存、机器变更、运行停止或桌面交互在 Windows 上成功。以下分别记录新增代码、原有保护、复核中修订和仍待处理项。

## 基线和核查范围

- 原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。已核对两个 HEAD、当前工作树、实际 diff 及未跟踪的 `windows_projects.rs`、`windows_installations*`、Windows providers 和测试。起点 `/tmp/flyhelper.start` 的 111 行包括 PHP、Projects.tsx、Rustup 和 StartupGroup 部分存量，未将其全部归因于本轮。
- 交叉查阅[入口前审](helper-project-routes-pre.md)、[Shell 前审](helper-shell-pre.md)、[上轮 Shell 后审](helper-shell-post.md)及[安装来源后审](helper-command-sources-post.md)。原版 C、F、L 分别指 `src/render/components`、`src/fork/module`、`C/LanguageProjects`。新版项目后端简写 LP 指 `crates/core/src/language_projects`。原版 D 为运行根，A 为 D/app。
- 本次是独立静态阅读及现成日志核对，未运行构建、GUI、真实系统授权或改写用户文件。下表的路径为从正式 UI 和声明到宿主的静态核对结果。没有 Windows 实机、同状态截图或完整打包启动记录，用户没有批准延期这些缺项。

## PR01　入口、注册和三类操作

原版 `src/render/core/Module.ts`、各模块 `Module.ts/Index.vue/aside.vue` 与新版 `src/app/Composition.ts`、各 `Module.tsx` 双向核对。宿主 `crates/application/src/composition.rs` 在 Windows 创建共享 shell_access，经 `composition/windows_projects.rs::register` 给 12 个 `Projects<S>` 注入相同授权协调器、授权数量判断与版本缓存。Composer 和 Gradle 单独注册为 Commands，未因此获得项目脚本接口。非 Windows 的已有 provider 另受 cfg 限定。

|正式操作|实际到达的边界|
|---|---|
|新增、完整编辑、快编、移动、删除、配置与手工环境|项目工作区 → `ProjectStore`、`Environment.ts`、`ModuleClient` → 模块自己的 `Projects<S>::operations`、`LanguageProjects` 及所需的专用操作。只有自动环境同步经 `prepare_windows`、清单和必需安装。打开项目列表不改 profile，手工保存环境不触发机器 PATH。|
|服务页环境、更多菜单、别名|安装表与 `Commands.ts` → `application.commandEnvironment/setCommandPath/changeAlias/resumeWindowsCommand` → 已扫描登记行与 `command_env/windows*` → 共享系统权限协调。没有从版本探测直接选择首选 PATH、写机器别名或启动项目。|
|运行、停止、侧栏与启动组|复用项目状态与组控制，能请求 `projectStart` 等方法。但 LP `run.rs::start_registered` 的非 Unix 分支明确返回不支持，项目终端也仍需 macOS。原版 Windows 普通/终端两种运行、变量及 Swoole 默认值、PID 创建身份和受保护停止均未由本包补齐。属于影响真实使用的起点限制，不能据项目接口已注册记为服务已验。|

Bun、Deno、DotNet、Erlang、Perl、RoadRunner、Ruby、Rust、SwooleCli、Zig 走 `languageProjectModule(...windowsInstalled)`，保留项目编辑器、预设、诊断并使用项目和服务页。PHP 走 `commandModule` 的项目扩展，另保留 Composer 与共享 PHP-FPM 安装列表。PHP-FPM 没有另一套项目或启动目标。Flutter 的 `projectWorkspace` 保留通用新增、专属创建和替代默认编辑的操作。共享页面仍按总项目数做授权锁，搜索不能解锁。Windows 隐藏通用和专属编辑器的 sudo，符合原版各 `ProjectEdit.vue` 的条件。

原版 Flutter 先 General 后项目，其他模块以项目为首，原版各有版本管理。Windows 当前 Flutter 首开项目，未带 General、版本及 Android，通用页面未开放原版完整 Static、下载和删除管理、Rustup 或 PHP 全套扩展等邻接业务。此次不把这些独立业务误报为新脚本动作，也不把现有安装行当成全模块 UI 等价。原版 DotNet 额外 VSCode 项、部分专属 IDE 支持及 Windows 运行菜单仍有差距。

## PR02　安装发现和重复刷新

1. 原版 `App.vue`、`core/Module/Module.ts`、`ServiceManager/setup.ts`、`F/Version` 负责已安装列表。新版 `ServiceManager/Installations.ts` 从模块偏好取目录，经 `ModuleClient.scanReport` 和 `application.installed` 用真实 provider 扫描。项目选择与服务表共用同一来源。编辑/快编和服务页会触发加载。PHP 的 `commandModule` 并行加载项目及安装项，项目文档出错不应阻断命令列表。其他工作区先初始化项目，按需补扫。没有证明完全复现原版启动时按可见模块并发预取。
2. `ModuleInstalledItem.ts`、`application/src/installed.rs` 和 `ScanControl` 分别约束在途请求、过期结果、强制刷新和取消。失败行带诊断，不能直接作为已验证安装。原版非 PHP 缺当前版本时优先选首个有效项，通用 `installationTable` 未启用 `selectFirst`，当前没有证据证明这一回退会自动发生。即便选择首项也不应自动写机器 PATH。
3. 原版 `src/fork/util/Version.ts` 及 `Fn.ts` 使用自定义目录、where 命中的实际父目录、A，常规深度 1，A 深度 2。新版 `platform/src/discovery/windows.rs` 用环境快照绝对 PATH 项直接查目标文件，规范化，按模块优先候选再根、bin、sbin，命中即停该子树。目录可按更大剩余深度重访，实际 bin 用 BTreeMap 去重，向上取最近小写 bin/sbin 的父级。首次同版本多路径的顺序不保证与原版倒序去重一致。未验证 where.exe 的当前目录、特殊 PATH、失联目录、超时等效性。
4. 扫描范围为新版根及可见的旧根。Windows `legacy_roots` 包括显式环境覆盖和便携目录两种候选，不完全等价于原版安装态、便携态按优先级只选一个 D。读取旧根不授予写入资格。普通探测用程序父目录、隐藏窗口与刷新快照。程序级 5 秒、Flutter 15 秒和既有总扫描预算与原版 60 秒处理有时序差异。缓存由路径、规则、文件大小和时间、Windows 卷及文件身份保护。仅通过有效性检查的结果才能用于项目或命令。
5. `windows_installations.rs` 维护经验证行，`projects.rs::known` 比较程序规范路径、扫描身份、独立 CLI、模块依赖及复核后的登记版本/根，替换后拒绝继续使用。原版按字符串保存与这些已有身份、修订、兼容保护分开处理。项目特有的自动重查不构成允许从任意前端路径直接启动程序的依据。

## PR03　逐模块双向核对

对应原版 `F/<模块>/index.ts` 的精确行号和正则见前审 PR03。以下逐项核对当前目标与反例。新版 `crates/modules/{php,js-runtime,interpreters}/src/windows*` 中 FILE、MODULE、Source 和 ProjectSource 共同决定能否显示、绑定和发出机器动作。

|模块及 typeFlag|探测、项目与差异|
|---|---|
|PHP / php|搜 php-cgi.exe，用 `-n -v` 找 PHP 版本。服务表保持 CGI 作为键，选择器从同级已核实 php.exe 取 `phpBin`。项目绑定另查 CLI 输出与 CGI 版本一致并防止同一文件冒充。原版 Windows 普通映射在无 phpBin 时用 bin/php，现保护下不会把仅 CGI 的行交给项目。与首选目录、别名是否能提交分别核查。|
|Erlang / erlang|搜 erl.exe，按上两级目录名去首个 erlang-，可为非数字。普通发现不运行 erl。只有本组该项在首选命令动作附带 ERLANG_HOME 和原版的长路径尝试。|
|Bun / bun|bun.exe、`--version` 首个点分数字，未把安装阶段 completions 引入扫描。|
|Deno / deno|deno.exe、`--version` 按小写 deno 标记取值，不取 V8 或 TypeScript。保留格式限制，原版能抓到的任意字符串并非全部可选。|
|DotNet / dotnet|dotnet.exe，先 `--version` 再英文 `--info`，错误退出仍可取 Host。只剩目录名时展示诊断，不授权 PATH 或项目，保留起点的保护，和原版目录名兜底不同。|
|Perl / perl|perl.exe、`--version` 匹配 v 后点分版本，未走 Unix perl5 枚举。|
|Ruby / ruby|ruby.exe、`-v`、ruby 后点分值，排除补丁尾缀。项目保留 RubyMine 目标声明，Windows 打开仍受限。|
|Rust / rust|rustc.exe、`--version`，自定义目录、A/rust 的版本目录、RUSTUP_HOME 或用户 .rustup/toolchains。排除指向 rustup.exe 的代理及硬链接。仅 cargo 不是 rustc。样例用 cargo/bin 下的 rustc.exe，未覆盖所有历史安装凭据及真实工具链。RustRover 同样仅声明。|
|Zig / zig|zig.exe、`version`，取 stdout 原串，包括 dev 后缀和尾 CRLF。原字符串和排序键须分开。|
|RoadRunner / roadrunner|rr.exe，先 `--version`，无有效版本再 `version`。保留专用配置读取、生成、保存及快编入口，PHP 列表与特殊快编见下。|
|SwooleCli / swoole-cli|先 bin/swoole-cli.exe 后根下同名。ini 指纹参与缓存，Windows 保留五次候选，即便没有 ini 也保留原版重复顺序。正常输出中仅 PHP 版本仍可接受。扫描写入另见 PR04。|
|Flutter / flutter|flutter.bat、`--version` 区分 Flutter 与 Dart，备选根、bin、flutter/bin。按 FLUTTER_ROOT、用户四个常用根、自定义根和逆序 static-flutter-* 扩充来源。启动器和 SDK 元数据共同校验。未显式选择 SDK 时取 in_path，找不到则首项，与原版优先 where flutter 的实机选择需对照。|

### 版本排序反例

原版 `src/fork/util/Version.ts:23–59` 用 versionFixed 分段 parseInt 再降序。初审时 `Commands::scan_report_in_batch` 直接按 `Reverse(version_components(raw))`，后者只接受 2–5 个纯数字短段。Zig 的 `0.13.0\r\n`、`0.15.0\r\n` 因尾 CRLF 都没有键，若安装于 app/zig/0.13 和 app/zig/0.15，按 bin 字典序会旧版在前。Deno 和 .NET 预发行也可能被放到更旧的稳定版本后。反例应同时检查原值、排序和可选性。

## PR04　Swoole 文件边界

原版 `F/SwooleCli/index.ts:35–121,149–294` 在版本缓存之前只为 A/swoole-cli 下的实际程序复制 php.exe、写 php.ini 和 php-fpm.conf，未授权扫描时下载 composer、证书或提升权限。新版 `interpreters/src/windows/swoole.rs` 在探测前准备同级文件，`publish` 用当前用户临时文件和 persist_noclobber，仅补缺失项，保留用户改动。相对原版覆盖式刷新，既有副本可能继续使用旧内容，按保护差异记录。初始化出错归到该候选的 issue，不保证复现原版整批置空。

**路径边界反例**　初审时 `discovery.rs::candidate` 先规范化 bin，Windows 可能带扩展路径前缀。原生启动时 `Commands::new` 复制由 LOCALAPPDATA 组成的普通根。若 `initialize` 直接用普通 `data.join("app/swoole-cli")` 做 starts_with，扩展路径与普通路径不匹配会直接跳过，且再比较规范化目录和原字符串也可能不等。mod146 的 macOS 例先规范化临时根，不能验证 Windows 两种表示。修复须在可信目录范围内核对实际路径，继续拒绝跳出的联接、自定义根和旧导入树。

## PR05　保存顺序、重试和专属编辑

- 普通新增仍走 `LP/windows.rs`。先校验授权数量、当前项目修订和版本身份，写配置和 .flyenv，进行临时授权与清单同步，必需安装成功后发布。取消或失败不得新增行，保留先前写入的独立文件。完整编辑先提交，环境失败不撤销已存行。引用按 module/id 维护，删除只撤该引用，不卸载 profile。原版全编停止、重启与原生实际进程所有权之间的差异见前轮，Windows 进程尚不可用。
- 同一 `ProjectStore.run` 忙时拒绝重复写，读取合并在途。全局安装尝试共享，原生票据绑定待处理意图，等待前撤回临时授权，恢复核目录、修订和运行时身份。原版没有前置目录信任对话框，现沿用既有保护。上轮发现的新增取消吞掉次清单告警，当前代码改为独立 `windows_shell_directory_warning` 并由 `WindowsController.shell` 交给目录提示。手工环境抽屉 `ProjectFiles.tsx` 当前 Windows 已传 ps1。上述两项为后续代码变化，未据此补记系统实测。
- 原版权限失败后受限文件根重试、旧数据根优先级、完整进度和返回对象，以及首次确认、重定向用户目录、UAC/Helper 回执等验收要求，仍沿用 [WSH 对照](helper-shell-post.md)。新的 12 个调用者没有让这些共用问题自动消失。

### RoadRunner 与 SwooleCli

- 原版 `RoadRunner/ProjectEdit.vue` 和 `project.ts` 保留 Worker、Existing、Laravel、Fileserver、Custom。新版 `RoadRunner/Project.ts`、`ProjectEditor.tsx` 及 `roadrunner_project.rs` 通过 inspectProject、createConfig 和 save_project_config 处理候选名、端口、命令和主配置，只在允许的预设下生成，已有文件按修订和身份复核。没有把该写入扩展到其他类型。Windows 的反斜杠、扩展目录前缀和自动生成命令仍应实测。前端相对路径逻辑使用正斜杠前缀，从宿主拿到完整反斜杠路径时可能保留绝对命令参数。
- **本轮已修接线**　原先 `Composition.ts` 的 siteVersions 在 Windows 直接返回空数组，导致有 PHP 也无法选择。当前 `createRoadRunnerModule` 独立读取 `phpInstallations()`，从 phpPreferences 和 application.installed 取候选再经 `projectRuntimes(...,true)`，站点仍保留原限制。探针传入的是空列表函数，尚未证明该正式来源在真实页面能显示且保存 Worker 和 Laravel 的 CLI。原版映射未验证版本的行与当前 PHP 保护有差异。
- Swoole 使用 `SwooleCli/Project.ts` 与 `swoole_project.rs` 检测 Hyperf、Laravel、EasySwoole、server.php，保留 Native、PHP Script、Custom 等预设及已存在配置。只读探测和项目环境初始化各有触发点。尚缺 Windows 特殊路径、实际生成脚本及主配置同状态证据。
- **特殊快编反例**　原版 L `index.vue:598–612` 对 RoadRunner 和 SwooleCli 的任意实际快编调用 setDirEnv。初审时 `Projects.tsx` 快编使用默认 fullEdit=false，LP `mod.rs::update_projects` 只检查整编、路径或版本绑定变化，两模块仅改备注或端口会跳过环境同步。应分别验证普通语言同样操作不重装，专用快编保留配置快速更新语义且只发一次安装。

### Flutter

- 专属 `ProjectDrawer/ProjectState.ts` 只经 Flutter 自有操作读、创建、应用配置、按用户输入查 pub.dev。原版 `F/Flutter/project.ts` 有这些调用。Rust `windows/flutter.rs` 以已探测并复核的 SDK 构造命令，`flutter_project.rs` 校验现存父目录、项目名、目标不存在、操作互斥以及配置修订。SDK 的创建、配置、pub 操作属于专属表单，不属于打开通用项目或首选安装行的授权。未发现新增独立联网服务或 Helper 执行 SDK 的入口。
- **专属新增的提交时机**　原版 `C/Flutter/CreateProject.vue:494–549` 先报告创建成功，勾选加入项目时先插入非服务行再异步同步环境。当前 `ProjectState.persist` 走普通 `store.save`，新增等待安装成功才发布。信任/提升取消或脚本失败时已创建目录仍在，项目行可能尚未登记。抽屉用 registration 信号重试登记而不重复执行创建，保留起点修复，但与原版已存行状态不同。编辑会先应用 SDK 配置，再按原 id、路径与修订持久化，安装失败不应重复应用。未勾选、取消、关闭后重开、失败重试均需运行验证。

## PR06　首选命令与别名的真实调用边界

原版 `C/ServiceManager/{base.vue,setup.ts,EXT/store.ts,EXT/alias*.vue}`、`F/Tool.win/{path,alias}.ts` 对照 `ServiceManager/{Installations.ts,Index.tsx,Commands.ts,CommandEnvironment.ts,WindowsPath.ts,AliasDialogs.tsx}`、`application/src/{installed.rs,command_env/windows*,windows_privilege/coordinator/commands.rs}`。

1. 使用 12 种模块各自的安装行，项目列表的 binBin 或自填路径不能替代命令选择。服务表挂载有行时读 PATH，按 bin 处理环境状态和别名。前端 `CommandStore` 共享在途读取、20 秒超时和成功后的 60 秒间隔，写前设置 pending，拒绝同 bin 重入并串行其他命令。部分读取失败保留已确认的别名、绑定、修订和先前 PATH，下一次重读。Windows 点击判断和显示使用不同的候选集合，新版点击也会规范化路径大小写而原版按原始值比较。错误行的可操作性与原版不同，已有身份保护优先。
2. `application.installed` 需要 Ready 和同代次，`command_item` 重查受信安装目录、精确 bin 与独立 CLI 的文件身份。待选择请求仅保留原生计划，按选择标识和修订恢复，提交前复核登记行、目标及别名。隔离根拒绝机器写入。项目 Shell 的普通权限安装优先并非机器 PATH 写入规则。不得从 AliasRequest 的名称或显示路径构造任意可执行程序、解释器或系统变量。
3. 只有主动切换调用 PathPlan。准备期间普通权限处理受管联接，确认 NTFS 范围后创建并复核，其他卷用实际安装目录。原生目录检查继续保护同名普通目录，不递归删目标。重建按已管理证据、原始 PATH 和冲突规则，首个明确冲突才重算。准备联接早于方式选择，所以取消后不应承诺磁盘完全没变。只有启用 Erlang 才伴随已选根的 ERLANG_HOME 和当前用户尽力设置 LongPathsEnabled，不另开提升。PHP 仅在启用并提交后按模板和现有 DLL 准备 ini 与 CA，失败只诊断。未将 HOME 或 ini 扩展到其余模块。
4. 用户明确新建、改名或删除时，普通权限操作受管 .bat。保留名称、保留字、跨模块冲突、已有文件内容及链接检查。命令行引用实际程序，传递 %*，PHP 通过 CLI，12 个模块未增加 Composer 专属解释器选择。百分号转义与关闭延迟展开是现有字面值保护。别名路径回显、复制和定位须与实际文件后缀分开验收。
5. 提交先设置 FLYENV_ALIAS，刷新缓存，再按快照加入或保留 %FLYENV_ALIAS%，最后结算本地索引。删除仍走同类系统动作。首步已提交后若后续失败，由 `Notify` 在结算时发环境通知，不能把失败当作全部撤销。机器写入成功后重读失败不会自动重发写入。真实 UAC 取消、两次冲突、失联回执与系统广播仍缺本轮 12 类行实机证据。

## PR07　逆向审查和阻断归因

|来源|本轮边界及证据不足|
|---|---|
|新增暴露面|12 类把已有安装表、项目接口及模块明确的 inspect/create/config 操作接到 Windows。未找到通用执行、任意注册表键、扫描即写机器 PATH、普通 Bash 交给 Helper 或随项目注册任意联网安装的新增入口。Swoole 受管文件、PHP 首选后 ini、Erlang 长路径、Flutter 显式 SDK 与 pub.dev 操作另有原版依据。|
|保留保护|许可、目录信任、私有根隔离、身份和修订、同名别名防覆盖、.NET 目录提示不授权、Rustup 代理排除、PHP CLI 与 CGI 分离、Flutter SDK 元数据、避免重复创建。保留保护产生的可见差异都不能冒充原版一致。|
|可修复项|复核中已看到 RoadRunner/站点的 PHP 数据来源分离，尚缺真实选择复测。排序、Swoole 普通根与扩展路径、两种特殊快编、Flutter 创建后的登记顺序已反馈主线。以本次快照列为待独立复核，后续修改或预期测试不提前计为通过。|
|起点及共用缺口|非 Unix 项目监督/终端、旧根与旧授权兼容、部分 IDE、受限环境文件权限回退、完整 UI 和状态回显。跨页、启动组、重复点击、失败撤销的共用测试不能证明每个新消费者。|
|独立邻接业务|Windows 的完整版本管理、包管理、Rustup、Flutter General/Android、PHP 管理暂未由本工作包齐备，不用这些入口缺失阻止对已接脚本、PATH、别名的独立核验，也不能将它们计作已迁移。|

## PR08　实证与复验

历史断言按前审列出的 Rustup 目录、纯 .NET Runtime、RR/Swoole、Flutter、where 超时和探测缓存、Windows 本地优先级和冲突边界对照。旧测试对 Unix 别名和版本下载的成功不等价于 Windows 机器变更。以下均为复读主线已有记录，未自行重跑。

|证据|实际覆盖|
|---|---|
|`/tmp/flyhelper-cross146.log`|Windows 交叉检查终行 Finished dev，含 manifest 警告。无启动和运行结果。|
|`/tmp/flyhelper-mod146.log`|6 个 interpreter、2 个 js-runtime、2 个 PHP、3 个发现测试，共 13 个通过。macOS 临时目录可执行替身，覆盖参数、版本、文件替换、PHP CLI/CGI、Rustup 硬链接、Flutter 元数据、Swoole 补缺和目录搜索。Erlang 特意不执行。注册操作名被枚举，未在这组测试中真正触发每种项目的系统授权。|
|`/tmp/flyhelper-phpui146.log`|PHP 可见性、CLI 与 FPM 分组的脚本通过。未证明 RR 二级下拉框有 Windows 已装 PHP。|
|`/tmp/flyhelper-nsh146.log`|原生检查和构建完成。|
|`/tmp/flyhelper-wcmd147.log`|3 项 NSH 测试通过。重点为 `tests/ui/WindowsCommand.test.tsx` 的第三项，使用 1200×800、英文、Windows 平台模拟，`WindowsCommandProbe.tsx` 直接装配真实模块工厂，逐一打开 12 个页面，查新增、服务/项目页签、无版本页签和 Flutter 专属新增。它没有逐一点击服务页、填表保存或请求 UAC，RR 传入空的 PHP 函数。另两项为模拟 PHP 行在 PATH 不可用时复制别名和 Node 版本状态，均不能代替新模块端到端操作。|

**下轮可复现动作**

1. 在真实 Windows 账号以普通根和扩展前缀表示同一目录。试 Swoole 的受管、自定义、前缀相似、重定向和已有编辑文件，验证补缺、五个候选和无额外下载。加入 Zig 双版本 CRLF、.NET Host/目录提示、Rustup 代理与真工具链、仅 PHP CGI 及 CLI 版本不匹配。
2. 从正式侧栏或启动组先进入，再打开各项目。RR 在 PHP 未先打开时选 CLI，检查 Worker、Laravel 和主配置。分别对 RR、Swoole 和普通语言仅改备注、端口，核对安装次数、清单与文件。Flutter 比较勾选、未勾选、取消、失败重试和重开，确保不二次创建且登记结果与原版对应。
3. 两模块共享一项目，在途换页、同 bin 连点、取消首选方式、替换程序、主/次清单拒绝、修改授权、删除最后引用分别留证。确认无任意根写入、无跨类型撤权、失败后可重试、无重复提升。
4. 逐模块从服务表环境列与菜单执行添加、移除、别名增改删，校验 HKLM、NTFS/非 NTFS、旧 PATH、自定义根、通知和重新启动。保留真实 Windows PowerShell、pwsh、Git Bash 运行结果，以及原版和新版相同数据、语言、主题和尺寸的完整窗口、抽屉、提示及失败态截图。

在修订项和上述真实平台证据补齐前，本包只记 **入口静态接通、部分隔离回归通过**。

## 第二次独立复核　PR03–05 的五项修订

本节更新上文及 PR07 的初审时点。基线不变。重新核对实际源码、未跟踪 provider 与夹具、对应 Vue 入口和旧版原生路径。只复读已有日志，不新增系统动作。**Zig 反例已有回归，Swoole 根目录匹配、RoadRunner 的 PHP 接线及 Flutter 登记顺序有针对性修订。Swoole 特殊快编漏接已由实际 provider 反例复现并修复。UNC 证书路径仍待复核。**

### 1　版本顺序

`crates/core/src/windows_installations.rs::display_version` 按点分段，取前导数字、补零并去尾零，降序使用此显示键。探测结果、选择和授权依然使用原值。与原版 `Version.ts` 对本次反例的排序一致。core148 覆盖补零、后缀与严格键分离，mod148 的 `zig_newest_first_preserves_the_complete_probe_result` 用两个实际启动器替身验证 `0.15.0-dev.20+abc\r\n` 在 `0.13.0\r\n` 之前，行内原值未截断。未宣称同版本来源顺序、所有异常字符串均等价。

### 2　Swoole 目录匹配

`Commands::new` 仍先取得受管目录，再规范化保存应用根，与 `discovery::candidate` 返回的真实 bin 处于相同命名空间。初始化继续限于受管 app/swoole-cli，保留对程序、父目录、受管根的复核及不得覆盖已有文件的保护。mod148 新增 Unix 例以 `app/..` 作为入口，故意让程序无法成功探测，仍能在探测前补 php.exe。原有外部根、相似前缀、保留已编辑文件的例仍通过。它没有验证 Windows 盘符、网络共享和 junction。

另有独立反例。首次复核时 `windows/swoole.rs::initialize` 在生成 php.ini 的两项 CA 路径时仅移除扩展前缀，扩展 UNC 路径会变成以 `UNC\server\share` 开头的相对文字，丢失网络共享的双反斜杠。原版 `F/SwooleCli/index.ts::runtimeIni` 使用同目录 cacert.pem 的实际路径。应验证转换后的普通盘符和 UNC 均为绝对路径，继续保留扫描不下载证书、不向自定义或旧根写入的限制。

### 3　RoadRunner 的 PHP 下拉框

当前 `Composition.ts` 的 `phpInstallations` 从已保存自定义目录读取安装行，`createRoadRunnerModule` 经 `projectRuntimes(rows,true)` 传给 `launchPresets.secondary`。编辑器调用 `secondary.versions()`，Worker/Laravel 可显示选项。Windows 站点的 `siteVersions` 仍独立返回空数组。未见重复注册 PHP、改动现有站点权限或把 CGI 当 CLI。wcmd150 的十二模块探针仍向 RR 直接传空函数，未验证真实 PHP 列表或保存生成的配置。这一项仅确认源码接线。

### 4　两类特殊快编

原版 L `index.vue:580–612` 对 RR 和 Swoole 的实际修改均调 setDirEnv。当前默认关闭 `sync_quick_edits`，开启后 LP `update_projects` 对已有行也同步环境，配置保存仍使用 Quick 语义。core148 的 `preset_quick_edits_refresh_the_shell_without_replaying_a_full_configuration` 验证手工开启与关闭时仅改备注的安装次数，且只保留一份授权。它给模拟 Profile 手工设置开关，并不实例化两个实际的 ProjectSource。

首次复核发现 `interpreters/src/windows.rs` 的 RoadRunner::prepare 已开启，`interpreters/src/windows/swoole.rs` 的 SwooleCli::prepare 仍只挂行预处理。`/tmp/flyhelper-red154.log` 新测试确认 Swoole 的备注已保存，但删除后的 .flyenv 未重建，断言实际 false、预期 true。

现两个生产 provider 都调用 `with_quick_environment()` 后再安装各自行预处理。`/tmp/flyhelper-green154.log` 同一测试 1 项通过。`windows/tests.rs` 逐项创建真实 Projects<Ruby>、Projects<RoadRunner>、Projects<SwooleCli>，经已注册操作登记、移除 .flyenv，再以 fullEdit=false 仅修改备注，验证 Ruby 不重建而后两者重建。该测试运行在 macOS，未注入 Windows 安装器。结合 core148 能核实开关接线和独立的模拟安装次数，不能据此声称真机 profile 更新、端口修改或实际重启已验。cross148 早于本次补接。

### 5　Flutter 非服务行和独立提交

- 原版 `Flutter/CreateProject.vue:494–549` 先告知创建成功，再按勾选插行、异步设置环境。现 `ProjectState.ts` 仅在 Windows 专属新建时提前提示创建成功。勾选后经 `ProjectStore.registerCreated`、`saveEnvironment` 调 Flutter 专属 `registerCreatedProject`。未勾选不进入此登记，编辑和通用新增仍用普通 saveProject。Windows provider 独立注册此方法，Flutter Wire 和 contract 已更新。非恢复请求拒绝已有 id 和服务行，普通保存不能以 fullEdit 选择该提交顺序。方法依赖模块内专用调用及既有项目校验，未见原生 SDK 成功凭据绑定。
- 目录信任仍是写入前的保护。未确认时返回 shellPermission，拒绝确认不会登记，已创建目录仍在。确认后在项目锁和原修订下先写登记文件，再用新修订准备环境。后续环境失败返回 `environmentError` 和已登记行，收到首次方式选择时撤回本次临时引用，取消只结束安装。core148 覆盖拒绝服务行、等待时已能重读行、撤权、取消不改修订、票据二次使用失效和安装失败保留行。此前普通新增未发布、失败不落行的反例也仍通过。
- 这是两个独立提交。SDK 创建、登记、安装不构成整体原子事务，成功写登记后不因环境失败抹除项目。登记遇冲突时保留 registration，刷新快照再试登记，不重跑 SDK。wcmd150 的实际 ProjectState 与 ProjectStore 配模拟客户端，检查前置成功通知、环境失败保留行和冲突后 `SDK → register → reload → register → created → close`。真实 SDK、首次目录拒绝后的操作、进程中断、二次打开、跨页以及 UAC/Helper 的最终系统写入均未实测。新版抽屉仍等登记结果再关闭，原版异步时序未完全等同。

### 复读的新增证据

- `/tmp/flyhelper-core148.log` 12 项通过。`mod148.log` 同前缀，8 项 interpreter、2 项 JS runtime、2 项 PHP、3 项发现测试，合计 15 项。后者与 mod146 多数重叠。
- `/tmp/flyhelper-cross148.log` 交叉检查有 manifest 警告，终行 Finished dev。wire149 记录漂移负例和 84 个 DTO/枚举、647 个方法匹配，不能替代新旧客户端或真实用户流程。
- `/tmp/flyhelper-wcmd149.log` 5 项中 3 项通过，两个 Flutter 用例均在等待预期文本时超时，保留此失败。wcmd150 重跑 5 项通过。当前夹具检查通知和提交顺序，日志不足以证明失败原因或生产窗口的视觉一致性。
