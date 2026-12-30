# HLP02 安装终端的拖选与键盘复制独立前审

归属 `setting.FlyEnvHelper`，补充[前审](helper-pre.md)与[终端显示前审](helper-terminal-presentation-pre.md)。先从 `../FlyEnv` 的 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 和其 `yarn.lock` 第 3130 行锁定的 `@xterm/xterm` 5.5.0 独立提取并回传，再查 Rust 起点与本机 NSH 0.8.1 源码。未参考本轮实现或最新对比结果。下文为源码结论及待验断言，未运行应用、构建、授权、安装、虚拟机，也未操作剪贴板。

## 原版入口与状态

- `src/render/components/Setup/Common/{Linux,macOS}.vue` 的设置行经 `Setup/FlyEnvHelper/setup.ts` 进入手工安装。Linux 直接打开，macOS 检查失败后打开。检查通过或 Windows 维护不进入此终端。`FlyEnvHelper/index.vue:1–55` 在下一次视图更新挂载，`FlyEnvHelper/setup.ts:36–106` 以控制器持有单次任务与 XTerm。`code=200` 保存命令，仍在执行。加载中确认按钮禁用、无叉号、Esc 不关闭，点遮罩始终不关闭。
- `src/render/style/index.scss:586–591,614–616,753–766` 和 `components/YbBaseDialog/index.vue:107–118` 定义 75% 宽高、最小宽度 600px、正文内边距上下 5px 左右 10px。标题、页脚不收缩，正文 `overflow:auto`。Linux 独有范围说明位于正文内满高容器之前，可能产生外层滚动。终端挂点为 `h-full overflow-hidden`，xterm 内部 `.xterm-viewport` 单独纵向滚动。外壳禁用普通文本选择，格子选择由终端自己实现。拖选范围不包含标题、说明、确认按钮或设置页。
- `src/render/util/XTerm.ts:27–157,173–236` 负责适应格子、焦点、数据和销毁。明暗选区底色分别为 `#a0cfff`、`#606266`。初次挂载及输出后请求焦点，xterm 常规 `focus` 使用 `preventScroll`。运行中卸下视图时销毁显示实例，继续持有任务和本次数据监听。重挂回放缓存，选区不跨实例沿用。缓存含覆盖行处理、最多约 101 个数据块，不等于打开状态下默认的 1000 行回滚历史。
- 最终回执先设 `end=true`。成功触发补写与提示，仍在显示的终端保留至关闭，可回看、选取、复制，后续键入不能写 PTY。首挂或安装失败先报错，等本次 `stop` 并处理停止异常，再 `destroy`、释放监听及选区、清日志和引用，解除加载，留下可关闭的对话框与空挂点。重挂已有实例时挂载报错走单独提示分支。已卸下视图的任务结束后由 `finally` 销毁。

## 选中文字、视口与按键

以下库文件相对 `@xterm/xterm/src`。核查固定安装命令常用的普通屏幕和主键，假定没有程序开启鼠标报告。

| 操作 | 原版可验行为 | 依据 |
| --- | --- | --- |
| 主键按下与拖动 | 禁止浏览器原生框选。按屏幕实际坐标、半格和当前回滚偏移定位，考虑双宽字符。移动由文档跟踪，按正反向扩选并刷新高亮，普通拖动不向 PTY 写鼠标数据。单击重置，Shift 延展，双击词、三击行、Alt 拖列由库提供。 | `browser/input/Mouse.ts:33–53`，`browser/services/SelectionService.ts:389–402,441–614,640–658` |
| 内部拖动与越界 | 相对终端画布纵坐标在 `[0, canvas.height]` 时拖选滚动量为零，包括首尾行、停在内侧边缘、仅横向移出。超过上下边界才每 50ms 请求滚动，按距离加速，越界 50px 达每次 15 行。普通模式分别扩至行首、行末，受历史上下限约束，移回内部或松手停止，卸载清理定时器。该逻辑驱动终端历史，不主动滚动外壳。 | `SelectionService.ts:21–35,139–154,409–422,489–508,626–698`，`browser/Terminal.ts:525–541` |
| 滚轮与新输出 | 内层可滚时处理滚轮，到边界可交外层。回看历史期间追加普通行保持所读位置，随尾时跟进，最早行淘汰或重排另验。普通用户输入默认回底并清选，复制快捷键在此动作前拦截。 | `browser/Viewport.ts:238–279`，`common/services/{OptionsService.ts:34–35,BufferService.ts:89–148,CoreService.ts:64–73}`，`SelectionService.ts:139–144` |
| 复制内容 | 从已解析的当前格子取选区。软折行相连，硬行在 Unix 以 LF 连接，保留选中空行，把不间断空格转普通空格，忽略行尾未写入的填充格。不能粗暴 trim 已输出空格、拼原始转义字节、用整屏或命令缓存替代。列选按各行列界独立提取。 | `SelectionService.ts:195–254`，`common/buffer/BufferLine.ts:461–470,524–530` |

`src/render/util/XTerm.ts:133–150` 检查 `ctrlKey && code === 'KeyC' && type === 'keydown'`，没有排除附加修饰键。以此刻 `getSelection()` 的字符串真值分流。非空时经 `util/NodeFn.ts:112 → src/main/core/AppNodeFn.ts:218–219` 写系统剪贴板，直接返回 false。复制本身不清选、不回底、不向 PTY 发送中断，不以复制结果改判安装状态。没有选中文字时交回库，普通 Ctrl+C 映射为 ETX，即 `0x03`。只有本次有 `ptyKey` 且未结束才通过 `sendSensitive('NodePty:write', …)` 写入并立即解除请求监听。此处没有把无选区 Ctrl+Shift+C 也定义为 ETX。对应 `browser/Terminal.ts:957–958,1001–1007,1066–1079` 与 `common/input/Keyboard.ts:332–335`。平台原生 copy 事件及 Linux 鼠标主选区另见 `browser/Terminal.ts:333–341,529–536`，二者均不能代替 FlyEnv 对 Ctrl+C 的显式拦截。

