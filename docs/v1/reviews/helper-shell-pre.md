# Windows 项目环境、PowerShell 与 Git Bash 独立前审

原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，工作区起点 `/tmp/flyhelper.start`。先从原版正式入口、历史和断言独立反查，再读 Rust 固定对象。未读迁移主清单或本轮实现 diff。原版路径以 `src/` 为根，`C/` 指 `src/render/components/`，`LP/` 指其中 `LanguageProjects/`，`W/` 指 `src/fork/module/Tool.win/`。`scripts/` 与 `static/` 从原版仓库根算起。

PowerShell 是项目环境的必要步骤，Git Bash 同轮用普通权限配置。无独立安装按钮或 Git Bash 管理页。

## WSH-01　所有正式入口与共享状态

`render/App.vue:1–10,62–86` → `C/Main.vue:1–16` 侧栏及路由 → 各模块 `Module.ts`、`Index.vue`、`aside.vue`。原版 16 个语言模块均有项目入口，未见 Windows 排除条件。

|组件目录与标识|页签、特殊出处|
|---|---|
|Bun / bun、Deno / deno、DotNet / dotnet、Erlang / erlang、GoLang / golang、Java / java|各 `Index.vue:9–17` 项目为 0，列表与侧栏共用状态|
|Nodejs / node、PHP / php、Perl / perl、Python / python、Ruby / ruby、Rust / rust、Zig / zig|同为 0。Nodejs 经 `projects/index.vue:2–16` 加入 package.json 操作，PHP 有独立二进制映射|
|RoadRunner / roadrunner、SwooleCli / swoole-cli|同为 0，专用 `ProjectEdit.vue` 和预设，快速编辑也有额外触发条件|
|Flutter / flutter|`Index.vue:9–29` 在 General 后的 1，隐藏默认编辑，插入创建与编辑，同时保留公共文件夹新增|

`LP/setup.ts:6–18` 按类型首次创建并缓存 Project，先发 `initDirs()` 后发 `fetchProject()`，两者无串行等待。`LP/ASide.vue:28`、`LP/index.vue:440`、`LP/sort.vue:51`、`C/StartupGroup/class/StartupGroupManager.ts:163–209`、`C/Flutter/CreateProject.vue:525`、`EditProject.vue:533` 都可取得实例。侧栏或启动组可早于项目页。仅同步已有目录。`LP/Project.ts:234–270` 合并同一类型尚未完成的拉取，从 `flyenv-${typeFlag}-projects` 恢复行、prepare、必要时保存修复项。拉取失败 `fetched=false`，finally 释放。项目列表按类型保存，`allDirs` 是实例内副本，持久化键 `flyenv-projects-dirs` 全局共享。项目行的 `saveProject` 发起异步保存，不等待落盘。

## WSH-02　可见动作与事件

- `render/style/index.scss:2656–2685,2739–2777`、`LP/index.vue:1–58,154–171,200–365,440–471`。满高裁剪，`version-manager` 卡片纵向排列，头部左右分组不压缩，正文零内边距，`service-table` 满高、加载遮罩和溢出提示。标题旁小号可清空搜索，trim 后按路径、注释、版本做包含匹配。未激活且该类型总数大于 2 时右侧换锁，24px 图标内缩 2px，右侧授权提示，点击进 `/setup` 的 licenses。正常显示扩展动作和同规格文件夹加号。不能以搜索后的条数解锁。
- 表格路径可打开，链接 300、版本 160、注释、服务 110、操作 110。服务处理中加载，已运行显示停止和重启，空闲显示启动，快编或删除中隐藏该行服务动作。更多图标 22px，深色弹层左上偏左、自动宽、无箭头，13px 图标。顺序为打开、默认编辑（可隐藏）、扩展、仅服务行的终端运行（运行中或处理中禁用）、项目环境、复制目录、日志、非空配置、Windows 下的 PowerShell 和 PowerShell7+、VSCode、PhpStorm、WebStorm、Sublime Text、扩展 IDE、排序、删除。非 Windows 在两个 PowerShell 位置显示 Terminal。
- `LP/ProjectEdit.vue:1–74,374–394,436–471,571–606`。默认 550px 抽屉，遮罩不关，顶部关闭和保存。新建 UUID、服务开、端口 3000、系统版本三字段空、命令模式、无 sudo 和额外环境、终端运行关。路径必填，服务还校验命令或文件、主端口及附加端口。已装选项要求版本与 bin 都非空且 `enable !== false`。PHP 使用 `phpBin ?? join(path,'bin/php')`，与 Windows 命令别名扫描分开。按所选 bin 写版本及根，系统清空。保存回传普通副本后收抽屉，异步初始化继续。
- `LP/index.vue:295–325,498–509`、`LP/config.vue:1–77`、`C/Conf/setup.ts:92–106,134–181,201–222,274–294,315–338`。项目环境打开该项目 `.flyenv`，`fileExt=ps1`，75% 无头抽屉、返回及文件名、Monaco、定位、带脏点保存、加载自定义、另存，提示延时 600ms。缺文件禁用，普通加载，未改不写。保存后清脏，`restartService(true)` 仅对已运行且不忙的模块服务延时 800ms 重启，失败至多再试一次。加载取消无变化，超过 5 MiB 拒绝，加载只改内存基线与编辑区，未再编辑时保存会判相同。另存默认文件名 `apache-custom.conf`、过滤 ps1。手工保存不调用 `setDirEnv`。
- `render/util/Project.ts:11–34` → `W/ide.ts:145–200` 的 `openPathByApp`。普通进程启动可见的 `powershell` 或 `pwsh.exe`，`-NoExit -Command` 进入项目目录，允许加载 profile，返回 code 1 显示错误。与内置终端服务运行、安装时固定系统 PowerShell 隔离。迁移时目录取受信项目行，按参数传递，保持含空格及特殊字符路径的字面含义。没有向前端开放通用执行或提权窗口的依据。

