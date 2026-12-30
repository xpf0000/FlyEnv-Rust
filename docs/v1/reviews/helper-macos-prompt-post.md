# macOS 帮助程序授权提示身份独立补后审

2026-12-28，审查人 `/root/privilege_post`。承接 [提示前审 P1–P3](helper-macos-prompt-pre.md)、[安装和归档后审](helper-macos-enrollment-post.md)、[实现记录](../modules/helper-macos-prompt.md)。本次聚焦 `surface.helper` 的 HLP03.forward、HLP03.reverse 及启动、诊断和手动安装与 HLP02、HLP04 的交接。没有代签 HLP03 或整个目标。

**结论为 OPEN。** 新路径有独立 FlyEnv 授权小程序，身份资源、固定命令、入口约束和分层验签均有代码依据。用替身验证的参数、回执和本地归档不能证明正式 Developer ID 请求、系统授权画面及守护进程已在真实主机生效。发布设计和已实际执行的检查分述如下。

## 基线与审查方法

- 实核 `../FlyEnv` master 干净，HEAD 为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Rust main HEAD 为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，在未提交改动上审查。核 `/tmp/flyhelper.start` 111 行及 Git diff，单独读未跟踪 `crates/platform/src/elevation/prompt.rs`、`prompt/{build.sh,main.applescript,Icon.icns}`、`tests/parity/verify-helper-macos-prompt.py`。核 `build.rs`、`elevation.rs`、监督命令、安装脚本、守护进程定义、应用和 TSX 调用、归档与测试增量。原始状态表不能还原所有已脏文件，并行工作亦不全属本包。
- Rust 起点与此次前审时点均由 osascript 直接提示。原有固定引导、调试摘要、私有暂存和站点 120 秒上限继续保留。工作区其他批次已有公共维护互斥、健康检查、手动 PTY、启动及错误通知。本包替换图形请求者和响应路径，未认领这些既有行为。
- 直接看固定原版、已删断言和历史修复，用内存解读原嵌入 ZIP、plist、脚本、图标摘要及本地已有调试产物头。审查人没有运行新旧小程序、构建、GUI、提权、发布或改动实现。以下运行结果均来自主线已有日志和对应断言，简称匹配 `/tmp/flyhelper-<编号或名称>.log`。精确核对系统 UI 仍需专门实机。

## P1 进入、确认和安装所有者

**原版来源。** `src/render/store/helper.ts:31–99,134–196` 在业务发现不可用时询问，确认后显示常驻可关闭的进度并请求安装。关闭通知不会取消系统授权。`IPCHandler.ts` 转到 `src/main/core/AppHelper.ts:379–458,482–542`。系统健康时直接就绪。确需安装才通知并执行，重复图形安装共享结果，手动终端与图形互斥，安装完还要等健康与就绪回调。设置的 `Setup/FlyEnvHelper/setup.ts` 在 macOS 先检查，失败按原因分到终端或缺二进制提示。没有以进入设置代替用户同意。

**复用（REUSE）。**

1. 交互失败由 `src/bridge/index.ts::nativeFailure`、`App.tsx::onHelperUnavailable` 进入 `src/components/FlyEnvHelper/Controller.ts::need` 和 Index.tsx 的询问。显式拒绝、已有安装或非空闲时不派发新的图形安装。仅关闭进度不会撤销系统任务。普通业务失败本身不会从这条路径重放。
2. Controller 的 pending 合并活跃等待，authorization 使超时后仍能关联原请求。原生 `settings.helperRepair` → `crates/application/src/{lib,helper}.rs` 校验空请求，由 AppContext 指定根。`platform/src/helper/maintenance.rs::repair` 获得原子 Lease 后复查健康，健康则不调用提示，仍执行 after_ready 并返回未实际安装。不可用时才准备 Installer 和 authorize。界面聚合与 Rust 拒绝竞争者是两层约束。直接并发桥请求可能收到 helperBusy，不能声称后端为任何调用者共享同一个 Future。
3. 设置的 `owner.fix()` 调用 `settings.helperCheck`。健康显示修复成功，缺二进制有单独分支，其余检查失败打开手动路径。终端通过 `settings.helperTerminal` 管理固定会话和 `/usr/bin/sudo` 参数。恢复已有会话不会新建安装，待进程和健康检查完成再释放所有权。未把图形小程序接入手动安装、独立证书授权或无条件的启动检查。
4. 站点显式授权另经 `crates/modules/hosts/src/split_dns.rs` 检查 install 和修订、已就绪状态，再进 `elevation::install_helper`。同一提示实现和安装租约，独立 120 秒预算覆盖签名预检与启动等待。此处的 Lease 到该调用返回即释放，后续由站点以 100 ms 间隔最多约 5 秒核已授权根并复核状态，并非公共维护的 30 秒健康重试。站点锁、修订与独立偏好结果未被公共图形安装替换。