## 历史与既有断言

`9ad0758f` 增加 Ctrl+C 选中复制，`ade8411f` 将剪贴板改经 NodeFn。`1a276797` 引入控制器、单次任务和卸挂，`96a8f0bf` 转主进程固定安装与终态，`966a44b6` 移除键盘数据日志、敏感发送、停止时标记结束并释放执行订阅。保留原有敏感输入保护，选择或复制不增加命令入口、剪贴板读取、密码回显或日志。

`885e2c2b` 删除的历史测试可在父提交 `043533fa41973ca81e9bb3863a99314fb637bbe3` 查验。`scripts/linux-helper-install-flow-test.ts:465–508,562–663` 覆盖复用任务、卸页继续、成功销毁与补写、初始化失败停本次 PTY、修复失败无成功及退出码。`scripts/helper-terminal-pty-test.ts:77–100` 覆盖一次写、无临时命令文件、等待真实退出与失败。未见这些用例断言拖选、滚动坐标或选区与中断互斥。

## Rust 起点与 NSH 适配风险

Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。本轮开始记录 `/tmp/flyhelper.start` 共 111 行，已有 `crates/terminal/src/{command,lib,output,session}.rs`、`crates/terminal/tests/pty.rs`、`tests/ui/PhpPortTerminalProbe.tsx` 等改动。通用 `src/components/Terminal/{index.tsx:18–76,Session.ts:37–84}` 未列入起点改动，使用 3000 行回滚、原生 Terminal 输入及按会话串行写。其隐藏和结束按钮、整套外壳及默认值没有帮助程序产品授权。保留绑定实例、输入与尺寸顺序、截断和终态保护。

- `nsh-base-0.8.1/src/term/mod.rs:83–137,439–465,535–580,667–706`、`keys.rs:35–45,76–111` 使用可选虚拟列表与另一个键盘输入控件。后者聚焦时注册 Ctrl+C 发送 ETX。`text()` 返回全屏和历史，不能充当选区。`nsh-core/src/selection.rs:585–617` 依据可选文本的衔接和行位置拼接，终端同一行分段有衔接，软折行的复制结果需单验。
- `nsh-platform-macos/src/selectable_view.rs:176–198,314–351`、`nsh-platform-linux/src/selectable_view.rs:233–244,887–931` 都取最外层可选区并向它报告变更。若用可选包装接收事件，范围只包本次终端，卸下或失败时使缓存失效。macOS `text.rs:2827–2852` 的原生 Cmd+C 与普通 Ctrl+C 有别。Linux `selectable_view.rs:374–398,598–611,704–722,887–895` 非空时会争取焦点，离开区域可能清选，拖完设置主选区，聚焦区内可处理 Ctrl+C。须核实焦点与输入先后，避免双写或刚选中就被重聚焦清空。
- `nsh-core/src/selection.rs:1069–1095` 在边界内 16pt 开始自动滚动，约每 16ms 12–64pt。macOS `selectable_view.rs:586–675,712–732` 与 Linux 同文件 `616–655` 向外寻找可滚动祖先，内层已到头时可能移动正文。两端还有 3pt 或按压目标上的 10pt 拖动阈值。均需和 xterm 的首尾行、短选区、越界滚动分开验收。
- 起点 `crates/terminal/tests/terminal.test.tsx:8–27` 与 [A6 既有记录](../../architecture/evidence/A6/terminal/README.md) 仅能支持通用终端无选择中断、恢复、AppKit 行中 80pt 拖选 `fghright` 高亮及独立的 Unicode 粘贴。原记录已标明剪贴板往返、跨视口拖动待验。

## 建议复验反例

用隔离宿主和无敏感内容的可控会话，在两端同字号、窗口、主题、历史位置下对照，记录选中文字、首个可见行、终端框与标题/说明/页脚坐标、写入次数及最终状态。剪贴板断言使用隔离替身或专用测试环境。

1. 短输出和超一屏的编号行，分别在中央、首尾行内侧 8pt 做短拖、长拖、反拖与仅横向越界，停住至少 200ms。无新增输出时高亮应随指针，首行及终端框位置稳定。Linux 同验正文有溢出。越过真实画布上、下 5px 和 50px，保持后回入、松手，再向顶底滚轮，分辨内层扩选、边界传递与外层误移。
2. 跨颜色段、中文双宽、软折行、硬行、空行与显式空格，复制结果与选区逐字比对。回看历史时追加输出及重复按 Ctrl+C，选区有效则每次只复制，不中断、不跳尾。单击清选后活跃会话普通 Ctrl+C 只送一次 ETX，松键不重送。另验附加 Shift、系统复制、其他窗口选区、仅空填充格、普通输入清选及回底。
3. 保持选择时让任务成功，仍可回看复制，空选不写入。分别模拟首次挂载失败，以及保持选择或越界拖动时执行失败，核对销毁后无高亮、无历史、无残留定时器或快捷键劫持。关闭重开、运行中卸挂及切换其他终端后，旧选区不得覆盖新选择或拦截新会话中断。本专项两平台实机均待验。