## WSH-03　新增、编辑、删除的成功条件不同

|入口与原版证据|可观察顺序和失败边界|
|---|---|
|`LP/Project.ts:271–294` 默认新增|再次检查条数，锁定显示 `host.licenseTips`。收到结果后创建行并 prepare，等待 `setDirEnv`。false 或异常不插入，ready 或 degraded 都是成功，插到最前再保存|
|`LP/Project.ts:169–216` 完整编辑|按模块选择编辑器。记住原运行状态，等 stop 严格为 true，否则报错并保留原行。合并编辑结果并恢复运行状态对象，prepare、保存，发起 `setDirEnv`。原先运行则另发 start，不等环境完成，环境失败不撤销已存行|
|`LP/index.vue:419–429,511–630` 快编|双击按 id 取行，处理中返回，否则复制。点击行外或备注变更触发提交，未改取消。无效服务端口保留编辑且同轮只报一次。nextTick 按路径取行，重算版本三字段、端口和注释，prepare、保存。原来运行且 bin 或端口改变时先发 stop.then(start)。bin 变化或 RoadRunner、SwooleCli 的任意实际修改才另发 `setDirEnv`。普通注释变更没有安装|
|`LP/Project.ts:84–167`|RoadRunner 与 SwooleCli 有独立预设修复。仅 RoadRunner 在写环境前同步已存在的主配置，普通读取、按 `projectPort 或 3000` 生成，内容有变化才写。此策略不能用于全部模块|
|`C/Flutter/CreateProject.vue:274–275,330,494–549`|`flutterCreateProject` 成功先显示成功消息，勾选加入项目（默认开）且有项目路径才创建非服务行，带所选版本，插到最前并保存，再发 `setDirEnv`，目录缺失还会独立追加、保存和同步，随后关闭。不能套用默认新增的失败撤销|
|`C/Flutter/EditProject.vue:518–547`|`flutterApplyProjectConfig` 成功，按路径匹配，更新版本三字段并保存后异步 `setDirEnv`，成功提示并关闭|
|`LP/Project.ts:319–346` 删除|警告确认后等待 stop 严格为 true，再确认该对象仍在列表，移行并保存。删除第一个匹配目录，保存后只同步清单。不删除项目文件、脚本或任何 profile，取消或停止未确认时保留可重试入口|

原版清单按字符串和实例副本维护，跨类型共享、路径变更及并发有误撤销和残留风险。删除按视图下标，快编按路径回写，重启回调未检查停止结果。保留 Rust 按身份、引用、修订和防重复启动保护。

## WSH-04　业务根、用户目录与启动重试

`main/core/ServerManager.ts:26–28`、`main/utils/RunPath.ts:24–82`、`main/utils/ServerPath.ts:105–147`。记 D 为 runpath，先中先用。

