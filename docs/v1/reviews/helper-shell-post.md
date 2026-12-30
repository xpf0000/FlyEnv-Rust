# Windows 项目环境及 PowerShell、Git Bash 独立后审

**结论为部分实现，平台验收阻塞。** 16 个原版项目入口中有 4 个能从 Windows 正式注册静态追到宿主安装动作。另 12 个缺入口，正式业务根、环境文件权限回退、安装状态契约及界面仍有差异。现有证据支持部分代码路径和隔离回归，不足以关闭 Windows Helper 的项目消费者或宣布一比一完成。

## 审查边界

- 原版取相邻仓库 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。逐项回查[独立前审](helper-shell-pre.md)指向的 Vue、fork、主进程、协议、Go 与静态脚本。下文 LP 指原版 `src/render/components/LanguageProjects`，W 指 `src/fork/module/Tool.win`。
- Rust 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，结合 `/tmp/flyhelper.start` 的 111 个存量条目、当前实际 diff 和未跟踪源码。已有项目表、StartupGroup、终端改动按原始记录区分。既有 `helper-go` 动作、macOS zsh 授权账本、进程所有权和私有文件保护沿用。新增或改动的 Windows 分支单独追查，不把 Go 动作的存在当成页面已经调用。
- 本次独立静态复核并复读现成日志，未执行构建、GUI、修改策略、写真实 profile、请求授权或运行 Windows 宿主。日志目录均为 `/tmp`，以下省略 `flyhelper-` 前缀。未取得 Windows 同状态原版/新版截图及正式包账号结果，平台通过项为零。未见用户批准延期其余入口或放宽保护。

## WSH-01　正式入口与持有者

原版各 `Index.vue`、LP 的 `setup.ts`、`ASide.vue` 和启动组按语言复用实例，首次并发初始化共享目录与该类型项目。新版从 `src/app/Composition.ts`、模块 `Module.tsx` 到 `src/components/LanguageProjects/Module.tsx` 的 `languageProjectModule → projectWorkspace → ProjectStore`，以及 `crates/application/src/composition.rs` 和各 Rust provider 双向核对如下。

|原版 Windows 入口|本轮正式路径及未达部分|
|---|---|
|Go、Java、Nodejs、Python|四者都有项目页签、工作区、启动目标和服务状态。原生侧共享一次创建的 `shell_access`，分别经 `golang/java/node/python` 的 `with_windows_shell` 进入 `LanguageProjects`。仅证实接线，未在 Windows 打开任一页完成保存。|
|PHP、Erlang|现有 Windows 注册为安装列表与命令环境，缺语言项目工作区。不能将 PATH/别名测试用于本包。PHP 项目专属二进制映射未到。|
|Bun、Deno、DotNet、Perl、Ruby、Rust、Zig|Windows 未注册原版项目路径，macOS 的 interpreter/provider 不能代验。|
|RoadRunner、SwooleCli、Flutter|Windows 未到两种特殊快编与预设、RoadRunner 主配置先同步，或 Flutter 创建/编辑先存行再尝试环境的专门顺序。|

工作区 `inUse`、`LazyService` 和宿主共享尝试支持离开页面后继续收敛。加载 `projects` 时先读按语言持久化的行，再同步已有授权，不安装 profile。与原版独立两路初始化及全局 `flyenv-projects-dirs` 存储有差别。没有从侧栏、排序或启动组先进入并切走、再回到另一语言页的 Windows 实测，也未证明能恢复 Electron 历史记录。

## WSH-02　可见入口与手动编辑

