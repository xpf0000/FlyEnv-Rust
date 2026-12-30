# 帮助程序独立前审补充 · 端口、登录启动与 Windows 命令环境

审查人为 `/root/helper_integrations_pre`。2026-12-28 在 macOS 独立读取原版 `../FlyEnv` 的 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，再查 Rust 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。两仓库 HEAD 与给定值相同。原版工作区干净。Rust 工作区已有改动，本报告的新版判断限于该提交的 Git 对象。未查当前实现 diff 或其他审查清单。以下源码相对原版，标明 Rust 的条目例外。

检索使用固定提交的 `git grep`、`git show`、`git log -- <路径>`、`git log --all -S <动作>`，从注册表和渲染入口追到真实执行，再反查调用者。以下为前审范围、实现依据和回归输入。本轮只读源码及测试，未启动原版、构建、截图、执行系统动作或运行用例。

## 一、先分清正式入口

| 用户动作 | 会到达帮助程序的条件 | 保持独立的行为 |
| --- | --- | --- |
| 工具箱 → 开发 → Port Kill，查询端口 | Linux 通过 `tools.getPortPids` 只读查询，再用普通进程表补树 | macOS 普通 lsof，Windows 普通 PowerShell。三端的表格结束选中或全部均按 PID 快照执行 |
| 工具箱 → Process Kill，按关键字查进程 | 未发现该查询依赖帮助程序 | 共用工具控制器、普通按 PID 停止及 Unix 显式 sudo 终端 |
| 原版 AI 启动故障处理，识别特定端口报错 | Linux 复用只读端口查询，Windows `tools.killPorts` 普通尝试遇权限拒绝才授权 | 仅原 AI 任务匹配到特定报错后执行。正常启动、服务停止、端口占用预检和 Port Kill 按钮均不可照搬此动作 |
| 设置 → 基础 → 登录自启 | Windows `tools.setAutoStartWin` 普通尝试遇权限拒绝才授权 | 与应用内自动启组、帮助程序任务、最小化开关分开。macOS 和 Linux 各自有无帮助程序的登录项实现 |
| 安装行切换环境、移除、别名，工具箱保存系统环境，Flutter 的 Android 平台工具加入 PATH | Windows `tools.setSystemPath`、`tools.setSystemEnv` 属机器写，已提升直接做，普通进程按选择授权 | 查询不安装帮助程序。各模块先准备目标，自己负责成功后的缓存、刷新、状态与失败展示 |
| 语言项目设置目录环境 | Windows `tools.installFlyEnvPowerShellIntegration` 先普通，权限拒绝才授权 | 项目文件、允许目录和 Git Bash 各有独立边界。单独安装、修复或体检帮助程序不写用户 shell |

共用入口在 `src/fork/Helper.ts:321–352`、`src/shared/WindowsPrivilegeOperation.ts:53–284`。正式 Windows 权限提供者存在时先进入共享权限路由。普通成功即返回，已提升失败和非权限错误直接传播。显式机器写还包括系统根证书信任及数据目录恢复，登录项和 shell 集成没有该例外。普通成功不读帮助程序密钥、不验活、不要求选择。授权前从主进程提供的根、原用户身份和已验证业务参数生成动作及原因。UAC 不依赖帮助程序。选择帮助程序时先准备，再在租约内发签名请求，不能静默换方式。读操作例外有固定动作名，禁止把未知写入结果按可重放读取处理。

`src/shared/WindowsPrivilegeReason.ts:116–166` 分开显示 PATH 增删、顺序、变量、运行时和 profile 目标、登录任务启停和程序位置、去重端口。脚本和文件正文不进入原因。只有动作名或选择界面词条不能证明存在业务调用。

## 二、端口查询与结束进程

### 工具箱页面和状态

