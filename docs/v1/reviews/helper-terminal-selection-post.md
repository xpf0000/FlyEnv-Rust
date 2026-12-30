# HLP02 安装终端选区独立后审

**LD-01 的首行横拖反例已闭合。** 1200×800 的真实 GTK 窗口中，授权说明不再上移，60px 横拖选中七格。客机剪贴板精确保留尾空格，待认证的 sudo 仍在，取消选区后再次按 Ctrl+C 才中断。AppKit 有原生选区和布局证据，尚无实际剪贴板往返证据。**跨软折行复制存在可定位的差异，选区底色也未完全相同。** 不据此关闭整个 HLP02。

## 对照范围和起点

2026-12-28 11:13–11:17 UTC。先核 [选区前审](helper-terminal-selection-pre.md)、[LD-01 初审](helper-linux-desktop-followup-post.md)，再查原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、`yarn.lock` 和 XTerm 5.5.0，Rust 起点及当前 HEAD 均为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。原版 master 干净，Rust main 有未提交修改。`/tmp/flyhelper.start` 已列出多个 Rust 终端文件和测试，不能逐行恢复开始时的全部脏内容。核对真实 diff 及未跟踪源码，含 `src/theme/index.ts`、`tokens.json`、`src/components/Terminal/Session.ts`、`src/components/FlyEnvHelper/`、两端取证脚本及截图。未启动应用、授权、构建或虚拟机，未读取宿主剪贴板和来宾原始敏感日志。

- 以下 I、C 分别为 `src/components/FlyEnvHelper/Index.tsx` 和 `Controller.ts`。读取时 SHA-256 前缀为 `3015f510021c8376`、`fcafc53db9b1f2cd`，主题入口 `df567a1f2f546c33`，`tests/parity/verify-helper-linux-desktop.py` 为 `7cefb22a2d065478`，`tests/ui/verify-helper-selection.py` 为 `c92a1ecfd05f0078`。后两项含调色后的断言。567 不含该轮调色。
- [选区归档](../evidence/macos/helper/selection/) 共 15 图，3 张与 `/tmp/flyhelper-orig565`、12 张与 `/tmp/flyhelper-selection582` 的同名文件逐字节一致。Linux 对照直接读 `/tmp/flyhelper-shots{557,564,567}` 留存，后续覆盖仓库目录不改变本次结论。

## 原行为与正式路径双向核查

原版 `src/render/components/Setup/FlyEnvHelper/setup.ts`、`src/render/components/FlyEnvHelper/{index.vue,setup.ts}` 从设置进入，Linux 直接维护，macOS 依检查结果决定。加载时不可关闭，终态成功保留输出，失败停本次 PTY、清空并允许关闭。`render/util/XTerm.ts:61–82,133–151` 在 Ctrl+KeyC 按下时取当前选文，非空交 `NodeFn.ts` 和 `main/core/AppNodeFn.ts:218` 写剪贴板，阻止传给 PTY。空选交给终端键盘逻辑，已结束不再写。`9ad0758f` 引入复制，`ade8411f` 改走 NodeFn，`966a44b6` 保留敏感发送与释放保护。`885e2c2b` 前的 `043533fa` 有 `scripts/helper-terminal-pty-test.ts:77–100` 和 `linux-helper-install-flow-test.ts:465–508` 等真实退出和失败边界断言，未核拖选坐标。

- `src/modules/Setup/Index.tsx:115` 到 I:100–110、C:72–85，复用应用控制器。I:116–198 的选择值属于本次安装窗口，reset、卸载清空。macOS 仍只在终端外包选择区域。Linux 将选择区域包在滚动正文内容外，说明设 `select-none`，标题和按钮在外，终端卸下后停用选择。NSH 0.8.1 的 GTK `selectable_view.rs:195–203,233–244,887–895` 取最外层并排除禁止选择的文字。拖动取焦时，以整个正文为界，已不需把终端下缘滚进视口。未将新逻辑推广至普通终端。
- C:181–252,274–305 拒收旧显示对象，先在选中时拦截 `0x03` 并复制，只有运行中才转发剩余数据。完成仍可复制，失败等待关闭回执，未获确认时保留会话以便再次关闭。GTK 的 `selectable_view.rs:704–769` 也可在选区自行获得焦点时消费快捷键并直接复制。实际剪贴板和存活结果能证明用户效果，不能区分究竟由哪条路径完成或精确统计剪贴板写次数。没有新增密码采集或剪贴板读取入口。xclip 仅用于隔离客机测试。
- `tests/architecture/helper-messages.mjs:48–107` 的控制器替身断言一次打开、复制、输入、无选中中断、补写、完成后复制和关闭，并过滤旧对象。`/tmp/flyhelper-node582-helper-messages.mjs.log` 共 34 项通过。该证据不承担原生鼠标、剪贴板或系统授权验证。

