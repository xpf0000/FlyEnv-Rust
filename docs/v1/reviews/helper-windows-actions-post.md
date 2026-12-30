# 帮助程序后审补录 · Windows 权限动作与工具箱机器 PATH

**结论为部分有证据，Windows 仍待验。** W2 的维护分流、W4 的回执保护、W5 的启动组等待和 W9 的登录程序校验已见修订。工具箱现在能从正式定义追到机器 PATH 的三种执行路径。05:16 的在途修改另补了共享变量读取、写后失效和新终端接入。其他环境消费者、部分原版交互和系统实跑仍有缺口。保留[上次后审](helper-privilege-post.md)的失败记录。本篇只复核这些改动，未将全部 W9 消费方或 Windows 发行验收关闭。

## 范围和方法

- 原版 `../FlyEnv` 固定在 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，新版 HEAD 为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。读取根目录状态、原版调用者、前审 [helper-pre](helper-pre.md)、[helper-consumers-pre](helper-consumers-pre.md)、[helper-integrations-pre](helper-integrations-pre.md) 和修订后的工作树。起点脏清单沿用 `/tmp/flyhelper.start`。本轮读取时主分支领先 45 个提交。修改过的 Composition、Tools、模块注册等须结合新增未跟踪的 Windows 目录、权限控制器、启动同步、PowerShell、C# 和夹具一起核。未把原有工具箱外框及启动系统的全部行为计为本次新增。
- 独立复读代码和已生成的日志，解析对照布局、截图尺寸并抽查实图。按复审范围未启动构建、GUI 或任何特权动作。下文的测试结果来自既有日志及对应测试代码。原版路径除另注外相对其 `src/`。新版平台路径相对 `crates/platform/src/`，权限协调器位于 `crates/application/src/windows_privilege.rs`。

## 对上次问题的复核

### W2　检查、恢复、安装与退出

1. 原版 `shared/AppHelperCheck.ts:203–211,304–328`、`main/core/AppHelper.ts`、`main/Application.ts:707–725` 以及确认安装回归要求区分只检查、恢复已有实例和明确修复。新版 `windows_helper/runner.ps1` 为 hostsExit 补上随包程序检查，再验活并发送指定读写。它不进启动任务或安装流程。交互业务路径包含 hosts、目录、登录和 PATH，在进入 `Confirm-FlyEnvReady` 前都校验主备程序。身份采集在脚本入口，若系统身份和包同时不可用，错误先后仍需实测。
2. `windows_helper/health.ps1` 已要求实例 schemaVersion、helperProtocol 为整数，校验 SID、实例 ID、管道、可执行文件摘要和配置路径。检查 RPC 要求 key 与数字 code 正确。非零 version 的允许根错误归 helper_acl_invalid，非签名的 health 拒绝归 helper_health_invalid，二者的签名错误独立分类。普通业务只有 Go 明确给出 code 1 和精确 invalid signature 才允许重取密钥重签一次。其他拒绝、派发后无回执均不会触发该重签分支。
3. 只检查失败直接返回。交互路径仅管道不可达会尝试启动既有任务并限时等待。其余明确不可用项通过 helperUnavailable 上报。桥 `src/bridge/index.ts` 根据交互标志通知，Windows 控制器还检查当前已选 Helper、未提升、存活和非忙碌。原业务以失败结束。单独 repair 才可执行安装，用户确认后无自动业务重放。随包主备均缺、取消和结果不确定不归入该业务安装提示。未见本轮用真实退出和残存健康实例演示缺包，也未见两次连续拒签与实际 Go 联调。

### W4　有效终态、重复写入和迟到结果

