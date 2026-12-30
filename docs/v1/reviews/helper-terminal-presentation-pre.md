# 手动安装帮助程序的终端显示与交互独立补充前审

2026-12-28，审查人 `/root/pre`。范围为 `setting.FlyEnvHelper` 的 HLP02.forward 和 HLP02.reverse。覆盖进入安装框前的分流、终端显示和输入、挂载与回收、成功与失败的可见结果。HLP03 只核交接入口，HLP04 只核补写触发时机。Windows 使用独立安装器。

先从相邻干净的 `../FlyEnv` master 固定提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 独立抽取，下列原版清单于 17:18 北京时间发给主审。再核 Rust main 的任务起点及工作区。本次是补做终端内容区前审，首次检查时安装链、对话框、公共终端和外框对照已存在。本文锁定本次补充修订前的观察，不把并行修改或既有运行证据记为独立后验。只读源码、历史、现有截图和断言，未运行应用、构建、安装、授权或系统操作。

## 从原版入口追到终端

**打开条件。** `src/render/router/index.ts` 的 `/setup` → `components/Setup/Index.vue` 顶部页签与 `main-block` → `Common.vue` 的滚动区 → `Common/macOS.vue` 第 44 行或 `Common/Linux.vue` 第 36 行最后一行左列 → `Setup/FlyEnvHelper/{index.vue,setup.ts}`。修复按钮在检查、手动安装、图形安装期间忙碌并禁用。双击、已打开或已卸载但仍在安装都不新建任务。Linux 明确维护直接打开，macOS 先查，已健康只报成功，`helper_binary_missing` 只报失败，其他检查失败开安装框。另一入口 `src/render/store/helper.ts` 第 155 至 196 行在一般 Unix 图形授权失败时只打开一次。取消、状态超时、macOS 签名、版本、ACL 拒绝均不走这条回退。

**视图和层级。** `src/render/util/AsyncComponent.ts` 把独立宿主挂到 document.body，关闭回调负责卸载和移除宿主。`src/render/components/FlyEnvHelper/index.vue` 第 1 至 62 行使用 Element Plus Dialog。标题 `menu.helperInstallTitle`，Linux 独有 `p.mb-3` 的 `setup.linuxHelperScope`，随后 `.main-wapper.h-full` 内只有占满且裁切溢出的终端，最后是右下角一个 `base.confirm` 主按钮。无独立命令行、密码输入框、占位、帮助程序专用工具栏或终止按钮。遮罩不关闭。正在安装时隐藏关闭图标，禁用 Escape 与确认，按钮有加载态。结束后用户可点图标、确认或 Escape 关闭。确认仅关窗，无再次提交。标题及范围说明详见 `src/lang/{zh,en}/{menu,setup}.json`。

模板传宽 600px。`src/render/style/index.scss` 第 586 至 616、753 至 766 行由 `.host-edit.new-project.installing` 指定最小宽 600px、宽高各 75%、纵向弹性布局、正文内边距上下 5px 左右 10px。`dark.scss` 第 303 至 316 行的对话框底色为 `#1d2033`。实际终端有独立底色。按最终布局量正文、终端实际表面、按钮及最后一行。不能用弹窗或外层容器相等推定内部列数相等。

**任务与视图。** `src/render/components/FlyEnvHelper/setup.ts` 第 10 至 109 行持有单例。打开时置 show，新任务清掉上次命令。组件挂载再等 nextTick，有目标节点才 mount。若已有 execXTerm，就重新挂载同一实例。否则 install 共用进行中的 Promise，先设置 loading，再新建 XTerm，等 mount 完成才以 ptyKey 发送 `APP:FlyEnv-Helper-Terminal-Install`。打开组件失败会释放入口并提示，重挂既有视图失败只报安装错误。活动视图卸载时清 show，移除旧视图和监听窗口尺寸的回调，保留 PTY 数据订阅、在途任务和回放缓存。结束时若仍不可见，销毁终端。成功且可见时保留，关闭后才移除数据监听、回放、视图和实例引用。

