# HLP02 手动安装终端的显示和交互独立后审

2026-12-28，独立 reviewer `/root/privilege_post`。对象为 `setting.FlyEnvHelper` 的 HLP02.forward、HLP02.reverse。核到设置和图形授权失败的入口、终端安装、回放、回收和验活后的 Hosts 同步交接。HLP03、HLP04 的内部实现、Windows 提权终端与用户自开的通用 Shell 不在本项签收范围。

**结论保持 OPEN。** 默认字体的网格和普通安装文本有同态对照，Linux 隔离桌面有真实选择复制、中断、重试、维护、写后核查及退出证据。本轮独立检查发现，初版会在对话框已卸载后保留成功会话，也会将一次用户输入或调尺寸的拒绝误当作安装终态。两项连同重挂光标、控制序列复位后的文字颜色，均已提交反例给主线并复核了修订。下文分别记录实现、反例与平台限制。原版可见的交互 Shell 回显、极长历史的重挂方式和平台渲染仍有差异。不能据常规提示图宣称任意转义流或 macOS 真实认证均已一致。

## 取证边界

- 独立对读相邻原版 `../FlyEnv` 的 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、[专项前审](helper-terminal-presentation-pre.md)、[终端设计](../modules/helper-terminal.md) 与 Rust 工作区。Rust HEAD 为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。按 `git status --short --branch`、相对 HEAD 的差异、未跟踪文件全文与 `/tmp/flyhelper.start` 交叉核对。后者 111 行包含 `crates/terminal/src/{command,lib,output,session}.rs` 和 `tests/pty.rs` 等既有修改。公共 PTY 并发、截断、按序收发与应用退出保护不可全记在本次补改名下。
- 起点有公共 Terminal 和 Session。补前审时已有帮助程序专属安装、授权及基本弹窗。前审三个文件哈希前缀按 Index.tsx、Controller.ts、application/src/helper.rs 顺序为 `48ba04d2e0621cbe`、`7ac3fea186772574`、`2b57c3e236461ae6`。独立租约修订后、分离输入错误前，实读为 `fc867e48c38b6f5a`、`e957b330f75a948d`、`2b57c3e236461ae6`。后续修订单列，不能把早期截图当成每版都已重拍。
- 按委派只读源码、依赖、现有测试、日志和图片，独立核对文件摘要、网格、夹具行数和部分像素。没有重跑构建、原版或 NSH 窗口、虚拟机、安装、授权或系统变更。以下“实测”均指已给出的原始记录。临时日志前缀为 `/tmp/flyhelper-`，复拍入口见[macOS 证据](../evidence/macos/helper.md)与[Linux 证据](../evidence/linux/helper.md)。

## 从原版到正式入口

### 两种进入方式

1. 原版 `src/render/router/index.ts` 的设置页，沿 `Setup/Index.vue → Common.vue → Common/{macOS,Linux}.vue → Setup/FlyEnvHelper` 到末行修复按钮。新版 `src/modules/Setup/Index.tsx` 仅 macOS 和 Linux 挂 `HelperSettings`，`App.tsx` 在 AppShell 同层挂 `HelperDialog`，控制器持有任务。切换设置页不等于卸载全局安装框。修复时忙碌拦截重复操作。Linux 主动维护即使健康也开终端，macOS 先检查，健康只提示成功，`helper_binary_missing` 只提示失败，其他检查失败打开手工安装。此处与图形安装后的分流不同。
2. 原版 `src/render/store/helper.ts:155–196` 的普通 Unix 图形授权失败分支只开一个手工框。新版 `App.tsx` 传递业务需要，`src/components/FlyEnvHelper/Controller.ts` 的 need、repair、failure 共用状态。取消无手工回退，超时、macOS 签名、版本和 ACL 拒绝只走说明。新版另保留退出取消、并发 helperBusy 和身份变化 helperChanged 的保护。正常 Unix 图形失败才转入同一手工状态。Windows 的选择和错误留在 Windows 路径，`crates/application/src/lib.rs` 仅在 macOS、Linux 注册 `settings.helperTerminal`。不应由普通失败触发新一轮图形授权。
3. 原版 `FlyEnvHelper/index.vue`、`setup.ts` 和 `AsyncComponent.ts` 的 body 宿主、挂载后再安装及关闭时回收，落到 `Index.tsx` 的 Installation、InstallerTerminal 和应用级控制器。原版按需 import 失败可重试，新版静态引用，没有等价动态模块下载步骤。需区分终端 open 拒绝、实际渲染异常与等待首个布局。后两者没有人为破坏 NSH 宿主的实测，不能以 open 失败代替。