1. `src/render/core/AppTool.ts` 按各 `Tools/*/Module.ts` 的 index 排序。主工具箱在 `Tools/Module.ts` 的 asideIndex 为 21。`Tools/Index.vue` 外层 p-5、卡片内 p-3，左树 w-60、行高 30px、默认展开。收起后宽和 padding 归零并平移 -240px。内容区 p-4，浅色 slate-100、暗色 gray-800，上方依次折叠、主页、搜索建议和添加。工具插槽保留收藏，主页和搜索同样能进。
2. `Tools/PortKill/Module.ts` 归 Development，index 5，图标 `portkill.svg`。相邻 `ProcessKill` index 6，图标 `process.svg`。二者的 `Index.vue` 从标题、like 插槽、自动完成、搜索按钮到操作行和卡片树表顺序一致。`src/render/style/index.scss:1833–1885` 设置主区撑满、下边距 0、搜索附加按钮无圆角，表区上留 30px、卡片上留 20px、body 内边距 0，表格文字可选。
3. Port Kill 使用 `v-model.number`，固定占位 `Please Input Port`。进程名用 `util.inputSearchKey`。点击、change、选历史项和 clear 分别驱动查询。空值禁用搜索，查询中加载。历史 `render/store/searchHistory.ts` 用 `flyenv-search-history-key` 分 port、process，去重置顶，正常最多 10 条，忽略大小写双向包含。查询前加入，进程名历史 trim，实际查询保留原字符串。清空输入同时清行、查询记录和错误，不删历史。
4. 操作行为结束选中、红色结束全部、仅 Unix 有且默认关闭的 sudo。无行或查询、停止中禁两按钮，未选再禁选中，停止期间禁 sudo。树默认全展开，以 PID 定位。勾选列 55，PID，非 Windows 的 User 110，COMMAND。进程名页 PID 固定 240，最后列标题 Command。两种停止分别使用 `base.killProcessConfirm` 或 `base.killAllProcessConfirm` 的警告框，在弹框前固定 PID 和 sudo，取消无动作。全部取完整平铺项，含子项。
5. `Tools/ProcessControl/Controller.ts:13–140` 每工具单例拥有查询、行、错误和停止。重复相同请求共用在途查询，改值仅追最新代次，旧结果及旧错误丢弃。收取响应 code 200 继续，终态退订。仅数组可作成功查询，递归按 PID 去重，再按 PPID 建树。真正空结果分别提示 `base.portNotUse`、`base.processNotFound`。查询失败清行并显示实际错误。停止中重复操作共用同一请求，严格 true 才报成功，之后使停止前结果失效并刷新当前查询。刷新失败独立提示，不撤销已完成的停止。

### 从端口到进程归属

- 正式 Unix 工具 `src/fork/module/Tool/process.ts:42` → `src/shared/Process.ts:328–393`。先验证 1–5 位十进制且值 1 到 65535。Linux 固定只读 `tools.getPortPids`，原版原因是同 UID 带绑定能力的进程也可能隐藏 fd。签名端 `src/helper-go/linux.go` → `module/tool.go:947` 使用绝对路径 `/usr/bin/lsof` 和固定参数，查询包含 TCP、UDP 等归属，不收窄到 LISTEN。macOS 直接普通 lsof。仅退出 1 且 stdout、stderr 都空可认无匹配，缺程序、访问失败、成功空输出和坏行保留错误。
- 有候选再取完整进程表，`Process.ts:37–68` 和 `Process.unix.ts` 指定普通 `/bin/ps`、C/UTC 创建时间、15s、16 MiB。按完整相等 PID 扩展根及子孙，创建时间排除重用 PPID 的旧子进程，跨根去重。禁止使用 PID 数字在任意命令行里做模糊查找。
- Windows 注册的是 `src/fork/module/Tool.win/process.ts:45–73`，导入 `src/shared/Process.win.ts:219`。端口先做同样范围检查，用受信任系统 PowerShell 查本地 TCP 所有状态，2 MiB 输出上限。JSON 标量或数组，过滤 TIME_WAIT 可能的 PID 0，拒绝非数字，去重。仅有候选才取严格进程表并精确补树。此入口不会进入 `Process.ts` 的 Windows 兼容分支。按关键字查询也走普通进程表。两端传 false 进行不分大小写的 COMMAND 包含匹配，PID 或 PPID 取完全相等，递归收集后代并去重。不要将关键字搜索语义用于端口建树。未找到本轮范围之外调用通用 `fetchProcessPidByPort` 的正式服务启动入口。

### 三类停止必须分别核验