**运行、回显、终态。** `src/main/core/NodePTY.ts` 第 26 至 68、114 至 156 行以 UTF-8、80 列 34 行、xterm-256color 和 truecolor 初始化 macOS zsh 或 Linux bash，输出按本次键发送。`IPCHandler.ts` 第 909 至 931 行拒绝 Windows。`AppHelper.ts` 第 147 至 159、225 至 236、330 至 375、411 至 457 行准备受控安装命令并与图形安装互斥。进度 200 只给控制器记录 command，不直出界面。Linux 主进程追加 sudo 前缀，macOS 命令本身含 sudo、清空环境和内联引导脚本。`NodePTY.ts` 第 195 至 274 行以单次直接写入将带转义的 /bin/sh 包装命令交给交互 Shell，保留退出状态并等待。用户可能看到 Shell 提示、命令编辑回显及换行，继而是系统认证和脚本结果。具体内容取决于 TTY、Shell 和本次认证状态。不能把完整进度对象当成输出，也不能将示意文字当成真实命令。

真实退出成功后还要验活。命令已发送、进度、停止请求、最后一行文字和退出零均不能提前解锁。最终响应才撤销请求订阅、置 end。成功触发一次独立 hosts 补写并显示 `setup.flyenvHelperFixSuccess`，保留已结束的终端可读。失败优先使用 msg，其次 reason，缺失时使用 `Helper installation failed`，包装 Error 后与 `menu.helperInstallFailTips` 一起提示。随后停止本次 PTY，销毁终端，释放 loading，仍显示可关闭的外壳。初始化失败也要释放。失败不报成功、不补写。终端失败与图形安装失败的信息框不同。

## 终端内部行为

`yarn.lock` 固定 Element Plus 2.14.4、XTerm 5.5.0、FitAddon 0.10.0。`src/render/util/XTerm.ts` 第 27 至 131 行先取有效的 `NodePty:init` 返回键，订阅本键的数据。挂载时取应用主题，未设置或 system 才问系统明暗。等主题期间目标改变会放弃对旧节点的挂载。WebGL 不可用或失去上下文仍能保留终端。

| 用户可见项 | 原版依据与断言 |
| --- | --- |
| 字体 | 跟随 codeFont，否则 Menlo、Monaco、Courier New、monospace。字号 14、字距 0、行高倍数 1.2、不透明。需实量行和列，不能只比字号。 |
| 明暗 | 亮色背景、文字、选区、光标依次为 `#ffffff`、`#334455`、`#a0cfff`、`#666666`。暗色为 `#282b3d`、`#cfd3dc`、`#606266`、`#dddddd`。光标为 8px 竖条、闪烁，挂载回放后显式恢复可见。 |
| 尺寸、焦点 | open 后立即 fit 并按实测列行发送 resize，挂载即聚焦。首个输出与窗口变化会重新 fit，存活时同步尺寸。每个数据事件写入后再次聚焦。FitAddon 按可用宽度扣除终端内边距和滚动条再除以单元格宽度，行列向下取整。 |
| 输入和选择 | 第 133 至 158 行。Ctrl+C 按下时有选区，写剪贴板并阻止传给进程。无选区时由终端按正常控制键处理。键盘、粘贴等 onData 在有 PTY 键且未结束时走 sendSensitive，立刻释放无回执的订阅。输入不进输出缓存，是否回显由 PTY 决定。 |
| 实时输出和回放 | 第 159 至 236 行。每次先将原数据交给模拟器，包括颜色、回车、擦行和宽字符。XTerm 5.5.0 自带默认 1,000 行滚动历史。另有重挂用缓存，片段以回车起始或以擦行、擦行再右移 13 列结尾时弹出上一片，含源码处理的转义形式。已有片段数大于 100 时先移除最旧一片，再追加，实际最多 101 片。此规则只影响重挂。 |

## 历史修复和回归边界

