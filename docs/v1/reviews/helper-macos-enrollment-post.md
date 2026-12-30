# macOS 帮助程序安装、归档与诊断独立补审

2026-12-28。审查人 `/root/privilege_post`。对象为 [M1–M5 前审](helper-macos-enrollment-pre.md) 对应的 `setting.FlyEnvHelper` HLP02.forward / HLP02.reverse、`surface.helper` HLP03.forward / HLP03.reverse，及其与 HLP01 业务通知、HLP04 成功补写的接点。原版 `../FlyEnv` 固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Rust 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，复核未提交工作区至第 352 轮。所称编号日志在当次机器 `/tmp/flyhelper-*.log`。长期证据见 [macOS 记录](../evidence/macos/helper.md)。

**结论为 OPEN。** 三处由源码或反例确认的问题已在本轮工作区更正，分别是本地宿主和归档架构不符、授权前断链被误分为缺文件、两次探测之间进程被替换却继续等待。另复核了 AppleScript 诊断和加载按钮颜色补改。现有证据能支持本地 ad hoc 归档、隔离安装脚本、私有套接字、已有健康服务的设置入口与受控状态的对照。尚不能签收官方身份发行、首次授权、真实升级和服务生命周期，更不能据此关闭其他平台或整个帮助程序。

## 核对方法与基线

- 检查两个仓库 HEAD、状态，取固定对象和历史脚本。比对 Rust 起点、`/tmp/flyhelper.start`、实际 tracked diff 和未跟踪文件。开始时工作区已有改动，起点状态表共 111 行。起点清单没有这批平台引导、plist 和归档文件的脏项，清单本身只标路径，不能证明所有已脏文件当时的逐行内容。未把起点已存在的保护认作新增业务。
- 补读未跟踪的 `helper-go/build-darwin.sh`、`tests/parity/verify-helper-macos-installer.py`、`crates/platform/src/helper/maintenance{,_tests}.rs`、应用维护路由、控制器、原版及原生截图驱动。逐项从原版找去向，同时从新界面、桥、生成物、权限和写入反查依据。未用新增测试倒推原版要求。
- 本审只读源码、Git 对象、日志、截图和二进制头，独立复算矩形并按 sRGB 抽样。以下构建、测试、界面结果均据主线记录核对。未重建或启动应用，未授权、安装、替换系统服务、读取系统密钥或执行实际业务写入。

## M1 桌面产物与目标

**正向。** 原版 `.github/workflows/macos-version-build.yml`、`src/helper-go/build.sh`、`configs/electron-builder.ts`、`build/afterPack.ts:75–109` 分别选择目标 x64、arm64，构建整包 Go，复制对应二进制到 `Contents/Resources/helper/flyenv-helper`，去 quarantine、设 0755，带启动脚本和 plist。封签版本见 `scripts/helper-version-sync-test.ts`。应用 4.21.2 与协议 50 独立。正式签名、公证条件及无身份本地配置另见 `build/notarize.ts` 和本地 builder 配置。

- 新 `helper-go/build-darwin.sh` 由 `crates/platform/build.rs` 和 `scripts/archive-macos.py` 共用。固定 darwin、arm64 或 amd64、CGO、xcrun 选 SDK 与 clang、对应 `-arch`、最低 12.0、整包只读模块构建。对 mac338-arm64 / mac338-amd64 各自用 file 和 `xcrun vtool -show-build` 只读复核，确为 arm64 / x86_64 Mach-O，均为 MACOS、minos 12.0、SDK 15.1。未据此推定 Intel 上可运行或系统 12 实际兼容。
- 调试同主机目标沿用本地离线构建、ad hoc 标识 `flyenv-helper`、嵌入摘要。已有显式开发摘要时优先用它。工具不足会警告，检查现有健康服务并不依赖重新生成程序。正式执行分支不读运行时环境切换二进制。
- 本地归档先校验 ad hoc 输入，在独立暂存副本填充资源。默认使用上述构建，外传 `--site-helper` 和默认路径均检查常规文件、非链接、架构、全架构签名及标识。复制字节到新目标、去 quarantine、0755、复验。原版同样把副本设成可执行，未给输入文件新增执行位前置条件。保留原输入与旧归档。写入封签协议后签 worker 及外层，再原子置换 ZIP。脚本和 plist 在 Rust 中由 `include_str!` 封入宿主，安装时还原，未随意引入旧 `flyenv.sh` 或整个 helper 目录。
- 原应用 `phpstudy.xpfme.com`，新应用 `nsh.json` 为 `com.flyenv.native.poc`。本轮把原 plist 唯一的宿主关联项对准后者，生产验签与之相符，保持团队、Helper 标识、系统 label、路径。Rust 的站点扩展在本轮前即使用 51。当前 Darwin 的 Go 常量、维护端 VERSION、Info.plist 和正式引导均为 51，非 Darwin 的 52 未引入。旧协议 50 无法按 51 通过健康检查，两套桌面共用系统服务，交替安装可能替换对方，缺真实切换演练。

