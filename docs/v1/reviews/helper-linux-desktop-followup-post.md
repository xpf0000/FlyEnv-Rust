# Linux HLP01–04 桌面增量独立后审

**结论为部分闭合。** 上次未核的 IPv6 主名和别名次数已补到系统文件和本地预览两处，缺一项或重复一项的反例都能检出。实际 GTK 里，输入前选中提示文字再按 Ctrl+C，剪贴板有提示文本，sudo 继续等候。清掉选区再按会结束本次安装，关闭后能重试。**拖选时正文上移、选区超出手势范围的差异仍待核实。** 520 的四次长等待和两种主动退出支持上次授权结论。557 只复测设置。该批结论不覆盖后续修改，不关闭整个工作包。

## 审查范围

- 2026-12-28 10:50–10:55 UTC 核对快照。依据 [前审 HLP01–04](helper-pre.md)、[设置上下文](helper-settings-context-pre.md)、[终端呈现](helper-terminal-presentation-pre.md)、[上次 340 与 387 审查](helper-linux-authorization-post.md) 和 [Linux 证据](../evidence/linux/helper.md)。原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，master 干净。Rust 起点及审查 HEAD 同为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，main 领先 45，工作区含未提交修改。
- 核过两仓状态、`/tmp/flyhelper.start`、前审 dirty 摘要、相对起点的已跟踪差异及未跟踪源码。起点已列 Hosts 的 Module、Page、若干终端文件等，仅路径和摘要不能还原每行旧脏内容。涉及的正式接线在 `App.tsx`、`src/app/Composition.ts`、Setup、Hosts 及 Terminal。未跟踪项包括 `src/modules/Setup/Layout.tsx`、`src/components/FlyEnvHelper/`、`crates/application/src/helper.rs`、平台的 linux、maintenance 和桌面实测脚本。未把同目录其他业务改动算入本次结果。
- 本文把原版路径从 `src/` 起算。新端 C 为 `src/components/FlyEnvHelper/Controller.ts`，I 为同目录 `Index.tsx`，A、P、H 分别表示 `crates/application/src`、`crates/platform/src`、`crates/modules/hosts/src`，D 为 `tests/parity/verify-helper-linux-desktop.py`。读取时的 SHA-256 前缀为 D `d985ff3c2bbf60b1`，C `fcafc53db9b1f2cd`，I `a984910fab68bd22`，`Setup/Index.tsx` 为 `feac81c911809e2d`，`Layout.tsx` 为 `a4daedac1a9ad7fe`，P 的 `command.rs` 为 `6ff8a69a094e0c99`。运行包未与每个源码摘要逐一绑定。
- 审阅既有离线 Debian 13 ARM64 客机记录，只提取 `/tmp/flyhelper-desk{481,520,557}.log` 中以 GUEST_DONE、Verified、VERIFIED、SCREEN 开头的状态行。未读取凭据，未启动应用、授权、编译或虚拟机。独立做了清单和图片字节比对、图像目检及内存输入下的 AWK 反例检查。

## HLP01　设置入口与拆分后的布局

原版 `render/components/Setup/Index.vue` 经 `Common.vue`、`Common/Linux.vue:26–39` 到 `FlyEnvHelper/index.vue`。修复行在滚动区左栏，右栏留空，Linux 有范围说明。`Setup/FlyEnvHelper/setup.ts:9–19` 明确维护直接开终端，健康时也允许维护。旧 `render/components/FlyEnvHelper/setup.ts:17–33` 阻止手工与确认中途重复打开。

新端 `src/modules/Setup/Index.tsx:26–40,115–118` 的正式页面使用 `SettingsLayout` 与 `BaseScroll`。`Layout.tsx` 只负责标签、边距、滚动和插槽，切换或渲染不会发安装请求。I:90–110 两个等宽列、间距 30、标题旁 12px 图标、左栏按钮。C:72–76 在空闲时直接进 Linux 手工流程。对话框和会话由应用控制器持有，设置页不生成第二套安装逻辑。

557 在首次警告取消后经侧栏进入 [设置](../evidence/linux/helper/settings.png)，滚到底部，[悬停说明](../evidence/linux/helper/scope-tip.png)中可读到完整授权范围。左面板约 x59–604、y688–780，Fix 约 x79–131、y718–750，问号在 x226、y652 附近。点击进入 [终端](../evidence/linux/helper/terminal.png)。首次成功手工关窗后，服务仍健康时再次点击，先见 [维护提示](../evidence/linux/helper/maintenance.png)，完成后可从右上角关闭。两次维护前各准备不同新注册项。第 708 行在第二次授权前核对旧 PID 仍在。日志 557:17–43 记录 0 → 516 → 650，分别完成 retry 和 maintenance 的双文件检查。