## 首行实证与反例

**Electron 565。** `tests/parity/original-renderer/helper-{renderer.mjs,captures.cjs,adapters.mjs}` 挂载真实 Vue、XTerm，安装、PTY 与剪贴板隔离。先程序选四格做自检，再用 Electron 实际鼠标事件从首行 x+2、y+9 分六步向右拖 60px。Ctrl+C 通过合成 keydown 交给原处理器。`helper-renderer.log` 的三条 selection 记录均为 `"[sudo] "`，尾部一个空格，无换行，复制计数到 2，先前普通输入形成的写计数仍为 1。800×640、1200×800、1519×934 的终端上缘先后均保持 232.5、256.5、255.59375，外层 scrollTop 为 0。三张 Linux 分支的原图独立量得高亮从行首延至 59px。这是原渲染器及内存回执，不代表真实 Linux 系统授权。

**GTK 557 → 564 → 567。** 仅核桌面日志的结果标记、失败行及既有 PNG。D 表示上述 Linux 脚本。D:670–703 在输入凭据前验证焦点和 PTY 不回显，先尝试 Esc 和忙态 OK，再从 (178,266) 拖至 (238,266)。截图在按 Ctrl+C 之前。测试给剪贴板输出附加句点再取 shell 字符串，避免去掉末尾换行后误过。要求原文七个字符、sudo PID 不变，仍为不回显提示。点击空白后第二次 Ctrl+C，等待进程退出且无安装，随后关窗重试。

| 帧 | 说明区域深色像素 | 原提示区域深色像素 | 首行高亮边界，含端点 |
| --- | ---: | ---: | --- |
| 557、564 locked | 4694 | 437 | 无 |
| 557、564 terminal-selection | 437 | 28 | x176–377、y194–209 |
| 557 interrupted | 0 | 0 | 无 |
| 567 locked | 4694 | 437 | 无 |
| 567 terminal-selection | 4694 | 445 | x176–234、y258–273 |
| 567 interrupted | 4694 | 0 | 无 |

按 D:762–766 的区域及阈值独立数像素，另按 PNG 实际填色定位高亮。`desk564.log:42,54` 退出 1，位置检查报 437、28，没有精确复制成功标记。失败日志未单独显示剪贴板实际字串，未据此声称取得完整错误文本。`desk567.log:17–43` 有复制成功、中断后未安装、重试服务 PID 0 → 524 → 658、两次 hosts 和退出回收标记，settings 返回 0。567 仍为旧色 `#e3f1ff`，新版 D:767–773 的颜色范围不能用该图通过。此处未计算 568 全套或 583 设置复测。

## AppKit 的视觉结果

- `tests/ui/HelperCapture.tsx` 复用正式组件、控制器和原生 Terminal，替换检查、安装和异步 PTY。`/tmp/flyhelper-native-log569.log` 记录两种平台布局三档尺寸。`flyhelper-colors569.log` 配合 `tests/parity/verify-helper-terminal.py` 比对 12 对非选区截图、21 行 ASCII 输出，最大边缘差 2.5。它验证文字和背景，不能证明复制或选区色值。
- `tests/ui/verify-helper-selection.py:47–101` 从提示中心在安装中向右拖 60，完成后另向左拖 60。实际几何与原渲染器终端框各维差不超过 1，拖前后提示位置稳定，确认按钮从禁用到可用。800 为中文深色，其余为英文浅色。复查 582 的 12 图，用同一 sRGB 配置提取首行实色，相对终端左缘，Linux 分支右拖为 [118,177)，左拖为 [51,118)。macOS 的短提示分别为 [42.5,75.5)、[0,42)。这是 AppKit 上两套布局，手势起点不同于 565 和 GTK。没有按键或剪贴板断言，未验证保持原选区跨越完成时刻。
- `selection581.log` 虽然窗口步骤通过，但第一张浅色图实测 `#e3f1ff`，色差断言失败。`src/theme/index.ts:36–51` 仅对帮助程序选区反算混色。NSH 的 Linux `text.rs:1618–1625`、macOS `text.rs:2009–2014` 用 30% 不透明度。`selection582.log` 六次窗口、十二张图通过，原版浅色 `#a0cfff`，AppKit `#bbd1ff`，红通道差 27。原版深色 `#606266`，AppKit `#67696a`。白底下即便红通道设 0，混合仍有 70% 白底。测试采用通道容差及一格位置容差，实际效果仍有差异。