**反查与修订。** 初审归档按 `platform.machine()` 选 worker、Helper 和 ZIP 名，仅验外层签名，异构单架构宿主也能进入。`enroll347red` 的真实异构 ad hoc 应用反例预期抛错却未抛。修后 `verify_input` 从本地 Info.plist 读取 `CFBundleExecutable`，限制为单个文件名，拒绝关键目录、属性文件及二进制链接。`verify_native` 对实际宿主、worker、Helper 分别检查本机切片。`enroll348` 18/18，`archmac344` 及修后 `archmac348` 真实暂存、解包、验签和失败保留旧包，记录 518 个包中 39 个 worker 依赖。后者的 runtimeInfo 由插件 worker 回答，不能证明 Helper 启动。负例中的失效 worker 也不能单独证明坏 Helper 被拒，后者另见 348。

**界线。** 此流程按本机出包，仅要求包含本机切片，没有通用二进制各切片完全相同的断言。原版有按目标发行流程。当前脚本只接受 ad hoc 输入，重签外层时仍用 ad hoc，带官方签名的单个嵌套文件仍无法取得生产授权。归档时校验签名结构与标识，不会执行外传程序验证其真实协议。外传同名旧版即使结构合格也不能由打上 51 的 plist 证明协议相符。正式发行工具链、两架构实际包、正确团队验签、hardened runtime 与适用的公证凭证均未闭合。348 的真实 ad hoc 拒绝恰好证明生产校验仍然生效。

## M2 入口、资源、授权与诊断

**正向。** 原版 `src/render/components/Setup/FlyEnvHelper/setup.ts:7–35` 的设置按钮、`src/render/store/helper.ts` 的业务确认，分别抵达 `src/main/core/AppHelper.ts:162–236,350–375` 的固定引导。核对新版 `src/modules/Setup/Index.tsx:119` → `HelperSettings` → `Controller.fix`，以及应用级 `onHelperUnavailable` → `need` → `repair`。Rust 路由见 `crates/application/src/{lib,helper}.rs`。

1. 设置先查现有服务。健康只报成功，明确 `helper_binary_missing` 只报失败，其余失败开内嵌终端。原版 `AppHelperCheck.ts:327` 的二进制预检限 Windows。新版 macOS 查健康时不先检查包内资源，缺文件不会使正在服务的实例失效。健康设置点击实据见 healthy349。浏览设置和普通失败本身都不授权。
2. 业务不可用先显示确认，拒绝即止。确认后立即显示安装中，后端 `maintenance::repair` 再探测，已健康则跳过授权、回调仍执行，返回实际安装标记 false。未健康才准备资源。授权中的重复业务通知被抑制。Unix 业务明确 ACL 拒绝独立报错，不靠安装绕过。真实缺包在 `Installer::prepare` 仍报既有 `helperMissing`，不同于设置健康检查里的 `helper_binary_missing`。GUI 普通错误可回退手工，缺包时手工也不能成功。
3. `settings.helperCheck`、`helperRepair` 收空对象，`helperTerminal` 仅接收列、行、是否仅恢复。拒绝未知字段。操作人由进程的 getuid/getgid 取得，数据根来自 AppContext，经 canonicalize。原版是 `realpathSync(dirname(Server.AppDir))` 的 PhpWebStudy / FlyEnv 运行树，新版沿用本仓库站点绑定的 Native profile，默认 `~/Library/Application Support/FlyEnv-Native-PoC`，隔离 profile 走其自身。恢复共享目录另按 `ServerPaths::for_profile` 判断。健康检查不会把既有授权自动改绑给当前 profile。新安装仍会改写唯一的系统登记，不能保证各 profile 各有一套。证书的默认账户、完全未安装等专用限制在 `split_dns/certificate.rs`，没有移作所有设置修复的附加条件。
4. 两路复用 `elevation.rs::Installer`。终端为固定 `/usr/bin/sudo` 和参数向量。GUI 为固定 `/usr/bin/osascript`，逐项取 quoted form，均用空环境、固定 PATH、`/bin/sh -c` 和编入的脚本。生产源取自运行宿主 Contents 下，桥不能传脚本、服务名、程序或数据根。调试源使用构建时固定的摘要、私有中转再核摘要、管理员副本再次核摘要和标识，保留 Rust 本来就有的保护。开发提示相应说明本地签名及嵌入安装器。原版开发提示写 unsigned，不能照其字面误报新构建。