- `9ad0758f` 对选区 Ctrl+C 特判，`4d7db707` 采用代码字体配置。`1a276797` 对终端安装的任务所有者、重复请求和卸载做处理。`96a8f0bf` 把先取命令再由渲染端执行的旧链切到主进程持有的安装和验活。`02efa6f5` 去掉旧 CA 指纹进度字段。`966a44b6` 移除键盘数据日志，使用敏感通道并释放无回执监听。`a9c8714d` 加入已有任务订阅能力，帮助程序仍走自己创建的终端。不可套用旧版 renderer 执行或额外创建通用 Shell 的测试预期。
- 固定提交已不含下列历史文件。用 `git -C ../FlyEnv show 043533fa41973ca81e9bb3863a99314fb637bbe3:scripts/helper-terminal-pty-test.ts` 可复查 `885e2c2b` 删除前的断言，同法读取其余文件。`helper-terminal-pty-test.ts` 第 77 至 137 行核单次写入、不经可写外层脚本、等待真实退出、缺失 PTY、拒写、字面量与退出码。`helper-terminal-install-test.ts` 第 23 至 85 行核两种方式互斥、验活期间仍占用、准备或执行或验活失败回收。
- 同目录 `linux-helper-ui-test.ts` 第 128 至 158 行核双击、已打开、卸载仍忙、打开失败可重试。`linux-helper-install-flow-test.ts` 第 356 至 508、663 至 719 行核终端与图形授权差异、含空格和引号的路径、取消及拒绝、卸载后保留任务、验活后一次补写、初始化失败停止、原服务健康也不能掩盖本次失败。旧 `APP:FlyEnv-Helper-Command` 的断言只作命令来源线索，正式调用以固定提交为准。历史测试未证明真实窗口的颜色、行列、选区和输入法。

## Rust 起点和工作区对照

起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。沿用 [HLP02 起点与 dirty 摘要](helper-pre.md) 的唯一双向计划。`/tmp/flyhelper.start` 所列 111 行中含 `crates/terminal/src/{command,lib,output,session}.rs`、`crates/terminal/tests/pty.rs` 等既有修改，未列下述 FlyEnvHelper 组件。不能将公共终端相对 HEAD 的所有差异归于本项。该 HEAD 已有 `src/components/Terminal/{index.tsx,Session.ts,Provider.ts}`、终端会话和按序读写，缺本次帮助程序专属弹窗。补前审首次对照的 `src/components/FlyEnvHelper/Index.tsx`、`Controller.ts`、`crates/application/src/helper.rs` 的 SHA-256 前 16 位依次为 `48ba04d2e0621cbe`、`7ac3fea186772574`、`2b57c3e236461ae6`。这些工作区标识只便于区分并行修订。

**正式路径。** `src/modules/Setup/Index.tsx` 在 macOS、Linux 用 HelperSettings。`App.tsx` 在 AppShell 同层挂 HelperDialog，授权回调和终端不依赖设置页常驻。`src/components/FlyEnvHelper/Index.tsx` 第 113 至 149 行用 Dialog、Terminal 和主按钮，Linux 额外正文滚动，令末行可达且页脚固定。`Controller.ts` 第 174 至 257 行用独立 phase 和 TerminalSession，首次 ref 才 attach，回执未知只试 resumeOnly。检查终态时区分读取失败、取消、非零、验活后处理失败和关闭确认丢失。已丢失的关闭回执仅在确证原会话缺失时视为完成，其他失败可重试。成功异步补写并提示，等待用户关闭。保留这些既有保护。

**实际差异与处置。**