同为 1200×800、英文浅色 GTK 下的结果，拆分后能到达同一控件。页面周边仍有原 Rust 设置项位置及内容差异，例如修复行之前可见强调色。这里没有对整页、其他宽度和深色主题给出同态结论。

## HLP02　输入前复制、无选区中断与维护回执

**正向和反向来源。** `render/util/XTerm.ts:133–151` 的 Ctrl+KeyC 在 keydown 且有选文时写剪贴板并拦下事件，其他输入经存活的 PTY。该处理可追至 `9ad0758f`。`render/components/FlyEnvHelper/index.vue:1–27` 将 Linux 说明放在终端前，忙时遮罩、Escape 与确认均不能结束安装。`setup.ts:36–105` 等待终态，成功补写并保留输出，失败提示、停止并销毁终端。`main/core/AppHelper.ts:411–449` 互斥并等待真实退出和健康检查。

- I:116–163 在可选择区域接收当前文本，清理或 reset 时清空。C:294–309 只收当前显示对象的输入，先处理 `0x03` 与非空选区，未截获时仅在 terminal 阶段转发。此处以终端数据字节识别，未证明物理按键以外的所有输入源与 XTerm 等价。I:166–194 负责关闭门槛。C:181–293 保留显示替换与会话分离，失败等待关闭回执，未获确认可再关。`tests/architecture/helper-messages.mjs:48–109` 有替身覆盖旧显示对象、重挂和完成后复制，本轮只核源码。
- A 的 `helper.rs:21–83` 只接收尺寸和恢复标志，指定所有者及固定 sudo 命令。P 的 `helper/maintenance.rs` 用同一安装锁覆盖手工和图形操作，成功退出后再验服务，并执行 A 的 `helper/data.rs` 回调。单凭退出码零不能给成功。客机剪贴板查看工具 xclip 仅由 D:844–847 的 settings 测试装入，生产写入使用 NSH 剪贴板。
- D:211–240,657–717 在实际 GTK 内验证焦点、sudo 的 PTY 关闭回显，先按 Esc 再点忙态 OK，复验 [终端仍锁定](../evidence/linux/helper/locked.png)。在输入任何凭据前拖选提示，按 Ctrl+C 后要求客机 CLIPBOARD 包含 sudo、进程号集合未变，焦点和关闭回显状态仍满足。点击空白处再按 Ctrl+C，[中断图](../evidence/linux/helper/interrupted.png) 顶部红色错误含退出码 1，终端已清，关闭按钮恢复。脚本等 sudo 退出并验证无安装二进制、套接字或策略，重开才能安装。未把敏感输入当作复制样本。
- 481、520、557 均在第 17 行见复制标记，第 19 行无安装，第 24–37 行两次成功。三轮 PID 分别为 0 → 520 → 654、0 → 521 → 660、0 → 516 → 650。D:242–266 限定非零新 PID、服务 active 且 enabled、UID 0、套接字、策略和客户端文件。同步结果另见 HLP04。截图和进程采样不证明会话所有输出均无泄露，也没有实测复制完成后文本、拒绝剪贴板写入、窗口重挂或关闭回执丢失。

**LD-01　选区精度与滚动仍 OPEN。** 520 与 557 均可复核。D:679–689 从 x178 横拖至 x238，纵坐标始终为 266。比较 locked 与 [terminal-selection](../evidence/linux/helper/terminal-selection.png)，提示从 y266 附近移到 y202，约 x176–378 整行高亮，Linux 说明滚出视口。中断后说明仍不可见。I:181–189 让说明和终端共享 Scroll，旧 Vue 模板也把说明放在终端上方。现有测试只判断剪贴板包含 sudo，未限制选中文字长度、选区坐标、外层滚动偏移，无法排除多复制。尚未取得原版同尺寸同手势实拍。应在原版与新端用同一段公开提示逐字比对选文、视口及中断后说明，保留同 PID 与不回显检查。该现象已反馈。其他批次修正须单独复测。

## HLP03　原授权、迟到回复与退出

原版 `render/store/helper.ts:32–97,124–156` 的 300 秒只释放前台等待。`main/core/AppHelper.ts:379–443` 在空闲时发询问，真实安装独立存活。`render/util/GlobalIPCOn.ts:88–125` 保留全局成功通知，取消静默，失败按等待者和手工窗口状态分流。已删的 `scripts/linux-helper-install-flow-test.ts` 可从 `043533fa` 追溯，含并发、取消和失败回退断言，`885e2c2b` 后不能按现存测试计算。