**反查 M2 的修正与差异。**

- 初版 Rust 的 `is_file` 对断链先报 `helperMissing`，触发普通错误的终端回退，脚本内原有的拒绝链接到不了。补改 `production_source` 先查 app、Contents、Resources、helper、Info.plist 和二进制六处，再判缺文件。mac-test352 对每处断链和指向目录的链接均断言 `helper_signature_invalid` 与具体原因。授权后 shell 再查，348 中有指向真实文件的链接拒绝。正式脚本和 plist 已嵌入，旧版两个外部脚本路径不再开放。
- `install-helper.sh` 对暂存父目录链逐级拒绝非目录和链接。生产在创建暂存目录前查来源、全架构深度严格验证宿主，再检查已封签的协议版本。原版先创建目录并去继承 ACL，本项目保留原先先检宿主顺序，多个故障并存时首个错误可能不同。宿主和私有 Helper 都校验 Apple generic anchor、中间证书扩展 1.2.840.113635.100.6.2.6、叶扩展 1.2.840.113635.100.6.1.13 和团队 956BZQ2F2P，分别绑定本项目宿主 ID 和 `flyenv-helper`。
- `set -eu`、umask 077，`/private/var/root` 下 mktemp 私有目录、去继承 ACL，cat 二进制、printf 原样还原脚本与 plist。仅三份文件，目录与二进制 0700。补回三文件去 quarantine，在验证私有 Helper 后才执行私有脚本，参数依次是二进制、plist、账户、数据根。HUP、INT、TERM 依次以 129、130、143 退出并走 EXIT 清理。348 是在去 ACL 后注入信号，未覆盖每个后续阶段或强杀。
- enroll335red 13 例中有宿主关联和签名分诊共四个失败，342 达 17/17，348 增至 18/18。脚本保留阶段错误标记，能区别 staging 父目录、链接、宿主、协议、私有二进制。两类验签失败继续给出 `Use an officially signed build.`。GUI 报错处理通过专用前缀和末尾数字剥除系统包装，保留前置诊断、换行、原标记和正文自带的括号。原版 `toAppHelperInstallError` 区分 reason 与 stderr，新版用类型码和消息传递。mac-test352 用真实 osascript 运行相同错误处理器，替换了唯一提权动作，核三个分类、带括号的原因和 -128 取消。未执行授权命令，无法证明所有系统语种、签名错误实际 stderr 或授权中断的最终显示。
- 原版 `src/shared/Sudo.ts:128–177` 临时 applet 设置 FlyEnv Password Prompt 名称及图标，收回状态文件，缺结果码按取消。新版直接调用 osascript，无同样的 applet 身份或结果文件。-128 静默可证，真实提示名称、图标、用户中途关闭及无法返回结果的等价性 **OPEN**。脚本运行目录、诊断和命令构造均未发现把任意 UI 内容当命令或显示客户密钥的接口。

## M3 旧进程、授权文件与发布

**正向。** `static/sh/macOS/flyenv-helper-init.sh`、Rust 起点和现工作区 `crates/platform/src/helper/flyenv-helper-init.sh` 内容相同，Git 对象前缀 `293df30feb4e`。Darwin 策略、Unix 策略和 socket 代码也沿用原版。Rust 起点已有的 `darwin_acl.go` 站点能力未被整文件覆盖。