- 对照 LP `index.vue`、`ProjectEdit.vue`、`config.vue` 和原版 `Conf/setup.ts`。新版 `Projects.tsx`、`ProjectStore.ts`、`ProjectEditor.tsx`、`ProjectMenu.tsx` 有路径、注释、版本搜索，许可阈值按总条数三行控制。新行默认系统版本、服务开、端口 3000。Windows 在配置和 IDE 之间显示 PowerShell、PowerShell7+，非 Windows 显示 Terminal。目录打开另接系统 Explorer。服务的“终端运行”在非 Unix 分支仍报需要 macOS，其他 Windows IDE 目标返回不支持。这些入口不能套用两项外部 Shell 的结果。
- `crates/core/src/language_projects/actions.rs` 在原有项目 id、版本和规范路径检查后，用系统 PowerShell 或从刷新快照的绝对路径查找 pwsh.exe，普通令牌新建可见控制台。复核时发现单靠 cwd 会被用户 profile 改写、查找与子进程环境不一致。修订后同时应用环境快照并用固定 `-NoExit -Command` 在 profile 后 `Set-Location -LiteralPath`，路径从专用变量取，随后清变量。无前端命令字符串或 RunAs。匹配 W `ide.ts` 的进入顺序并保留字面路径保护。reg125 检查命令构造和缺失 pwsh。真实新窗口、Windows 特殊字符、加载原 profile 以及启动后失败能否显示均未验。当前 spawn 后异步等待并忽略退出值。
- `ProjectFiles.tsx`、`ProjectDocuments.ts` 与原生 `documents.rs` 按选定项目和修订读写现有配置，手工保存不触发安装。既有环境编辑器使用 `ini`，原版 Windows 指定 `ps1`。原版 75% 抽屉的缺文件、脏点、5 MiB 自定义加载、另存过滤和延时重启/重试未取得同状态链路证据。另有新增目录信任确认，详见 WSH-05。未确认抽屉关闭、警告及失败重试与原版异步顺序和视觉一致。

## WSH-03　保存、编辑、删除和取消

原版 LP `Project.ts:169–216,271–346` 和 `index.vue:511–630` 对照 `language_projects/{mod.rs,run.rs,windows.rs}`、前端 `Module.tsx`、`Environment.ts`。

|动作|核查结果|
|---|---|
|普通新增|原生重新校验许可、选择和目录，把新行放在未发布快照首位。先探测项目登记文件可写，保存配置和环境，记录环境修订，再登记目录、同步清单、安装。成功或可选项降级后再次核对修订才正式写行。必需失败或取消不发新行，已写的环境、配置及 profile 可保留。与起点的 macOS 新行写环境失败仍可提交明确分支。|
|完整编辑、快编|全编即使绑定不变也触发。普通快编仅备注或端口不重装，路径或版本绑定变化才进入安装。已存编辑遇安装失败带 `environmentError`，取消保留行。起点 `commit_registration` 对展示注释变化不停止，其他按实际进程所有权判定并处理，重启路径在环境准备之前，与原版全编先严格 stop 再保存并并行初始化/重启有差异。原版两种特殊快编见 WSH-01。|
|改路径、删除|按 module/id 撤销旧引用，保留同目录其他拥有者及 legacy 授权，不删项目文件、脚本或 profile。删除只同步，注册提交失败尝试恢复授权。原版按实例字符串移除且先存行，Rust 沿用引用、修订及先安全撤权的保护。停止失败、切页删除与改路径中断的 Windows 实机结果未验。|
|等待选择与恢复|普通权限被拒后在提示前撤销本次新增引用，保留待处理意图。每个模块有单个 pending，票据一次消费，取消不执行闭包。恢复使用宿主保存的项目和请求，重新查版本、许可、目录、项目修订及环境修订，最后发布前再查。等待期间不长期持有文件、项目或运行锁。正常前端按工作区串行，第二个直接请求覆盖同模块 pending、偏好在提示后变化、宿主丢失回调及真实跨页取消仍待验。|

## WSH-04　根目录、用户和启动