- `windows_helper/health.ps1::Invoke-FlyEnvRpc` 对目录恢复、登录和 PATH 的成功 data 要求布尔 true。hosts 写只接受 changed 或 unchanged。发出后失联、错误 key、非法类型、无效成功内容等走 helperUncertain。上一轮指出的登录和目录在 runner 提前转为确定失败的分支也已修改。工具真实拒绝如 system_path_changed 仍交由业务处理。目录恢复的外层 changed 表示安装与否，不能将已健康 Helper 返回的 false 当作恢复失败。
- `windows_helper.rs::execute/receive` 在工作线程中先解析唯一终态再执行 `windows_outcome::verify`。普通操作调用侧等待 181 秒，check 为 30 秒，工作线程保留额外 600 秒接收迟到结果。有效终态释放写入，helperUncertain 或 elevation_status_timeout 保持未决。进程内的摘要按根分开。登录绑定启停方向和程序，目录按根，hosts 按原值见证和内容，PATH 用原始 expectedPath 与分号连接后的新值。切换 Local、UAC、Helper 或仅改变相同新值的分段不能解锁重复写入。只读操作无写入摘要。过期清理资源本身不会释放不确定写入，也没有跨进程持久化保证。
- `envunit52` 的路径测试验证同值不同分段、跨路由摘要等价，大小写不同的快照可区分，且 false 被判未决。实际短时钟迟到测试以 hosts 为例，登录和 hosts 有未决去重复测。尚缺 Windows 真实 UAC 等待、用户撤销、业务已落地却断开、同值再点、迟到成功或失败、应用退出时的结果链。不能用控制器只调一次推断系统只写一次。

### W5　目录就绪与首次同步

原版 `main/utils/ServerPath.ts`、`render/App.vue:129–157` 要求按依赖启动。新版 `src/components/FlyEnvHelper/WindowsController.ts::initialize` 在选项未确认、恢复失败或销毁后不置就绪，`src/app/Composition.ts` 的 Windows visibility 读取等待该结果，失败留设置页重试。安装后同步回调受目录状态限制。`src/app/Bootstrap.ts` 等待可用数据后预热及加载偏好，首次可见性 ready 后激活会话并调用 opened。`src/app/StartupSync.ts` 只登记一次同步，首轮成功或报告失败后置 ready。`src/modules/StartupGroup/Module.ts` 的预热观察者同时检查自动开关、可见性和该 ready，补回自动启动等待。

仍应分清调用范围。Bootstrap 在 opened 返回后可立即初始化当前选中页，opened 自身没有等待 hosts Promise。原版 await 之后的其他初始化和版本发现能否保持同样顺序，须逐个追查真实消费者。现有 auto46 只支持自动组控等待及首次同步失败后继续的结论。未见 Windows 新安装目录拒权、取消、设置重试、安装后恢复与启动并发的全过程。

### W9　登录任务的前提

原版 `shared/WindowsHelperFallback.ts:312–341,372–388,864–891,1437` 与 `main/core/AppNodeFn.ts:378–407`。新版 `windows_helper.rs::login_executable` 从 current_exe 取程序，处理扩展长度盘符及 UNC 前缀，`windows_paths.rs::login_allowed` 校验 FlyEnv.exe、数据目录范围或历史受管应用目录，排除系统敏感目录、设备名、尾点尾空格和歧义组成。程序位置不由前端指定。`windows_helper/login.ps1` 对普通和 UAC 路径在创建及删除前检查系统 schtasks。Go 仍沿用删除时才用 schtasks 的逻辑。

原用户 SID 与 FlyEnvStartup 固定，用户登录任务仍与 SYSTEM 的 Helper 常驻任务分开。先试普通权限，明确权限拒绝且未提升才续办。登录选择 ID 绑定原方向和保存后的选择代次。仅严格成功后更新偏好。程序路径的便携测试、控制器和签名夹具不包含真实任务 COM、缺 schtasks、换账户批准、登录触发或卸载后残留。上次 W10 对 Windows 正式桌面发行包的限制继续适用。

## W9　工具箱系统环境变量

### 入口和页面