1. 内层校验 root、私有位置、普通文件、plist 和账户格式、绝对根。只补缺失的 `/Library/Application Support/FlyEnv` 与 Helper 子目录，root:wheel 0755，保留已有目录权限及 ACL。
2. `launchctl print system/com.flyenv.helper` 仅认可两条既定缺失文案。已注册则记 PID、bootout，每 250 ms 等到注册消失且旧 PID 不在。无 PID 仍等注册消失。没有固定五秒截断。查询或停止失败不会继续换密钥。
3. 私有二进制运行 `--install-darwin-policy`。Go 核实正整数非 root 账户、匹配主组、规范且存在的非根数据目录，生成 32 字节随机密钥。密钥 root 0600，指定用户读 ACL。策略 0644，写入同步替换并移除策略文件继承 ACL。再分别经 .new 替换系统 Helper 0755 和 `/Library/LaunchDaemons/com.flyenv.helper.plist` 0644，root:wheel。尽力移除发布件 quarantine，依次 enable、bootstrap。失败前可能已退旧或部分发布，未承诺整套回滚。
4. plist 程序仍为 `/Library/Application Support/FlyEnv/Helper/flyenv-helper`，RunAtLoad 和 KeepAlive 开启，标准输出与错误指向 `/var/log/com.flyenv.helper.log`。没有增加另一套 label、任意命令、读设置触发服务注册或退出桌面卸载常驻服务的动作。

**反查证据边界。** 348 的临时目录和沙箱实际测试含引号、空格、中文和美元符路径、无关锁定项、仅三文件、隔离属性、继承 ACL、既有 0775 / 0777 与新目录 0755、账户形状错误、旧 PID 延迟、查询和停止失败、策略与发布失败不注册、bootstrap 原码 5。测试对 launchctl、root 身份、策略可执行体及等待作替身，install 去掉所有者参数，部分签名检查以分支替身注入。28 次轮询只计数。没有真实写根目录或实际等待旧 daemon。未单独实测无 PID、第二种缺失文案、注册延迟、enable 单独失败、实际 UID ACL 与新进程读钥。发布成功文字仍只是进入后续验活的前提。

## M4 退出码、健康、并发与界面

### 进程和已完成步骤

- 原版 `IPCHandler.ts:916–930`、`AppHelper.ts:411–458,482–542`、`Application.ts:689–703`。新版 GUI 与手工共用 `maintenance::Lease`，覆盖准备、真实命令返回、安装后核验及就绪回调。手工终端由固定 owner、namespace、key 保持，`reserve_interactive(...).after_success(...)` 只在成功退出时调用 `TerminalInstall::verify`。非零退出、取消、丢连接和 post 错误不走成功路径。退出码 5 在隔离脚本层已证，未把它认作真实 sudo、PTY、桥、UI 全链证据。
- `Controller.attach` 重新挂接既有会话，晚回执受当前会话和一次性完成标志约束。仅在启动回执不明确时尝试 resumeOnly，找不到会话不会重启。失败通知后释放，释放回执丢失保留同一对象，不重复安装。完成保留可见对话框，成功保留终端，允许用户关闭。应用层 `App.tsx` 挂载，不依赖设置页生命周期。
- GUI 持有授权 promise，前台只等 300 秒。授权未结束时可重新等待，普通业务不再发起另一轮提示。Rust `command::helper_authorization` 无前台五分钟截断，应用退出时由监督路径取消。站点原有显式登记另有 120 秒截止，未推广到公共修复。直接绕过控制器并发打两次 repair RPC 会因租约拒绝第二次，原版主进程本身也能共享图形请求。正式前台通过共享 promise 合并，未见正常点击新增授权。
- `data::after_ready` 尽力恢复目录，默认 profile 才尝试共享运行树，隔离 profile 不借此获取原版数据根。目录失败独立记录。原版目录就绪事件适用于原主进程，本项目已有打开的 AppContext 与按需初始化，未核到完整复现每一项外围事件。手工确认成功先触发一次补写再通知，图形成功通知并触发一次补写，均经 `src/app/Composition.ts` 的 `onHelperInstalled` 到 `hosts.syncAfterHelper`。失败单独报错，不重复授权，不回滚已装结果，不自动重放最初业务。无等待者的迟到图形成功只有全局通知，未再触发补写。