## 仍待复验

**跨软折行复制有具体源码反例。** `crates/platform/src/helper/linux-install.sh:73` 的 100 字符成功输出同时用于取证。[1200 完成图](../evidence/macos/helper/selection/native-helper-selection-linux-1200-finished.png) 可见 97 列把 `repair.` 拆为 `repa` 和 `ir.`。原 XTerm `SelectionService.ts:220–251` 按 isWrapped 拼回同一行。NSH `nsh-base/src/term/mod.rs:667–699` 只给同一行后续文字段设置 continues_text，`nsh-core/src/selection.rs:606–615,697–713` 将不相接的视觉行以 LF 连接，现有复制路径未复原软折行。因此跨此词拖选时可能多出一个 LF。已反馈，尚未用实际剪贴板验证。可用同一公开输出加显式换行对照，既核跨行复制也核硬换行保留。

11:17 UTC 收尾复查时，D 已更新为 `f26a31e215dea75c`，第 707–723 行新加完成后跨两行复制并精确比对成功文字的探针。567 未执行该段，本文不提前归入通过。

前审提及的多字宽、附加修饰键、普通键清选、长历史边缘拖动和重挂时旧选区清除仍缺逐项实窗证据。原 XTerm 在超出画布后请求滚动，NSH `selection.rs:1069–1095` 在边缘内 16pt 已开始滚动。首行短拖的通过不能外推至长历史、滚轮和跨视口拖选。

## 598 增量后审　软折行、硬换行与按键

**上节完整安装消息的反例在 GTK 598 闭合，短选区和附加 Shift 仍有具体缺口。** 本节固定于 2026-12-28 11:31–11:32 UTC 读到的 598 版本。基线未变。实际未跟踪的 C、I、D 及 `tests/ui/HelperSelection.test.tsx` 的 SHA-256 前缀分别为 `7c6078d5d12f2040`、`bfa320942870ed43`、`94d3b73a7e6c3a87`、`2a68f918e064e460`。消息测试 `367b719583a46590`，原版捕获脚本 `3f16ba7963c3dda3`。以下不将后续测试增补、实现修改或其他客机重跑计入 598。

### 原版成功后的选文

`/tmp/flyhelper-orig587/helper-renderer.log` 中 12 条 copied rows 已逐条按 `helper-terminal.json` 核对。`tests/parity/original-renderer/helper-captures.cjs:116–135`、`helper-renderer.mjs:29–41` 在结束后用真实 XTerm 的 select 分别选择结果、提示连同结果，再发送 Ctrl+C。两个平台分支各三档宽度。单取结果均无内嵌 LF，连提示则有一个 LF，Linux 冒号后、换行前还有一个实际空格。即使结果折行，内容也相同。与 `SelectionService.ts:220–251` 及 `XTerm.ts:133–151` 一致。内存剪贴板回执相等且 PTY 写次数仍为 1。这里由程序指定整行选区，未作部分跨行的鼠标拖选。

### 实现与反向检查