- 工具箱普通动作调用 `killPids`，两平台模块都转 `ProcessKillStrict`。Unix 逐项按用户权限发送信号，保序去重，非法 PID 单项失败，已不存在可幂等，权限等错误聚合。Windows 使用 `WindowsTaskkill`，失败可见，不能偷偷再走 UAC、帮助程序或第二个停止通道。
- 显式 sudo 由 `Tools/ProcessControl/SudoKill.ts` 持有，Windows 不可选。只接受十进制正 PID 2 到 2147483647，非法项警告，无有效项拒绝。去重后的 PID 集合相同共用，其他集合在忙时失败。固定系统程序、固定参数和 XTermExecDialog，保留直接执行、实际退出码及成功文本。关闭前先标取消，再等挂载完成，收回已创建 PTY，最后销毁。stop 本身令 send 解锁不能冒充执行成功。回收失败另告警，已成功执行不受影响。此路径不赋予常驻帮助程序任意 root 信号能力。
- 原 AI 任务经 `render/components/AI/key.ts`、`Chat/tool.vue:145–163` 进入 Nginx、Apache、MySQL、MariaDB、Memcached。具体匹配在 `Fn/{Nginx,Apache}.ts` 和 `Task/{Mysql,Mariadb,Memcached}StartFail/index.ts`。Nginx、Apache 及 MySQL 部分表达式匹配明确的错误 48，MariaDB、Memcached 另有固定报错文本。MySQL 的另一个 PID 分支调用 `killPid`。平台有菜单不能证明所有系统文本都能匹配。只在对应任务中去重端口、调用 `Fn/Util.ts:4`、尝试再次启动。原 AI 包装器收到 IPC 回调即返回 true，未检查业务 code。这里有误报风险，不能据此给普通服务附加自动清理。
- Unix `Tool/process.ts:11` 逐端口去重，查询后按普通权限严格结束返回 PID，聚合各端口失败。Windows `Tool.win/process.ts:75` 使用专属 `tools.killPorts`。在 `WindowsPrivilegeOperation.ts:69–165` 固定最多 256 个有效端口、仅 TCP Listen，授权前采集去重 PID 和创建时间，拒绝访问才尝试严格 CIM 创建时间及路径，证明不足即失败。执行端 `WindowsHelperFallback.ts:1968–2068`、`helper-go/module/tool.go:761–906` 复查监听者与相同来源身份，拒绝替换者，不扩大到后代。空目标可幂等。仅明确权限拒绝进入选择，查询失败、身份失败或未明结果不得触发另一轮结束。

### 端口验收反例

先在隔离系统用带绑定能力与不带能力的普通用户进程占不同端口，观察同 UID 查询、释放变空和错误诊断。测试端口 0、65536、非数字、无 lsof、退出 1 有 stderr、坏进程行、相同数字只出现在命令参数里、父 PID 复用和重复子树。再测 Windows TIME_WAIT、非监听连接和权限等待期间换监听者。界面测快速输入 A→B→清空、迟到 A 失败、确认中换选中项、关闭后重开、终端挂载中取消、停止成功后刷新失败。仅在隔离环境以本次创建的目标验停止，不操作用户真实进程。

## 三、Windows 用户登录自启