1. 非空 `FLYENV_DATA_ROOT` 调 `resolve` 成绝对路径。相对值会解析，空值继续。
2. Windows 开发态 `resolve(__static,'../../../data')`。
3. 便携态 `PORTABLE_EXECUTABLE_DIR` 下有 `PhpWebStudy-Data` 则用，否则用 `FlyEnv-Data`。
4. 安装态以 E 为 `app.getPath('exe')` 文件路径。A 为 `resolve(E,'../../PhpWebStudy-Data')`，依次尝试已存在的 A、`resolve(A,'../../PhpWebStudy-Data')`，否则 `resolve(E,'../../FlyEnv-Data')`。原版此处分隔符转为正斜杠。

AppDir 为 `D/app`，BaseDir 为 `D/server`，两种运行脚本和清单都在 `dirname(AppDir)/bin` 即 `D/bin`。H 取原用户 `app.getPath('home')`，J 取同一用户 `app.getPath('documents')`，支持重定向、非系统盘、OneDrive。不把 H 拼上 Documents，不取 RunAs 账户路径。J 获取失败或空白只记录警告，仍建数据目录，后续必须安装时才失败。

`render/core/DataDirectoryStartup.ts:9–43` 复用 ready 标志，否则合并 `application:data-directory-retry`，仅 code 0 且 data 严格 true 时置位并释放等待者，结束清空重试。`setDirEnv` 开始与 `initDirs` 都检查。数据目录修复有自己的权限动作，不能将任一项目路径用作新业务根。

## WSH-05　环境文件与授权顺序

`LP/Project.ts:42–57,347–433,486–539`。计时分段包含数据目录、RoadRunner 配置、写文件、保存目录、初始化目录、初始化 hook，日志含模块和项目 id、耗时和终态。

1. 数据未就绪返回 false。先同步专属配置，再写 `<项目>/.flyenv`。新文件系统版本写空串，选定版本按 `binPath`、其 `bin`、其 `sbin` 顺序只取实际存在者，全部缺失则拒绝。每项必须是盘符绝对路径或双反斜杠开头且含服务器和共享名的 UNC，拒绝 C0、DEL 和分号。分号拼接并保留末尾分号，单引号成对转义，整体单引号包裹，美元和反引号不展开。
2. 新文件选定版本时为以下两行，无附加尾换行。已有文件必须严格读取，整体 trim、按 LF 分行，去掉空行和包含该项目标记子串的行，保留其他行。选定版本只在尾部追加第二行，系统版本不追加，LF 拼接。缺目录、读取失败保留旧内容。原版按子串匹配可能误删相同前缀 id，Rust 已有精确匹配保护应保留。

```powershell
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$env:PATH = 'D:\Tools\Runtime;D:\Tools\Runtime\bin;D:\Tools\Runtime\sbin;' + $env:PATH #FlyEnv-ID-sample
```

3. `render/util/NodeFn.ts:239–255,290–304`、`main/core/AppNodeFn.ts:704–763`。直接读写用户文件，Windows 只有 EACCES 或 EPERM 触发 `tools/readFileByRoot` 或 `tools/writeFileByRoot`，仍受原受保护文件范围约束。选择任意外部项目目录不扩大 Helper 根。严格读需要字符串，写需要 true，结构化失败恢复权限错误类型，false 也失败。自动生成失败 MessageError 后抛出，不得继续注册。
4. 记录 `allDirs.includes(item.path)`，新字符串追加。等待 `saveDirs`，再等 `initDirs`，仅成功才等 `ShellInitController.ensure`。后两步任一返回假时仅新加入的授权按 lastIndexOf 移除，重存并重同步清单后返回 false，原有授权不删。初次保存本身抛错走外层 failed 记录再抛出，并非上述返回假分支。已写的 `.flyenv`、配置或用户 profile 没有整组回滚。

## WSH-06　两种清单与终态显示

`LP/Project.ts:295–318`、`C/Tools/ShellInitController.ts:20–130`、`W/index.ts:211–214`、`W/init.ts:108–121`、`W/GitBashIntegration.ts:7–24`。持久化读取出错置本实例空数组并返回 false。缺键返回 true，不创建清单。存在的空数组必须同步以撤销旧项。