1. 原版 `render/components/Tools/SystenEnv/{Module.ts,main.vue,Index.win.vue,setup.ts,edit.win.vue}`。main.vue 动态选择 Windows 页，并未转发 like 插槽。新版 `src/app/Composition.ts` 注入 windowsPrivilege.machinePath，`src/modules/Tools/Module.tsx` 按 Windows 和可用路由创建同 ID SystemEnv，分类 development，详情头沿用不显示收藏按钮的行为。macOS 保留既有文件页。测试单独注入环境对象可在 macOS 渲染，不能用它证明 Windows 正式窗口提供了同一依赖。
2. `src/modules/Tools/WindowsEnv/{Index.tsx,Table.tsx,Editor.tsx,Controller.ts}` 在进入时关闭编辑、发起重读。表头、添加、刷新或忙碌、系统属性、取消、保存和未保存红点，表中条目、解析值及 150 像素操作列均可追到原组件。首项上移和末项下移隐藏并禁用。仅按忽略大小写的两个字面量 `%systemroot%` 和 `%systemroot%\system32` 禁止删除，仍允许移动和编辑。删除有二次确认，取消恢复上次快照。新条目插入首行，编辑原位替换。每次修改用新数组和新行，按顺序比较 path、raw、error。忙碌期间合并读取或保存，已取消或失效的校验不覆盖现编辑。页面重开重新读取，未另加离开确认。
3. 绝对且存在的值可直验。原版编辑的第二条路径通过 echo 后 trim 和 realpath 验证。新版只展开受限的环境变量标记并检查实际路径，保留既有禁止执行任意表达式的边界。原列表本身已明确禁止执行表达式。原版点击绝对存在的条目交给 shell.openPath，新版 `windows_env/native.rs::open` 仅用系统 explorer 打开绝对目录。存在的普通文件会改为复制。右列仍复制带 `echo ` 前缀的解析值。应保留执行边界并披露文件、特殊表达式及 Windows 路径判定差异。
4. 原版表格设 show-overflow-tooltip，解析错误另有 600 ms 提示。新版 Path 只见错误提示和单行文字，长普通条目没有看到显示完整文本的同等悬停分支。短样本未覆盖截断、悬停、键盘、焦点和输入法。未把原生目录选择夹具计为系统文件对话框实测。

### 只读、快照与比较

- `src/bridge/ModuleClient.ts::specific` 调用 tools.ext 下的 envPathList、envPathCheck、envPathOpen、envPathUpdate、openSysdmCpl。`crates/modules/tools/src/lib.rs` 注册固定动作。`windows_env.rs` 的选择只收 path，写入只收字符串数组 paths 与字符串 expectedPath，拒绝多余字段和 NUL。无任意注册表键、其他机器变量、脚本、进程名或指定提升方式入口。受保护字面量的删除限制在原页面，未扩大为其他消费者的全局 PATH 整理规则。
- 原版 `fork/util/PATH.win.ts::createReadSystemPathDirect/createFetchRawPATHSnapshot` 即使传 true 也直接读取，失败不请求 Helper。新版 `crates/modules/tools/src/windows_env/native.rs` 通过平台 `windows_environment/{native.rs,variables.ps1,path-read.ps1}` 从进程环境补 Machine 和 User，用户 Path 接机器 Path。固定系统 PowerShell 读取 HKLM Session Manager 环境键的 Path，使用 DoNotExpandEnvironmentNames。失败退到系统目录 reg.exe 查询，保留值的空格。仅按分号切分，保留前后空项、重复、原文及顺序。对照 `fork/module/Tool.win/path.ts::buildEnvPathListing`，绝对值取真实路径，含变量的值生成展示信息，未知变量保留，其他相对条目原样存在。展示数据不进入写入负载。
- 仍需测 Windows PowerShell 5.1 和本机 reg.exe 在非英语系统及非 ASCII 路径下输出。新版统一要求输出为 UTF-8，回退命令没有单独的系统编码转换。原版直接读取清尾换行，新版脚本使用 Write 不追加尾换行。原有读失败、缺值与空值都须从系统层复测。

### 选择、路由和提交顺序