### 签名探测

- 原版 `AppHelperCheck.ts:227–324,342–358,387–410` 每次使用 32 字节密钥，在 `/private/var/run/flyenv-helper/helper.sock` 做 version 和 health 两次签名请求。Rust `Endpoint` 沿用起点的额外保护，密钥打开不跟链接，要求常规文件、root、单链接、0600、精确长度。socket 核规范路径、类型、当前用户、0600，再看内核 root 对端及真实非零 PID。逐次核返回 key、code。健康真值、版本、策略版本、UID 和 PID 必须吻合。Go `validateDarwinHealth` 对比启动快照与磁盘策略、密钥、ACL 和 socket。新凭据不能由仍在服务的旧进程热替换。
- 初审发现 `send` 已在第二个连接 PID 不符时给出 `helper_health_invalid`，但维护层统一重写为不可达。补后 `check_error` 保留 causeCode，`wait` 仅对两种不可达错误按 250、500、1000、最多 2000 ms 退避，30 秒预算用尽时带最后消息。mac-test352 在真实私有 Unix socket 上用另一 PID 作为 version 的预期值，health 写请求前拒绝，读到零字节、不睡眠、不再连接。此用例没有真实替换系统服务。
- 352 共 19 项通过，含错误回执键、无效帧、空连接、错版本与策略、错 UID、PID 零或不符、错误权限和缺钥、确定拒绝的重签次数、租约直到就绪、关闭取消及前述 Rust 修订。重签仅限业务发送收到明确的派发前拒绝，维护探测不重签。原版有每次请求含连接共 3 秒的定时器，Rust 沿用 connect_timeout 3 秒、exchange 另给 3 秒。极端阻塞时总耗时不完全相同。底层连接错误也可能归并为通用不可达文案，不能保证超时中保留每个系统错误原文。已确认的进程身份变化已区别于连接失败。

### 可见结果与对照图

- 原版 `store/helper.ts:15–99,134–196` 与新版 `Controller.failure`。用户取消静默。图形超时和 macOS 签名、版本、ACL 拒绝走信息框，保留先格式化连接文案再截 1024 个 UTF-16 单位的诊断。开发摘要变化另按既有 `helperChanged` 保护处理。普通异常保留一次手工入口。手工报错本身不套用 GUI 信息框的长度限制。安装中、成功、补写失败及关闭通知各自失败不改变安装业务终态。
- `node343-helper-messages.mjs` 21/21，包含 macOS 等待超时、挂起期抑制重复、重附请求、迟到核验失败、断线、独立通知失败、补写失败不重装及格式化顺序。早期 `ui-helper232` 的 `Helper.test.tsx` 有 14/14，含 Linux 模拟滚动等跨平台夹具，和本轮 351 的几何复测分开计算。真实操作见 `healthy349` 及 `tests/ui/verify-helper.py`，三个临时 profile 从 App.tsx 侧栏进设置、滚到底、点击修复，在已有健康实例上见成功且无安装终端。脚本比对已装二进制、策略、密钥和 Hosts 的 inode、mtime，并检查未创建站点网络记录。未模拟成真实新装成功。
- 原版 `tests/parity/original-renderer/helper-captures.cjs` 挂真实 Vue、替换 IPC 和终端，原生 `HelperCapture.tsx` 及 `verify-helper-dialogs.py` 挂真实 TSX、隔离安装。对照 `orig335/helper-renderer.log`、`native-log346` 的确认、`native-log351` 的其余五态。800×640 中文深色、1200×800 和 1519×934 英文浅色各六态，共 18 对。对可由双方日志直接复算的 30 框逐项比 x、y、宽、高，均无隐藏和裁剪。各态最大绝对差见下表。未把未打印的独立断言或整页都算进这 30 框。