原版 `RunPath.ts`、`ServerPath.ts` 区分数据根 D、原用户 HOME H 与 Documents J。Rust `platform/src/paths.rs` 的 Windows 默认路径为 `%LOCALAPPDATA%/FlyEnv-Native-PoC`，`windows_privilege.rs::is_default_root` 及 `coordinator/shell.rs` 只在此默认桌面且没有 `FLYENV_POC_HOME` 时接入账户安装。私有根可生成自身目录投影，不应动 H/J。此为隔离保护。原版 `FLYENV_DATA_ROOT`、开发根、便携目录以及安装态新旧 PhpWebStudy/FlyEnv 数据根的逐级选择仍缺，不能据此认定升级和旧授权兼容。

`windows_environment/{native.rs,shell-user.ps1}` 在提权前取当前用户 UserProfile、MyDocuments 的已知文件夹值，未用 HOME 推算 Documents，也不向 pwsh 查询。J 为空时固定目标构造失败，在可选 Bash 之后。若整个查询进程失败会提前退出。OneDrive、重定向、另一个提升账号与缺路径未实际运行。全局数据目录启动流程有接线，未证实原版 `DataDirectoryStartup` 在每次目录同步及写环境前合并重试并只认严格 true 的完整行为。

## WSH-05　环境文件、信任与权限

LP `Project.ts:347–433,486–539` 对照 `language_projects/environment.rs`。先复核已登记 runtime 的版本与根，再按根、bin、sbin 顺序过滤实际目录。清理 Windows 扩展路径前缀，拒绝相对路径、残缺 UNC、控制符及分号。单引号加倍，保留末尾分号，美元与反引号仍为字面值。系统版本新文件为空，选定版本新文件有 UTF-8 输出头和带 id 的 PATH 行。已有文件只替换本项目精确标记的 PATH 行，保留手写行、相近 id 和内部空行。与原版 trim、去空行及子串删除不同，保留已有数据保护。

- `permit_user_file`、修订检查、规范父目录与私有文件限制独立于授权。环境准备后 `environment_revision` 复核文件，Windows 还调用 `windows_private::open`。应用、Helper 和提升安装脚本不执行项目正文。未运行 NTFS 目录联接、硬链接、文件替换竞争或只读父目录反例。
- 原版 `NodeFn.ts/AppNodeFn.ts` 的读写只在 EACCES/EPERM 后尝试受限根操作。新版环境文件直接走用户文件 API，未找到原保护范围内被拒后调用 `readFileByRoot/writeFileByRoot` 的等价接线。新增会失败，已提交编辑会报告失败。不要扩大 Helper 到任意项目目录。
- 已有 macOS 目录授权模型扩到 Windows。默认桌面无该目录授权或缺运行脚本时 `shell_approval → shellPermission → Environment.ts` 先确认，重试必须绑定完全相同目录，再进入环境写入。此确认与普通写入被拒后的 UAC/Helper 首选方式是两个步骤。原版 Windows 无此前置对话框，属于可见差异，保留信任保护并单列验收。

## WSH-06　两份清单、警告和结果

`language_projects/shell/mod.rs` 以 `project-shell/directories.json` 维护顺序、旧引用及 module/id 所有者。无账本但已有非空主清单、非法路径、重复引用和损坏文档拒绝接管。原版对坏值有跳过路径，Rust 保留拒绝伪造授权的保护。存在账本时先写 D/bin/.flyenv.dir UTF-8 JSON，再写同目录 .flyenv-bash.dir LF 文本。已授权集合清空时分别为 `[]` 和单 LF。主清单失败短路并尝试回退账本，次清单失败返回附带警告，可继续安装。次清单滞后时 Bash 可能仍使用旧投影，恢复后须复验。