## P2 请求者身份、资源与权限

### 固定原版身份

`AppHelper.ts:130–142,350–375,505–510` 动态引入正式 `src/shared/Sudo.ts`，name 为 FlyEnv，开发使用 build/Icon.icns，生产为应用资源中的 icon.icns。`configs/electron-builder.ts` 对应旧宿主 phpstudy.xpfme.com。`Sudo.ts:102–177,325–351` 先取临时目录和 USER，按 UUID 解包 FlyEnv.app，覆盖图标、修改 CFBundleName、写命令文件，再从 MacOS 目录直接运行 applet，按结果清理。没有走 Sudo-Raw.js。

只读解码原版常量，ZIP 7818 字节、13 项，SHA-256 为 `728a0cbadd939d3cc1f5270153d271daa24120625b2caf950d35b2b45f5589de`。模板名 Password Prompt、标识 com.sudo-prompt、LSUIElement 为真、无独立 CFBundleDisplayName。实际名字经 macPropertyList 改成 FlyEnv Password Prompt。改写为 osascript 的中间版本已由 `02efa6f5` 的 macos-helper-hardening-review 第 11、12 节撤回，`5d164f9b` 再次说明保留名称、认证和图标，取消类型另行统一。

### 新版身份与分流（ADAPT）

| 项目 | 独立核查 |
| --- | --- |
| 提示外观资源 | `prompt/build.sh` 调系统 osacompile 生成 FlyEnv.app，写 FlyEnv Password Prompt、LSUIElement 和 applet.icns。固定原版 build/Icon.icns 和新资源 SHA-256 均为 `6e21c1759177f5515e6dfe44f8a7a7de06aeb5126983b27ab8102897fa14a66a`。未让宿主图标替代原图标。 |
| 实际生成物 | 只读抽查 `target/debug/build/flyenv-platform/{bf973bebd93a0afe,bdf6ccac6001916a}/out/FlyEnv.app`。两份 plist 名称、LSUIElement、图标键一致，均无 CFBundleDisplayName，执行文件为 applet，授权模式字段长 64，应用内图标摘要同上。Mach-O fat 头均有 x86_64 和 arm64，不能据此推定两种机器均跑过。临时构建目录不保证后续保留。 |
| 分离身份 | 新小程序标识 `com.flyenv.native.poc.helper-prompt`，宿主 `com.flyenv.native.poc`，特权二进制 `flyenv-helper`，launchd 服务 `com.flyenv.helper`。标识与旧模板、旧宿主有差异。保留现仓库签名身份，不能把宿主、提示应用和守护进程当成同一个签名要求。 |
| 开发 | 平台 build.rs 限本机 macOS debug。用现有开发 pin 或离线本地 Go 构建并 ad hoc 签名。跟踪构建脚本、图标、AppleScript、引导和作业资源。编译时写入提示可执行文件摘要。运行时校验 Helper 及其私有临时副本、提示文件摘要、签名和与 Helper pin 一致的 profile，未将运行时环境、前端目录或脚本输入当成另一套可信摘要。缺 Go 或提示构建失败时有警告，不能把警告当作已提供可用开发安装。 |
| 生产 | Installer 从当前宿主 Contents 下固定资源定位 Helper，预查含断链的应用资源路径。`prompt.rs` 由该路径推导 `Contents/Helpers/FlyEnv.app`，拒绝 Helpers、包和列出的关键资源链接，检查 executable。启动前以系统 codesign 严格、深度、全架构校验小程序，要求固定标识、production、Apple 锚、Developer ID 证书和团队 `956BZQ2F2P`。验签失败归签名拒绝，不降格为开发模式。二次启动按路径打开，没有同一文件句柄贯穿验证与执行的实测，未推断任意替换时序都安全。 |

