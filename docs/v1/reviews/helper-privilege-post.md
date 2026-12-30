# 帮助程序独立后审 · Windows 权限与启动

审查人 `/root/privilege_post`，北京时间 2026-12-28。用户要求“把原版的帮助程序相关功能, 迁移到新版, 功能/逻辑/UI需要一比一复刻, 不要遗漏.”。本篇核 HLP03–06 的 Windows 业务、授权、启动、Go 调用和发布，另核各端启动组条件。外观度量由界面后审负责。

**首轮结论为未通过。** 实现已有真实调用路径，安装确认、授权等待、未知结果保护、启动失败、部分业务入口和旧实例兼容仍有差异。检查时没有 Windows 宿主。以下区分源码、已有日志和仍需运行的场景，首轮行号指本轮检查时工作区。

**当前结论见[第二轮复核](#第二轮复核)。** 部分首轮问题已有修复。Windows 系统验收仍开放，以下保留原发现、修复与反例。

## 起点和取证

- 原版 `../FlyEnv` 的 HEAD 为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，工作区干净。新版 HEAD 为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。已核 `/tmp/flyhelper.start` 的 111 行与 SHA-256 `db4b2c323675798b948d5882a7c14ae4aa5a5d73e365aef288d4963957c70c46`。沿用[主前审](helper-pre.md)与[消费者前审](helper-consumers-pre.md)的存量边界。尤其契约、Hosts 页面、通知、启动组页面和终端已有工作区改动，不能把整个文件差异归入本轮。
- 对照两仓 `git status --short --branch`、`git rev-parse HEAD`、原版历史和回归断言、Rust 起点的 `git show` 与实际 `git diff`，另读未跟踪的 Rust、TSX、PowerShell、C#、Go、打包与测试源文件。下文原版 TS 路径相对 `../FlyEnv/src`，新版 `windows_helper/` 相对 `crates/platform/src`。未重建、未启动 UI、未执行系统安装、提权或修改 hosts。现有日志只证明产生它们的版本和平台。

## HLP03、HLP05 · 选择、维护与失败

| 入口与原版语义 | 新版反查及首轮结论 |
| --- | --- |
| `render/components/Setup/WindowsElevationMethod/{index.vue,Choice.vue,Controller.ts}` 和 `shared/WindowsPrivilegeReason.ts`。实际拒绝后首次选择，版本 1 才有效，取消不保存 | `src/components/FlyEnvHelper/{Windows.tsx,WindowsController.ts,Reason.ts}` 与 `crates/application/src/windows_privilege.rs`。共享选择 ID，拒绝旧 ID，先落盘再推进 revision，旧快照不覆盖。设置等待 360 秒，阅读无倒计时。目标项数、长度、控制字符和敏感键有限制。原因生产端实见数据目录和 hosts 路径，未见通过弹窗传递文件正文。当前 SID 的偏好在默认配置下独立存于漫游目录，隔离配置写自己的根。未验证账户切换、既有偏好升级和重启保留。 |
| 设置选 Helper 才主动准备，管理员跳过。首次选择放行业务。选 UAC 持久化后另停旧实例，停用失败保留新选择 | 控制器区分 choiceId、设置和管理员，复用同操作 Promise，冲突操作拒绝。停用失败独立提示。Rust 限已确认 UAC 方可停用，已确认 Helper 且非管理员方可修复。选择和取消有测试，真实系统令牌与停用未验。 |
| `main/core/WindowsPrivilegeCoordinator.ts:183–242`、`shared/WindowsPrivilege.ts:96–125`。按所有者排队，等待中可保存新选择，取得执行权时复查原授权方式 | **W1** 首轮 `windows_privilege.rs:187–204,248–301` 持同一个互斥锁跨越 UAC、健康检查及文件操作，快照和改选也等待。普通互斥锁没有 FIFO 保证，等候前未保留期望方式。排队后改选可能使旧请求改道，或先按旧设置继续执行。需测 A 持有、B 等待、改选、A 释放、B 不复活旧实例，同时核退出释放与取消。单进程可替代原跨 worker 协议，仍需保持这些可观察结果。 |
| `main/Application.ts:707–725`、`main/core/AppHelper.ts:393–409,460–480`。交互业务可验活或恢复既有任务，失败后保留原失败并另行征求安装确认 | **W2** 首轮 `runner.ps1:35–56` 对 hostsHelper、recoverHelper 和 repair 都可自动安装并继续原业务，`App.tsx:13` 又过滤了 Windows 安装请求。原版历史 `ba81269b` 明确分离 ensureReady 与安装，`scripts/windows-helper-confirmation-test.ts:89–152` 约束恢复失败安装次数为零。仅已选 Helper、非管理员、交互且未关闭、明确不可用时才可提示。缺包、用户取消及派发后状态未知不得提示重试或改道。确认后执行独立维护，用户原操作保留原结果。 |
| `main/Application.ts:787–817`、`render/util/GlobalIPCOn.ts:88–123`、`render/store/helper.ts:118–133`。确认安装与设置就绪提示分开，补写独立结算 | **W3** 首轮 `Controller.ts:78–88` 未取 Windows 安装实际发生标志，全跳过安装成功提示。应区分设置忙态、健康复用、恢复和实际安装。图形链成功触发补写，补写失败不影响维护结果。原版 `AppHelper.ts:520–527` 的非取消安装失败还读任务状态、LastTaskResult 和 startup.log 末 3072 字节，首轮未找到等价诊断。不得把仅退出码为零当作已就绪。 |

### SID 实例和脚本

- `windows_helper.rs` 从系统目录构造 PowerShell 和 ipconfig 路径，经标准输入提交固定计划。桥不接收任意 SID、任务名、程序、命令或系统目标。角色、原用户 SID 和 ProgramData 实例分别由令牌和 `health.ps1` 推导。按原 SID 的 SHA-256 前 32 个十六进制字符派生目录、计划任务与管道，不能采用同意 UAC 的另一管理员的个人目录。
- `install.ps1` 与原版 `static/sh/Windows/flyenv-auto-start-now.ps1` 的 SHA-256 同为 `62f6d70dbc42914db500a46b36b0c60228f62b97ec3869c29bd89ce8c77a83e9`。原脚本保留实例互斥、重解析点拒绝、主备和暂存摘要、受保护目录及密钥 ACL、精确授权根、旧任务与进程收束、注册启动、失败清理及有限回滚。停进程片段和注入的配置由新版提供，不能凭模板一致推定实测成功。
- `task.ps1` 和 `health.ps1` 核实例记录、安装文件与记录摘要、路径、密钥长度、SYSTEM 主体、登录类型、运行级别、目标用户触发器、动作和参数，再分别读取 version 与 health 的版本、正 PID、SID、实例。按原版 `scripts/windows-helper-update-test.ts`，健康实例不因随包文件哈希不同而强制覆盖。仅不可达允许恢复旧任务并等待 10 秒，安装后最多等待约 30 秒，退避从 250 ms 到 2 秒。首轮实例记录的 schemaVersion 与 helperProtocol 使用 PowerShell 可转换比较，需补字符串数字、缺字段、错误任务、键错配及拒签分类反例。
- `disable.ps1`、`stop.ps1` 对照 `main/core/WindowsHelperDisable.ts`、`shared/WindowsHelperProcess.ts`。实例目录缺失不提权，已有任务核主体、动作参数、用户身份，先禁用再停。核目标进程路径、参数与创建时间，等待任务收束，保留文件。停用失败不可伪报成功。未在两 SID、旧进程占用和异账户提升环境验证。
- `ActionPipe.cs`、`broker.ps1` 和 `child.ps1` 有首实例本地管道、ACL、nonce、客户端进程及映像、会话和令牌检查，收到 READY 后才执行。原版按动作传固定摘要脚本，新版将固定代码编入程序，hosts 内容单走数据帧。启动错误、1223、连接失败、回执缺失与业务错误有分流。测试中的手工 READY 不覆盖 Windows 身份认证。
- **W4** 原版 `shared/WindowsElevation.ts:35–38,64–98,179–183,392–424` 与 `main/core/WindowsHelperInstaller.ts:196–222` 区分 180 秒等待、约 1 秒终态宽限和 10 分钟迟到回执通道。相同未决写操作在进程内受保护。首轮 `windows_helper.rs:224–280` 及 `broker.ps1:96` 等待 360 或 900 秒，超时终止 broker。UI 的 300 秒和 360 秒计时不能替代这一层。一次性预览 ID 只能挡同一票重放，重新预览或自动同步仍可发出同一未决写入。需短时钟注入，分别验证未派发、迟到成功、迟到失败、无可信终态、只读重查、不同写入和退出。

## HLP04、HLP05 · 数据就绪、站点与退出

1. **W5** 原版 `main/utils/ServerPath.ts`、`main/Application.ts:744–780`、`render/App.vue:129–151,243` 和 DataDirectoryStartup 要求目录就绪后启动数据相关流程，失败可重试。新版先用普通目录权限探测，仅默认数据根拒绝才恢复，恢复后复测。首轮 `WindowsController.initialize` 在取消时正常返回，`src/app/Composition.ts:141–144` 继续同步，`App.tsx:29` 的 finally 无条件解锁 AppShell。需确认取消、恢复失败和安装后均可重新检查，未就绪不得启动依赖目录的流程。同步本身失败应独立提示，并继续其他已具备条件的启动工作。
2. `crates/application/src/{lib,composition,windows_privilege}.rs` 将同一授权对象接给设置与 Windows hosts。默认根以外不接自动系统访问。原版 `main/core/AppNodeFn.ts:700–766` 与 `shared/WindowsPrivilegeOperation.ts:166–264` 要求普通成功直接返回。新版 `crates/modules/hosts/src/writer/windows/{file.rs,tests.rs}` 只在普通打开明确 PermissionDenied 时转授权。共享冲突、无变化和已经写入后出错不转授权。首次选择前未派发才允许保留原限时凭据，确认时复核站点与文件，超时或其他失败消费凭据。
3. `HostsFile.cs`、`helper-go/windows_hosts_windows.go` 和 Rust 普通路径用固定系统文件、受控句柄、文件身份及摘要，拒绝替身、重解析点、多硬链接和非法内容。保留本仓已有预览、确认、回执及冲突保护。需在真实系统盘与非 C 盘上核中文、空格路径、授权时替换父目录或文件、写入失败恢复、手工清空、受控块外字节和 Ctrl/Cmd+S 失败保留草稿。
4. `system_hosts.rs`、`writer/windows.rs` 读取当前登记和开关，排除回环、待审旧站点，维护托管块及预览。真正改变后才刷新 DNS，手工全文替换不刷新。**W6** 原版 `render/components/Host/Index.vue:75–102` 和 HostsSettingsController 对 Windows 也提供写入和 IPv6。首轮 `src/modules/Hosts/{Toolbar.tsx:172,Module.tsx:115}` 限 macOS，新版 Windows 缺省开启却没有对应关闭或调整入口。应先等系统结果，再保存偏好。保存失败不能重放文件写入。Tomcat 和 MCP 单独路径未取得 Windows 运行证据。
5. **W7** `main/Application.ts:1317–1330` 的退出清理失败仅记录，`shared/WindowsDnsRefresh.ts` 的刷新失败不影响已完成结果。首轮 `writer/windows.rs:231–245` 将刷新启动错误直接传播，并将清理错误交给模块、注册表及关机等待，可能导致退出进入重试。关闭时不得新选、恢复或安装。可按原版用已选 UAC 或健康 Helper，先收束已接纳工作，清理只依已拥有回执，保留外来和手改块。需测无变化、UAC 取消、缺任务、管道断连、刷新失败及重复退出。

## HLP06 · Go 兼容、启动组与其他入口

- **W8** 原版 v50，本仓起点已是 v51。首轮新增受控 hosts 读 2 参、写 3 参，兼容旧 1 参读、2 参写。起点 `helper-go/main.go` 的 v51 只接受旧参数。首轮 health 仍只核版本和身份，旧 v51 可能通过健康和手工修复，随后拒绝业务新参数。需验证旧实例能进入明确升级流程，新实例兼容旧请求，不能靠拒绝后重发无保护写入。另 `helper-go/utils/health_windows.go` 只要求存在可信根，`utils/whitelist.go:551` 的目录恢复要求精确配置根。健康不代表有权修复另一目录，不可静默覆盖授权策略。
- `health.ps1` 用当前签名客户端进程身份、时间戳、nonce 和 HMAC。Go 核对实际用户 SID、进程绑定、签名及新鲜度后分派。首轮业务仅对明确 invalid signature 重读密钥再签一次。已发送后断连、空帧、错误 key 或结果不明不自动换通道。还应在 Windows PowerShell 5.1 直连实际 Go，覆盖中文、空数组、换行、HTML 特殊字符、请求上限及损坏回执，区分探测失败和已派发写入。
- 原版 `render/components/Aside/Index.vue:832–869` 的自动组控与登录自启是两项业务。新版 `src/app/Bootstrap.ts`、`src/modules/StartupGroup/{Module,AutoStart,Power,Model}.ts` 从预热观察开关、就绪和运行状态，可用的非空默认组优先，否则走旧组控。Windows 不做健康等待，以非交互标志传入目标。Unix 静默失败后 2 秒再查。已运行跳过，退出取消定时器，异步返回需再核运行状态。已读 `tests/architecture/startup-groups.mjs` 的注入场景，尚无真实 Windows 组成员授权、托盘和退出运行证明。
- **W9** 对照 `fork/util/PATH.win.ts`、`fork/module/Tool.win/{alias,init,process}.ts`、`fork/module/Host/SSL.ts`、`fork/Fn.ts`、`main/core/AppNodeFn.ts` 和 `shared/Process.ts`。实见新版权限入口为目录恢复、系统 hosts 读写。未找到机器 PATH 与别名环境、PowerShell 集成、用户登录计划任务、机器 CA 查询及信任、受保护的其他文本和二进制保存、删除、端口查询与结束占用者的等价正式 Windows 调用。须逐项核业务接入。原因词典、Go 方法存在和平台过滤均不足以结案。普通服务停止 taskkill 失败不擅自升级，历史禁用通道保持关闭。

## 发布与验证边界

- `scripts/package_helper.py` 可离线生成 Windows amd64 与 arm64 的主备 PE 和许可证，路径与 `windows_helper.rs::binaries` 发布分支一致。调试缺两文件时查 helper-go/dist。**W10** 首轮未找到完整 Windows 桌面发行包自动调用或真实解包启动证据。Linux 归档另有脚本，不能推定 Windows 发行物已携带资源。
- `/tmp/flyhelper-pack.log` 显示两个测试通过。按 `scripts/test-package-helper.py`，Windows 检查 PE 机器标记、主备相等和许可证，Linux 使用替代 runner 并模拟部分 notices。未执行 Windows 上的安装或启动。
- `/tmp/flyhelper-wincheck9.log` 末尾为 dev profile 完成，含警告。按执行方说明为 Windows 交叉检查，日志未列完整命令。单凭此项不能证实链接、桌面启动或运行结果。
- `/tmp/flyhelper-pstest9.log` 显示四类动作脚本编译和压缩回读、私有管道收发、签名、丢回复、健康与实例反例、退出 0 和 1 的回执。已读 `tests/parity/verify-helper-windows.ps1`。本机 PowerShell 使用 .NET 真管道和 C#，测试对端构造响应，任务检查被替换，非 Windows 改用可用构造器，测试端手发 READY。没有真实 UAC、令牌、ACL、COM、Go 服务进程或系统 hosts。
- `/tmp/flyhelper-wnsh7.log` 记录 8 个 WindowsHelper 用例通过，属 macOS 注入运行时。覆盖首次选择、取消、管理员、切换、保存失败、忙态、过时快照及未决响应。`/tmp/flyhelper-winunit.log` 仅能确认当时两个协调单测通过。工作区另有 hosts 选择及文件测试源码，仅凭源码不算通过。

复测应在可回滚 Windows 环境，分别以普通账户、其他管理员批准和已提升进程运行。保留使用原版同状态的调用顺序、授权次数、任务快照、文件前后摘要、通知、进程退出及清理证据。先验拒绝和未派发，再验正常终态、超时及迟到响应。没有 Windows 系统证据前保留平台缺口。

## 在途修订复核 · 03:23

- **W6 已补正式入口。** `Toolbar.tsx:77–90,172–175`、`Module.tsx:46–49,71–76,119` 和 `SiteNetwork.ts` 在 Windows 与 Linux 提供写入和 IPv6 开关，绕开 macOS 专属分域 DNS 登记。反查 `crates/modules/hosts/src/{module.rs,split_dns/hosts.rs}` 的状态、修订、拒绝启用分域 DNS、先写入再保存和未保存警告。选项缺失默认均为 true。Windows 调用同一 writer，业务拒绝后仍经首次授权流程。需在 Windows 实窗验失败恢复和重启持久化。
- **W7 已补错误边界。** `writer/windows.rs:236–241` 在真正变更后启动刷新，失败只记代码。`module.rs:346–362` 对 Windows 清理失败仅记录并继续保留独立网络关闭结果。关闭仍在 mutation 锁后收束写入。未验证 Windows 真实退出时 UAC 取消、清理失败和 ipconfig 启动失败。
- `/tmp/flyhelper-host16.log` 的新开关测试曾在用临时目录读取偏好时触发 outsideRoot。当前断言使用 `sites.application_root()`。`/tmp/flyhelper-host17.log` 显示 97 通过、3 忽略，含新开关顺序与过时请求，以及 Windows writer 的四条可移植夹具。它们覆盖普通读写、无变化、冲突和过期、未派发保留及未知结果消费凭据、读取拒绝分流。夹具没有访问真实 Windows 系统文件。其余编号仍依首轮结论，整体验收保持开放。

## 第二轮复核

北京时间 04:35 起，重核同一组 HEAD、工作区增量、[集成前审](helper-integrations-pre.md)与负责方提供的五份日志。另查本轮补丁与迟到回执测试。没有运行构建、图形界面或受控系统动作。以下“已补”只说明找到相应实现，系统级结论见文末。

| 编号 | 当前从正式入口复查的结果 |
| --- | --- |
| W1 | **已补队列与改选校验。** `windows_privilege.rs:169–213,261–292,329–430` 把选择状态锁与取号、等待、释放分开。业务记下原方式，放开偏好锁后排队，轮到时检查是否仍有效并重读偏好。失配拒绝，Lease 离开作用域推进下一位。设置、停用、目录、登录、hosts 共用该对象。`wr26` 有真实临时偏好与并发单元测试，尚未在 UAC 正在等待时切换方式。 |
| W2 | **业务自动安装路径已拆，错误分类有缺口。** `runner.ps1` 与 `health.ps1::Confirm-FlyEnvReady` 对 check 只检查，对交互业务仅验活或恢复，退出走独立健康检查。只有 repair 发起安装。缺主备程序在准备前失败。App 的 `onHelperUnavailable` 经 `canRequestInstall`、交互标志和控制器状态过滤，用户确认后才发独立修复，原业务失败不被改写。下文列出仍可能漏报的健康错误。 |
| W3 | **已补实际安装和诊断。** `WindowsController.ts` 设置请求传 `repair(true)`，`Controller.ts:78–110` 只在非设置确认链且安装确实执行时提示 Windows 安装成功。设置成功提示就绪，图形链补写失败单独结算。`health.ps1:160–185,208–217` 读任务状态、上次结果和最多 3072 字节启动日志，排除 UAC 取消。测试能确认截尾、取消、保留原错误，COM 的真实结果未验。 |
| W4 | **已补 181 秒调用等待和 600 秒迟到通道。** `windows_outcome.rs` 的独立线程处理迟到结果，确定终态后释放对应写入，失联和不确定结果保留。同一 hosts 写入和数据目录恢复跨路由去重，读取可重试。04:37 修订进一步覆盖登录及业务回执，详见下文。 |
| W5 | **已补失败隔离和重试入口。** `WindowsController.initialize` 返回布尔值，取消、过时状态和销毁不置 directoryReady。Rust 恢复后复查目录权限。`Composition.ts:139–164,203` 的 Windows 可见性读取先等目录就绪，`Bootstrap.ts:12–36` 延迟预热、偏好加载，首次 ready 后才启动会话和同步。失败时 `AppModules.ts:123,181` 限设置，`Setup/Visibility.tsx` 的 retry 重入加载，安装回调也受可用数据根限制。与原版 `App.vue:139` 的 await 相比，当前 `opened()` 异步发起同步，随后可初始化选中页。需核相同状态下的启动顺序、失败后发现重试入口及读写并发。 |
| W6、W7 | 复看开关、`configureSiteDns`、`syncSiteHosts`、`syncAfterHelper`、writer 与模块关机，03:23 所列修复仍在。Windows 未实测文件身份、系统写入、授权取消、刷新与退出收束。 |
| W8 | **已补版本区分。** `helper-go/{main.go,version_native.go,darwin.go}` 分平台取版本，Windows 与 Linux 为 52，macOS 沿用 51。`windows_helper.rs` 计划给安装和检查相同的 52，旧版 51 无法通过版本相等检查。保留原有 Go 读写参数和受保护的新参数。测试中见旧版本和字符串版本反例，未见真实 Windows 从 v51 升级、回滚或异根实例实测。精确授权根仍须由目录动作独立验证。 |
| W9 | **已接入 Windows 用户登录项。** 详见下文。原版工具箱 Port Kill 在 Windows 为普通权限 PowerShell 查询与 taskkill，当前 `src/modules/Tools/PortKill` 和 `crates/modules/tools/src/port/windows.rs` 已有正式入口，不应当成已接通特权 killPorts。按补充前审，后者需追到原 AI 故障处理调用者。其余消费方仍逐项开放。 |
| W10 | **已接入桌面 zip 归档。** 当前能从符合名称和机器类型的原始 zip 添加主备程序及许可证。尚缺真实 NSH Windows 发行物和系统运行证据。 |

### 用户登录自启和回执

1. `Setup/Index.tsx:71–77` 与 `AutoStartService.tsx` 的左侧 Windows 登录自启、右侧应用内组控独立。读取 `autoLaunch === true`，未配置为关，未见挂载即写任务。对照原 `AutoLanch/index.vue` 与 `AppNodeFn.ts:378–407`，`WindowsController.login` 只有严格 true 才调用 saveSettings，失败保留旧开关。偏好保存失败与已成功的系统动作分开，未自动重发任务。
2. 正式桥 `settings.windowsSetLoginItem` 经 `crates/application/src/lib.rs:225` 到 `windows_privilege.rs:329–362`。反序列化拒绝额外字段。只接受目标布尔和可选选择 ID，固定使用应用自身 FlyEnv.exe，隔离根不操作真实任务。普通成功直接结束，已提升失败、非权限错误和不确定结果都不改道。未提升且明确拒绝才用已选方式或弹首次选择。续办绑定第一次拒绝的 ID、方向和选择 revision，一次性取用，不重复普通尝试。显示原因只含开关方向、固定任务名和程序位置。
3. `broker.ps1` 在提升前保留原 SID。`login.ps1` 和 `helper-go/module/tool.go:1121–1175` 限用户任务 FlyEnvStartup。登录触发器 9 和 Principal 均为原用户，LogonType 3、RunLevel 0、PT0S，电池限制关闭，注册标志 6。删除调用系统目录下 schtasks，非零保留失败。Helper 分支 `health.ps1:68–71` 发固定三参，安装器的 SYSTEM 任务和用户任务分开。
4. **需校验登录路径和分支前提。** 原 `WindowsHelperFallback.ts:312–341,372–388,864–891,1437` 对普通和 UAC 都拒绝敏感、歧义及非受管目录，创建和删除前检查系统 schtasks。04:35 时 `login_executable` 只核当前程序、绝对路径和名称，`login.ps1` 仅删除时取 schtasks。Go 原实现本来就只在删除时查找。需分别验证正常安装目录、敏感目录、非受管目录和缺系统工具，避免把 Go 分支的条件推广到另两条路径。
5. **未决保护回查。** 04:35 时仅 hosts 和目录有摘要，带登录参数时未取摘要，且外层成功但内层值错误可能提前释放。反馈后 04:37 的 `windows_outcome::stamp` 按根、登录方向和程序位置跨 Local、UAC、Helper 识别同一操作，`windows_helper.rs::execute` 在 worker 内调用 verify，登录须 true，hosts 写须 changed 或 unchanged。仍需核 `runner.ps1:59–66` 在 Go 报 code 0 但登录或恢复的 data 缺失、类型错误或为 false 时先抛 helper_execution_failed 的分支。此时 worker 收到确定错误，可能在到达 verify 前释放写入。要测重复点击和迟到响应，不能只看一次 UI 动作的调用次数。

### 维护反例与消费方范围

- 原 `shared/AppHelperCheck.ts:203–211,304–312` 区分 version 与 health 的非零返回。Go 的 `allow-roots health validation failed` 属明确健康失败。04:35 的 `health.ps1:121–126` 除精确 invalid signature 外均归 helper_execution_failed，未命中确认条件。还要区分探测的签名分类与业务精确拒签后仅一次重签。原 `WindowsHelperIdentity.ts:167–173` 严格检查数字，PowerShell 实例记录的 schemaVersion、helperProtocol 需覆盖数字字符串等类型反例，不能只测试 RPC 返回的版本。
- 原 `main/Application.ts:708–710` 的退出权限路径调用 `AppHelperCheck`，按 `shared/AppHelperCheck.ts:326–329` 先核随包程序。当前 `runner.ps1:32–35` 的 hostsExit 早于第 56 行的主备存在性检查。反例是随包主备均缺、旧实例仍健康、退出需要特权写，此时应跳过写入并继续退出，不应尝试安装。
- W9 在本次读取时，机器 PATH、别名和机器环境、PowerShell 集成、Windows 机器 CA 查询与信任、非 hosts 的受保护文本及二进制保存、删除、AI 故障处理的端口结束动作，尚未取得从真实业务到受控权限执行的完整证据。未将 W9 的在途开发或其他平台通过计入 Windows 结果。

### 归档和本轮证据

`scripts/archive-windows.py` 面向 `nsh package --target windows --name FlyEnv` 的原始 zip，查唯一 FlyEnv.exe、PE 机器类型、重复及歧义路径，拒绝覆盖已有 helper 和 Licenses。按原可执行文件的父目录调用 `release_notices.collect_notices` 与 `package_helper.stage_helper`，保留原条目，加入 `helper/flyenv-helper.exe`、同源备份和许可证，再替换目标归档。与发布态 `windows_helper.rs::binaries` 及登录程序名称相符。普通项目名称未必生成 FlyEnv.exe，正式命令和真实生成物须一起核。

| 已读日志，目录为 `/tmp` | 直接证据和限制 |
| --- | --- |
| `flyhelper-pstest25.log` | 安装、停用、恢复、hosts、登录五组编译与压缩回读。实际 .NET 管道覆盖签名、登录三参及丢回复，健康与实例反例、40 组准备逻辑、限长诊断及退出 0、1 单次回执。按 `tests/parity/verify-helper-windows.ps1`，40 组为 hostsHelper、recoverHelper、check、repair 各 5 种检查结果乘 2 种恢复结果，不含登录 COM。真实任务检查和提权动作被替换，测试对端手发 READY。 |
| `flyhelper-package28.log` | 三个测试通过。Windows amd64、arm64 校验 PE、主备一致、解包布局、原 bundle 和许可证，拒绝错误架构与重复包装。`scripts/test-package-helper.py` 使用实际 Go PE 代替 NSH 主程序，模拟 Rust notices 收集。未验证完整真实依赖图及 Windows 启动。 |
| `flyhelper-wr26.log` | 五个协调单测通过，包括首次选择、保存失败、登录续办绑定、排队改选和 hosts 选择合并。不是系统授权测试。 |
| `flyhelper-wui34.log` | 十个 macOS NSH 注入用例通过，含登录成功后才保存、结果未知不自动重放、取消和首次拒绝后不重复普通尝试。未触达 Windows 后端。 |
| `flyhelper-wincheck35.log`、`flyhelper-wincheck42.log` | 依执行方说明做 Windows 交叉检查，日志末行为 dev profile 完成，含警告。日志未列完整命令，不能证明打包或运行通过。 |
| `flyhelper-winout18.log`、`flyhelper-wo41.log`、`flyhelper-wo42.log` | 旧版迟到回执单测一项通过。新增用例的首轮编译因找不到 verify 失败，补齐后两项通过，含跨路由登录和 hosts 未决写入。Rust 夹具没有经过生产 PowerShell 的业务错误转换。 |

**后续优先级。** 先核不确定写入是否会被再次派发，随后验证健康失败的提示、实例记录的类型、登录程序范围与缺 schtasks 分流。用正常桌面发行包在可回滚 Windows 环境验用户登录、任务创建及删除、UAC 异账户批准、真实 Go 签名与版本升级。补齐 W9 的其余消费者前，不能作出 Windows 全覆盖结论。