- NSH 0.8.1 的 `nsh-base/src/term/vt.rs:157–175` 省略默认样式的行尾空格，复制层按显示行拼接。C:24–44 的 `installerSelection` 保留单行选文，多行时仅在本会话输出中忽略常见 SGR、归一化 CRLF，逐对检查相邻行。左片段唯一、右片段紧随时去掉软折行，也可恢复两片段间的普通空格和一个硬 LF。无法确认时保留 LF。仅用现有回放缓存判断分隔符，未从缓存补入其他文字，也不使用输入缓冲区。C:295–303 的 65,536 个 UTF-16 码元上限与截断清理仍在。
- GTK 原生选区能先于终端输入控件复制视觉行。I:116–155 用当前安装窗口选文信号，在含 LF 时注册窗口范围的 Ctrl+C，macOS 另有 Cmd+C。绑定随 effect 清理，reset 和卸下清选。C:321–325 检查显示实例，复制被消费后不写 PTY。单行及空选不注册这组窗口快捷键。`when: "always"` 和 `overFocused` 在有多行选区时优先于同窗口聚焦控件，未见应用全局常驻监听。未实测叠加其他模态时的焦点竞争或销毁后再次跨窗口复制。
- `/tmp/flyhelper-node598-helper-messages.mjs.log` 35 项通过。C 的测试包含 61、96、97、125 列，颜色控制、显式空格、空行、硬换行、Unicode 与歧义回退。`/tmp/flyhelper-head-598-HelperSelection.log` 两项通过。`tests/ui/HelperSelection.test.tsx` 在 800×640 的 headless 环境等待完成，再从结果首行中间、提示行中间分别跨行拖动，精确比较隔离剪贴板。Linux 覆盖 Ctrl+C，macOS 覆盖 Ctrl+C 和 Cmd+C。两项均关闭确认并检查终端消失，不等于 AppKit 系统剪贴板取证。

### 真实 GTK 失败、复测与归档

| 记录 | 实际覆盖 |
| --- | --- |
| `desk583.log`、`desk590.log` 第 38–43 行 | 首次安装和 retry 补写均成功，复制时明确报软折行含多余 LF，两批均返回 1。服务成功不能替代复制验收。 |
| `desk593.log` 第 54、57、59 行 | 临时长度诊断为 101 对 100，多 1。混合选择为 137，分段计数 34 与 102，返回 1。只取数字及结果，未输出剪贴板原始内容。两张图可见选区已跨行。 |
| `desk596.log` 第 16–43 行 | 复制验证标记、维护、退出均通过，PID 0 → 519 → 698。仅有 13 帧，未按 598 新加的两帧作同批声明。 |
| `desk598.log` 第 14–43 行 | settings 的 15 帧及精确断言通过，PID 0 → 522 → 705，两次主机映射均通过，应用结束后授权进程检查通过。 |

D:679–699 仍先测输入前七字符、同 sudo、无选区中断。D:707–738 在完成后先取 [两行成功消息](../evidence/linux/helper/terminal-wrapped.png)，用末端哨兵确认复制得到精确 100 字符，没有多余 LF。再清选、向前多取 [systemd 通知末行](../evidence/linux/helper/terminal-mixed.png)，首段只核含服务名，首个 LF 后须精确为上述整条消息。能证明两条消息之间的硬换行保留和消息内部软折行消失，不能证明通知首段每个字符。两次截图都在按键之前。D:945–946 还要求仅 settings 出现相应标记。重新计数 [首行选区](../evidence/linux/helper/terminal-selection.png) 的实色填充为 705 像素，仍为 x176–234，`#b3cfff`，原版 `#a0cfff`。说明区域深色像素拖选前、拖选后、中断后均为 4694。补偿后的 GTK 浅色已核，未据此确认 GTK 深色。

`/tmp/flyhelper-desk568.log` 的 13 例各有完成、退出码 0 与授权进程检查标记。`shots568` 的 99 帧缺下述两张跨行图，首行仍为旧色。按 D 的 FRAMES 复算 [Linux 归档](../evidence/linux/helper/)，101 个名字均唯一，15 张设置图逐字节对应 `/tmp/flyhelper-shots598`，其余 86 张对应 `/tmp/flyhelper-shots568`。按[上一轮归档算法](helper-linux-desktop-followup-post.md) 该时点清单摘要为 `9dd177381896050f975d598cf089c2ba25edef778edb2e5429cd5d85b42a0408`。本次未将 13 场景归为同一最终版重跑。

### 598 未闭合反例