1. **复审中已改**　首次仅加载或先拒绝信任时，以前可能写出没有账本的非空 `[]`，下一次被自己的保护拒绝。现无 ROOT 或无 ledger 均不发布。reg125 的 `fresh_list_reads_never_create_an_unowned_windows_directory_list` 连读、拒绝、再成功新增，测试透过 `uses_windows_shell` 选用 Windows 双清单，真实路径仍为 macOS 临时目录。
2. **复审中已改**　删除前投影降级曾被 `Pending::finish` 丢掉。现 `mod.rs` 保留 `directory_warning`，`Module.tsx` 删除也调用 `shellWarnings`。成功同步以空字符串重置本轮目录去重键，安装警告另用全局键，按 LF 合并且干净成功保留上次非空键。reg125 覆盖主失败不安装、保存/删除次失败警告且不会再装。
3. **尚有取消边界**　普通新增、次清单持续不可写、必需安装需选择、用户取消。撤权后的次清单警告存入待处理快照，`Registration::failed` 对新增把它追加到 `windows_choice_cancelled` 的 message，`WindowsController.shell` 见该码直接返回 undefined，告警随静默取消丢失。已存编辑能返回列表提示。该组合据当前代码推导，无 Windows 实测。
4. 原版 `ShellInitController.ts` 有 `phase/running/error/lastResult`、进度 200、旧布尔成功兼容、安装与清单两组提示，提示函数异常不应反转同步结果。新版 `ShellStep::Ready(Vec<String>)` 与 `ProjectList` 传达结果和告警，未保留完整对象、六段计时、进度状态及旧成功适配，提示调用未见相同隔离。原版没有独立安装进度页。旧控制器兼容与实际安装必须验收 profile 结果是不同层次。

## WSH-07　普通请求、选择、并发和跨页

- 对照 W `init.ts:42–260`、原版 `WindowsPrivilegeOperation.ts`。Rust `coordinator/shell.rs` 的共享 `Flight` 以 Weak/OnceLock 合并进行中的操作，选择期由各待处理意图持有，恢复时再合并真正的提升安装。最后引用释放后新请求可重试。未把上次成功当作永久已安装。reg119 验证共享单元，reg125 使用注入的 StartShell 分别验证项目注册，尚缺真正两个页面、同时选择、一个取消一个继续与异常离页联测。
- 环境快照后由当前用户固定系统 PowerShell 查询 CurrentUser，仅 Restricted 改 RemoteSigned。成功后复用，策略失败变警告允许重试。运行时脚本随编译嵌入，免去原版 Static 的运行时缺文件分支。随后普通权限尝试 Git Bash，失败给警告。PowerShell 两目标都必需，不以未装 pwsh 跳过。
- `ShellProfiles::install` 总是先 `shellLocal`。只有权限拒绝且进程未提升才按偏好或首次弹窗继续。选择动作绑定 `tools/installFlyEnvPowerShellIntegration`，请求含运行脚本、Windows PowerShell、pwsh 三条原用户路径。恢复按确认偏好获取租约，分别走 `shellUac` 或 `shellHelper`。普通与 UAC 路由不以安装 Helper 为前提，Bash 不走任何提升路线。已提升仍被拒、非权限错误或选定方式失败未见自动切换。未确认回执受 `windows_outcome.rs` 记录约束，不得用重放伪造成功。
- `FlyEnvHelper/Windows.tsx` 对照原版 `Setup/WindowsElevationMethod/Choice.vue`。宽度取 640 和窗口减 32 的较小值，遮罩不关闭，正文滚动，原因侧线及三条文本路径在方法说明之前，说明 UAC 在前，页脚取消、Helper、UAC。当前 NSH 居中且限制高度，长路径换行、方向、关闭/键盘、中英文及深浅色无同条件截图。wui121 用模拟权限运行时验证选择、取消及恢复，不代表正式项目弹窗全链已验。

## WSH-08　签名、回执和受保护目标

原版 `WindowsHelperFallback.ts`、`helper-go/main.go`、`module/tool.go`、`utils/{whitelist,windows_paths}.go` 对照 Rust `platform/src/windows_helper.rs`、同名目录的 `broker/runner/health/shell.ps1` 与本地 Go。