新端 C:89–178 将授权结果与等待标记分开，`need` 拦下在途再询问。`src/modules/Hosts/Module.tsx:504–511` 仍只有 macOS 获得系统文件编辑器的安装动作。Linux 通过 Rust 起点已有的 Refresh 再读。上次 LA-01 的额外安装按钮和成功自动重读均未重新出现。P 的 `helper/linux.rs:108–122,182–198` 选图形授权并区分取消，`command.rs::helper_authorization` 允许等待系统结果，保留退出取消。没有把 300 秒改成底层终止条件。

D:409–455,725–730,760–796 在确认前记录 Bash 秒数，到第 302 秒复查原 pkexec PID、可见窗口 ID、代理 PID 及无 sudo，检查超时提示可见与关闭，并复查同一授权。检查点之间没有连续事件追踪。481 与 520 每轮各四个长等待成功标记。以下行号和 PID 属 520。

| 场景与日志 | 输入、真实效果和边界 |
| --- | --- |
| policy-timeout 367–387 | [超时](../evidence/linux/helper/policy-expired.png) 后关闭提示，再到 MATE 按 Escape。原授权结束，系统摘要不变、预览缺失、无安装和终端回退。 |
| policy-late 403–430 | 读取失败取消，Refresh 后确认。超时后同意，服务 PID 854，有成功消息。等待后 [编辑器仍空](../evidence/linux/helper/policy-late-ready.png)，[主动刷新](../evidence/linux/helper/policy-late-refresh.png) 只出现原两行。刷新前后系统摘要不变、无新预览。 |
| policy-pending 444–473 | [仍在授权时再读](../evidence/linux/helper/policy-pending-read.png) 仅见读取错误，同一授权，无新询问或写入。取消后重读，[再确认](../evidence/linux/helper/policy-pending-again.png) 才有新 PID。安装服务 PID 930，补写后 3 秒正文仍空，[刷新](../evidence/linux/helper/policy-pending-refresh.png) 才见受管块四行。D:554–555 再验两个文件。 |
| policy-refused 532–559 | 超时后 LXPolkit 拒绝，先确认尚无补写，[红色失败消息和手工终端](../evidence/linux/helper/policy-refused-fallback.png) 同屏。手工成功后 PID 863，两个文件均同步。 |
| policy-cancel 279–301、policy-denied 487–516、approval 72–86 | 前台仍在时 MATE 取消不安装，LXPolkit 拒绝 [只转手工](../evidence/linux/helper/policy-fallback.png)，后者成功 PID 537。无图形工具时确认也转终端，成功 PID 426。D:181–191 的 126 和 127 来自同代理下单独的 true 探针，应用分支另由窗口和副作用判断。 |
| policy-lost 144–172 | 安装 PID 550。由客机控制进程停止服务，读失败后取消，不自动修复或写入。外部恢复后仍需主动刷新。 |

### 两种主动退出

D:277–306,328–392,456–470 使用应用真正发布的 D-Bus 菜单 Exit，面板侧由脚本发事件。520:101–129 的 policy-allow 在编辑有未保存修改时先 [从托盘请求退出](../evidence/linux/helper/manual-tray.png) 再取消，文件摘要不变。取消多次确认后键盘提交仅添加测试行，余下文件和预览逐字节不变，PID 不变。最后从侧栏确认退出，保留手工首行和原有 helper-test，目标映射已去除。此处未逐字节复核退出后的所有非目标行。520:325–344 的 policy-quit 在授权尚未回答时 [从托盘确认退出](../evidence/linux/helper/policy-quit-confirm.png)，核原授权窗口消失，无安装、无预览，系统摘要不变。

其他 11 例及 557 由脚本结束应用，接受 0 或 143，不能作为用户主动退出证据。每例轮询约 6 秒检查 sudo、pkexec、polkit-agent-helper-1 不再存在。安装成功路径另确认系统服务的当前 PID 在应用结束后仍存活。图形代理由客机脚本管理。未证明所有进程树均被回收，未覆盖批准后安装到一半时退出、强制崩溃、kdesudo 或其他桌面代理。

## HLP04　两份文件各四条与补写失败