### 生产发布及临时文件

- `Installer::prepare` 规范数据根。原版从 main 用户信息取得 UID:GID 和原安装根，按架构选择 Helper。新版桥不接受命令、脚本、认证方式、UID/GID、路径或摘要，只在本地两个进程间传 Helper 和数据根。小程序内从普通账户 `/usr/bin/id` 取得 uid、gid。生产按自身包路径定位宿主 Resources/helper/flyenv-helper，核相符后强制使用推导值。开发限制暂存路径前缀，真正的内容约束另由 pin 和签名承担。数据根在小程序侧只做绝对路径门槛，不能据此称小程序验证了任何调用者身份或完整根归属。
- 旧版 `Sudo.ts` 的临时命令文件、写 sudo 时间戳、chown 结果文件不迁入。新版在构建时嵌入固定引导、内层安装器和 plist，解码后逐个 quoted form，`env -i` 和固定 PATH 后执行 `/bin/sh -c` 的固定脚本，参数为 Helper、账号、数据根、内层脚本、作业和验证模式。系统的 `do shell script … with administrator privileges` 是唯一图形提权点。没有把用户输入拼进脚本体、向界面暴露 shell 或自绘口令框。外层普通小程序不收口令。
- `install-helper.sh` 查 root 暂存父目录及应用资源链接，生产对宿主作严格全架构深度验签与协议 51 检查。只在受保护目录创建 root 私有副本，去继承 ACL，写入内嵌脚本和作业，清隔离属性。执行前另验私有 Helper，生产要求固定 ID 和官方证书，开发要求内容摘要及签名。正式小程序先验、提权后宿主再验、私有 Helper 再验三个环节不能相互替代。调试助手临时副本为 `/private/tmp` 下的 NamedTempFile，校验后随 Installer 持有，正常离开作用域释放。
- `helper/flyenv-helper-init.sh` 检查 root、暂存位置、文件、作业格式及账号。查询旧作业，必要时先 bootout，待旧注册与旧 PID 均消失，再由已验证的副本安装策略和密钥。发布二进制及 LaunchDaemons plist 分别采用新文件后移动，清隔离，再 enable、bootstrap。plist 的固定服务、程序路径、KeepAlive、RunAtLoad、日志位置和关联宿主不因新提示改变。旧进程退出等待本身没有独立固定截止。后续环节失败不保证恢复已停止的旧服务或将所有文件一起回滚。
- 小程序在构建目录或归档内长期保留，授权时不再按 UUID 新建用户可写 applet。构建脚本仅接受预定名称、空目标和有效 profile，在同级临时目录生成后移动，EXIT trap 与信号分支清理。root 临时目录也有 trap。临时输出为 `command.rs` 的私有文件，stdout、stderr 各有 1 MiB 上限。监督进程清环境、使用私有进程组及 EOF 监视，在退出和取消时回收，等待异常交给 reaper。模拟关闭不能证明系统认证服务内的实际特权命令也已终止，或强杀后没有文件残留。

### 归档和签名限制

`scripts/archive-macos.py` 先检本地 ad hoc 输入与宿主架构，仅修改暂存副本。按受管 Helper、嵌套 FlyEnv.app、协议键、插件 worker 和宿主重封顺序处理。拒绝链接或占用的目标，沿用之前归档成功后才替换旧文件的规则。`scripts/test-archive-macos.py` 解包后校验小程序存在、路径类型、签名、可用架构、模式、名称、标识、LSUIElement 和图标字节，检查宿主输入未增加这个包。

本地归档把模式置 production，但构建脚本用 ad hoc，生产运行时的官方证书要求不会因此满足。按当前代码，若维护确需安装，未按生产要求另签的嵌套提示会在授权前被拒绝。即使宿主自行重签，仍须满足小程序与私有 Helper 的独立条件。当前脚本不能被当作已具备可直接用来生产授权的官方签名分发流水线。系统实际显示哪个名称、图标、文案、来源和按钮，以及焦点归属，均不能用 plist 或解包结果签结。