|边界|复核结果|
|---|---|
|固定目标|D/bin/flyenv.ps1 与 J/WindowsPowerShell/Microsoft.PowerShell_profile.ps1、J/PowerShell/Profile.ps1 在普通宿主产生，edition 固定为 windows-powershell、pwsh。已绑定路径传入提升子进程，不从提升用户重算。UI 不提供任意写入路径或脚本。|
|签名与返回|broker 有序构造 profiles、scriptBase64、scriptPath，各 profile 按 edition、path。Go 入口要求单对象。health 对 key、module、method、参数 JSON、时间戳、nonce、进程号及程序路径按协议次序签名，参数 JSON 对特殊字符采用 Go 兼容转义。三路回执均经 `Confirm-FlyEnvShellResult`，脚本及每个目标只收 updated/unchanged，两项数量、edition 唯一性和对应路径都核对，拒绝单纯 true、空数组、漏项和未知状态。之后内部折为 true，未回传原版逐项状态。|
|受限写入|普通/UAC 严格匹配可信根的指定脚本与原用户两条目标，Base64 解码需非空且至多 1 MiB。拒绝遍历和链接链，profile 可辨别云占位标签，运行脚本不接受此例外。Go 另有实例 allowed-roots、ACL 与受保护路径检查。严禁把任意用户项目目录扩大为可信根。真实重定向、云占位、SID、ACL 以及 Windows PowerShell 5.1 的写入分支未运行。|
|历史文件|脚本按字节比较。profile 识别旧 Auto-Load、成对标记、换行及 BOM，保留 UTF-8、UTF-16 LE/BE，字面路径单引号转义，临时文件写入再替换。普通/UAC 顺序写，后者标记异常时前项可已生效。Go 先规划全组再调用批量写入，不保证后段 I/O 失败跨文件回滚。ps115 有普通路径和模拟 RPC，没有真实 Windows Go Helper 安装。|

## WSH-09　Git Bash 与两个运行脚本

`language_projects/shell/bash.rs` 只处理原用户 H/.bashrc 和第一个存在的 .bash_profile、.bash_login、.profile，均无时创建 .bash_profile。两份先规划、拒绝不成对/反序/多个标记，按脚本、bashrc、登录文件顺序只写差异。BASH_VERSION 与 cygpath 条件保留，路径按 Bash 单引号规则转义。无 git 安装探测门槛，无额外提权。后段失败可保留前序写入。

|原版 static/sh/Windows|当前文件及实际核验|
|---|---|
|fly-env.ps1|`crates/platform/src/windows_helper/fly-env.ps1`，同 blob `539c4d00db14942c78d91531c9397eec449003ca`。Prompt 精确匹配已授权目录，用户交互式 PowerShell 执行 .flyenv，缓存非空清单并记录最后成功目录。离开不撤销 PATH，回到同一成功目录不会自动重载。|
|fly-env.sh|`crates/core/src/language_projects/shell/fly-env.sh`，同 blob `e1e92d619fa7e109548bd47fec739d318e7135ff`。仅解析 PATH 数据，保留原提示处理和命令状态，列表或内容变化重新计算。退出授权目录或撤销只移除先前注入项。|

Bash 5.3.9 隔离测试和原版对照都成功。macOS Bash 3.2 对照两侧都跳过含单引号目录，日志未出现通过标记，属于原版同现限制。未改运行脚本，也未把替代 cygpath 的宿主测试当成真实 Windows Git Bash。

## WSH-10　历史断言和实证

回看前审列出的 `0427fbd8/f84aed13`（编码、路径、生产路由）、`42dce943/b820469b`（合并、校验）、`c99552df/6bc96ed0`（Bash、警告）对应的最终源码和断言。历史集成测试的旧路径选择、nonce 文件和命令长度样例没有直接升级为新业务规则。保留原版 Go 单文件、批量、白名单及签名用例，Windows 专用分支未见本次实跑。