- `app-fork:tools/initAllowDir` 解析 Windows JSON 字符串数组，混入非字符串直接失败。每个含 C0 或 DEL 的路径跳过且加一条警告。原始项目目录清单的过滤与版本 PATH 字面量校验是两件事。普通权限递归创建 `D/bin`，先写 `.flyenv.dir` 为 JSON.stringify 结果，失败即停。再写 `.flyenv-bash.dir` 为 LF 拼接再加 LF，空数组也是一个 LF，失败只降级。没有提权重写这两个文件的依据。
- 同步控制器忽略 code 200，终态移除监听。成功的 warnings 按 LF 聚合，与上次不同且非空才提示，干净结果清空目录告警键，提示框自身报错也不使同步失败。同步失败显示 MessageError 并抛出，`initDirs` 转为 false。
- `app-fork:tools/initFlyEnvSH` 由 Tools 全局单例持有，离页仍继续，只合并执行中的调用。开始 running、phase=starting、清空 error。200 将 msg 或 working 设为阶段，终态解除监听。旧成功布尔 true 兼容为 ready、脚本和 Bash 均 unchanged、空路径/配置列表/警告。对象成功更新 lastResult 和阶段，非空警告按 LF 合并且同文只提示一次。这里干净结果不清空上次非空警告键，和目录告警相互独立。
- 失败用 `shared/WindowsHelperState.ts:44–85,111–143` 恢复类型，phase=failed 并保存 error，Helper 不可用由全局流程处理，避免再弹通信实现细节。其他错误 MessageError，返回 undefined。finally 清运行态和 inFlight，后续可重试。各阶段是控制器状态，原版未为它增加进度页面。

## WSH-07　安装路径与授权

`W/init.ts:42–106,123–260` 的 fork 也仅合并进行中请求，两个终态都释放。绝不能将一次成功永久视为所有项目已配置。

1. 发送 `Preparing FlyEnv PowerShell integration`。等待 `EnvSync.sync`，失败忽略。随后当前用户普通权限以固定系统 PowerShell、受控环境、隐藏窗口、`-NoProfile -NonInteractive -EncodedCommand` 检查 `CurrentUser`，仅 Restricted 调为 RemoteSigned。此项成功复用，失败清缓存加警告，下次重试，不提升执行策略。
2. 必需读取 Static 下 `sh/fly-env.ps1`，原资源 `static/sh/Windows/fly-env.ps1`。再读同目录 `fly-env.sh` 并安装 Git Bash，读取或安装失败保留警告和 gitBashState=failed，继续。
3. 发送 `Preparing PowerShell profile targets`。按顺序固定 `windows-powershell` 对 `J/WindowsPowerShell/Microsoft.PowerShell_profile.ps1`、`pwsh` 对 `J/PowerShell/Profile.ps1`。不运行用户 profile 查询，不探测 pwsh 安装，不以文件尚不存在跳过。J 不可用时没有候选，失败发生在可选 Git Bash 之后。
4. 发送 `Installing FlyEnv shell hook with Helper or UAC fallback`。单次 `Helper.send('tools','installFlyEnvPowerShellIntegration', request)`，一对象含 `scriptPath=D/bin/flyenv.ps1`、`scriptBase64` 和 `profiles=[{edition,path},…]`。运行文件名与资源文件名不同。只认 scriptState 及每个请求 edition 对应结果 state 为 updated 或 unchanged。缺结果或跳过均失败，单纯返回 true 不能通过这层。成功返回状态、路径、脚本和 Bash 状态、profiles 与 warnings，有警告为 degraded，否则 ready。
5. `fork/Helper.ts:298–354`、`shared/WindowsPrivilegeOperation.ts:58–68,164–285`。生产 provider 先校验固定动作并取展示快照。安装不属 machineWrite 或 readOnly。先以当前令牌执行，普通成功无需检查 Helper 安装。只有权限拒绝且进程未提升才走已选方式或第一次选择。Helper 先准备再租约内签名 RPC，UAC 独立租约执行，无 Helper 安装依赖。取消、非权限错误、已经提升仍拒绝、已选处理失败都不得自动换方式或自动修复重放。阶段文案和无 provider 的旧分支不能代替该路线。
6. `shared/WindowsPrivilegeReason.ts:47–76,143–150`、`C/Setup/WindowsElevationMethod/Choice.vue:1–60,83–109`。首次选择弹窗宽 `min(640px, calc(100vw - 32px))`、顶距 10vh，遮罩不关，无自动关闭，仅正文滚动。题名、操作本地化、原因侧线、明细按 shellRuntime 和两个 shellProfile 显示目标路径，长路径可折行、ltr、文本插值，不展示载荷。正文先 UAC 后 Helper，设置提示，页脚依次取消、使用 Helper、使用 UAC，关闭时跟随控制器结束请求。