## P3 退出、诊断与完成标准

### 从固定原版核对结果

原 `Contents/MacOS/sudo-prompt-script` 把命令输出、诊断和退出码分写再以 0 结束。macResult 读 code 的 ENOENT 才是取消，实际命令非零用错误回传。图标、解包、启动及其他读取失败不能当取消。成功等清理结束，异常清理保留初始错误。原手段避免了用 AppleScript 退出或 stderr 单独推定成功，也避免另一个错误框。`AppHelper.ts:94–142,505–540` 只剥离精确的命令前缀，再从真实诊断首个合法标记及支持列表判断。旧 WindowsHelperState 的共用回复把 msg、stderr 分别截 4096 个字符。业务消息在原 `GlobalIPCOn.ts`、helper store 继续判断待决结果，签名、版本、ACL 与等候限时走信息框，详情格式化后最多 1024 字符。用户取消静默，其他安装失败保留手动安装。

### 新路径与本轮纠正

1. `main.applescript` 在成功时单独回一行零状态。捕获系统或脚本错误时返回状态及原因，-128 留空。`prompt.rs::receipt` 先看小程序退出，非零退出或信号不会因缺输出就转成取消。正常退出且无回执对应取消，缺换行、非法整数或零状态带错误文本不算成功。命令内容含全部错误标记也不参与解析。真实 AppleScript 原因的回车归一化。脚本中出现字面 “(-128)” 不代表用户取消。
2. **多标记反例。** 首次审到的实现用 contains 固定按签名、版本、ACL 排序。例如先报版本、后有签名的诊断，会错误选择后者。447 改为只取首个语法成立的标记。对照固定版正则，前缀忽略 ASCII 大小写，代码须是原拼写的七种之一。首码未知、大小写不符或伪取消不继续寻找后面的签名，含连字符的非法码不构成合法首标记。测试覆盖带中文前缀、七种已知码和上述反例。此项有旧代码静态反例和修后测试，没有宣称跑过混合标记的失败前态。
3. **取消和无效调用。** 早期脚本对参数数目错误、相对数据根和不在开发暂存目录的路径也空返回。合法父进程应只给两个绝对路径，但此时无效调用与用户取消同形。446 的五组子例实际失败。447 改为显式错误并核非零、非 -128、诊断非空且无命令副作用。模拟 -128 保持无回执。缺失真实输出的其他异常如恰好正常退出，仍不能从空回执本身证明发生了用户取消。
4. **接口差异。** 新路径用状态和原因替代临时三文件，成功不会像原版一样把命令两路原文交 appDebugLog。失败保留诊断文本，通过原生 Error 传递，未见旧版两个 4096 字符独立字段或退出码原样穿桥。UI 仍对信息框格式化和截到 1024。取消内部码为 cancelled，界面同时兼容 elevation_cancelled，普通安装失败可进入手动终端。提示本身校验失败为明确的签名拒绝，开发摘要不符的 helperChanged 也走信息框。未测试真实授权失败时标准命令对输出流、换行和系统附加上下文的改写。
5. **成功与迟到。** 公共维护在授权后复核是否仍活动，按版本 51 和签名健康探针核身份与响应。只对不可达按 250 ms 至 2 s 退避、总计约 30 s，其余拒绝不循环。健康失败不执行 after_ready。成功持有维护租约到就绪回调返回，`application/src/helper/data.rs` 尝试准备目录，独立失败不推翻已装结果。活跃等待成功由 Controller 调一次注册的同步，`Composition.ts` 进入 hosts.syncAfterHelper，后者失败单独通知。前端 300 秒等待上限不杀公共授权进程。无人继续等待时，迟到结果由全局通知逻辑接收，不补发原活动等待者的同步。复核了失败不自动再开图形授权以及关闭后不重复派发的现行代码，未实际操作系统弹窗。

## 证据边界和仍待覆盖的入口