|复读的 .log|已见记录与边界|
|---|---|
|ps115|普通临时 profile 测试覆盖两套目标、BOM、UTF-16、旧块、重复、部分失败及错误原用户目标。另有 shell 脚本编译往返、.NET 测试管道、签名、丢回执及组合用例。40 个组合含其他维护和业务动作，不是 40 个 Shell 实机案例。|
|shell117、reg119、reg125|第一批 20 项项目测试、5 项平台结果测试含部分回执不解除待确认。第二批 1 项并发尝试及 4 项注入式注册。最新 28 项项目测试通过，含首次加载、主次清单、二次消费、替换输入、取消、文档变更、失败撤销、编辑保存、控制台字面目录。不同批有重叠，未累计。|
|wincross118、nsh121|前者 Windows 目标检查完成并有警告，后者原生检查和 Rust 构建完成。两者早于 reg125 的补修，均非最新 Windows 正式运行。|
|wire120、wire122|漂移反例按预期拒绝，终行均为 84 个 DTO/枚举与 646 个模块方法匹配。没有替代手工核查旧客户端和新增票据的行为。|
|wui121|14 项全部通过。WindowsHelper 测试页面和注入式 runtime 覆盖选择/取消、原始 profile 目标和只消费待安装动作。未从正式项目新增、服务、手工抽屉贯穿宿主。|
|prompt123|CurrentUser 策略夹具及 PowerShell Prompt 隔离验证白名单、缓存和重复进入。未改真实 Windows 策略。|
|git-bash123、git-bash123-modern-baseline、git-bash123-legacy、git-bash123-baseline|前两份为 Bash 5.3.9，均有完成记录和本机 locale 警告。后两份为宿主旧 Bash 与原版的相同单引号失败，须在 Windows Git Bash 按原版脚本再验。|

## WSH-11　逆向核查与关闭条件

从当前正式新增的外部效果反查，环境写入、目录发布、CurrentUser 策略设置、两份可选 Bash 启动文件、必需 PowerShell 运行文件和两份 profile、外部控制台均能在 WSH-02 至 09 找到原版动作。未发现新增通用提权命令、Git Bash 提权、任意脚本入口或外部服务。改变默认根、额外信任确认、严格私有文件与撤权账本、按身份修订发布、确认回执保护和隔离运行的差异需要保留记录。未覆盖的产品行为不能由安全保护或协议检查自动豁免。

优先复测以下情形，并保留操作前后文件、受控日志和相同数据、语言、主题、尺寸的正式入口截图。

1. Windows 独立测试账号用正式默认根，连续两次从侧栏/启动组加载，无主清单时新增第一行，再让两个语言共享同一目录。完成整编、备注快编、切版本、切页、移动、删除最后一个引用，核对原文、授权和投影。另用明确的私有根验证完全不触碰用户 profile。补齐或单列其余 12 个入口。
2. 主清单不可写、次清单不可写/恢复/再失败、环境文件受保护、编辑运行项目停止失败分别注入。组合次清单失败与首次方式选择取消，确认只撤回本次引用，告警仍可见，新增不落行，编辑不丢已提交结果。
3. 重定向 Documents 和缺 J、普通写成功、已提升仍拒绝、Helper 未装、已选 UAC、取消、真实 Go 签名回执、部分 profile、延迟回执和两个项目同时等待分别验证。记录方法、账户、目标及是否重复写入。补跑最新版 Windows 交叉检查与签名集成。
4. 实际 Windows PowerShell 5.1、pwsh、Git Bash login/interactive 测试含中文、单引号和特殊字符。确认用户 profile 改目录后仍进入选中项目，两个运行脚本各自的授权刷新和 PATH 恢复行为不混用。复验原版与新版环境抽屉、错误提示和首次选择对话框。

以上项目未补证前，保持 **部分实现、未完成 Windows 同态验收**。
