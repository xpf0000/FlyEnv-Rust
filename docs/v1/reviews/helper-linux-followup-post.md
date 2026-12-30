# Linux 帮助程序补审 · 授权、系统 Hosts 和受管服务

**结论为 OPEN。** 审查人 `/root/consumers_post`，2026-12-28 06:29–06:41 UTC，固定检查 314 桌面与 294 业务脚本两批证据。上轮未验证的只读挂载、断联取消与恢复、正常退出清理、只允许 root 读取的手工编辑、杀进程后的兄弟存活及监听端口重绑都有实证。**HLP03 的 300 秒前台等待与底层任务生命周期仍有可观察差异。** 页面真实超时不等于原版迟到处理已复刻。此报告不变更库存状态，不把工作区或未验平台登记为 VERIFIED。

## 起点、范围与可重复性

- 按 AGENTS 及 `flyenv-migration` 复查 [主前审](helper-pre.md)、[消费者前审](helper-consumers-pre.md)、[提示前审](helper-message-pre.md)、[手工 Hosts 前审](helper-manual-hosts-pre.md) 和 [224、261 后审](helper-desktop-post.md)。交叉核 [手工编辑后审](helper-manual-hosts-post.md) 与 [消息后审](helper-message-post.md)。本篇只追加独立结论，旧未闭合项未自动继承为通过。
- 两仓核 `git status --short --branch`、`git rev-parse HEAD`、起点差异和新增未跟踪文件。旧版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，master 干净。新版 `main@a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，对照 `/tmp/flyhelper.start` 区分存量。起点已有监督进程、请求取消、终端、站点编辑二次确认与数据保护。Linux 固定命令图形安装、应用级 Helper 控制器和离线桌面探针不在起点。原版以下路径相对 `../FlyEnv/src`，新版 `A`、`P`、`H` 分别指 `crates/application/src`、`crates/platform/src`、`crates/modules/hosts/src`。
- 只读核源码、两份现成验收结果的测试摘要、归档图与尺寸。未执行安装、系统业务、构建、网络或界面，未读取原始串口、应用和代理私有日志。复现环境与命令见 [Linux 验收记录](../evidence/linux/helper.md)。桌面与服务组均使用独立离线 Debian 13 arm64 临时来宾。当前仓库的脚本与未提交修改可能继续变化，以下为取证时的 SHA-256 前 16 位，供区分不同批次。

|对象|前缀|本篇使用方法|
|---|---|---|
|`/tmp/flyhelper-desk314.log`|`f1b20f703a101cdd`|九组 GTK 结果，结束于 06:24 UTC|
|`tests/parity/verify-helper-linux-desktop.py`|`d3c48e0b608fb550`|06:29 保存的只读审查快照，692 行，正常退出点侧栏|
|`/tmp/flyhelper-suite294.log`|`9eabb2edaca3d253`|05:41 UTC 完成的无桌面应用、模块和服务组|
|`tests/parity/verify-helper-linux.py`|`c192c34226322f63`|检查隔离输入、来宾命令、过滤与退出判断|
|`crates/application/tests/helper.rs`|`173d53c51f35faa1`|含双子进程和唯一监听描述符转移|
|`crates/application/tests/helper/linux_web.rs`|`f5b53bb0cfcb9520`|该工作区文件修改时间 05:49 UTC，晚于 294，逐项断言按现行源码解释，日志只能证明当时编进测试程序的内容|
|`src/components/FlyEnvHelper/Controller.ts`、`P/helper/linux.rs`|`26167732595314ff`、`c34ce5c0900cff5f`|核计时与实际返回的代码基准|

没有构建 ID 将每份源码、应用、Helper 和每帧图锁为同一产物。`A/helper/data.rs` 当前为失败时仅记录类别、Linux 尽力创建 profile，`P/process.rs` 当前按运行句柄分支处理。后续诊断和 match 调整未由 314 或 294 单独验证。审查中出现的托盘用例改动、抽屉内 timeout 和新授权逻辑不归入此次执行。

## HLP03 · 首要差异与修正依据

### 300 秒在原版结束的是哪一层

1. 旧 `render/store/helper.ts:32–97` 复用本地安装 Promise，确认后立即显示可关闭、无自动到期的安装中提示。`69db0aa6` 的引入 diff 在计时回调里 `IPC.off(sent.key)` 并结算这一次请求，现行基线的 300000 ms 仍如此。超时返回 false，撤掉进度，`showInstallFailDialog` 只提示结果未知。`msg` 就是本地化 timeout，后面按原诊断逻辑再次拼接同一段。`policy-expired.png` 两段相同警告符合这一分支。
2. 旧 `main/core/IPCHandler.ts:833–870` 调 `AppHelper.initHelper`，不依赖原渲染监听是否还在。`main/core/AppHelper.ts:389–443,482–542` 的 main 所有权直到实际安装、健康确认和后处理完成才释放。再次显式发起图形安装可共享同一在途结果，终端与图形安装互斥。**业务失败再次提示另有门槛。** `fork/Helper.ts::notifyNeedInstall` 经 `main/Application.ts:839–846`，或由 main 直接调用 `AppHelper.needInstall`。`main/core/AppHelper.ts:379–383` 要求 state 为 normal。真实安装未结束时，即使前台已返回 idle，普通业务失败也不会再发安装询问。`shared/Sudo.ts:280–324` 的 Linux `execFileAsync` 设置缓冲、环境、编码和 cwd，没有 300 秒 timeout，也没有订阅前台取消。用户或桌面代理自己仍可结束认证。
3. 旧 `main/Application.ts:684–703,787–820` 的 `APP-FlyEnv-Helper-Notice` 是独立通道。`render/main.ts:28–33` 标记初始化，`render/util/GlobalIPCOn.ts:88–125` 接收通知。退出原 IPC 等待不会注销此广播。`1a276797` 的取消过滤、`96a8f0bf` 所有权和 Unix 编辑修复与当前基线一致。`scripts/windows-helper-confirmation-test.ts` 是共享类准备与安装的参考断言，不能当作 Linux 迟到系统试验。

|超时以后发生的事|原版仍有的后果|不能附带的动作|
|---|---|---|
|用户晚同意，安装和验活成功|`afterHelperReady` 尽力恢复目录，发送 `checkSuccess`。全局监听显示成功，Linux 不套用 Windows 的安装偏好过滤。|失效的请求不再运行 `handleInstallResult`，单凭广播不触发 `syncHostsAfterInstall`，也不重播失败业务。|
|有后来经确认的图形等待者|main 复用在途任务，新监听仍可获真实结果。有效请求按结果决定安装后同步。|不创建第二个授权进程。成功广播与本地结果不能各显示一遍成功。|
|pkexec 在执行标志前返回 126|映射 `elevation_cancelled`，全局先过滤，未超时的本地结果同样静默。|不能转手工、再弹询问或补写。|
|127、标志后 126、健康失败等明确失败|`installFaild` 广播在已初始化、无手工窗口显示或加载、无本地响应等待或手工窗口打开中时先报安装失败，再按原因分流。一般 Linux 失败转手工。|有效等待者仍在时由它处理，不叠加广播失败。不把未知结果当明确失败。|

另有独立启动路径。`main/Application.ts` 可在数据目录就绪后发 `APP-Data-Directory-Ready`，`render/App.vue:129–142,242–247` 仅在还未初始化时跑首次同步。已启动页面的迟到成功不等于重新初始化。

### 实际实现、反例和已有保护

**反例一。** 314 的 `policy-timeout` 从启动询问进 MATE，未发送任何按键。脚本 385–401、467–475 行要求从点击起约 298–312 秒 pkexec 结束，代理框也须消失。`desk314:325–344` 记录 301 秒，见 [等待认证](../evidence/linux/helper/policy-timeout.png) 和 [超时警告](../evidence/linux/helper/policy-expired.png)。无手工降级、安装产物与新目标映射。这个断言能验证当次的退出和清理，却把授权窗口必须同步消失作为成功条件，不能说明原版前台超时后也必然失去同意机会。

**反例二。** 当时 `Controller.ts:83–121` 只有 `Promise.race` 和本地 `pending`，没有独立的真实终态通知。即使底层授权赶在截止前完成，随后 30 秒内的健康重试仍可使真实请求晚于前台计时。此时用户只看到超时，成功通知缺失。旧 `tests/architecture/helper-messages.mjs:290–319` 让模拟任务在计时后成功，仅断言一次 install、零补写、idle 和两段 timeout 文案，未核全局成功通知。它不能证明用户可见结果对齐。`P/helper/linux.rs:117–135` 同时给 `isolated_output` 传入 300 秒，`P/command.rs:247–284` 到期尝试向私有进程组发 SIGKILL 并回收。两个时钟起点也不同。若子命令已取得另一身份，不可从本轮未输入口令的结果推断超时后所有系统动作已回滚。

**可否分离。** 核 `a8715b64` 的 `git grep`、`P/command.rs` 历史以及当前 AGENTS、模块 Skill、`docs/architecture/ADDING-A-MODULE.md`。起点生产树没有 Linux pkexec 或 kdesudo 调用，未找到规定授权程序必须在 300 秒结束的项目条款。公共执行器已有私有进程组、限量输出、环境隔离、取消、父进程消失时由 EOF 触发清理、先观察退出再回收等保护，期限由调用者给出。旧版没有这个外部时限，公共工具的可选数值不能单独决定业务上限。

**ADAPT，尚未据此验收。** 可以只让固定 Linux 安装命令在其所属应用仍存活时等真实结果，其他普通命令继续使用已有期限。保留 `ext/flyenv-native/src/lib.rs::request` 的后台执行、`A/lib.rs::request` 与 `A/admission.rs` 的请求计数、取消作用域和退出屏障，继续检查 `check_active`，不要另起不受控的后台子进程。`P/helper/maintenance.rs::Lease` 覆盖安装、验活与目录回调，前台计时不释放该租约。图形任务和一轮前台等待分别持有身份。超时只结束该等待并撤销进度，同一图形请求可再加入。迟到结果依上表派发一次，显式退出后不重开 UI。保持签名、固定程序参数、环境白名单、输出上限和控制管道，不修改其他提权路径或放开公共执行器。

**补验动作。** 控制时钟分别验 299999 ms、到期、迟到成功、晚取消、明确失败、第二位等待者、关闭进度和退出。对成功消息、失败消息、手工终端次数、补写、进程身份及租约释放分别计数。真实隔离来宾在无输入跨过 300 秒时先确认应用警告与原授权仍可区分，分别晚同意及晚取消，再验证服务、两文件、进程消失、退出与迟到回执。若代理自行结束，应记录实际结束原因。另让第二个普通业务在超时后、原安装真实结束前收到明确不可用，要求该业务失败但没有第二个询问。核对显式 repair 可加入与普通业务 need 不再询问的区别。另在已打开的 Hosts 抽屉中核对告警层级。以上是可复现的后审建议，不计作 314 已执行。

**时点补记。** 审查中看到 06:38 UTC 的 `Controller.ts` 前缀 `e89ff34954fd8cd6` 新增 Unix 真实授权 Promise 和 waiting 分支。相应 `helper-messages.mjs` 已新增迟到成功消息、第二个显式等待者、迟到取消和失败断言。该快照的 `need` 仍只查 phase 和缺二进制原因。可在前台超时后、原授权未结束时再触发一个业务请求或手工 Hosts 读取，核对原版 main 状态门槛。后续修正和运行结果另验，不并入 314。桌面脚本前缀 `e8706b3871188f35` 亦已增加托盘退出标志，314 仍按先前侧栏退出解释。

## HLP01–03 · 314 的九轮窗口与系统结果

**正式路径。** 原 `render/components/Setup/Common/Linux.vue`、`Setup/FlyEnvHelper/index.vue`、`FlyEnvHelper/{index.vue,setup.ts}` 对应 `src/modules/Setup/Index.tsx`、`src/components/FlyEnvHelper/{Index.tsx,Controller.ts}`。Linux Fix 即使健康也进入维护终端。启动 `src/app/Composition.ts::desktopStartup` 的站点请求或交互业务明确失败，通过 `src/bridge/index.ts::nativeFailure` → `App.tsx:16` → `helper.need`，确认后才发 `settings.helperRepair`。消息显示失败不能改写业务终态。`A/helper.rs` 解析固定载荷，图形及终端共用安装互斥。终端仅用 `settings/flyenv-helper` 所有者、预设 sudo 命令、窗口尺寸与恢复标志。`P/helper/linux.rs` 选择固定 kdesudo 或关闭内部代理的 pkexec，找相邻二进制，执行安装脚本。`P/helper/maintenance.rs` 验证 Linux v52，仅连接不可达允许退避重查。健康后执行目录准备。安装成功后 `onHelperInstalled` 调 `hosts.ext.syncAfterHelper`，不再次提交原失败命令。

**环境。** `verify-helper-linux-desktop.py:64–143,557–569` 将应用、前端 bundle 和资产、`test-helper` 放到 `/opt/FlyEnv` 及其正式子目录。每组新 initrd，来宾标记、主机名、PPID 和普通用户 UID 均有检查。`run_guest` 只列随机与串口设备，不挂宿主盘或网络。图形组在临时根恢复软件包所需的权限与用户，使用 logind、PAM、系统与用户 D-Bus 和真实认证代理。Xvfb 1200×800、英文、亮色，应用 UID 1000，GTK X11。选中超时组时来宾单元上限 390 秒、外层 vfkit 420 秒，其余分别为 220 与 240 秒。此测试没有安装完整发行包。

**核验标准。** `desk314` 中九组各有 `GUEST_DONE status=0` 与 `Verified … in a fresh guest`。外层耗用完整处理后的来宾输出，核对帧名和顺序、active、有无安装的抽查次数、前后 PID、映射目标及各组特定标志。摘要每组仅打印来宾末 30 行。被截掉的早期行不登记具体 PID。图证见 [Linux 归档](../evidence/linux/helper/)。

|场景、帧数与日志行|用户动作|实证及限制|
|---|---|---|
|settings，12，1–43|拒绝启动询问，设置页滚到底部，悬停范围，点 Fix。口令期 Esc 与确认均无效。Ctrl+C 后关闭并重试，成功后再次维护。|`interrupted` 显示退出码 1。释放 sudo 后无安装。`0 → 496 → 629`。第二次等待口令时旧 PID 未变，右上关闭后服务仍在。`maintenance` 尚有上次成功通知，不等于第二次已成功。|
|approval，4，44–86|启动确认，两个图形程序都不存在。|进入手工终端，口令不回显，`0 → 424`，修复成功，返回原页。未测已装 pkexec 但代理缺失。|
|policy-allow，16，87–129|MATE 实际批准，显示图形成功，进入手工 Hosts，编辑、三种取消、确认保存后正常退出。|有对应映射、手工保存、退出清理及进程检查。首个服务 PID 在末 30 行之外。正常退出路径仅此组。|
|policy-lost，8，130–172|批准安装并打开站点页。外部按约定停止服务，再点手工 Hosts，取消弹窗。外部恢复后等候，再点刷新。|初装 `0 → 537`，服务停至 PID 0，取消时仍停。恢复后新 PID 且 socket 重现。等待画面无正文，刷新才有。|
|policy-write-error，3，173–215|确认期间将登记内容换成损坏 JSON。|`0 → 488`。安装成功与解析失败并列，系统文件摘要不变，损坏登记未修复，预览没有重建。|
|policy-readonly，3，216–258|将本来宾的 `/etc/hosts` 只读绑定，验证连 root 追加打开也失败。有效登记下批准安装。|`0 → 491`。签名发布的 rename 真实返回 device or resource busy，成功通知和错误同时可见。系统摘要未变，新域名不在系统文件，预览有主名及别名。未覆盖手工保存失败或 ACL 拒绝。|
|policy-cancel，3，259–301|MATE 的真实授权框按 Esc。|独立探针 126。正式动作静默回原页，无新目标、预览、安装或手工终端。|
|policy-timeout，3，302–344|MATE 真实授权框保持不输入。|301 秒后应用警告，未见安装或手工降级。前台结果有证据，底层生命周期问题见上。|
|policy-denied，4，345–387|lxpolkit 的真实授权框按 Esc，随后批准手工 sudo。|独立探针 127。正式窗口转手工并恢复，`0 → 534`。未测输错口令。|

**取证不等于逐条日志复述。** 126 和 127 来自同代理另跑 `pkexec --disable-internal-agent /usr/bin/true` 并 wait。应用真实动作只查代理窗口与进程变化、后续界面和系统结果，没有直接记录该次应用启动的 pkexec 原始返回码。`suite294` 的 `only_polkit_before_the_marker_can_report_a_dismissed_dialog` 另核标志与退出码组合，没有实际提升程序执行后返回 126。KDESudo、不同桌面策略、Wayland、真实多用户与其他发行版仍待验。

**系统副作用。** 八次成功安装或维护分布在七个来宾。每次要求 root MainPID 非零且变化、active、enabled、socket、policy 和普通用户可读 client key。六次成功补写都在询问出现之后先移走旧的 `app.hosts.txt`，准备此前系统中不存在的 `retry.invalid`、`maintenance.invalid`、`approval.invalid` 或各自来宾的 `policy.invalid`。`has_mappings` 对系统和预览分别数 IPv4 主名及 `alt.` 别名各一条。另两次分别在解析和发布失败，预览结果相反。检查未保证所有非受管字节一致、旧维护域名彻底清除、每次只调用一次底层方法，或验证每个域名的 IPv6。取消的 `absent` 核指定进程、socket、policy、binary，不证明从未有临时写入。

**回收与截图边界。** `finish_app` 只在 policy-allow 通过主窗退出并 wait 到成功，其他八组发 TERM 并等到退出码 143 或 0。九组均轮询确认无同名 sudo、pkexec 和命令行匹配的认证辅助进程。服务已启用的组还要求退出前后 MainPID 相同。代理和 Xvfb 按本轮启动的 PID 结束，测试没有证明全系统零残留。只读检查 56 个 PNG 的尺寸、块类型和哈希，37 种不同图像逐一目视。各图仅 IHDR、IDAT、IEND，未见明文口令或密钥。MATE 与 lxpolkit 画面可见测试账户、路径或命令摘要。一次性输入经管道，前台图形取空框并复核焦点与所属进程，PTY 先查应用焦点及 sudo 关闭回显。来宾输入文件对本机其他进程可读，PTY 检查取全来宾首个合格终端，截图通过全屏缓冲生成，过滤不能代替遮盖像素。仅限该隔离测试。

## HLP04、HLP06 与 MH05–09 · 系统 Hosts

**旧动作与现行对应。** 旧 `render/components/Host/{Hosts.vue,UnixHosts.ts}` 的手工入口固定文件，严格读取。首次失败不建编辑器，不能把错误文字或空内容写回。保存来自按钮或编辑器快捷键，保留原摘要，保存中防重复，成功后再读取。`fork/module/Host/UnixHosts.ts` 串行编辑，退出先等已接收的操作，`main/core/ServerManager.ts::cleanHosts` 再清块。Linux 不走 macOS DNS 刷新。自动补写经 `render/util/Host.ts::handleWriteHosts` 取现行偏好，与手工全文件操作分开。

- `src/modules/Hosts/Module.tsx` 给手工抽屉传 `systemHostsPreview({manual:true})`，`H/module.rs:430–462` 另留普通预览。`H/writer/unix.rs::preview` 经 `writer/transport.rs::editor_peer` 和 `H/split_dns/linux.rs` 认证，登记根相符才用 `host.readHosts`。`H/system_hosts.rs::signed_snapshot` 校验固定路径、常规单链接、长度、摘要及前后元数据。签名请求失败不能用普通可读内容伪装成功。不同登记根仅保留原有普通预览和写入约束。
- `SystemHosts.tsx` 展示读取失败消息并禁用保存。有效输入经 prepare、确认、commit 或 cancel。`H/writer/unix.rs` 将编辑内容、摘要、设备和 inode、会话与 90 秒有效期装入一次性计划，提交前取走并复核。普通读取权限不足时，仅受控的全文件替换用固定签名快照继续。`helper-go/{linux.go,unix_site_hosts.go,unix_hosts.go}` 核登记根、设备、inode、有效期、操作、原文与结果摘要，再发布。写入成功消息和后续回读失败分别处理，不用回读错误覆盖已完成的写入，未确认的新稿不能当作外部文件的新基线。
- `H/module.rs:488–506` 的安装后动作只收空载荷，在修改锁内重取设置与登记。`H/split_dns/linux.rs::sync_linux` 先解析再生成预览，写开关开启时按实际数据根和已认证的服务身份读旧摘要，仅处理受管块。系统写入失败不回滚已成功的本地预览。`helperUnavailable` 在此动作转为 `siteNetwork`，不递归发起安装。`manual_commit` 保留仍匹配的自动清理凭据，`shutdown` 先退网络再收手工写入。与旧版退出直接清完整受管块有保护差异，当前只清可确认归属的块。

**MH 的复验。** `policy-allow` 在侧栏站点页用顶部 Open hosts file 进入抽屉，首行增加 `# manual guest`。依次点击保存后 Esc、Ctrl+S 后 Tab 再 Enter、Ctrl+S 后向左再 Enter，三个取消动作后系统文件摘要均未变，画面保留同一草稿。第四次 Ctrl+S 直接 Enter。`manual-applied` 看到成功，新首行正确，去掉该行后的全文摘要与原文件相同，应用预览摘要及服务 PID 未变。关闭抽屉后经侧栏退出。`manual-quit` 显示确认，实际进程正常结束，首行和独立 helper-test 记录仍在，主名与别名不在。没有核对退出后全文件逐字节等同于预设目标，见脚本 276–303、321–366 行。