| 项目 | 补充前审首查及建议 |
| --- | --- |
| 表面 | 原生 Terminal 沿用字号 14、17 点行高、codeFont 或 monospace、3,000 行滚动历史、`bg-foreground/60` 单元格光标。未设终端底色时沿用弹框，暗色为 `#1d2033`。主题前景亮 `#193252`、暗 `#e3e4e9`，均与 XTerm 默认文字不同。限该调用对齐背景、光标色宽和历史参数，核实实际字形、启用系统主题和自选代码字体。 |
| 输入 | `.nsh/types/nsh/base.d.ts` 第 5345 至 5389 行、锁定依赖 `nsh-base 0.8.1/src/term/mod.rs` 第 439 至 465、549 至 580、667 至 739 行和 `keys.rs` 第 42 至 43、76 至 110 行。内部可选列表和键盘接收器分开，聚焦时默认 Ctrl+C 生成控制字节。TerminalRef 可取全屏文本，未直接公开当前选区。控件公开光标样式，默认文字跟随主题。需单测有选区复制与无选区中断的系统分发。若受宿主限制，列明受影响平台和实测结果。不能把复制映射为中断，或全局吞掉 Ctrl+C，或复制整屏。 |
| 视图与焦点 | `Terminal/Session.ts` 初始 80×24，打开后 resize 并首次 focus。NSH 由布局按实际格宽与行高产生 onResize。`Controller.ts` 重挂写入 history 后遇到现存 session 即返回，输出回调仅写入。需补核重挂与新输出到来后的焦点，尤其先卸载再初始化完成、旧 ref 迟到和输出时正在选择的情况。应只有本次活动显示接收输入，不能在弹框外抢焦点。 |
| 回放 | `Controller.ts` 首查按字符串末尾 65,536 个 UTF-16 码元缓存，没有原版按片回退。`crates/terminal/src/output.rs` 有 2 MiB 上限、约 64 KiB 分批、跨读 UTF-8 解码及截断标志。一次 read 可合并 PTY 多帧。不可对整个合并批次盲目 pop 或切开代理对。用实测覆盖历史回放、擦行和长输出，保留有界缓存和错过窗口时的重置。卸载后继续读的全局会话若在无显示时结束，要核最终释放，不能永久占用已完成会话或重复启动。 |
| 终态 | 首查失败路径 release 成功后仅 reset，仍有控件和光标。应在真实失败回收后移除终端视图和输入，保留说明及可关外壳。成功保留可选择复制的最后输出，终态按键不得写回，关闭后不遗留旧输出。关闭失联时保留重试句柄。 |
| 命令与保护 | `crates/application/src/helper.rs` 第 13 至 71 行仅接收 cols、rows、resumeOnly，按 settings、flyenv-helper 和 owner 校验后启动受控 `/usr/bin/sudo`，Unix 退出成功后的安装验活仍由 Rust 持有。`Program::Executable` 没有交互 Shell 自身的命令回显。不得切换为任意命令入口。`crates/platform/src/elevation.rs` 第 147 至 166 行和 `helper/linux.rs` 第 70 至 106 行实参包含嵌入脚本，macOS 还有 plist 和校验参数。直接切换到回显所有实参的 EchoExecutable 会把这些内容写入视图及重放缓存。如恢复显示，应由受信端从实际执行项安全生成一次显示内容，转义控制字符并排除敏感或内部载荷，严禁把显示字符串用于执行。未还原的交互 Shell 提示及回显差异需明示。 |

## 证据的适用范围