1. 原 `setup.ts` 保存按页面当前顺序取 path 数组和读取时的 rawPath。新版 `Controller.save` 在第一次调用前固定两者，`Index.tsx` 用同一输入闭包调 ModuleClient。原 `fork/util/PATH.win.ts::writePath` 由授权方式决定执行者。新版 `crates/application/src/composition.rs` 注册的 `windows_privilege.rs::path_access` 仅为默认数据根提供写入者。已提升走 Local，普通用户不先试写 HKLM。未确认授权方式时返回 windowsPathChoice，操作固定 tools/setSystemPath。确认方式持久化后才允许原闭包续办一次，取消和其他失败不重发。此处是全局方式选择，和登录任务的拒权续办 ID 语义有区别。已有选择的普通用户进入共用队列，出队复核当前保存的方式，未静默切换路由。
2. 首次选择原因对应 `shared/WindowsPrivilegeReason.ts`。新版 `windows_privilege/reasons.rs` 用保留重复次数的差异显示添加和移除，跳过空条目的展示，只有排序变化时提示顺序，否则给出设置动作。32 项及单项 4096 个 UTF-16 单位限制、控制符替换只影响提示。受测例子包括重复值、空段、仅改序、截短及原输入不变。载荷没有按展示逻辑去重或排序。
3. Local 在 runner 二次检查已提升身份，调用固定 `windows_helper/path.ps1`。UAC 经过 `broker.ps1`、`ActionPipe.cs` 和 `child.ps1`，使用固定脚本和有界私有通道，连接核实后 READY 再发 JSON 数据。用户条目不拼进提升的命令行或脚本文本。两条路径先读未展开原值，逐字比较 expectedPath，不同报 system_path_changed。再连接原始各段，写 Path 为 ExpandString，再写 FLYENV_ENV_FLUSH 为字符串 0。失败沿原请求返回。原版 `WindowsHelperFallback.ts::buildSetSystemPathScript` 使用区分大小写的 PowerShell 比较，新版用 Ordinal。两者均是先比后写，未见跨进程事务保证。标记写失败时前一笔可能已生效，不能据失败回执推断回滚。
4. Helper 先按 W2 验活，随后用签名发送 tools/setSystemPath，三参为路径数组、空映射和原文，业务限时 30 秒。`helper-go/main.go::parseSetSystemPathArgs` 保留原二参和三参兼容，此入口始终三参。`helper-go/utils/whitelist.go::ValidateSystemPathPayload` 对原条目只排除 NUL，`module/tool.go::SetSystemPath` 对照原文再提交相同类型和标记。收到明确 true 才继续。没有路径通用命令、自动安装、拒绝后改走 UAC 或未决重写。以上为源码和受控管道证据，未访问真实 Windows 管道服务。
5. 成功后 UI 重新加载。仅包含 system_path_changed 的错误触发重读和原版英文冲突消息，要求重新检查再保存。其他错误保留编辑和快照，失败读取不会产生新快照。冲突刷新自身失败时英文提示仍先称已重载，须同时关注随后的读取错误。与原 `setup.ts` 一致。工具箱不应套用 `PATH.win.ts::addPath` 的一次冲突重试。

### 环境与通知的差异和在途复审