`policy-lost` 在手工读取之前停止系统服务，区别于已经发送写请求但回执丢失。取 [中断询问](../evidence/linux/helper/outage-prompt.png)、[取消](../evidence/linux/helper/outage-cancel.png)、[外部恢复后等待](../evidence/linux/helper/outage-wait.png)、[显式刷新](../evidence/linux/helper/outage-refresh.png)。只有点击刷新后系统正文才出现，含主名和别名的 IPv4 与 IPv6，系统摘要未变。脚本查窗口局部色块、错误可见性、正文深色像素、服务及摘要。能排除出现新的可见确认、成功自动填入正文或系统内容变化，不能排除所有瞬间重探及不可见请求。未在这里验证用户重新点击安装按钮后的一切后果。

`suite294:139,254–257,322–324` 补充后台边界。`linux_private_manual_hosts` 前由来宾将系统文件权限设为 0600，UID 1000 实际普通读取被拒，普通预览仍报 permission。手工签名读取、替换、拒绝重用票据、读回新摘要、相同内容返回 changed=false、旧摘要失败、还原后摘要相同，普通读取仍拒绝，未创建空站点登记。外层检查仍为 0600 后恢复 0644。`linux_before_install_preserves_ordinary_and_failed_start` 的当前实现覆盖文件普通可读但手工仍需 Helper、拒绝额外路径。`linux_guest_hosts_startup_and_switches` 覆盖读状态不发布、显式同步、IPv6、localhost 过滤、过期偏好、关闭与重启持久化、关闭时补写不改系统、重开和退出复原。分组的通过记录不代表全部条件都在真实 GUI 触发过。