### 命令、回显、权限与结果

- 固定版 `src/render/util/XTerm.ts` 先拿有效 NodePty 键再挂载。控制器发送 `APP:FlyEnv-Helper-Terminal-Install`，进度码 200 只保存命令，不显示进度对象。主进程 `IPCHandler.ts:909–931` 排除 Windows，`AppHelper.ts` 管理固定命令、互斥与验活，`NodePTY.ts:195–274` 向已开的交互 Shell 一次写入转义包装，保留真实退出。Linux 与 macOS 的 sudo 来源不同。原版可能出现 Shell 提示、编辑回显及换行，视本机 Shell 和认证缓存而变。删除旧 CA 进度后不可再把旧字段当成前置条件。
- 新版先等 ref 和首个布局尺寸均到，再由固定 `settings.helperTerminal` 开始。桥只收 cols、rows、resumeOnly，未知字段拒绝。`crates/application/src/helper.rs` 固定 namespace settings、key flyenv-helper、owner settings.helperTerminal，使用应用根和受控安装器参数，在 `/` 下直接启动 `/usr/bin/sudo`。首次请求冲突返回 helperBusy，重接仅查询同一 owner，缺会话不创建。TS 对未知回执或相应可重连错误只再试一次 resumeOnly，确定拒绝不走第二次启动。通用 `terminal.read/write/resize/close` 按 id 操作现有会话，不能从本入口指定命令、任意根目录或新脚本。
- `crates/platform/src/helper/maintenance.rs` 的原子 Lease 从 prepare 移交给成功后处理，与图形安装互斥。进程成功后还要验身份、版本与健康并执行 after_ready。版本为 macOS 51、Linux 52。准备、启动、运行与收尾各有失败出口。界面只在收到完成批次后判定，命令送达、打印“已安装”、退出码为零而验活未完均不算成功。应用关闭保护、捕获签名或身份不一致以及真正安装失败不能用已有健康服务覆盖。
- **保留差异。** `Program::Executable` 直接进入受管 PTY，没有原版交互 Shell 的提示和整段命令回显。macOS、Linux 的实际安装参数包括嵌入脚本，macOS 还有 plist 与校验配置。全量切换 EchoExecutable 会将内部参数写入显示和回放，恢复由渲染端执行命令也会扩大权限。这里保持现有受控边界。成对图仅比较相同的系统提示与发布信息，未恢复的 Shell 部分仍须明示。未见本次为产品新增外部依赖、网络、独立密码表单、命令选择或额外授权步骤。

## 从当前实现反查可见效果和回收

### 视图、尺寸和焦点