- 原入口 `src/render/components/Setup/Common/Windows.vue:18–25` 第三行左栏为 `AutoLanch`，右栏是 `AutoStartService`。相同左右关系见 `Linux.vue:20–23`、`macOS.vue:28–31`。保留原拼写 `AutoLanch` 以匹配文件和库存。后续行先 AutoHide 和 TrayStyle，再 WindowsElevationMethod 和空栏。
- `AutoLanch/index.vue:1–61` 顶部标题 plant-title、水平居中 gap-1，`setup.autoLaunch` 后为 12 × 12 的 question.svg，上方自动宽度浮层 `setup.autoLaunchTips`。下方 main reset-pass 放受控 el-switch。读取 `setup.autoLaunch ?? false`，没有额外确认或初始 Windows 任务查询。只有 macOS 挂载后读系统登录项同步内存值。
- 写入动作 `app.setLoginItemSettings({ openAtLogin })` 经 `main/core/AppNodeFn.ts:378–407` 从应用取自身可执行文件路径，仅调用 `tools.setAutoStartWin`，参数为布尔、固定名称 `FlyEnvStartup`、可执行路径。成功必须收到严格 true 才改配置并 saveConfig。开启和关闭均可能被拒绝，失败保留原开关并显示 message，经 IPC 带回 errorCode，兼容旧字符串。未见允许先改偏好、申请失败再假定系统已停用。
- 原用户 SID 由 `WindowsPrivilegeOperation.ts:69` 在授权前采集。普通令牌先试，成功无选择及验活。创建、删除都可触发权限拒绝。按选择进入 UAC 或已准备的帮助程序。不得以 SYSTEM 或代输管理员代替目标用户。原版 UAC `WindowsHelperFallback.ts:864–891,1415–1460` 与 Go `helper-go/module/tool.go:1121–1175` 都禁止业务动作修改安装器的系统任务。任务必须限 FlyEnvStartup。程序绝对路径和名称受白名单及业务根约束，不接受界面指定任务名、SID 或任意程序。UAC 旧校验器接受的可执行文件名为 electron.exe、flyenv-helper.exe、flyenv.exe、phpwebstudy.exe。若新版产物名不同，需核验可信应用自身身份，不能借此允许任意 exe。
- 启用使用 Task Scheduler 登录触发器 9，原用户 SID 同时作为触发目标和 Principal，交互登录类型 3，RunLevel 0，ExecutionTimeLimit 为 PT0S，允许电池供电，注册标志 6。删除走受信任系统 schtasks，非零退出是失败。原 Go 仅在删除时查 schtasks，UAC 脚本在分支前查。保留各实现真实分支证据。macOS 由应用本身的登录项 API 设置，Linux 用用户目录下的桌面启动文件，二者不属于 Windows 系统任务。
- 复核普通权限可完成、拒绝后取消、管理员直接完成、帮助程序不可用、关闭时 schtasks 非零、切换授权偏好与登录项独立、登录触发后实际以原用户身份启动、重启后偏好与系统任务一致。系统成功与偏好保存失败是两个阶段，不应重复派发任务。此项不承担自动启动服务的等待或轮询。

## 四、Windows 安装行 PATH、别名和工具箱环境

### 可见入口与权限边界

1. `src/render/components/ServiceManager/EXT/store.ts:98–123,181–293` 由实际安装项决定操作。每个 bin 的重复切换在忙时不再派发，appPath 包含 item.path 或 item.bin 时为移除，其他为添加。查询与提交分开。别名列表 `EXT/alias.vue` 含复制名、可打开路径、编辑、删除确认，Composer 另有 PHP 版本。`aliasEdit.vue` 宽 600px，新增或编辑标题，Composer 可选系统 PHP 或指定版本，输入 trim，空名和与其他 ID 重名不提交。保存中禁重复，失败留窗。成功后保存返回的整份 alias 配置。新版已有别名安全校验要保留。
2. `src/render/components/Tools/SystenEnv/Module.ts` 的 id 是 `SystemEnv`，Development 的 index 1，图标 env.svg。`main.vue` 在 Windows 选 `Index.win.vue`，Unix 的文件列表与编辑框不能替代这个入口。标题、收藏、PATH 表单，增加、刷新或加载、系统设置、取消和带未保存红点的保存操作。加载或写入时表格遮罩，新增和取消受限。保存可用性按当前列表与备份的深相等值判断。挂载读列表，取消从备份恢复。原值、解析结果、操作列依次显示。错误结果红色并有 600ms 上方提示。点击真实存在的绝对路径打开，否则复制。解析结果按钮传给复制逻辑的字符串有 echo 前缀。上下移动在边界禁用，编辑、删除确认，系统根及其 System32 两个变量字面项大小写无关地禁删除。新增放首行。`edit.win.vue` 含输入、选目录、取消、确认，先认已有绝对路径，再检查展开后目标是否存在，非法保留输入并提示。原弹窗模板写 size=600px，实际宽度需用原版测量。保留现有命令安全边界，变量展开不得成为任意命令接口。
3. `SystenEnv/setup.ts` 以 rawPath 与列表形成同一保存快照。只有更新成功或返回 `system_path_changed` 才自动重读，冲突显示重新审阅并保存的提示，不自动覆盖外部变化。其他错误保留草稿。列表异常有单独错误，不能清空既有 PATH。`openSysdmCpl` 是单独打开系统设置的入口，见 `Tool.win/index.ts:227–274`，不能包装成帮助程序任意 RunAs 命令。
4. `src/fork/util/PATH.win.ts:35–152,215–246` 先尽力同步环境，受信任系统 PowerShell 从 HKLM 读取未展开原值，失败才走系统注册表工具。即便传 useHelper=true，固定提交的 fetchRawPATHSnapshot 在直接读取失败后直接 reject。不能仅凭参数名增加帮助程序读取或安装请求。工具箱 `Tool.win/path.ts:626–685` 保持条目次序、原始值与展开结果，逐项标记失效。安装行 `fetchPATH` 独立解析系统项和受管目录，缺失或不可访问的单项可跳过。
5. `src/fork/util/PATH.win.ts:270–327` 只把 PATH 数组、配套变量、可选原始值交 `tools.setSystemPath`。Windows 首次选择可显示增删、顺序或完整目标和键值，敏感值掩码。原参数特例只适用 PATH 项与原值，保留相对字段、空项、百分号表达式、UNC、原大小写和分隔符。不得将此例外外推至文件写入或删除。授权动作在 HKLM 的 Session Manager 环境键中按未展开原值区分大小写比较，冲突在变更前报错。Path 用 ExpandString，配套变量按实际值类型写入，含原版刷新标记。变量白名单及值校验见 `WindowsHelperFallback.ts:620–655,819–860,1320–1411` 和 `helper-go/utils/whitelist.go`。正式单变量调用只写 FLYENV_ALIAS。配套 JAVA_HOME、GRADLE_HOME、ERLANG_HOME 按模块确定，无任意键值入口。