**UI 对照和存量。** 旧 Hosts.vue 有 75% 右抽屉、标题、Monaco 与打开和保存两钮。起点 `git show a8715b64:src/modules/Hosts/SystemHosts.tsx` 已有刷新、当前文件、站点条目、预览、同步与清除、放弃稿件与二次确认等功能。新版保留数据保护，Linux 用同级 `HostsConfirmationDialog` 解决确认框被 Sheet 遮挡。`manual-confirm`、`manual-tab`、`manual-left`、`manual-keyboard` 均能看到前景标题、固定路径、Cancel 与 Confirm。加载中按钮受限，确认后才写，取消不写。方向键帧采于移动焦点前，焦点转移由 Enter 后的结果佐证。`check_hosts_frame` 的亮色局部阈值仅适用于此分辨率和测试文本。

抽查 [macOS 同态夹具](../evidence/macos/helper/manual-hosts/) 1200 档原版与原生的 ready、read。抽屉左边界均约 300，标题、编辑器文本和底部按钮位置对应，读取失败提示覆盖同一顶部区域。额外页签、路径、刷新和同步控件依旧可见，原版缩略地图、当前行描边、行号位置及窗口外框存在差异。Linux 现场是 `/etc/hosts`，该夹具是 `/private/etc/hosts`，无 56 组同机旧 Vue 画面对照。设置完整前序项、终端字体和窗口遮罩等差异沿用上审。