| 状态 | 三档共复算的框 | 最大差，逻辑像素 |
| --- | ---: | ---: |
| 设置行与修复按钮 | 6 | 0.5 |
| 自启行与开关 | 6 | 0.25 |
| 悬停说明 | 3 | 2 |
| 授权确认正文与取消 | 6 | 0.6171875 |
| 安装中终端与确认 | 6 | 0.59375 |
| 完成确认 | 3 | 0.59375 |

- 目检 800 安装中与确认、1200 完成等对应图。安装层宽高约 75%，顶部 15%，进行中禁关闭，按钮忙碌，完成有关闭和确认。346 中禁用蓝色偏亮，补改 `HelperButton` 和公共主题后，独立对原版 335 与原生 351 三档 loading、finished 各取按钮内部同位置，12 张图先按 ICC 转 sRGB 比较。深色为 #1d3e60 / #409eff，浅色为 #adcef7 / #1573e6，底色相同。另对 `native-msg349` 与原版消息逐框计算，27 态共 102 框、408 个数值，最大差 1.0078125。内含其他平台模拟，无法替代 macOS 系统授权框中的错误实拍。
- 仍有字体栅格、字重、阴影、原生光标和窗框差异。夹具原版外围分段导航没有同样挂入原生侧，真实设置外围布局沿用项目现状。这里只对目标组件做同状态比较，未判为全窗逐像素相同，也没有用空终端图证明真实 sudo 提示或输入行为。

## M5 历史修复与反例

| 原版历史或回归 | 本轮去向 | 尚缺的可检验条件 |
| --- | --- | --- |
| `96a8f0bf` 权限、身份与健康，`02efa6f5` 引导和错误标记 | M2 的双重验签、私有三份文件、M4 的两次签名探测、明确失败与取消分流 | 使用真实正确与错误 Developer ID 包，观察系统诊断、等待者和迟到通知中的原因 |
| `f2727a14` DMG 隔离导致 bootstrap 5 | 保留已发布文件尽力去 quarantine，补回暂存三份文件的强制处理。安装夹具单独传播 5 | 真实带 quarantine 的发行包、发布后属性和 launchd 首启 |
| `ba81269b` 先通知，`7507ccd7` 最少复制、兼容目录和慢退出 | 设置和业务两条入口分别核过。原 `macos-orig335` 12/12，隔离 `enroll348` 18/18 | 真实慢退出、处理中退出应用、重开后服务归属和授权撤销。没有移植 Windows 特有的 `6fe1e4df` 身份步骤 |
| `885e2c2b` 删除前的 `043533fa41973ca81e9bb3863a99314fb637bbe3:scripts/macos-helper-health-test.ts` | 已核请求次数、有效字段、密钥先检和拒绝行为。多出 Rust 既有的真实进程绑定 | 截至 352，源代码拒绝 31 字节密钥及缺失 policyUID，未见这两个精确反例进入该轮私有 socket 表。错权限和错误 UID 不能代替它们 |
| 同一历史提交 `scripts/helper-install-failure-test.ts` | 系统原因、标记与官方包指引由引导、AppleScript 处理器、Controller 测试分段覆盖 | 老 IPC 的 msg / stderr 与新类型码和消息结构有差别。缺正式包触发拒绝后从系统原文到前台信息框的实测 |

## 待验动作

1. 先在发行环境按架构核对同一包中宿主、嵌套程序、协议、最终签名、公证适用条件和包名。确认正式资源不能降级到开发源，正式接受和拒绝都留证。Intel、Apple Silicon 与 macOS 12 最低系统分别记录。
2. 在获准、可复原的专用 Mac 上分别从设置和业务入口覆盖健康但丢包内资源、首次安装、旧版升级、拒绝和中断、错误身份和协议、授权跨五分钟、离页、关闭与重开。对照提示名称、图标、诊断原文、终端退出、是否只补写一次。真实系统授权与应用自己的确认层分别截图。
3. 记录启动前后服务登记、旧 PID、目标账户、文件身份与 ACL、进程健康、临时目录清理和未改变的独立资产，不收集凭据内容。故障覆盖旧服务退出慢、查询或停止失败、部分发布、注册失败。确认应用退出后 daemon 独立存续，且切换旧版与 Native 时没有被遗漏的覆盖风险。

以上为所列工作区的独立核查记录。正式发行和实机结果仍为 OPEN，不能作为交付签收。