## WSH-08　受保护目标与文件兼容性

`shared/WindowsHelperFallback.ts:442–445,550–577,676–767,943–957,1011–1045,1099–1177,1899–1924`、`helper-go/main.go:897–912`、`helper-go/utils/whitelist.go:141–186,585–642`、`helper-go/utils/windows_paths.go:13–50`。

- 宿主只从 BaseDir、AppDir 的父级去重得运行根，空集合不回退。现代普通和 UAC 直接携带可信根，无需 Helper 安装配置。Go Helper 另读实例的 `allowed-roots`，必要时检查 ACL，要求常规、非链接、至多 64 KiB 文件，空、缺失、不可读或无有效根均不能安装。运行脚本精确等于某可信根的 `bin/flyenv.ps1`，不能凭通用业务根的后代资格写任意子目录。动作请求恰一对象，脚本载荷需合法 Base64，解码非空且不超过 1 MiB。生产调用的脚本字节来自打包资源，不能由页面提供。
- 每个 profile 目标必须是受支持的 edition、父目录名和文件名匹配且 edition 不重复，协议至少一个，正式调用两者齐备。生产宿主还逐项验证在原用户 J 内。Go 按标准后缀、绝对路径、路径链检查，信任宿主获得的 J，不反推用户 HOME，不要求目标 SID 拥有 Documents 祖先。跨账户 UAC、重定向 J 需保持此区分。前端不能自行指定脚本、profile 路径或可信根。
- 正规盘符绝对路径和允许场景的 UNC 与盘符相对、设备路径、ADS、保留设备名、尾点/空格、穿越不同。检查祖先及文件，等待授权后执行时再核验。普通或 UAC 运行脚本禁止重解析点。只有 profile 处理明确允许无 NameSurrogate 的 CLOUD 及 CLOUD_1 到 F 占位标记，junction、symlink、未知标记或查询失败仍拒绝。此例外不扩展至脚本或 Helper 的根配置。Go 路径检查与脚本的原生占位标记特判需分别测，
- `shared/WindowsHelperFallback.ts:1178–1305`、`helper-go/module/tool.go:22–26,228–324,354–409,433–540`。按字节比较脚本，相同不写。profile 默认 UTF-8，识别 UTF-8 BOM、UTF-16LE/BE BOM 并按原编码回写。Go 对奇数字节 UTF-16 拒绝。先去旧两行 `# FlyEnv Auto-Load` 和对应引号包裹的 bin/flyenv.ps1 点加载语句。保留其余用户内容，含 CRLF 则块用 CRLF，否则 LF。
- 标记为 `# >>> FlyEnv shell integration >>>` 与 `# <<< FlyEnv shell integration <<<`。缺半、重复、顺序反向均报错，成对时仅替换块。没有块时非空正文后加两次换行、块及末尾换行。纯空白正文普通/UAC 会舍去，Go 保留。块中 `$flyenvScript` 单引号赋值，路径单引号加倍，`Test-Path -LiteralPath` 为真才点加载。内容未变返回 unchanged。
- 同目录临时文件用 PowerShell provider 按字节写以兼容重定向目录，随后替换或移动并清理临时文件。普通/UAC 先更新脚本再依次读改 profile，第二份标记异常可能已有前序修改。Go 先检查并准备全组变更，再一个 PowerShell 批次逐文件移动，读或标记错误时不启动批次。后续 I/O 错误不保证跨文件原子回滚。

## WSH-09　Git Bash 独立范围及两个 Shell 的加载差异

`W/GitBashIntegration.ts:26–98`。始终只用普通用户权限。H 下 `.bashrc` 加登录文件，按 `.bash_profile`、`.bash_login`、`.profile` 选择首个已存在者，全无则新建 `.bash_profile`。仅 ENOENT 当缺失，其他读取错误导致该配套步骤失败。以 UTF-8 处理，先规划两份 profile，任一含不成对、反序或多组 `# >>> FlyEnv Git Bash integration >>>` 和 `# <<< FlyEnv Git Bash integration <<<` 时都不开始写脚本或 profile。替换仅动块内，无块时原文与块之间空一行，块末 LF。两份都在 BASH_VERSION 非空且存在 cygpath 时直接 source 经 `cygpath -u` 转换的 `D/bin/fly-env.sh`，路径单引号按 Bash 规则转义，无须登录文件先引用 bashrc。无 Git 安装探测门槛。只写有差异的脚本、bashrc、登录文件，依此顺序，任一改变即 updated，全相同 unchanged。后段写失败可留下先前结果，警告，不请求提权。