1. **部分拖选时仅左侧重复。** 598 真实成功消息在 96 列断为 `rep` 和 `air.`。从上一行末字母 p 拖到下一行句点，旧 XTerm 应得到 `pair.`。在内存取 C:27–44 的函数体，去除类型标注，传入正式取证样本与选文 `"p\nair."`，实得仍含 LF。61 列从 binding 末三字符拖到下行也留下 `"ing\n, root"`。原因是小片段在输出中重复，虽左右相接唯一，仍按左片段不唯一提前回退。已有 `"rep\nair."` 正例不覆盖此情况。建议同时核左右及合法分隔符，保留多候选歧义负例。已确认函数行为，未执行对应客机手势。
2. **Ctrl+Shift+C 未经过同样的拼接。** 旧版 `XTerm.ts:135` 检查 Ctrl 和物理 KeyC 的 keydown，不排除 Shift。I:130–139 在 598 仅显式注册 Ctrl+C 和 macOS Cmd+C。NSH 的 `nsh-core/src/keymap.rs:1046–1052` 比较完整组合键，GTK `keymap.rs:438–452` 区分字母的 Shift。GTK `selectable_view.rs:704–769` 则对持有 Ctrl 的 c 或 C 直接复制视觉行。在上述多行选区按 Ctrl+Shift+C 可能重新带入 LF。此为可定位的分支差异，尚无该按键的客机实测。补验需区分多行、单行和空选，避免给空选新增中断。

以上两项均已反馈。其余保留边界包括缓存之外、重复内容存在多个合法接点、退格或覆盖行，以及未通过该快捷键处理的系统选区复制。

## 605 定点复核　短选区与 Ctrl+Shift+C

**598 的两条具体反例已在 605 关闭。** 2026-12-28 11:38 UTC 复核，原版、Rust HEAD 和本轮脏起点同上。C、I、D 读取时的 SHA-256 前缀分别为 `7c1750f1c87ae98d`、`fe2eb9c6f5337505`、`92a9bed4815dc628`。仅核既有取证、源码与内存样本，未启动应用、构建或授权。

**来源。** 原版 `XTerm.ts:133–151` 的处理条件允许同时按 Shift，`SelectionService.ts:223–244` 按软折行标记拼接。`/tmp/flyhelper-orig604/helper-renderer.log` 的 12 项 copied rows 逐条符合上一节的提示、尾空格和硬换行。另有六项 copied suffix，三档 Linux 分支用普通及附加 Shift 的 Ctrl+C，读取后缀均为 `pair.`。`helper-renderer.mjs:29–40` 和 `helper-captures.cjs:124–144` 在实际 XTerm 按格指定后五字并合成按键。1200 宽的原版为 97 列，跨 `pa` 和 `ir.`，800 和 1519 宽后五字各在同一行。两次后缀相同，只查 lastCopy 和 PTY 写数，未要求第二次复制计数递增。该日志单独不能排除 Shift 沿用前值，原处理条件及新版不同内容的交替复制另有依据。

**短选区。** `flyhelper-copy602.log:38–64` 的 35 项中有一项失败，实为 `"p\nair."`，期望 `"pair."`。C:27–51 现遍历左片段每次出现的位置，包括重叠位置，要求左右及中间分隔在本次输出中有唯一接点。可恢复普通空格和至多一个硬 LF，避免把右侧本有的前导空格算两次。空白、找不到、存在第二处候选均保留 LF。独立用该函数体及固定样本在内存复算，`"p\nair."`、`"ing\n, root"` 分别得到 `pair.`、`ing, root`。重叠的 `aaa`、同时有 `pair.` 与 `p air.`、包含额外正文的接点均不拼接。`tests/architecture/helper-messages.mjs:44–73` 加入正反例，`/tmp/flyhelper-copy605.log` 和 `/tmp/flyhelper-node606-helper-messages.mjs.log` 均为 35 项通过。

**快捷键。** I:116–155 只在选文含 LF 时绑定当前窗口 Ctrl+C 和 Ctrl+Shift+C，macOS 另有 Cmd+C。清选、reset 与卸载解除绑定。C:327–332 仍检查当前显示身份，复制成功分支提前返回，无选区仅向仍运行的终端转发实际产生的输入。没有为空选的 Ctrl+Shift+C 定义新中断。`head-603-HelperSelection.log` 两端均超时失败，日志未指明哪一个等待条件。`head-605-HelperSelection.log` 两项通过。`tests/ui/HelperSelection.test.tsx:12–32` 对每个组合键依次用不同选文检查软折行和含硬换行的结果，最后关闭窗口。使用隔离 headless 剪贴板，未取得 AppKit 系统级回执。