安装行调用者反查覆盖 `ServiceManager/{base,index}.vue`、`ServiceManager/EXT/index.vue`、`VersionManager/local/index.vue` 和 `PHP/List.vue`。以 `ServiceManager/index.vue:136–174` 为例，每个 bin 忙时显示加载，受管项显示 primary 选中图标，外部已有项显示 warning，说明在上方延迟 600ms 出现，未设置项悬停显示操作。另有 `Nodejs/List.vue` 的 FlyEnv 页，Windows 隐藏 fnm、nvm，`Nodejs/default/{index.vue,setup.ts:58–76}` 的 versionChange 以 node 标志和所选版本目录调用同一个 updatePath，成功后重读，最后释放行及全局切换状态。`render/core/Module/ModuleInstalledItem.ts:270` 也定义了 setEnv 包装，此次没有检索到直接调用点。

### 安装行切换、环境写入和别名的顺序

- `Tool.win/path.ts:31–79,154–321,419–580` 识别 env 子目录的 junction 或链接，普通目录不算受管根。只清理有证据归属的条目，避免误删同名前缀或用户项。移除时先识别并移除所选链接，再按对应受管范围重建。切换时准备 env，记录上次链接，移除所选旧链接。一次探测 env 和安装卷，同盘不重复。非 NTFS、UNC、查询不可用时使用实际安装目录。确认 NTFS 应建链接时必须创建并核实指向，替换失败不能误报成功。重建时再读链接并复核目标。
- 按原名排序规则组成受管根，优先已有 bin、sbin、满足 python.exe 与 Scripts 下 pip.exe 的 Scripts，再根目录。失效链接不提升。Composer 按需生成启动脚本，追加按用户环境可解析的首个 Composer vendor bin 变量。Java、Gradle、Erlang 的 HOME 在无链接时使用实际目录。Erlang 的配套 LongPathsEnabled 尝试仍在当前权限，失败不阻断 PATH 写入。PHP 提交后读取 ini 失败只诊断。
- 自动重建和 addPath 只在首次明确 `system_path_changed` 时重读、重建一次，第二次冲突原样返回。addPath 计算结果完全相同时不写。手动编辑无此重试。安装行写入明确成功后立即登记 EnvSync 缓存失效，不等回执、不主动 sync，下次真实读取由内部屏障负责。刷新失败返回 refreshError 并保留写入成功，旧值不可伪造成空列表。渲染端更新 appPath 及 `flyenv-app-env-dir`，区分刷新警告、成功和写入失败。环境通知由业务结算后异步触发，见 `shared/WindowsEnvironmentBroadcast.ts:107`，不得因通知、缓存、PHP 附加动作或列表失败重复写入。
- `Tool.win/alias.ts:17–117` 先处理 alias 目录、旧 ID 和旧 .bat，再写新启动文件。支持 php-cgi.exe 转 php.exe 及绑定 PHP 解释器，参数透传。然后写机器 FLYENV_ALIAS，明确成功立即失效缓存，再 addPath 加入 `%FLYENV_ALIAS%`，最后清除失效程序、解释器的记录与启动文件。删除别名也有相同的环境维护步骤。拒绝和取消不能声称已生效。前一步变量已完成而下一步失败时保留现实副作用并在结算后通知，不伪造整次成功。旧文件清理原版存在尽力删除路径。
- `src/fork/module/Flutter/android.ts:205` 的调用来自 `Flutter/AndroidToolchain.vue:57–63,598` 的 Fix PATH 与全部修复。单独 Fix SDK Env 走普通用户级 setx，不能附加机器 PATH 授权。原版用 addPath 的布尔返回值判断是否应通知，成功后按需补进当前进程环境。未授权将安装 Android SDK 或其他模块作为修复帮助程序的前置步骤。
- 验收应覆盖普通读取无需授权、无效单项与整表读取失败、冲突重建次数、手工冲突、非 NTFS、链接替换、外部未管理目录不变、多版本、空项、别名生成后取消、一次写入后刷新失败、缓存读取和通知均不可重放。分别观察用户 UI、注册表值及类型、下一次环境读取与启动新终端的效果。