- **派生变量。** 原 `shared/EnvSyncLocal.ts::WINDOWS_ENV_SCRIPT/fetchWindows` 合并 Machine 和 User 时对派生的 Path 去空、去重，在隔离子进程用新变量展开含百分号的值，再给派生的 PATH 补系统目录、Windows PowerShell 目录和 Podman。首读时只见两个范围拼接。05:16 复读平台层 `windows_environment/variables.ps1` 及 native.rs 已补去空、去重、子进程变量展开和前缀。此处只处理展示与进程获得的环境，原始快照或提交值不经过这些处理。仍需用 `%PATH%`、嵌套变量、空机器值和非 ASCII 条目实测解析列与有效性。
- **共享环境失效。** 原 writePath 在完整提交后立即登记 EnvSync.clean，不抢先 sync，`shared/EnvSync.ts:98–166` 的下次读取观察失效并排除旧代次。代表消费方有 `main/core/NodePTY.ts:70` 和 `fork/util/ServiceStart.win.ts:206`。首读时 `path_access` 只调用 `DiscoveryEnvironment::invalidate`，对应 `discovery_env.rs` 的包管理器发现缓存，非 Unix 下 SearchPaths 为空。05:16 已另调平台 `windows_environment::invalidate`。新的 Cache 对一次在途读取共用 OnceLock，读完复核是否仍为同一条目，失效则重新加入当前读取。成功快照有效 300 秒，变量读取失败时用进程环境降级 5 秒。原版 5 秒针对共享 provider 失败后的本地快照，系统查询自身失败也可能由读取器回退，需核这个条件差异。并发反例见 cache63。
- **新终端。** 另核 `crates/application/src/terminal.rs::open`、`crates/terminal/src/command.rs` 和锁定的 portable-pty 0.9.0 的 `src/cmdbuilder.rs::get_base_env`，新建命令有独立读 HKLM、HKCU 并合并 Path 的实现。05:16 又见 Shell、UserShell 覆盖为共享快照，之后保留调用方显式环境。需验写后首次新建终端、并发旧读取、外部修改后的缓存期和调用方覆盖，不能由此推断所有 Windows 服务启动消费者已经接入。未启动终端。
- **通知时序。** 原 `Tool.win/path.ts::envPathUpdate` 先结算业务，finally 再安排通知。新版 `windows_env.rs::update` 在权限回调成功后、返回 true 前启动独立通知线程。固定 `broadcast.ps1` 发 WM_SETTINGCHANGE Environment，不等待通知成功，无重试。发起相对桥返回的顺序有差异，尚缺真实系统下慢通知、失败、只发一次、第二笔标记写失败时不得通知的证据。
- **系统属性。** 原 `Tool.win/index.ts::openSysdmCpl` 先等待 EnvSync.sync，异常即返回，后用固定系统路径 RunAs 启动 rundll32 和 sysdm.cpl，失败再试 SystemPropertiesAdvanced。新版 `windows_env/sysdm.ps1` 保留两个固定目标和 RunAs。首读缺同步，05:16 的 `native.rs::properties` 已先取共享变量快照。底层取变量失败有降级，未见真实系统路径失败及取消后分支。此按钮与 PATH 保存独立，不走 Helper 选择。隔离根的写入者为空，读取、目录打开与系统属性在 Windows 侧仍为独立路径，不能据此宣称隔离根完全不会启动系统程序。

## 证据与复拍

日志位于 `/tmp/flyhelper-` 前缀下。日志编号记录取样时点。编号 52–56 早于上述共享环境调整，后续复核见 61、63。

| 证据 | 可确认的范围 |
| --- | --- |
| `envunit52.log`、`appenv54.log` | 平台 4 项、工具 3 项、应用协调器 7 项通过。含未决、路径、原始数据、选择合并、取消、队列切换和原因。无真实系统写入。 |
| `pstest52.log` 与 `tests/parity/verify-helper-windows.ps1` | install、disable、recover、hosts、login、path 六组脚本编译及压缩回读。用替身注册表核未展开读取、空项、类型、标记及冲突不写。实际 .NET 测试管道核参数、签名、失联及不合格回执。schema 和 protocol 类型及健康检查反例。40 组仅为 hostsHelper、recoverHelper、check、repair 的组合，不含登录及 PATH 的完整准备流程。另有诊断和退出 0、1 的回执。替换的注册表、任务、对端握手及进程身份不能证明 Windows ACL、UAC、Go 服务及真实系统写入。 |
| `envui56.log`、`wui55.log`、`auto46.log` | 分别有 3 组控制器断言、11 个注入的 NSH 权限用例、7 组启动断言通过。包括保留原快照、错误恢复、过时校验、审批仅续办原挑战、登录成功后落偏好和首次同步失败释放自动组控。各层替身交界仍缺一次正式联调。 |
| `nsh54.log`、`wire53.log`、`wincheck52.log` | NSH 检查及构建完成，协议核对 84 个 DTO 或枚举、646 个模块方法及故意漂移反例。交叉检查日志显示 dev profile 完成并有警告，日志未完整打印目标参数。无正式 Windows 安装和运行结果。 |
| `cache63.log`、`wincheck61.log` | 平台 2 项通过，覆盖 reg.exe 解析保留空白、旧读取尚未返回时写后失效、旧读取加入新快照、缓存命中及过期。工具 3 项再次通过。交叉检查列出平台、工具、终端和应用，dev profile 33.60 秒完成，有警告。未运行真实 Windows 变量读取、广播或终端。 |
| `pstest63.log` | 再次完成六组脚本回读、仿真写入及冲突、私有管道和维护反例。path 脚本已扩为 2949 字符的启动参数。当前脚本夹具还含配套变量及别名。复核 `windows_helper.rs::set_machine_path` 对本工具固定传 None，桥仍只接受 paths、expectedPath，未把别名或随版本变化的其他变量开放给工具页。此处仅核公用执行器对工具页的影响，未验新的安装列表和别名业务。 |