**GTK 实窗。** `/tmp/flyhelper-desk605.log:13–43` 的 settings 返回 0。D:679–751,958–960 先复核首行、同一 sudo 和清选后的普通中断。成功后先复制 [整条消息](../evidence/linux/helper/terminal-wrapped.png)，再从 (978,323) 选到下一行，实际 96 列分为 p 和 air.，Ctrl+C 精确回读 `pair.`。脚本比对的第二个句点是行尾哨兵。随后 [混合选择](../evidence/linux/helper/terminal-mixed.png) 改按 Ctrl+Shift+C，要求首段含服务名，第一个 LF 后精确为 100 字符消息。前一份剪贴板只有五字符，不能靠残留值过关。服务 PID 0 → 527 → 735，两次主机映射和退出回收检查均通过。15 张设置图与 `/tmp/flyhelper-shots605` 逐字节一致，按前述算法清单摘要为 `665d55d784759296a594e5a4ad4f1e400050f6aed6c7dcf2e7754d849a64957d`。短选区本身无单独截图，由精确回读及第 24 行标记佐证。

**保留边界。** 本次没有证明任意短选区都能还原。例如同一 Linux 样本仅选 `"p\na"`，提示和结果均有 pa，内存检查仍保留 LF。这符合多候选保守回退，同原版按格判断仍有差异。空选的附加 Shift、重叠窗口及系统菜单复制没有此次实窗断言。未把设置单例视为整套回归或跨平台完成。

11:39 UTC 收尾时原版取证脚本已从 `a6b6dd32a07326c2` 更新为 `7d331bc1a782e87f`。`helper-captures.cjs:126,133,143` 补查逐次复制计数。604 的既有日志不含此新断言结果。

## 609 和 610 补记　2026-12-28 11:44 UTC

**609 证实两次按键各自触发复制。** 原版 `XTerm.ts:133–151` 识别 Ctrl+KeyC，未排除 Shift。`helper-renderer.mjs:29–40` 用真实 XTerm 按偏移选取、合成按键，`helper-adapters.mjs:15–23,34–36` 在替身剪贴板每次写入时独立累加。复核上一段新版 `helper-captures.cjs` 和 `/tmp/flyhelper-orig609/helper-renderer.log:39–40,79–80,119–120`，1200、800、1519 三档 Linux 结果末五字符依次均为 `false pair. 5`、`true pair. 6`，对应 Ctrl+C、Ctrl+Shift+C。每步还断言 PTY 写入数保持 1，排除了只读到前一次副本的可能。三档各 97、61、125 列，只有 97 列时第 95–99 格（零起算）跨行，断点在 pa 后。其余 12 条 `copied rows` 也与两平台样本逐字相符，包括提示末尾空格和硬换行。这里只证实原版控件及写入调用，未测 OS 剪贴板和物理按键。

**610 更新归档。** 11:42:50 UTC 同步后复核[选区目录](../evidence/macos/helper/selection/)，3 张原版图和 12 张原生图分别与 `/tmp/flyhelper-orig609`、`/tmp/flyhelper-selection610` 同名文件逐字节一致，取代初审的 565 和 582。按文件名排序 15 对（文件名，SHA-256 小写十六进制），对 Python 默认 `json.dumps` 的 UTF-8 字节取 SHA-256 为 `644c842dbb655ad4f1c6c4b34c8eba37592cdaed4a823ccc20b6655b5e972d33`。

`/tmp/flyhelper-selection610.log` 逐一对应 `verify-helper-selection.py:13–101` 的六窗十二帧。AppKit 实窗加载时右拖 60 pt、完成后重新左拖 60 pt，检查确认按钮禁用到可用、提示不位移及终端边界与原版相差至多 1 pt。独立从归档原图复算，三档首行选区相对终端左缘的范围相同，Linux 布局为 [118,177)、[51,118)，macOS 布局为 [42.5,75.5)、[0,42)。原版 Linux 从首格开始拖，范围 [0,59)，两端起点不同。浅色和深色实测原版 `#a0cfff`、`#606266`，AppKit `#bbd1ff`、`#67696a`，符合脚本容差，仍有色差。两布局均在 AppKit 运行，安装与 PTY 用固定样本。未验证结束时原选区能否保留、跨行实际复制、系统剪贴板或真实提权。保留上节多候选限制。