- 原版 `FlyEnvHelper/index.vue`、`style/index.scss:586–616,753–766`、`dark.scss:303–316` 的标题、Linux 专属范围说明、满高终端和右下主按钮逐项对应当前 `Installation`。宽为窗口 75% 且至少 600，高为 75%，上沿 15%。遮罩不能关闭，运行时禁用 Escape、确认并隐藏关闭图标，完成后图标、确认或 Escape 仅关闭。Linux 说明在终端上方，外层 Scroll 保留可滚达的最后一行与固定页脚。未增加运行、停止、另开命令、清屏或授权按钮。
- 原版 XTerm 5.5.0 配 FitAddon 0.10.0，字号 14、行高倍数 1.2，原版日志单元格宽约 8.43、高约 19 逻辑像素。新版 `terminalFamily(fallback)` 读取 codeFont，无有效值时安装器传入 Menlo、Monaco、Courier New、monospace。其他终端默认仍为 monospace。安装器字号 14、行高 19、历史 1,000 行、右留 15，底部留出不足一行的余数。公共默认值未改成安装器样式。
- 亮暗两套背景、正文、选区和光标分别为 `#ffffff/#334455/#a0cfff/#666666`、`#282b3d/#cfd3dc/#606266/#dddddd`，暗色终端与对话框 `#1d2033` 分开。选区值是主题色。GTK `nsh-platform-linux 0.8.1/src/text.rs` 以约 30% 透明度绘制，479 的选择图实读高亮内大面积为 `#e3f1ff`，字芯 `#334455`。XTerm 的 ThemeService 也有透明混色路径，未同时实拍两端选区，不能认定选择像素已对齐。
- 新版通过首个布局回调取得网格。ref 与网格先到任何一个都等另一个，就绪后按实际网格开 PTY，再由 Session 送最新尺寸，布局变化再同步。同一会话重挂先补历史、同步新尺寸并恢复焦点。首次打开、每批非空输出也调用 focus。原版 open 后一次 fit、首个数据事件再 fit，窗口变化再调整。新版依赖 NSH 实际网格变化，未复刻尺寸不变的第二次 FitAddon 调用。已证六个静态网格，无拖动窗口中每个瞬间的实时对照。
- 组件用 8 点宽竖条、600ms 翻转、重新聚焦恢复可见。退出视图清理定时器和选区。减少动态效果打开时不闪烁，属已有宿主无障碍偏好适配。成功时控件仍可显示光标，不能将光标存在理解为能继续输入。静帧无法验证闪烁周期、窗口失焦或减少动态效果切换。

### 输入、选择和回放

- 原版 `XTerm.ts:133–158` 在 Ctrl+C 按下且存在选区时仅复制，其他 onData 在有效键且未结束时走 sendSensitive 并立即移除无回执监听。新版 NSH Terminal 的输入接收器与可选文本列表分离。包裹 View 用 onSelectionChange 只保存当前选文，收到单字节 ETX 时优先复制，选区存在即消费该键。未选中才向 PTY 发送中断。成功后仍可复制，但输入须通过当前显示对象、运行阶段、有效 id、未关闭且未收到退出码等条件。旧视图输入和 resize 都以对象身份过滤，已排队请求始终持原 id。未见将输入拼接到正文、缓存或调试日志的路径。实机剪贴板拒绝、复制多行 Unicode 内容以及输入和关闭之间已排队请求的时序仍未完整覆盖。
- `Terminal/Provider.ts` 将输入、resize、read 和 close 转给原生通道。`Terminal/Session.ts` 串行化写入和调整，轮询按 next 续读，more 时立即继续，否则间隔 45ms。结束或 detach 增加 epoch 并撤销后续计时。Rust `output.rs` 保留 2 MiB 缓存上界和分批增量、分片 UTF-8 处理。新显示只回放 PTY 输出，不回放用户输入。实际回显仍取决于 TTY。不能将夹具对 write 的计数当成真实认证无回显。
- 旧 XTerm 有两套历史。现场 1,000 行，重挂缓存按回调分片处理。以 CR 开头、以清行或清行后右移 13 列结束的分片及部分转义文本触发弹出上一片。大于 100 再移除最早一片，实为最多 101 片。新版现场同样 1,000 行，重挂保存原控制流末尾 65,536 个 UTF-16 码元，移除切开代理对产生的首个低代理。跨批 CR 和清行交给模拟器，避免合并批整批 pop 误删较早的多行。桥标记截断时先丢弃旧缓存、重置模拟器和选区。差异包括长短片混合时保留范围、字面量转义、截断点处尚未闭合的控制序列与既有格式状态。不能以代理对断点测试推断所有字形和样式都能还原。
- 底层 NSH `TerminalRef.write` 会将模拟器回答设备查询等内容经 onData 送出，原版也先注册 onData 再 initLog。工作包固定安装文案没有这类查询，当前反例只证明普通提示、颜色、回车和清行回放没有重复转发用户输入。不能外推为任意终端协议回放都绝对无回送。