对照 `tests/parity/original-renderer/windows-env-{adapters.mjs,captures.cjs}`、`tests/ui/{WindowsEnvProbe.tsx,verify-windows-env.py}`。原版隔离渲染器与新版注入状态均显示三条记录，包含受保护的系统目录、普通 FlyEnv 目录和缺失变量。原版适配器仅提供 SystemEnv 一个工具，限制了外层侧栏可比范围。新版脚本从搜索进入 SystemEnv，检查初始禁用、编辑取消、移动和还原、删除确认、复制、调用系统属性、无效输入和选择目录、保存后刷新。open、copy、sysdm、读写等由夹具回答。

- 原图及日志在 `/tmp/flyhelper-origenv52/` 和其中的 `windows-env-renderer.log`。新版在 `/tmp/flyhelper-natenv56/` 与 `/tmp/flyhelper-natenv56.log`。按 ready、add、edit、dirty、remove 五态核对。1200×800 和 1519×934 为英文亮色，800×640 为中文暗色，15 对 PNG 尺寸一一相符，均为两倍像素。
- 独立按脚本映射核对 108 个控件的 x、y、宽、高。标题区和表格外框差值为零，首行最大 0.305，操作组最大 1.016，红点最大 0.907，删除确认最大 0.813，编辑取消最大 1.125 个逻辑像素。脚本只断言各坐标差值不超过 2。1200 和 1519 的 add、edit 共四个 env-edit-field 另报 clipped。抽看 1200 编辑短路径及目录按钮完整，不能排除长值和焦点状态的裁剪。抽看 800 初始态与 1200 编辑态仍见文本字重、遮罩阴影、外框和搜索框差异，宽版左栏内容也不同。不能据局部几何相近宣称整个主窗一致。

## 下一次验证

1. 用可回滚的 Windows 正式包，分别走已提升、普通 UAC、普通 Helper 三种机器 PATH 保存。对照 HKLM 未展开值及类型、标记、通知次数和新终端实际环境。用原文含空段、重复、非 ASCII、变量、长项的夹具，包含清至空数组和仅一个条目的结果。
2. 在授权等待期间外部改原值，验证冲突不覆盖、不自动重发且只刷新一次。分开检查保存拒绝、UAC 取消、缺包、错误版本与签名、部分写失败、回执丢失、跨路由重试及迟到结果。独立实测登录任务及退出时缺包、目录失败重试与启动并发。
3. W9 另行核查已安装版本行及 Node 切换、别名与其他机器变量、PowerShell 集成、机器 CA、非 hosts 的特权文本和二进制保存及删除、AI 故障处理 killPorts。工具箱普通 Port Kill、Go 内有相关方法、授权原因可显示或本页 PATH 成功，都不能充当这些独立入口的验收。未取得用户延期依据。