## HLP06 · 294 的真实服务、端口查询和终止

**来源。** 旧 `fork/module/{Nginx,Numa,Apache,Caddy,Frankenphp,Tomcat}/index.ts` 仅为明确参与的服务设置 Linux 低端口标志，`fork/util/ServiceStart.ts:582–628` 先查内核阈值，缺失用 1024。普通启动失败仅参考本次新输出中的 bind 或 listen 权限错误。`../FlyEnv/scripts/service-start-diagnostics-test.ts` 保留历史日志不能触发本次授权的反例。新版 `crates/modules/{nginx,numa,apache,caddy,tomcat}/src/service.rs` 正式入口落到 `P/helper/low_port.rs::start`，Caddy provider 明确选择 Caddy 或 FrankenPHP。签名路由核对 Helper 身份，`helper-go/linux_service.go` 验引擎和参数。`P/process.rs` 区分本地与 Helper 持有的服务监督句柄，不能从任意 PID 取得受管归属。

**实证分层。** `verify-helper-linux.py:64–149,314–336` 在独立来宾按条件运行真实程序、平台夹具和应用入口。先测缺安装，再以 root 准备专用 Helper，业务主体 UID 1000。应用主组 9 项，另有单列安装前、受保护手工文件和启动开关。脚本核非零通过数、指定标志、无失败和来宾返回 0。存在过滤和随后用 `--ignored` 单独运行的用例，不能外推到完整套件。