|行为|`static/sh/Windows/fly-env.ps1:1–45`|`static/sh/Windows/fly-env.sh:1–165`|
|---|---|---|
|接入|全局 Prompt、UTF-8，按 PowerShell 主版本是否至少 6 选择当前目录表达式，保留嵌套提示符|初次注册并调用 flyenv_autoload，重复 source 刷新且不重复注册。Bash 至少 5.1 追加 PROMPT_COMMAND 数组，旧版在已有字符串后换行追加，保留用户 cd、已有处理器和原退出状态|
|授权|惰性缓存同目录 `.flyenv.dir`，UTF-8 JSON，解析失败返回空集合。正斜杠换反斜杠并去尾斜杠，按 -contains 精确目录匹配，不隐含子目录。非空缓存不随文件变化自动刷新|按内容刷新 `.flyenv-bash.dir`，去行尾 CR、跳空行，cygpath -u 确认目录、-aml 取实际长路径大小写，仅完整目录匹配。无效路径在 stderr 提示并跳过|
|项目文件|仅允许目录、有文件且与上次成功目录不同，在用户自己的交互 Shell 读取 UTF-8 并执行原项目环境。青色加载、绿色成功并记目录、红色失败不记成功。应用、Helper 和提升脚本都不执行用户项目内容|只解析 PATH 赋值的数据，支持成对转义的单引号和旧双引号，不执行项目文本。按分号拆分、绝对路径且可转换并存在者入列，跳过无效同伴。后行整组优先，行内顺序不变，仅对注入项去重。仅交互且有可用项时青色和绿色提示|
|切换和撤销|离开不还原旧 PATH，也不清最后成功目录。成功 A 后仅经过未授权目录再回 A 不重复加载|当前目录、列表内容或项目内容变化才重算。先只按上次注入数量移除，保留原重复项、尾部空项和外部编辑。离开、授权撤销、文件不可读清除注入，回到已授权目录重新加载|

## WSH-10　历史与可复用断言

|来源|保留与适用限制|
|---|---|
|原版 `0427fbd8`、`f84aed13`|PowerShell UTF-8、生产权限路由、字面路径和重定向配置路径处理，固定提交的执行分支优先|
|`42dce943`、`b820469b`|安装并发合并、执行策略复用、目标及结果校验、Go profile 验证|
|`c99552df`、`6bc96ed0`|Git Bash 兼容、登录文件选择、路径恢复和安全解析、目录与安装提示分开|
|`scripts/windows-git-bash-test.ts:12–64,66–94,107–218`|临时根带中文、空格、方括号、单引号和美元。验证两份 profile、反序标记、主清单失败短路、次清单失败降级、控制符过滤。真实 Git Bash 另看 `GIT_BASH_TEST_BIN` 或 Windows 下 where.exe git 推导，检查实际运行输出，跳过不可记通过。使用隔离 HOME、CHERE_INVOKING=1、HISTFILE=/dev/null、20 秒限时，覆盖重复 source、大小写、A/B、注入次序、命令状态、login 和 interactive|
|`scripts/renderer-operation-boundaries-test.ts:437–480`|Tools 控制器拥有请求生命周期、六段计时、项目层不直连 IPC、progress 与取消监听、目录警告、Git Bash 禁止 Helper 和提权进程。`scripts/shell-init-test.ts` 是 Unix 路径，不能替代 Windows|
|`helper-go/module/flyenv_shell_test.go:12–163`、`utils/whitelist_test.go:152–186`、`main_test.go:213`|Windows 单文件和批量写、无目标 SID 祖先要求、重定向、幂等、编码往返、旧块替换、残缺及附加标记、对象参数签名。平台跳过项需 Windows 复核|
|历史 `043533fa41973ca81e9bb3863a99314fb637bbe3:scripts/flyenv-shell-integration-test.ts:34–135,137–306`|`885e2c2b` 前旧测试。可继承重定向 Documents、合并、失败撤销、执行策略与内容兼容断言。旧 `EnvSync.PowerShellPath`、直接 UAC 命令长度负例和 nonce 文件校验属于旧执行路径，不能把其中 64 KiB 样例变成现代业务载荷上限，也不能取代现有系统程序定位|