核对历史 `885e2c2b` 删除前 `043533fa41973ca81e9bb3863a99314fb637bbe3:scripts/macos-helper-installer-test.ts` 和 `helper-install-failure-test.ts`。当时在图形运行边界替换启动，检验临时 plist、名称与图标、字面参数、缺 code 取消、命令伪标记、发布后无权读取密钥、信息框和手动分流。固定 HEAD 的安装脚本测试并不能取代这些图形断言。下表为后审独立比对过的日志、测试体与限制。

| 主线证据 | 结果与实际覆盖 |
| --- | --- |
| mac-prompt433 → 434、438 | 433 四例因构建脚本尚不存在而失败，说明起点缺少该部件，未复现系统密码框差异。434、438 各四例通过。 |
| mac-prompt441 | 六例通过。`verify-helper-macos-prompt.py` 拷贝源到临时树，先移除唯一管理员调用，真实调用系统编译器和签名工具。使用无系统写入的替身脚本，验证显示身份资源、字面参数、收到退出 19 的三种真实错误原因、取消无副作用、生产路径约束及错误 profile。另一个用例捕获实际引导、安装器和作业拼出的命令，逐项比较 shlex 拆出的值，没有执行该引导。替换图标或 main.scpt 会破坏检验。 |
| mac-prompt446 → 447 | 新无效调用用例覆盖无参数、缺一个、多一个、相对数据根和错误开发路径，446 同一用例五个子项均失败，447 共七例通过。旧用例曾直接接受空回执，未把该旧断言计作修复。模拟取消用脚本抛 -128，未点真实系统取消。 |
| mac-test439 → 447 | Rust 定向 21 → 22 通过，447 另有 41 项过滤。含第一标记、伪取消、损坏回执、签名拒绝、链接、两个路径参数、私有调试副本、监督取消与回收、互斥到回调、健康探针和身份失败。生产启动测试以闭包替代验签与进程调用。调试签名测试实际调用 codesign、替换提示进程，但缺自动开发 pin 时会提前返回，单看通过行不能断定所有构建都执行了验签。 |
| archmac436 → 437 | 436 解包后应用内缺授权小程序，437 实际归档解包校验通过，原输入保留，错误 Helper 不替换前一归档。runtimeInfo 针对 worker，没有启动授权小程序。437 早于 447 的脚本错误分支修订，不代表最后字节重新归档。 |
| rel444，inst448 | 前者有 release 构建检查完成记录。后者为安装器 18 项通过，含真实 ad hoc 签名与不可作为生产的负例、不同架构宿主、私有暂存、链接、错误协议、旧进程延迟退出、策略和发布失败、信号清理。路径和 launchd 操作用隔离夹具，未实际停止系统服务或写入生产目录。 |

[macOS 证据记录](../evidence/macos/helper.md#macos-授权小程序) 还记录正式签名要求拒绝临时签名的独立校验。其具体返回值归主线记录，本审核查上述验签条件及测试，未自行运行或将之作为正式签名成功证据。此前 [通知和信息框后审](helper-message-post.md) 以及 [应用内界面证据](../evidence/macos/helper.md#同状态界面和操作) 涵盖授权前后的一部分视图。读过 `tests/ui/Helper.test.tsx` 的取消、诊断、合并、超时及手动回退断言，授权和 PTY 为替身。本轮没有原版与新版同系统状态下的真实密码框对照截图。

### 下一轮可复测项

- 在隔离 macOS 账户，分别用正式签名包和调试包，从普通业务拒绝、设置、单独站点显式登记及已有健康实例进入。对比固定原版同语言和主题下的小程序名、图标、应用焦点、说明和按钮。开发与正式、Intel 与 Apple Silicon 分开记录。不得保留用户识别信息、口令或私有路径。
- 独立记录拒绝、取消、确认、关闭进度、重复操作、手工终端竞争、300 秒后返回、站点 120 秒超限及应用退出。核真实系统授权次数、额外错误窗口、私有文件回收和终态。避免仅凭界面关闭推定提权脚本未运行或已终止。
- 对 447 后正式归档再校验内外签名、模式、协议、CPU、原图标与脚本完整性。在专机验证旧服务停止、真实执行账号、发布、验活拒绝、就绪回调及一次独立补写，按提交阶段检查失败影响。当前不具备据此关闭 P1–P3 的全平台证据。