## 五、Windows 项目 PowerShell 集成

1. `src/render/components/LanguageProjects/Project.ts:191–215,282–318,347–524`、`LanguageProjects/index.vue:607`、`Flutter/{CreateProject,EditProject}.vue` 都可能进入 setDirEnv。新增项目等待设置目录环境成功才加入列表，编辑会先停止，停止未成功时不能覆盖旧配置。编辑成功后的更新、版本切换和 Flutter 部分路径异步调用，不能统一改成先申请权限再保存。Tools 的 ShellInitController 负责跨页初始化，不依赖项目页存活。
2. 数据目录就绪后按模块处理 RoadRunner 配置端口，再写项目的 .flyenv。Windows 已选择版本时先确认实际存在的目录，保留手写内容并只替换当前项目 ID 标记。严格读取或写入失败不得清空源文件、继续登记目录或报 ready。之后保存 `flyenv-projects-dirs`，加载并同步允许目录，成功才执行 ShellInitController.ensure。未成功且本次新加入目录时撤销新记录并重新同步，不删除原有目录或假称已经撤销其他写入。
3. `Tool.win/init.ts:108–122` 的 initAllowDir 只收字符串数组 JSON。`Tool.win/GitBashIntegration.ts:8–24` 跳过含控制字符的目录并警告，主目录表为 bin 下 .flyenv.dir，Bash 目录表为 .flyenv-bash.dir，后者失败为独立警告。渲染端区分目录警告和集成警告，重复相同告警去重。
4. `Tools/ShellInitController.ts:25–130` 与 `Tool.win/init.ts:42–106,123–258` 各层合并同一在途请求，终态释放。code 200 仅推进阶段。先尽力同步环境，使用固定系统 PowerShell 查看 CurrentUser 执行策略，原版仅 Restricted 尝试 RemoteSigned，失败仅警告且以后可重试，成功缓存。该配套动作不应扩大到机器级或变成通用执行策略接口。接着读取随包的 sh/fly-env.ps1，再独立安装 Git Bash hook，警告不阻塞 PowerShell。
5. Git Bash 读取 sh/fly-env.sh，目标 bin/fly-env.sh，保留用户 .bashrc 及按优先级命中的首个 .bash_profile、.bash_login 或 .profile，均无时准备 .bash_profile。按原管理块幂等维护。该步骤不随 PowerShell 进入 SYSTEM 权限，失败为 degraded 的独立原因。
6. 使用主进程提供的 Documents 已知目录，支持重定向。只处理 WindowsPowerShell/Microsoft.PowerShell_profile.ps1 及 PowerShell/Profile.ps1，缺目录不猜 HOME，不额外要求祖先属于目标 SID。无目标报错。运行时仅受管 bin/flyenv.ps1，脚本非空且解码后至多 1 MiB，edition 不得重复。权限框只列目标，不暴露脚本内容。
7. `WindowsHelperFallback.ts:678–766` 和 `helper-go/module/tool.go:228–324,359–405,433–539` 约束运行时、版本与 profile。读原文件并保留编码、BOM、换行与非受管内容，识别旧管理块，拒绝残缺或多余标记。先准备变更，逐文件临时写入和替换，未变文件不写。批量处理仍可能已有单文件结果，不能承诺整个目录事务回滚。
8. 返回必须有运行时和各目标的 updated 或 unchanged，缺任一项失败。警告可令整体 degraded，仍视为有结果。旧终态 true 可转换为 ready。已由全局处理的帮助程序不可用错误不重复弹管道细节，其他错误正常显示。验证重定向 Documents、UTF-8 BOM、UTF-16 LE/BE、初装与复用、残缺块、目录表失败、Git Bash 部分失败、首次拒绝和取消、迟到响应、跨页及新旧目录回退。