## WSH-11　Rust 起点逆向核查

以下路径从 Rust 仓库根算起。`/tmp/flyhelper.start` 标识相关存量修改有 `src/components/LanguageProjects/Projects.tsx`、`src/modules/StartupGroup/Page.tsx`、`crates/terminal/src/{command,lib,output,session}.rs` 和 `crates/terminal/tests/pty.rs`。以该记录区分存量，不把工作区已有改动计为本轮迁移。

|项|冻结起点的入口与差异|迁移边界|
|---|---|---|
|已存在的 Helper|`helper-go/contract/helper-contract.json:111`、`helper-go/main.go:897` 已有安装动作。对比对象 id，`helper-go/module/tool.go`、`module/flyenv_shell_test.go`、`utils/whitelist.go`、`utils/windows_paths.go` 与原版 `src/helper-go` 对应文件逐字相同，blob 前缀依次 62c01a80、f9b506fe、9ee3a95a、c715cce9|保留窄动作和原断言。仅协议或 Go 用例通过，无法证明正式页面到达该动作、普通权限路径、UAC 或配套 Git Bash|
|模块注册|`crates/application/src/composition.rs:532–551,676–689,1186–1289` 及 `src/app/Composition.ts:146–158` 注册 Node、Python、Go、Java 的项目入口。Bun、Deno 和另九个 interpreter 受 macOS 编译条件限制。PHP 在 unix 范围，`src/modules/PHP/Module.tsx:71,103,301–304,357–389` 项目页限 macOS|逐项验证 Windows 正式入口，未接入列为缺口。注册文本无法证明宿主运行，不按 Helper 任务扩建全部下载管理|
|前端和启动命令|`src/components/LanguageProjects/{Module.tsx:62–110,169–205,lang.ts:29–30,ProjectMenu.tsx:9,137–158,Wire.ts:54–65,ProjectFiles.tsx}` 有项目、配置、终端等入口。`shellPermission` 只接受以 / 开头的错误路径，文案为 zsh，确认后同参数加 shellDirectory 重试。`crates/core/src/language_projects/actions.rs:86–151` 按修订及项目 id 重读登记目录，解析路径后使用 `/usr/bin/open`|保留绑定和复核，Windows 的两种外部 PowerShell 与菜单、授权原因、结果告警均需证明。不可把 macOS 命令、zsh 提示或字符串前缀当 Windows 成功入口|
|路径和保护|`crates/platform/src/paths.rs:44–126` 覆盖根 `FLYENV_POC_HOME` 要求绝对路径，Windows 偏好根为 `LOCALAPPDATA/FlyEnv-Native-PoC`。ServerPaths::for_profile 只在 macOS 默认桌面且没有 POC 覆盖时共享原版数据根，非 macOS 返回 None|偏好根、原版 D、H、J 分别处理。显式私有根、嵌入测试和 POC 隔离不可改真实用户 profile。正式桌面的 `FLYENV_DATA_ROOT` 和便携版仍需核对原版定位，不能按名称把 POC 覆盖等同业务数据目录|
|项目与文档|`crates/core/src/language_projects/{mod.rs:240–247,456–568,579–630,747–764,documents.rs:84–102,240–332,environment.rs:1–114}`。绝对且实际存在目录、canonical、修订、许可、runtime.known、选择快照、私有单文件、外部文件绑定、跨语言锁和精确 id。当前写 zsh export，拒绝路径内冒号。新行写环境失败为 warning 并保留行，完整编辑先提交再同步，项目列表读取触发清单同步|保留数据保护，Windows 需按 WSH-03 与 05 处理写失败和版本语法，不把现有 macOS 新行降级套用到 Windows。应用不得解释执行环境正文|
|授权账本|同目录 `shell/mod.rs:16–29,62–159,181–302`、`shell/profile.rs:5–72`、`shell/loader.zsh:28–85`。私有 `project-shell/directories.json` 记录 module/id 与 legacy 引用，互斥且支持失败恢复。无账本却有非空清单、损坏授权或重复引用拒绝。只接受 Unix 绝对目录，投影是 `project-shell/bin/.flyenv.dir` 的 LF 文本，生成 `project-shell/server/shell/flyenv.sh`。仅 macOS 默认用户根可经确认改 `.zshrc`，用户 Shell 按 chpwd 和规范路径、单链接私有文件判断装载|保留来源、旧引用、移动回收和并发保护。Windows 的两种清单与 profile 安装需另核，不能用已有私有 LF 文件直接充当 PowerShell JSON，不能为写真实 HOME 放宽私有测试约束|