`render/store/helper.ts:103–132`、`render/components/FlyEnvHelper/setup.ts:67–82` 在成功后发起独立补写。`render/util/Host.ts:32–45` 读取当时的 write 和 ipv6，后者缺省开启。`fork/Fn.ts:233–236` 去重排序，`fork/module/Host/index.ts:395–438` 跳过回环名，每个有效名称先生成 IPv4，再按开关生成 IPv6，先预览后系统。C:62–66,139–146,236–251 与 `src/app/Composition.ts:148–150` 接至 Hosts 的 `syncAfterHelper`。H 的 `module.rs:503`、`split_dns.rs::hosts_preferences`、`split_dns/linux.rs:112–164`、`store/catalog.rs:120–139` 和 `system_hosts.rs:29–67` 读取注册与选项，两个输出均使用同一逐名称格式。保留目录绑定、受管块回执、防重定向和受保护写入。预览自身写失败记录诊断，系统写失败独立上报。A 的 `helper/data.rs` 在 Linux 仅尽力准备应用根，本批未观察原版所有目录准备的逐项目效果。

**上次次数缺口已补。** D:308–327 在首问后移走启动预览，确认系统没有新目标，再用合成 Tomcat 注册和别名单独触发。D:255–257 要求 `/etc/hosts` 与 `app.hosts.txt` 分别满足主名和 alt 别名各有 1 条 `127.0.0.1` 和 1 条 `::1`，该两名称在第二列共 4 条。520 包括 settings 两次、approval、policy-allow、policy-lost、policy-pending、policy-denied 和 policy-refused 共八次正向双文件验证。policy-allow 的早期 PID 和映射标记不在日志末尾打印范围，依据 D:528–531,857–905 的完整记录检查和场景终态，未推断其具体 PID。557 再覆盖其中设置两次。

| 边界输入 | 旧 429 | 新 430 和复现 562 |
| --- | --- | --- |
| 0，四项完整 | 通过 | 通过 |
| 1–4，依次缺主 IPv4、主 IPv6、别名 IPv4、别名 IPv6 | 漏过 2、4 | 全拒绝 |
| 5–8，按同序各重复一项 | 漏过 6、8 | 全拒绝 |
| 9，全部错地址 | 拒绝 | 拒绝 |

依据 `/tmp/flyhelper-map{429,430,562}.log`，输入次序按补存的 `/tmp/flyhelper-map562.py` 核对。429 和 430 原日志仅含编号和状态。独立从 D 提取当前表达式，经本地 AWK 标准输入送入内存样本，完整及换序加 localhost 均返回 0，逐项缺、逐项重复、空、只有 IPv4、额外错误地址及错误名称均返回 1。若另行把目标附在其他名称的第三列，则仍返回 0。断言适用于本例一行一个名称的 FlyEnv 产物，未覆盖任意多别名手写 hosts 语法，也不计实际写调用次数。来宾使用 BusyBox AWK。

两条失败路径分别由 520:194–215 和 236–258 覆盖。注册损坏时 PID 494，保持损坏内容，无预览，系统摘要不变。只读系统文件时 PID 495，本地预览仍通过四项检查，系统摘要不变，[成功和独立保存错误并列](../evidence/linux/helper/policy-rejected-write.png)。没有第二次提权。迟到成功另外要求无补写。未在这批实窗下切换 IPv6、禁用写入、并发改动或迁移旧配置。

## 归档核对及后续边界

- 481、520 每批 13 个独立场景均有退出 0、授权进程不再存在及 fresh guest 结束标记，557 仅 settings 有同样标记。按 D:813–837 的 FRAMES 核对 [归档](../evidence/linux/helper/)。99 个名字无缺失或额外文件，按内容分 57 组。13 张设置图与 `/tmp/flyhelper-shots557` 逐字节相同，其余 86 张与 `/tmp/flyhelper-shots520` 逐字节相同。相比完整 520，替换后字节变化的为 locked、terminal-selection、interrupted、repaired。557 对应主审记录的 544 布局拆分后包，其余场景没有在此包重跑的证据。
- 将各目录 PNG 按文件名排序，记录含扩展名的名字和字节 SHA-256 小写十六进制，列表经 Python 默认 `json.dumps` 编码后再算 SHA-256。完整 520 为 `b6fdb3cd91d699c061860e71fb17a7f144e4763bf8d474e4d3df4f21432063d1`，557 的 13 张为 `bad342b4db456c4efa101d7ce10c76b05988ef2e11e406269355cc12f75eb1b8`，本次归档为 `1c1cf390f87f9fcb7dc8f1efb28a3bc17a70171755e95d5a168756204382d8f5`。相同帧复用前审目检，另核新画面及关键对照。脚本的像素阈值能检出局部遮挡和空文档，不能替代词句或选区精度检查。
- 建议复核顺序为 LD-01 同手势对照，按 [隔离桌面流程](../evidence/linux/helper.md) 复测 settings，再对实际出包版本核验 13 例。现有证据限 ARM64 GTK、X11、1200×800 和本轮源码，不外推至 Wayland、其他架构、Windows、macOS 或发行包。没有给未提交版本标记 VERIFIED 或 COMPLETE。