### 任务独占、失败与关闭

- 一次安装由单个控制器、一个 TerminalSession 和 Rust 安装 Lease 持有。页面退出、终端控件替换、整个安装框卸载、收到退出码、验活后处理、用户关闭是不同事件。detach 只放掉旧显示，继续读在途输出。窗口级 `mountInstallation` 使用唯一标识，旧安装框延迟清理不会释放替代框。首个布局前已卸载时不启动。运行中卸载等真正结果，重挂复用同一 id。隐藏且成功时同样发一次安装成功和 Hosts 同步，之后自动 close。用户在完成后卸载也触发回收。故障回收后若仍显示，只留下可关闭外壳。
- Session 在 code 非空时先禁写，只有 finished 且 code 非空才交 drained 收尾。成功并通过验活后 `sync()` 和修复成功提示各一次。回调由 `src/app/Composition.ts` 接入 `hosts.syncAfterHelper()`，同步拒绝另报本次保存原因，不撤销安装或再次授权。失败加入原安装失败前缀与 Error 原因，处理断线、非零、取消、输出流和验活失败。实际消息和退出码来自本次结果，不能硬编码中断一定为 130。
- 失败或确认关闭时 `release → end → channel.close`，确认结束才放掉引用，清空历史、视图和可见位。关停回执未知时保留可达会话并恢复轮询，允许原 id 重试。只有匹配 `BackendError("terminal", "terminal.session_missing")` 才视为已删除。新加入的 alreadyClosed 只在本控制器指定。若彻底离屏且关闭回执永久丢失，仍需重挂后重试或应用退出清理，不能记成无人值守自动释放。原版在失败时 stop 后销毁，保留当前对未知回执的防重发保护。
- 初始化和读取失联不会因空错误对象被当作成功。原版在命令准备或唯一一次命令写入阶段失败会终止，此处靠 Rust 启动固定程序及真实 PTY 结果判断。键入和调尺寸属于已打开会话的辅助操作，不能掩盖后续真实结果。关闭或通知失败不应把已验证的安装改成失败。

## 后审发现、修订与反例

### T1 整个弹窗卸载后仍保留完成会话

初读 `detach(view)` 只放掉显示对象。若安装在卸载后成功，或成功后直接卸载，一直保有 session、history 和 done，阻止下次修复。原版 `FlyEnvHelper/setup.ts` 的 show 与内部 XTerm 生命周期分开，detach 在空闲时销毁，finally 在已隐藏时销毁。全局宿主常驻降低发生概率，不能消除这条反例。

已核修订。`Index.tsx` 的 Installation 独立取得和清理 `mountInstallation`，InstallerTerminal 只 attach/detach。完成回调受 settled 与活动实例身份约束，成功后仅在无弹窗时主动 close，关闭未确认保留原会话。对照 `pre489.log`，六个用例中早退、后台成功、完成后卸载、后台失败、关闭回执丢失五项旧实现失败，重挂一项原先也可过。`hlpnode490.log` 的 29 项全过，包含重新挂载后旧清理迟到、失联后再挂只重试 close。`ui-helper491.log` 的 16 项全过，两项新增 NSH 实际组件卸载分别在运行时与完成时触发，受控调用均为 check、open、sync、close 后回 idle。尚无真实 sudo 运行时卸载全局安装框并重挂的系统实测。

### T2 用户输入或 resize 拒绝覆盖有效安装结果