- 首查的 [macOS 记录](../evidence/macos/helper.md) 及 16:48 的 `helper/{original,native}/macos-800-loading.png` 只能证明暗色外框。原图无终端，原生图仅见原点光标。首查版本的 `tests/parity/original-renderer/helper-adapters.mjs` 用空 mount 替换 XTerm，`tests/ui/HelperCapture.tsx` 读回空数据。`verify-helper-dialogs.py` 核 `.main-wapper` 和按钮几何。`tests/ui/HelperProbe.tsx` 只注入一行 FlyEnv，写入和 resize 为空函数。已有控制器测试可证明忙碌、关闭、验活及外层滚动，未核真实终端显示或键盘写入。
- 17:20 以后并行改动的 `helper-adapters.mjs`、`helper-captures.cjs`、`helper-renderer.mjs`、`vite.proof.mjs` 和 `HelperCapture.tsx` 改用 `helper-terminal.json` 共享两段文本。允许真实 XTerm 与原生控件在隔离链上对照提示和结果。`t.input` 及敏感写入计数仅证明模拟器回调与结束门控，不能替代物理键盘、剪贴板、重挂、真实命令回显或系统授权。新截图和实测结果由后审核验，后续同名文件更新时请以对应构建和输入为准。
- [Linux 既有记录](../evidence/linux/helper.md) 在隔离 GTK 桌面正式入口有 [等待输入](../evidence/linux/helper/terminal.png)、[中断](../evidence/linux/helper/interrupted.png)、[成功保留输出](../evidence/linux/helper/installed.png)。首查等待图以 sudo 提示开头，中断图可见错误及清空后的原点光标，成功图保留多行输出。`tests/parity/verify-helper-linux-desktop.py` 的 settings 路径按无选区 Ctrl+C。`crates/application/tests/helper.rs` 第 70 至 172 行隔离用例覆盖中断、重接同 id、拒绝重复、认证输入不回显及验活。后者直接走桥，未验证 UI 选择与焦点。既有 [公共终端拖选记录](../../architecture/evidence/A6/terminal/README.md) 也未覆盖帮助程序的复制分支。

## 两端复验清单

沿用 [UI 基准](../UI-BASELINE.md#后置核验记录要求) 和 [隔离窗口复拍命令](../evidence/macos/helper.md)。在独立输出目录先运行 `tests/parity/verify-original-renderer.py --views helper`，再让 `tests/ui/verify-helper-dialogs.py` 读取同轮 `helper-renderer.log`。以下为待验动作，未在本次运行。

1. **HLP02.forward，外框到首屏。** 两端同一组 1200×800 英文亮色、800×640 中文暗色、1519×934 英文亮色，记录构建、缩放、字体、系统主题、侧栏展开和滚动位置。设置末行修复及普通图形失败各入一次。明确夹具替换的祖先、IPC 与系统边界。比较标题、Linux 说明换行、首字位置、亮暗底色、字体、光标、实际列行、底部余量与按钮。再用真实窗口从侧栏进入并调宽、调窄，复核隐藏末行可滚达且页脚不动。
2. **HLP02.forward，交互。** 只在无害受控 PTY 使用固定文本、中文宽字符、长行、颜色、跨包回车擦行和分片 UTF-8。比对挂载、提示、输入、验活等待、成功只读和手动关闭的画面。记录有效输入次数和尺寸，不留输入内容。验证真实键入、粘贴、中文输入法提交、退格、回车、Tab 和焦点恢复。有选区 Ctrl+C 应仅复制选区，清空选区后 Ctrl+C 才中断。认证场景只在隔离系统验证口令不回显，不保存认证原文、完整命令或原始记录。
3. **HLP02.reverse，禁止重复。** 双击、初始回执失联、输出中卸载再重挂、旧视图迟到回调、超过回放边界、关闭回执丢失分别验证。应只有一个固定任务、同一会话、无重发输入，旧输出不串到新安装。新提示后可直接输入，回放不造成第二次安装或额外业务写入。系统健康、图形取消及特殊拒绝不打开手动框。
4. **HLP02.reverse，失败与收尾。** 初始化失败、拒写、非零、Ctrl+C、进程已退出但验活未决、验活失败、补写失败分别测试。忙碌时遮罩、Escape、确认均不提前结束。真失败释放终端且无残留光标，不报成功或补写。成功只同步一次，补写失败另报，保留终端至关闭并拒绝后续写入。跟踪回收会话、计时器、视图订阅及独占锁，重试从新会话开始。

结论保持开放。首查已具备原生终端和固定安装的基础流程，补查发现内容区呈现、命令回显、焦点、选区快捷键、重挂回放和失败后光标缺口。应在不增加权限、请求或用户步骤的前提下逐项验证。本文不签署通过，不将 macOS 模拟 Linux 窗口计作 Linux 系统验收。