|检查|证据与边界|
|---|---|
|未安装与错误来源|`suite294:139` 的安装前用例通过。当前 `linux_web.rs:64–135` 分低端口失败和普通端口启动，校验失败不留 starting、未生成 policy。实际断言与源码批次差异见页首。`suite294:223–235` 的旧日志、本次权限失败、关闭输出后继续排空等反例另有通过记录。|
|平台签名启动|`suite294:261–268` 跑真 Nginx 81 及四个 `/fixture/*` 前台程序 82，包含声明高端口但实际 bind 低端口失败、带本次权限错误再授权、拒绝向本进程发送受管信号及进程退场。夹具不能替代以下真实引擎。|
|Nginx、Numa|`suite294:347–355`。Nginx 的 81 和 18088 返回预期 HTTP 内容，CapEff 0400 转 0。Numa 的 53 与 10553 查 UDP 绑定、15380 管理 API 和相同权限切换。UID 1000。停后检查 TCP 不通或 UDP 记录消失。未发送实际 DNS 查询，未显式重新 bind 这些服务端口。|
|Apache、Caddy、FrankenPHP、Tomcat|`suite294:368–381` 四项正式配置与服务入口，83、84、85、86，均 UID 1000、CapEff 0400、HTTP 200。测试按引擎核站点正文、停止及连接失败。未逐项验证切换普通端口。|
|Pure-FTPd|旧 `fork/module/PureFtpd/index.ts` 走 ftp.start、stop、refreshUsers。新 `crates/modules/pure-ftpd/src/{lib.rs,service.rs}`、`helper-go/linux_ftp.go` 绑定受管用户。`suite294:357–366` 见 systemd 用户专属单元启停、真实新增登录 230、改密旧 530 新 230、删除后 530。未知启动不重放与停止失败保留 owner 另有单元反例，未在实际服务中强制造成丢回执。|
|证书消费者|`suite294:367,391–422` 普通自动信任测试与 Tomcat 保存、同组补签、启动补签各自成功。外层在每个 Tomcat 入口前比较公有根、移走来宾锚、重建系统库并要求旧根验证失败，再查 HTTPS SNI。不能据此验收其他平台。|