初读 `Session.send` 的错误与 `batch.error` 共用 error 信号，`Controller.drained` 用它作为失败依据。一次 resize 丢失，或超过 `crates/terminal/src/session.rs` 单次输入 1 MiB 限额被拒，随后正常输入、状态零且已验活，仍会报安装失败并跳过 Hosts 同步。原版 onData 后即释放监听，单个用户输入的接收状态不决定最终安装成败。

已核修订。公共 Session 增加可选的第五个 drained 参数，单独记住读取批次返回的流错误，现有界面诊断仍保留。安装器仅按 postprocessError、输出流错误、取消和实际退出状态判断。此前通用终端调用方无需传入新策略。输入长度保护未放宽。`hlpnode496.log` 的 input、resize 两项红，stream、health、exit 三项已绿。`hlpnode497.log` 全部 34 项绿。测试用首个输入拒绝后第二个写入成功，或首次尺寸拒绝后健康退出，两条仍有一次同步和一次关闭。早一批输出流失败、验活失败或非零即使可继续读也不会同步。未向真实 sudo 传输超大输入。

### T3 重挂光标与终端颜色复位

原版在 initLog 后写入显式显示光标序列。初版 NSH 外层只改透明度，重挂重放 `CSI ?25l` 后模拟器内部仍隐藏光标。已核修订，当前有历史才在本地重放后加 `CSI ?25h`，不写入缓存，不向 PTY 送入该指令。`hlpnode498.log` 的重挂聚焦、长回放截断、替代框重挂三项红，`hlpnode499.log` 的 34 项全过。测试以接收到的字符串断言，未拍摄真实模拟器隐藏再恢复的过程。

原版用 XTerm 主题的默认前景。482 版本给模拟器首屏和 reset 各发一次 truecolor SGR，固定提示图正确，但 `nsh-base 0.8.1/src/term/vt.rs:267–291` 处理 `CSI 0m` 和 `CSI 39m` 会清除显式颜色，默认值落回应用前景。主线据反例补了 `font501.py`、`font501.log`、`font501.png`。隔离 NSH 窗口在 6 个 Terminal 逐个写入默认色、红色、0m、红色、39m 的样本。独立检查带 ICC 的 PNG，按五段字芯深色像素众数横向比较，第 6 组仅预设 SGR 时得到 `2d3c4b / c62b2b / 182c48 / c62b2b / 182c48`，两段复位字落回第 1 组的应用默认值。第 2 组 View 与 Terminal 都设置 `text-helper-terminal-ink` 时为 `2d3c4b / c62b2b / 2d3c4b / c62b2b / 2d3c4b`，保持默认色且未改掉指定红字。这些是同一显示配置下的原始图像通道值，只用于组内对照，不当作 sRGB 主题值。

原先颜色检查只要求一处抗锯齿像素接近目标色，可能放过错误字芯。复查时两端 `helper-terminal.json` 与 adapter、HelperCapture 在结果文本前添加不可见的红色指令再复位，macOS 用 0m，Linux 用 39m。严格检查改为每行字芯颜色众数。`colors482.log` 证明普通文本 12 对、21 行通过，最大边缘差 2.5 逻辑像素。带复位的旧版 `native507/native-helper-macos-800-finished.png` 在 `colors507.log` 明确失败，第二行实得 sRGB `#e3e4e9`，目标 `#cfd3dc`。独立抽取暗色小窗三行的原始字芯值，482 三行均为 `c8cdd7`，507 为 `c8cdd7、dfe0e6、dfe0e6`，与实测方向一致。

已核 `Index.tsx` 撤下预置 SGR，安装器外层 View 与 Terminal 同设 `text-helper-terminal-ink`。颜色适配只作用于当前安装视图，未增加或过滤真实终端字节。`orig506/helper-renderer.log` 的六个网格、写入和复制计数与 462 相同，1200 宽两组格高读数相差不到 0.000002 逻辑像素。`native-log508.log` 单项通过，独立抽读修后 `native508` 的 macOS 800 暗色完成图，相同坐标三行的原始字芯颜色已恢复为一致的 `c8cdd7`。