## 614–628 复核　2026-12-28 12:00–12:03 UTC

**96 列重复短选文已修复。** 本段取未提交 I、C 的 SHA-256 前缀 `7f49458e87aa0d32`、`00553de7fe63aaf6`，D 为 `67c43c8027426736`。I:130–155 把当前终端列数连同选文、输出交 C:27–80。C:332–360 仍检查显示身份，只读当前会话有界历史，选中优先，结束后不向 PTY 写入。多处命中且都无分隔时，增加可打印 ASCII 行整数列边界的佐证。命中相互冲突、无有效列数或重复位置只能靠猜测制表符及宽字符宽度时，仍保留 LF。缓存只在本次复制内复用相邻片段。未改变服务、授权、普通终端或用户步骤。

- **原版。** `helper-captures.cjs:116–164`、`helper-renderer.mjs:29–54`、`helper-adapters.mjs:15–38` 对照 `/tmp/flyhelper-orig628/helper-renderer.log`。三档两平台共 6 次首四格选文在完成后仍为 `Pass` 或 `[sud`，新增一次完成后复制。12 条整行和混合结果逐字正确。三档 Linux 的 `pair.` 与 `pa` 各按 Ctrl+C、Ctrl+Shift+C，复制计数依次为 6、7、8、9。常规 97、61、125 列的短 `pa` 都未跨行。第 45 行是独立的决定性样本，1200 宽完成取图后把 XTerm 调到 96 列，从结果零起算第 95 格选两格并按 Ctrl+Shift+C，`isWrapped=true`，读回 `pa`，复制增至 10，PTY 写计数保持 1。仍为真实控件、合成按键和内存回执。
- **失败与回归。** `/tmp/flyhelper-copy614.log` 的 `helper-messages.mjs:59` 得到 `"p\na"`，预期 `"pa"`。`desk614.log:40–42` 中五字符通过，两字符多出 LF，客机退出码 1。`node619-helper-messages.mjs.log` 的 35 项通过，覆盖 96、97 列对照、同文硬换行、空格冲突、制表符、宽字符与重复千行。`desk616.log:19–43` 中 D:709–765 依次精确检查整句、`pair.`、`pa` 和服务消息加硬 LF 加整句。两字符从 (978,323) 拖到 (185,342)，Ctrl+Shift+C 后给 xclip 输出追加句点，要求 `pa.`。第 24 行出现对应标记，客机返回 0，服务 0 → 522 → 753，两次映射和退出回收通过。宿主只打印末 30 行，首次复制未中断 sudo 的结论依 D:972–975 必查条件及最终成功。15 图与 `/tmp/flyhelper-shots616` 同名文件逐字节相同。[整句](../evidence/linux/helper/terminal-wrapped.png)可见 rep 与 air. 分行，[混合](../evidence/linux/helper/terminal-mixed.png)另含服务行。两字符没有单独截图。

**627 补足 AppKit 私有粘贴板往返。** `tests/ui/verify-helper-appkit-copy.py`（`31f243e571b33da6`）在临时目录复制应用与本地 NSH 0.8.1，Cargo 离线。复核缓存源码的 13 处 `generalPasteboard`，脚本全部替换为同一 UUID 命名板，数量变化或残留调用即拒绝。宿主启动须写入并核对同名标记。每次检查前独立进程先重置、读回 `test-only`，再执行动作并精确比较命名板的 UTF-8 文本，最后释放该板。此替换仅用于取证。

`/tmp/flyhelper-appkit-copy627.log` 有两窗 16 次步骤通过，去除两次关闭后，按固定样本独立计算的 14 次读回全符。800×640 中文深色，两布局均先向左拖 60 pt，加载中和完成后不重选各按一次 Ctrl+C，分别两次得到 `"Passw"` 和 `" passwor"`。完成后再测跨软折行与含提示尾部和硬 LF 的混合选择。macOS 63 列按 Ctrl+C、Ctrl+Shift+C、Cmd+C，每组为 39、76 字符。Linux 布局 61 列按前两键，每组为 69、115 字符，保留提示末空格。Cmd+C 有固定原版 `src/main/menus/darwin.json:20` 依据，628 未实际触发原版系统菜单。627 证明选文可继续复制，未证明原高亮持续可见。`HelperCapture.tsx:33–48` 用定时结果且写入函数为空，不能证明真实 sudo 未中断。两窗都在 AppKit，未读写通用粘贴板做对照，未覆盖正式包、物理按键、各类失败与重叠窗口。