**端口工具的上轮缺口已由业务入口复验。** 原 `render/components/Tools/PortKill/Index.vue` 与 `Tools/ProcessControl/Controller.ts` 冻结选择、确认再终止、成功后重查。新 `src/modules/Tools/PortKill/{Index.tsx,Controller.ts}` 保留树选择及半选逻辑。`crates/modules/tools/src/port/unix.rs` 的 Linux 查询走签名只读 `tools.getPortPids`，八个服务端口都要求进程树中存在预期 PID。`port.rs::targets` 核确认、快照及 PID 成员。sudo 是单独 PTY，参数固定为 `/usr/bin/sudo /bin/kill -9 --` 加已选数字 PID，未在 Helper 接口开放任意发信号命令。

1. `crates/application/tests/helper.rs:177–263` 与 `suite294:341–345`。父进程持有动态端口 42809，另起两个 sleep 子进程。同次查询包含父及两子，符合 UI 只选一子时父半选的结构。未确认请求报 argument，确认后同一 resumeOnly 取回同会话。检查无口令回显、退出 0、关闭后不能再恢复。目标死于信号 9，重新签名查询父和兄弟仍在、目标消失，兄弟 try_wait 未退出且同地址重绑失败。
2. 唯一监听描述符转移给新子进程，查询需看到新持有者且无测试父进程。再次走同样受控终止，确认信号 9、签名查询空数组、兄弟仍在。此时同一地址重新绑定成功。最后才由测试程序结束兄弟并 wait。这纠正 246 只杀非监听子进程的证据缺口。
3. 这是直接调用 `tools.ext.portSudo` 的业务组。没有实际点工具窗口或验证刷新后的列表渲染。来宾 sudoers 的 kill 条目只许可单个数字 PID。没有多进程同时终止、确认期间进程退出或 PID 重用的实证。`targets` 保证来自当前快照，未在真正执行前再核进程创建时间。旧版亦依赖冻结的数字 PID，记录风险，不把新增授权步骤写成产品要求。

## 仍需单独验收

- HLP03 以本篇的前台超时与真实完成分离为首要反例。新的代码与探针应保留 314 的旧结果并标清修复后批次。GTK 抽屉超时可见性、脏稿托盘退出与应用退出中断授权未计入此次结果。
- HLP04、MH 与服务按现有证据保留边界。受保护文件在真实手工提交时的系统拒写、发布过程中断联、事务结果未知、长时间编辑与迟到响应仍缺同时覆盖 UI 和系统结果的反例。升级安装、实际目录恢复和其他桌面代理未验。
- `P/process.rs` 变更后再看监督进程回收、信号、停止和异常退出，`A/helper/data.rs` 变更后再看安装已完成时坏目录是否仅影响准备、诊断是否受限。站点二维码的 Windows 原机联测与上轮其他平台问题继续保留，不用本次 Linux 证据替代。