工作区复核时 `Index.tsx`、`Controller.ts`、`Terminal/Session.ts`、`crates/application/src/helper.rs`、`helper-terminal.json` 的 SHA-256 前 16 位依次为 `a984910fab68bd22`、`fcafc53db9b1f2cd`、`9ff042d6a8e6491f`、`2b57c3e236461ae6`、`403d0b0a668f929f`。这是未提交工作区的核对点，不能仅凭 HEAD 唯一还原临时构建。

复核修后 `orig506` 与 `native509`。原版共 93 张含其他消息，本组 66 张。新版 `native-log509.log` 与 66 张图齐备，终端的六个真实网格与下表相同。在原版 .main-wapper 坐标与实际行高取样，独立读取新版 12 张终端图中 21 行行首的字芯通道众数。亮色各行均为 `2d3c4b`，暗色各行均为 `c8cdd7`，0m 和 39m 后的文字均与提示本身一致。独立复算日志直接列出的六个等待态终端位置及尺寸共 24 个值，最大绝对差 0.25 逻辑像素。12 帧确认按钮 48 个值最大绝对差 0.59375。结束帧的日志中间一项是关闭图标，不能按终端几何计数。

`colors509.log` 的严格复验通过，12 对、21 行的可见边缘最大差 2.5 逻辑像素。对更新后的两侧归档再次逐图核 SHA-256，原版 66 张均匹配 506，新版 66 张均匹配 509。下文 462、482 是首轮对照时点，同名归档链接现指向复拍版本。以上实测均不能推断整个 ANSI 调色板、所有字体或所有语言均与 XTerm 等价。

## 证据逐项核查

### 原版运行与新版窗口

- 原版 `orig462/helper-renderer.log` 使用真实 Vue 安装框、真实 XTerm 和 FitAddon。检查 `tests/parity/original-renderer/{helper-adapters.mjs,helper-captures.cjs,helper-renderer.mjs,vite.proof.mjs}`，替换的是 NodePty、安装 IPC 与剪贴板。真实 XTerm 用 select、合成 Ctrl+C 和 t.input 触发事件。六次 loading 记录均为一次复制、一次输入、两次尺寸回传。finished 再输入不增加写入，原版检查还验证拼接后的缓冲区文字。没有真实 Shell、实际密码或系统剪贴板。
- 新版 `native-log482.log` 和 `native482/` 由 `tests/ui/HelperCapture.tsx` 与 `verify-helper-dialogs.py` 产生，运行真实 TSX 安装器、Terminal 和布局。外层是独立窗口，不是完整导航。check、open、read、输入及关闭使用隔离通道，同一份 `helper-terminal.json` 给出两个平台的固定提示和脚本结果。第一批给提示，约 2.75 秒后完成，resize 返还实际网格，write 为空实现。这里不能证明口令传输或真实选择和输入。
- 在 482 时点独立对归档 `docs/v1/evidence/macos/helper/{original,native}` 各 66 张图逐张做 SHA-256 内容匹配，均能对应 462 和 482 的实拍文件。66 对包含设置、通知与 Windows 等其他状态。与终端文字直接有关的是 2 个平台分支 × 3 档窗口 × 2 个状态，共 12 对。这 24 张 PNG 的像素宽高均为各自逻辑窗口的两倍。macOS 两端用相同语言和显式主题，默认代码字体，无自定义滚动或文本选择。主窗口其他模块与侧栏区域在夹具内省略或以留白定位，视为未验。逐条解析 XTerm 原始日志、NSH 的 Terminal grid 和夹具字符串，按 ASCII 列数重算出 loading 6 行、finished 15 行。