**保留反例。** 取本段 C 函数体及两固定成功样本，在内存枚举从 60 列到消息长度减一的单处折行。左段去行尾空格、右段取非空前缀，两端均有正文的 63,475 种片段都还原正确。若右段只选到下一行首个空格，C:44 直接保留 LF。例如 macOS 63 列 `policy health.` 中零起算第 62 格 y 至 63 格空格，`"y\n "` 仍为 `"y\n "`。按 XTerm `SelectionService.ts:238–244`、`BufferLine.ts:524–528`，软折行应得到 `"y "`。627 的拖选跨过这个空格继续至句尾，未测恰停此处。此项仅有函数与源码依据，尚待原版和原生实窗确认。

## 631–633 空格终点补审　2026-12-28 12:12 UTC

**上节空格反例已在 AppKit 复验闭合。** 原版 `helper-captures.cjs:165–175`、`helper-renderer.mjs:34–46` 在 800×640 macOS 分支确认 63 列，用 XTerm 从结果零起算第 32 格选 32 格，再合成 Ctrl+C。`helper-adapters.mjs:16–25` 容许该切片并计次。`/tmp/flyhelper-orig631/helper-renderer.log:65` 与 `result.slice(32,64)` 逐字一致，即 `"rify the new version and policy "`。选区止于下一行首格，末尾一个 ASCII 空格，无 LF。脚本同时要求复制计数递增、最后副本相同和 PTY 写数仍为 1。原版仍用内存回执。

**修复前后。** `/tmp/flyhelper-copy631.log:49–64` 的最短反例得到 `"y\n "`，35 项中失败 1 项。`/tmp/flyhelper-appkit-space.bPa61P/log631:31` 的私有板实测在同一 32 字符片段末空格前多出 LF。当前 C（`9e498db1351f205b`）第 30–53 行只在两段非空、有一侧纯空白、可打印 ASCII 输出行能在实际列边界对上两段且找不到相同硬换行时去掉 LF，仅保留原选空格。空段、错列、可能的硬换行仍保留 LF。I 和 D 与上节相同。`helper-messages.mjs:66–77` 覆盖该片段、最短例、Linux 62 列、反向空白片段及分隔歧义，`/tmp/flyhelper-node632-helper-messages.mjs.log` 为 35 项通过。

按上节范围用两版函数体在内存复算，macOS 4,173 种与 Linux 59,746 种跨行片段中，旧版分别错 63、381 种，新版均与原字符串切片相同。另查无列数、空段、硬换行前有空格、制表符和宽字符无法佐证时保留 LF。该枚举只覆盖两份固定成功消息及指定折行模型。

`verify-helper-appkit-copy.py:104–115,141–166`（`d9e822510d8a3f0e`）新增从首行中点横向 −257、纵向 +19 pt 拖选并按 Ctrl+C。`/tmp/flyhelper-appkit-copy633.log:15` 回读与原版完全一致。逐条核对两窗共 17 次步骤，扣除两次关闭，macOS 布局 9 次、Linux 布局 6 次均符合预期，含原 14 项。沿用上节离线测试宿主、命名板重置及模拟 PTY 边界。该终点只实测普通 Ctrl+C。

`/tmp/flyhelper-desk632.log` 的 GTK 设置回归返回 0，`pair.`、`pa`、整句与混合选择通过，服务 0 → 525 → 758，两次映射和退出回收通过。`/tmp/flyhelper-shots632` 的 15 图与 Linux 归档逐字节一致，按 610 算法摘要为 `f1dbc46068941a7e6a2dedad5667efb8ac70c4ca5113d58f54454718f333c079`。核图仍为 96 列，未在 GTK 实窗拖到 62 列的空格终点。本轮未追加通用粘贴板、发行包或高亮色一致性证据。