## 六、历史和可复现断言

- `335beab3` 的 `src/shared/Process.ts`、`src/helper-go/{linux.go,linux_test.go}` 新增 Linux 只读归属动作。历史 `3bcbd2c6:docs/task/linux-port-query-fix.md` 记录 Debian arm64 上仅普通用户 lsof 无法观察带能力的 Numa 与 Tomcat，以及停止前旧查询覆盖刷新结果的修复。该记录在 `4f216d50` 移除。固定原版 `src/helper-go/linux_test.go:339` 的 TestLinuxPortOwnershipQuery 将 PATH 指向假 lsof，创建真实回环监听者、核 PID、关闭后查空，可选以 FLYENV_TEST_PORT_OWNERS 只读复核。原版记录不能替代当前平台实测。
- `1a276797` 的 Unix ps 创建时间规则、`96a8f0bf` 的普通信号边界、`f84aed13` 的 Windows 严格查询和端口专属动作与 `966a44b6` 抽取的 ProcessControl/Controller 一起核对。原版独立 sudo 入口不能替代常驻帮助程序或改变默认查询。Windows 普通按 PID 停止使用一次系统 taskkill，`src/shared/WindowsTaskkill.ts:15–83` 对启动失败和超时直接失败，仅非零退出且确认所有目标已消失时可幂等。原版普通按 PID 确有选择到执行期间 PID 复用风险，新版已有目标保护不得削弱。
- `f84aed13` 还改过 AppNodeFn、AutoLanch 和 Tool.win/alias 的失败及环境变更传播。PATH 依次查 `661dcea7` 的优先规则、`55e9a1d1` 的原值冲突、`6fe1e4df` 的单项坏路径隔离及 `3d6e937f` 的原值参数回归。固定原版 `scripts/windows-helper-path-args-test.ts` 验证 PATH 字段和原值含相对部分仍按原数据传递，普通文件越界继续拒绝。Go `main_test.go:234–280` 约束可选原值类型和 NUL，`utils/whitelist_test.go:97,126` 查 PATH 项及载荷。
- Shell 集成沿 `42dce943`、`b820469b`、`f84aed13`、`c99552df`、`6bc96ed0`。固定原版 `helper-go/module/flyenv_shell_test.go` 断言 Documents 路径、原子写、编码往返、管理块幂等、残缺和额外标记、旧 AutoLoad 块。`scripts/windows-git-bash-test.ts` 断言原文件保留、已安装不重写、损坏标记拒绝、主目录表失败中止和 Bash 次要写失败告警。随包来源为 `static/sh/Windows/fly-env.ps1` 与同目录 `fly-env.sh`，`configs/plugs.build.ts` 处理平台资源到 sh 目录。
- `885e2c2b` 删除过一批回归。用 `git -C ../FlyEnv show 043533fa:scripts/<文件>` 可从删除前最后提交读取。重点为 `port-kill-controller-test.ts:86–117`、`process-tools-controller-test.ts:63–85`、`process-tools-view-test.ts:73–95` 和 `tool-sudo-kill-test.ts:115–136` 的进度、终态、单飞、确认前快照、过时丢弃、关闭与实际退出码。`windows-helper-fallback-plan-test.ts:186–213` 核系统工具路径、普通用户任务和拒绝帮助程序任务。`windows-privilege-choice-test.ts:213–249` 枚举受限构造。`windows-path-write-test.ts:33–111` 核快照、UNC 及空项保留和优先级。`flyenv-shell-integration-test.ts:31–52` 查目标和全局路由，注意历史断言可能仍引用旧 fallback，正式提交优先。上述为阅读所得，未在本次审查执行。