| 逻辑窗口及状态 | macOS 两端列×行 | Linux 分支两端列×行 | 完成图正文行数，含提示 |
| --- | --- | --- | --- |
| 800×640 中文暗色 | 63×18 | 61×18 | 3、3 |
| 1200×800 英文亮色 | 98×24 | 97×24 | 2、3 |
| 1519×934 英文亮色 | 127×30 | 125×30 | 2、2 |

- [原版亮色等待](../evidence/macos/helper/original/macos-1200-loading.png)和[新版亮色等待](../evidence/macos/helper/native/macos-1200-loading.png)可见首行、标题和忙碌按钮对位，未出现顶部关闭按钮。新字形较厚，右侧原版滚动条槽、淡化后的背景页签、系统标题栏有差异。[原版暗色结束](../evidence/macos/helper/original/linux-800-finished.png)与[新版暗色结束](../evidence/macos/helper/native/linux-800-finished.png)有一致的提示和发布结果换行，Linux 范围说明的断行位置、光标闪烁相位、字体栅格和滚动条仍不同。早期空白图和未修正前的 61 列 macOS 小窗不能作为当前通过证据。
- `tests/parity/verify-helper-terminal.py` 从原版实测的 .main-wapper、格宽、行高和主题计算区域，使用显示器配置转换到 sRGB。背景采点允许各通道差 2，修订后要求每行可见字芯颜色众数各通道容差 3，比较可见字形边界的最大差值不超过 3 逻辑像素，避开闪烁光标。该项的执行结论来自 macOS 工程记录与 colors482 日志，本次复算行数并核脚本和图，未重跑图像比较或取得单行误差明细。它不做全字形 OCR、光标宽度实测、拖选检查或宽字符断行验收。

### 交互、失败和真实授权

| 证据 | 可成立的结论 | 仍有限制 |
| --- | --- | --- |
| `node469.log` 与 `tests/architecture/helper-messages.mjs`，补测见 490、497、499 | 同 id 首次 63×18、选中只复制、无选区中断、旧视图事件丢弃、离屏继续读取、重挂按原始序列恢复，成功后拒绝输入仍可复制。长输出、高低代理切点、truncated 后丢弃旧历史有断言。 | 受控时钟、通道和视图。断言接收字串与聚焦次数，未在 NSH 显示器上量出中文单元格、退格或颜色。 |
| `ui-helper485.log` 14/14、`ui-helper491.log` 16/16，`tests/ui/Helper.test.tsx` | 健康和缺文件分流，询问并发与取消，普通回退一次，忙碌时禁关闭，验活拒绝无残余控件，非零 7 与中断 130，补写失败单独提示，丢首个回执只重接，关闭失败重试和确证缺失，窄窗正文末行与固定页脚，两种卸载。 | 运行真实 NSH 组件，通道由 HelperProbe 替代。测试集合还含 Windows 等其他分支，不能把 16 项都算作手工安装授权实测。491 早于 T2 和 T3。 |
| `desk479.log`、`shots479/` 和 `verify-helper-linux-desktop.py` 的 settings | GTK 隔离来宾从正式设置按钮进入。检查 sudo 控制终端已关闭回显，Escape 和点击确认后仍在等待。输入认证数据前拖选提示，Ctrl+C 后 xclip 含选中文字、sudo PID 不变、仍为无回显。清空选区再中断，释放进程且未安装。 | 仅测试来宾额外安装 xclip，应用运行时未依赖它。测试要求内容包含 sudo，未逐字符比较跨行结果。实际输入成功前脚本还点击终端，不能证明每次无需点击即可键入。 |
| 479 的中断、重试、维护和退出 | 独立看过 terminal-selection、interrupted、installed。中断图为真实退出码 1，只有可关外壳，无终端原点光标，不能与模拟 130 混用。重试后服务 0 → 521、维护前旧 PID 仍在、维护后 521 → 657，两次均验对应 Hosts 标记，结束后无授权进程残留。成功图保留系统服务输出和安装结果。 | 可见系统原始诊断与固定夹具不同。此项没有原版同系统、同 Shell 的实机对照。 |
| `desk481.log` 与 `shots481/fallback.png` | 独立重验 settings，approval 在图形工具不可用时进入同一终端。两次确认无回显，服务 0 → 427，Hosts 的 approval 标记通过，退出无授权进程。policy-denied 记录图形进程退出 127、未安装，然后 fallback 中两次无回显，服务 0 → 534、Hosts 标记及退出进程回收通过。 | 只据已写入的独立场景终点判断。其他图形授权超时、晚到、取消及业务页不作本工作包全套通过结论。 |
| `crates/application/tests/helper.rs` 的来宾测试 | 源码检查发现包含中断、同 id 恢复、重复启动 helperBusy、认证原文不出现在 PTY 输出和验活。 | 属桥接用例，未用它代替本轮 GUI 的输入、选择和焦点实测。 |