`crates/application/tests/project_shell.rs:33,142,211,245` 覆盖隔离 mac HOME、并发、损坏、移动撤权和确认目录。`crates/core/src/language_projects/environment_tests.rs:49,103,137,175,214,244` 覆盖快编与整编、链接、zsh 引号、跨类型、损坏文档和只读注册。`tests/parity/verify-original-project-shell.mjs:31–73` 固定原版 macOS 脚本并设置 isWindows=false。以上均不能证明 Windows 集成已验。

## 可复现验收与反例

在隔离 Windows 账户、独立数据根执行，正式入口和可控故障分支分开记录动作、权限、文件、通知、中英文同状态截图及未运行项。

|编号|操作|必须观察到的结果|
|---|---|---|
|01–03|从 16 个模块、侧栏、启动组进入，未激活 3 行搜到 1 行，打开更多与环境抽屉，点击两种外部 Shell，另测缺 pwsh|加载仅同步目录。锁按总数。Windows 两项在项目目录打开，失败提示。手存不安装，非 Windows 隐藏两项|
|03|普通新增、整编、快编仅改备注或端口、改版本、删除。对比两种专用预设、Flutter 勾选与否和特殊编辑|符合 WSH-03。整编和删除遇 stop=false 不破坏原行。Flutter 先保存的行不撤销|
|04|遍历 WSH-04 各根、J 重定向或缺失。另以独立 POC 根打开|脚本与清单在 D/bin，J 缺失只阻断安装。Git Bash 配置只动 H。POC 不改 HOME、Documents 或共享数据|
|05|版本路径含中文、单引号、美元、反引号。系统版切到仅有根和 bin 的版本再切回。加入手写行、相似 id，注入缺版本、读拒绝、写 false 和取消|验证转义、尾分号、新旧头行。手写和其他 id 保留，失败不注册。拒绝相对路径、分号与控制符|
|06|依次准备无键、空数组、混合非字符串、控制字符路径。让主清单或次清单目标分别成为目录，重复失败、恢复、再失败|空数组投影 `[]` 和单 LF。主失败不写第二份也不安装，次失败可继续。仅首次新增授权被撤销，旧授权保留。检查两组告警键独立|
|07|两模块同时保存，关闭一页，注入进度、策略失败、Git Bash 失败、缺必需脚本或缺 pwsh 结果，重试|在途安装共用，离页后收敛，策略成功才复用，警告降级允许新增，缺必需项失败不新增。无卡住或重复 Helper 通信提示|
|07–08|分别测普通成功、拒绝后选 UAC 或 Helper、取消、已提升仍拒绝、非权限失败。跨账户和重定向 J 复核。伪造额外根、错误 edition、重复 edition、同名但在 J 外、载荷空或超限、等待期间改链接|普通成功不提示，不自动切换方式，不扩大权限。展示与执行目标一致，拒绝越界。仅 profile 放行受支持 Cloud 特例。验证宿主和 Helper 各自的校验层|
|08|准备多编码、CRLF、旧块及用户前后文，安装两次。第二个 profile 分别放半块、逆序和额外标记|首轮只动受管内容，次轮 unchanged。异常保留错误文件，普通和 UAC 允许前序已写，Go 规划失败不发写入批次|
|09|逐次加入 .profile、.bash_login、.bash_profile，保留用户 cd、提示器、重复 PATH 和尾空项。重复 source，登录及交互切换 A、B、其他目录，原地改文件或撤权|只更新优先级最高的登录文件和 bashrc。状态保留，PATH 不增长，后行优先，缺项可跳过，离开仅撤注入。Bash 不执行正文。另测 PowerShell 缓存和最后成功目录|
|11|两类型同目录，移动其一再删除另一，模拟陈旧修订、目录替换、账本损坏、授权等待后路径改变|保留其他项目和 legacy 引用，失效旧路径不被重新授权。无越权写、未授权启动或误删文件，既有 macOS 断言仍成立|

前审状态为来源与起点核查完成。未运行构建、原测试、实际授权、Shell、GUI 或系统写入。Windows 可达性、真实运行结果、截图、主清单差异裁决和独立后审均待后续验证。