## 七、Rust 起点与处置建议

| 范围 | 固定 Rust 提交观察 | 建议及待验证边界 |
| --- | --- | --- |
| 工具与端口 | `src/modules/Tools/Module.tsx:38–52`、`crates/modules/tools/src/lib.rs:310` 已有工具定义、收藏、专属操作和 UI 宿主。未找到 PortKill 或 ProcessKill 的注册、调用及对应桥。库存有 `tool.PortKill`、`tool.ProcessKill`。 | REUSE 工具宿主及 `helper-go/linux.go` 既有签名只读动作。ADAPT 确认工具箱真实 Linux 查询能到达并处理结果、错误及刷新。进程名查询、普通停止及明确 sudo 终端各自核边界，不能把整个工具业务归到守护进程。 |
| AI 启动诊断 | `src/app/Composition.ts` 有 AiCli，未找到原版 AI/Chat 故障处理任务或按端口结束监听者的调用。 | Windows `tools.killPorts` 受限动作的服务端与正式 AI 消费者分别记录。无同一宿主时保持缺口，不能在普通服务启动、停止或工具箱按钮合成该调用。AI 对话、错误匹配与重启有独立验收义务。 |
| 登录启动 | `src/modules/Setup/Index.tsx` 有公共设置与托盘样式。未找到 `autoLaunch`、`openAtLogin` 或 `FlyEnvStartup` 的 Rust 或 TSX 正式调用。库存 `setting.AutoLanch` 与 `setting.AutoStartService` 独立。 | ADAPT 原用户登录任务及严格失败展示。若复用相邻自动启组行，保留各自偏好、交互和成功条件。不要给 Unix 引入登录项提权。 |
| PATH、别名 | `src/components/ServiceManager/{Installations,Commands,CommandEnvironment}.ts` 已有安装项和任务状态。`crates/application/src/lib.rs:4,328–332` 及 `crates/core/src/lib.rs:1` 限 command_env 及相关路由为 macOS。工具箱 SystemEnv 在 TSX 仅给 macOS 注册，Rust 现有环境文件操作不处理 Windows 注册表。 | REUSE 扫描身份、解释器验证、命令状态和冲突保护。ADAPT Windows 实际机器写及失败路径，工具箱编辑、安装行和 Flutter 分开。macOS 既有 shell 文件确认不表示 Windows 也应额外确认。 |
| 项目与 PowerShell | `crates/core/src/language_projects/shell/{mod,profile}.rs` 已有项目目录、授权和 .zshrc 加载器。未找到 Windows PowerShell 集成消费者。Flutter 的 `src/modules/Flutter/Module.tsx:28` 限 macOS。 | ADAPT 仅由真正的 Windows 项目设置路径触发。原语言项目、Flutter 的完整项目管理及发行支持不能靠单独帮助程序安装达成。保留既有数据根隔离、确认及目标身份保护。 |

Rust 起点的 `helper-go/main.go:897,1022,1049,1065,1072,1100` 已有对应 Windows 方法，Linux 签名端也保留只读端口。每项仍需验证生产客户端路由、实际业务入口、权限条件、失败边界以及系统侧效果。接口可构造、Go 分派存在和平台未注册均不能单独作为完成证据。上述缺口未获延期授权，继续按真实入口逐项复核。涉及独立业务宿主时说明当前帮助程序可覆盖的动作和仍未触达的上层功能，不额外接入无来源的特权入口。

UI 后审需在完整祖先布局对照原版与 NSH，至少覆盖 800、1200 和 1519 宽度、中文暗色及英文亮色，工具树展开与收起、搜索建议、选中与空态、确认取消、终端中断、登录开关保存前后、权限选择与拒绝、环境编辑冲突和成功后补充失败。区分源码核对、隔离夹具、正式窗口和真实系统结果。此报告不构成任何平台的完成验收。