公共 Session 修订后，`term-check503.log` 的 TerminalProviders 1、MkCertTask 2、PhpCreate 2、PhpPortTerminal 2、Helper 16 共 23 项均过。Git、Rust、PortKill、Homebrew 等原有 drained 调用仍按自己的参数和策略处理。未将安装器口径扩散到其他终端。此批主要验证公共回调和实际组件，单独的 ANSI 复位证据见 T3。

收尾补查。Unix `session.rs::read` 在 finishing 尚未收尾时隐藏子进程退出码，`Output::read` 要等 EOF、读到末尾并有退出码才给 finished。因此旧命令可能已退出而画面仍忙，此时不判定成功，也不能从画面推断已停止接收所有按键。`App.tsx` 的窗口隐藏与应用退出分开处理。真正退出经 `closeSessions`、`application.shutdown`、`AppContext::shutdown` 与 `TerminalRuntime::shutdown` 调用 close_all。已核关停顺序，仍未以本轮修订在 macOS 真实授权中途退出复验。

## 历史防倒退与待验动作

- 对照原版 `9ad0758f` 的 Ctrl+C、`4d7db707` 的代码字体、`1a276797` 的任务持有与卸载、`96a8f0bf` 的主进程命令、`966a44b6` 的敏感键入处理及 `a9c8714d` 的任务订阅。现有入口没有恢复旧渲染端执行命令、记录键入、裸放安装脚本或擅自进入通用 Shell 的行为。原版 `02efa6f5` 之前的 CA 指纹进度不构成固定基线要求。
- 复看删除前 `043533fa41973ca81e9bb3863a99314fb637bbe3` 的 `scripts/helper-terminal-{pty,install}-test.ts`、`linux-helper-{ui,install-flow}-test.ts`。单次启动、不在用户可写的外层命令文件中转、等待退出、图形和手动互斥、验活期间持有、拒绝后重试、卸载不重启和验活后只补写一次等断言有上述实现或回归承接。旧“向交互 Shell 写一次完整命令”在新版对应一次受控 argv 启动，不能逐字比对已删除的旧命令 IPC。路径空格与单引号、准备失败和系统健康服务残留没有在本次窗口专项逐一复跑。
- 下次在无害 PTY 先验证未额外点按即键入、输出后焦点、拖拽期间来新输出、跨行选择、粘贴、中文输入法、退格、Tab、Enter 与分片 UTF-8。动态缩放并切换代码字体和系统主题，复核末行、滚动位置、中英文混排和宽字符、长进度与颜色序列跨包。再测健康待决、拖延写入与关闭乱序、短时断开、系统剪贴板拒绝、全局宿主卸载后重新连接和退出时无任务残留。仅在隔离系统核实际认证，避免留存口令、完整命令或敏感原始记录。
- 现有 macOS 证据能证明组件布局、两种平台分支的同文本显示和受控交互。真实 macOS 从正式设置到 sudo、签名安装与系统认证的同态操作，原版同分支 Linux 实窗对照，最新修订后的全套系统复拍仍待补证。本文不代为关闭库存、平台验收或全部帮助程序工作包。
