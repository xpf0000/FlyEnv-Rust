# HLP03 Linux 图形授权与退出独立补审

## 结论与审查时点

**部分闭合，保留 OPEN。** 在 340 的 ARM64 Debian GTK 证据里，界面超时后授权仍然存在。迟到成功保留全局消息，不自动补写。迟到取消保持安静。迟到拒绝提示失败并转入手工安装。托盘确认退出能结束尚未输入凭据的授权。**同批发现 Linux 额外安装按钮和一例已过期的编辑器内容。** 主审收到复现后已移除多余入口。该改动和替换的真实业务反例需单独核验。本文未改动业务、测试或存量报告，没有执行构建、代理、虚拟机或系统授权。

- 原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，master 干净。Rust 起点和本轮读到的 HEAD 均为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，main 领先远端 45，当前含大量未提交改动。核对两仓状态、实际 diff、未跟踪文件与 `/tmp/flyhelper.start`。起点脏清单已列 `src/modules/Hosts/Module.tsx`、`Page.tsx` 和终端命令等，只凭路径无法恢复当时每一处未提交文本。下文明确区分起点已提交行为、340 工作区及其后改动。
- 2026-12-28 07:55 UTC 固定 340 对照。脚本 `tests/parity/verify-helper-linux-desktop.py` SHA-256 前缀 `c90aaa998e69bf91`，共用来宾 `verify-helper-linux.py` 为 `0261082045ddc1e4`，`tests/architecture/helper-messages.mjs` 为 `a3ffd825bf568af7`。`Controller.ts` 为 `0c6094adcec4e8e0`，`Composition.ts` 为 `992e2d18bbc17f63`，`SystemHosts.tsx` 为 `ecaa4ebcae4c64c1`。`crates/platform/src/command.rs` 为 `6ff8a69a094e0c99`，`helper/linux.rs` 为 `a5a6a38141b33fa3`，`helper/maintenance.rs` 为 `69ba1a027bf6470a`。这些标识对应读取时的源码，缺少运行包与该快照逐文件绑定的证据。340 是在按钮颜色末次调整前采集的证据。
- 继 [314 补审](helper-linux-followup-post.md) 与 [较早的桌面后审](helper-desktop-post.md)。本次只核授权长等待、消息、相关业务请求、托盘和退出。日志限取 `/tmp/flyhelper-desk340.log` 的 `^(GUEST_DONE|Verified|VERIFIED|SCREEN)` 标记。对照 [Linux 记录](../evidence/linux/helper.md) 初读版本 `1ac4f8ed585f8c53`，后改版本另列。以 `/tmp/flyhelper-shots340` 冻结本批图片。仓库证据目录会被复测更新。
- 下文原版路径省略 `src/`。新端 P 是 `crates/platform/src`，A 是 `crates/application/src`，H 是 `crates/modules/hosts/src`。TS 控制器指 `src/components/FlyEnvHelper/Controller.ts`。行号未另注时以 340 对照为准。

## 核心反例及处置

### LA-01　Linux 新增安装入口让用户看到过期的系统文件

**反向追溯。** 旧 `render/components/Host/Hosts.vue:1–39,72–102,125–159` 进入时读取，按钮为打开和保存，读取失败销毁编辑器。恢复后重新进入可重读。旧 `render/store/helper.ts:134–153` 在收到可询问的原因后确认，再发安装。全库检索 `APP-FlyEnv-Helper-Install`、`.repair()` 和 `.showNeedInstallDialog`，除该确认外，直接调 HelperStore.repair 的设置路径属于 Windows。旧 Linux 设置 `render/components/Setup/FlyEnvHelper/setup.ts:9–19` 使用手工终端。旧 main 合并并行图形请求不能为 Linux 增加另一处安装操作提供产品依据。

起点 `git show a8715b64:src/modules/Hosts/SystemHosts.tsx` 第 157–161 行有 `hosts-install` 模板。起点同目录 `Module.tsx:446` 仅在 macOS 传入 enable。340 里 `Composition.ts:123` 将 Linux 显式意图传给 `helper.need`，`Module.tsx:545` 把它接到系统 Hosts。`SystemHosts.tsx:116–129,228–232` 在确认成功后主动 `load()`。`Controller.ts:159–173` 的 explicit 可以绕过尚未完成的真实授权。该可见入口、等待中再询问及成功后的自动读取均缺少原版 Linux 依据。

**可复现。** 340 脚本 `first_read` 取消启动询问，进入站点，打开系统 Hosts，取消首次读取触发的询问。再点左上方 Install or update Helper 并确认，等到应用显示五分钟超时，关闭提示。`policy-rejoin` 再点该按钮、再次确认，再在仍存活的同一 MATE 窗口批准。`desk340:450,453,456–457` 记录原授权、单一授权、服务启动及映射验证。`verify 0` 要求两个文件各有一条测试主域名和一条别名的 IPv4 记录。脚本第 515–519 行在验证后截图，再等 3 秒复拍。`policy-rejoin-success.png` 和 `policy-rejoin-ready.png` 编辑器只有 localhost 与 helper-test 两行，缺少已写映射。后者 SHA-256 前缀 `9103fcd9ed5c`。第 724–727 行只验存在文字，旧文本也通过。

**时序。** `Controller.ts:132–136` 与旧 store 一致，不等待安装后的独立补写。图形安装已向调用者返回成功。额外的 enable 接着调用 load。H 的 `module.rs:445–463,503–519` 仅补写持有 mutation，手工 preview 不等它完成。先读旧快照、后写映射便会出现上述画面。随后用旧摘要保存可能触发 `writer/unix.rs` 的冲突保护。没有证据指向实际丢写或文件被覆盖。另一个未执行的静态边界是新确认还没回答时旧任务报告失败，340 的 `failure(..., true)` 因 phase 为 asking 提前返回。旧 `GlobalIPCOn.ts:103–111` 不用 HelperStore.show 过滤失败消息，仅 `FlyEnvHelper/setup.ts:18` 阻止同时再开终端。此边界亦依赖多出的入口。

### LA-02　分开前台等待与真实安装任务

|旧版动作与约束|340 实现及复核|
|---|---|
|`render/store/helper.ts:32–97,124–184` 确认后立即给出常驻进度，同请求合并。中间 code 200 不结算。到 300000 ms 只解除当前 IPC 监听，返回 false、移走进度。超时正文另带同一条诊断，截断诊断至 1024 个 JS 字符单元。|`Controller.ts:98–151` 的 pending 复用当前前台 Promise，Unix 的 authorization 另留真实结果及 waiting。超时只置 waiting 为假、结束本轮前台等待。`failure` 走一次 info，`finally` 清计时器及进度。`src/core/Notification.ts:54–86` 允许用户提前关进度，显示异常不阻断实际操作。图形安装的新桥仅返回终态。|
|`main/core/AppHelper.ts:379–443,482–542` 的 needInstall 只在 normal 广播。重复图形安装共用一个任务。终端与图形互斥。先查健康，必要时安装，再验活和执行目录回调。`main/core/IPCHandler.ts:833–870,909–931` 保留实际结果。|`src/bridge/index.ts:33–55` 在正式请求边界上报交互的 helperUnavailable，`App.tsx:16–18` 交给 need。`Controller.begin` 保留一个真正的 Unix 请求，`repair` 可再次加入。P 的 `maintenance::Lease` 在同一进程防止并行启动，冲突报 helperBusy。直接绕过 JS 向 Rust 发第二个请求不承诺合并。LA-01 已说明显式入口差异。|
|旧 `shared/Sudo.ts:85–100,280–323` 优先 kdesudo，次选禁用内部代理的 pkexec。只认无 SUDOPROMPT 标记的 pkexec 126 为取消。有标记的 126、无标记的成功码、127、缺图形程序均为失败。未给子进程设置 300 秒上限。|P 的 `helper/linux.rs:70–199` 使用固定路径、二进制、当前 UID/GID、规范化根和一组 argv。标记与退出码都要匹配。用 `is_file` 判断，与旧 `stat` 对非普通文件或不可访问路径的分流有差别。实际 MATE 和 LXPolkit 路径见下表。kdesudo 与脚本自身 126 没有本批实机证据。|
|旧 `AppHelper.ts:51–92` 安装后只对管道或连接不可达重试，预算 30 秒，250 ms 起逐倍增长到 2 秒。`main/Application.ts:682–703` 成功后尝试恢复目录，发送 ready。|P 的 `helper/maintenance.rs:45–139` 用 Linux v52 验活，保留同样退避及取消检查。授权与健康预算各自独立。健康实例仍处理目录。A 的 `helper/data.rs:6–18` 在 Linux 仅尽力建 profile，具体模块依现有应用上下文按需建目录。与旧 initServerDir 和首次 Data-Directory-Ready 初始化不能逐目录等同。340 的应用在安装前已启动并执行过首次预览。|
|旧 `main/Application.ts:787–820` 发全局状态，`render/main.ts:28–44` 确保初始化，`render/util/GlobalIPCOn.ts:88–125` 负责通知。成功广播独立于安装回复。失败广播在已初始化、无终端、无本地等待时给错误并交给手工路径。取消安静结束。|`Controller.begin` 始终接收真实结局。等待者仍在时由 install 发一次成功并启动一次补写。超时后无人等待时只给成功通知，晚取消不弹提示，晚拒绝在 idle 下给错误并打开终端。对应 `policy-late`、`policy-timeout` 和 `policy-refused`。仍在等待时的普通失败只进入手工终端，见 `policy-denied`。|
|`render/store/helper.ts:118–132` 和 `render/components/FlyEnvHelper/setup.ts:67–82` 只由真实成功的本地回复或手工安装发起后续 Hosts 操作。`render/util/Host.ts:32–46` 按当前 write 与 ipv6 取值，`fork/module/Host/index.ts:552–605` 取站点。|`Composition.ts:148–150` 转入 `hosts.ext.syncAfterHelper`。H 的 `split_dns/linux.rs:111–164` 从当前注册及偏好生成预览，用受管块及摘要保护发布，拒绝异根、独立修改与非受管写入。授权未绑定时 after_install 可返回 false 不发布，控制器只报告拒绝的 Promise。关闭写入且无本次回执时只维护预览，区别于旧版尝试清块。`module.rs:503–519` 将补写的 helperUnavailable 改为 siteNetwork，避免再申请权限。补写失败不改成安装失败。|
|原 `Setup/FlyEnvHelper/setup.ts` 的 Linux Fix 直接开手工终端，已健康时仍维护。`main/core/IPCHandler.ts:909–931` 等待实际子进程退出，`AppHelper.ts:412–449` 再验活与准备目录。|`Controller.fix/attach/release/close`、`Index.tsx:113–149` 与 A 的 `helper.rs:21–83`。固定 sudo 命令、固定终端所有者、仅接收尺寸及恢复标志。恢复请求不能新建。真实成功后才执行验活与目录操作。加载中不能提前关闭。恢复、掉线和回收失败分支没有全部在 340 触发。|

**历史反例。** 复查 `69db0aa6` 引入前台计时、`1a276797` 取消处理，以及 `96a8f0bf` 互斥与真实退出。`885e2c2b` 删除了一批原测试，检查其父 `043533fa41973ca81e9bb3863a99314fb637bbe3` 的 `scripts/linux-helper-install-flow-test.ts:338–460,475–505`、`helper-install-hosts-retry-test.ts:19–49`、`helper-terminal-install-test.ts:32–85`、`windows-helper-renderer-controller-test.ts:107–119`。其中有双询问计数、图形与终端互斥、标记后 126、无标记取消、失败只开一次手工入口、超时撤监听再发请求和补写约束。共享 controller 可重试的单测不能证明 Linux 存在重试按钮。旧用例本轮只读。

**新反例。** `tests/architecture/helper-messages.mjs:290–447` 初版有进度已关闭、299999 ms、再推进 1 ms、迟到成功且零同步、连续超时、普通业务不重问、显式 repair 合并、新一轮重新安装、晚取消及晚失败。新 P 的 `command.rs`、`helper/linux.rs` 和 `helper/maintenance.rs` 含挂起取消、标记、互斥及退避测试。这里只审断言与触发条件，没有把未亲自核读运行结果的用例记作实测通过。

### LA-03　退出、进程归属与保护差异

**生命周期。** `ext/flyenv-native/src/lib.rs:731–739` 在线程上执行真正的请求，A 的 `lib.rs:179–186,247–251` 把 repair 纳入 `admission.rs:34–72` 计数及同线程取消作用域。`helper.rs:74–83` 拒绝附加命令参数，仅以应用根执行安装。P 的 `helper/maintenance.rs:11–38,108–139` 让同一份租约经过授权、健康检查和目录回调，再随实际返回或错误释放。前台超时不会调用后端取消。

**REUSE 与 ADAPT。** 起点及仓库强制约束没有规定 Linux 授权子进程在 300 秒强杀。314 的后台另设 300 秒截止，曾妨碍真实迟到结果。现 `git diff a8715b64 -- crates/platform/src/command.rs` 将公共实现改为可选截止。原普通命令、隔离命令及目录元数据读取等仍显式携带期限。新增私有 `helper_authorization` 仅供 Linux 图形安装与 macOS 本轮维护使用。已有 macOS 站点显式登记 `elevation.rs::install_helper` 仍指定 120 秒。未将 Linux 证据套给 macOS。

- P 的 `command.rs:44–96,153–159,187–303` 保留隔离环境、私有进程组、控制管道和 EOF 监视、每个输出流的 1 MiB 限额、15 ms 轮询取消、先观察退出再发信号及对子进程的 wait。回收超出 2 秒或发信号失败时另有等待线程且返回错误。旧 `Sudo.ts` 的环境、工作目录、128 MiB maxBuffer 与这里不同，保留起点隔离及限量机制。没有截止的作用域包括真正授权命令退出前的安装脚本，若用户一直不回答或授权程序卡住，租约可持续到应用关闭。不能据此声称启用了新的后台超时。
- 旧 `AppHelper.ts:146–160,323–348` 选择应用目录下的资源。现 P 的 `helper/linux.rs:70–103` 按当前程序相对目录取二进制，拒绝资源末段软链接，有 debug 回退。安装脚本编入程序，`cmp` 核对 P 的 `helper/linux-install.sh` 与固定原版 `static/sh/Linux/flyenv-helper-init.sh` 字节相同。保留现有服务停止、检查退出 PID、装入策略和二进制、写入 systemd unit、重新加载启用和启动顺序。未据此认定整个发行包已验证或安装具有失败回滚能力。
- `src/app/Tray.ts:87` 关闭托盘层、唤回主窗、调用 `requestExit`。`Composition.ts:218–228`、`Lifecycle.ts:3–34` 合并退出、读取 dirty、确认后等待 application.shutdown，第一次 shutdown_unknown 时再观察一次。A 的 `lib.rs:722–769` 和 `admission.rs:74–137` 先禁入及取消，按需打断终端，等待已受理请求，再清模块与终端。同一退出过程由多个调用者观察，等待超时不代表已回收。P 的 `maintenance::active` 在授权结果和健康重试前把退出转换成 cancelled，控制器不因这一结果再启动手工终端。
- 旧 `main/Application.ts:932–940,1175–1180,1224–1248,1318–1332` 的托盘 Exit 隐窗、待在途请求后清理、退出。原应用没有同样的主窗二次确认。`a8715b64` 的 `Tray.ts`、`Composition.ts` 已有确认和脏稿保护，属于保留的差异。GTK 覆盖层适配由 `src/components/UI/confirm.ts` 与 `src/modules/Hosts/HostsConfirmation.tsx` 处理，仅在 Linux 抽屉生命期注册前景展示，处理栈顶回答、卸载拒绝、焦点及键盘。`manual-tray` 和 `policy-late-expired` 验证可见性，单靠接收回车不足以证明前景正确。

## 340 的 13 个来宾和 94 张图片

**证据身份。** 第一轮对照时，`/tmp/flyhelper-shots340` 与 `docs/v1/evidence/linux/helper` 的 94 个 PNG 同名逐字节相同。核对脚本 FRAMES 和实际文件名，无缺项、重名或额外文件。全部 1200×800，按内容合并得 57 组。按文件名排序，对 `(文件名含后缀, 文件字节 SHA-256 十六进制)` 列表取 Python `json.dumps` 默认输出再求 SHA-256，结果 `14a3b229bb6ddf5d9904ec21aa1728df209227094580b19ccf4573143e3e0049`。与 314 内容指纹分组比较，27 组沿用原图样，逐张复看其余 30 组的代表图，并复看超时取消。文件仅见 IHDR、IDAT、IEND 数据块。授权框在输入之前截图，手工 sudo 测试先查焦点和 PTY 非回显，再输入并等进程消失。实际新增图片未见口令。这是测试账号的隔离画面，不能证明任意失败日志都已脱敏。

**环境与判据。** `tests/parity/verify-helper-linux.py:296–313` 每轮构建私有来宾，vfkit 只附随机与串口设备。桌面脚本 `64–192,679–690` 以测试身份 UID 1000、X11 Xvfb、GTK 英文亮色、应用和真实独立认证代理执行。`410–429,441–493` 四轮用 Bash SECONDS 在点击应用确认之前起算，循环到差值达到 302，每秒检查应用存活。来宾上限 410 秒，外层 440 秒，其他轮分别 220 与 240 秒。超时前后特定检查点比对单个 pkexec PID、代理窗口及其 PID，要求无 sudo，检查未建套接字与预览。图形代理窗口被挪到一侧以观察应用提示。未连续跟踪整段时间的每个瞬态进程，不能把 302 当作从 pkexec 创建起精确测得的耗时。

|场景、图数|过滤日志行号|用户操作与实际结果|
|---|---|---|
|settings，12|19–43|取消启动提示，设置页进入终端。Esc 和确认都未提前关闭，中断后无安装。重试与再次维护两次验证，服务 PID 0 → 488 → 623，各自匹配新的 retry、maintenance 映射。maintenance 帧顶部仍有上一轮通知。|
|approval，4|72–86|均无图形程序，应用确认后转 sudo PTY，0 → 424，匹配 approval。|
|policy-allow，18|101–129|MATE 真实确认，手工 Hosts 新增测试首行。D-Bus 选择托盘退出后取消，脏稿保留。保存弹窗分别 Esc、Tab 后回车和方向键后回车取消，Ctrl+S 后回车提交。原有内容、预览和服务 PID 未变。最终侧栏确认退出，清受管映射，留测试首行和旧主机记录。该轮服务 PID 数值未出现在可见尾部摘要。|
|policy-lost，8|144–172|0 → 547 后停系统服务，再打开编辑器。读取错误与确认并存，取消不修复。外部恢复，等待仍空，显式刷新才出现正文，系统摘要不变。|
|policy-write-error，3|194–215|0 → 494。确认时登记换成无效 JSON，补写独立失败，系统不变，没有新预览或第二个授权进程。|
|policy-readonly，3|236–258|0 → 495。只读挂载下实际替换失败，安装成功与保存错误同屏，系统摘要仍旧，有新的本地预览。|
|policy-cancel，3|279–301|MATE 单独探针 126。应用授权按 Esc 后无安装、预览、系统修改或手工入口。|
|policy-quit，3|325–344|授权仍在时通过实际托盘发出 Exit，`policy-quit-confirm` 可见。确认后应用自行退出，原授权消失，未安装或补写。|
|policy-timeout，5|367–387|超时弹窗有重复两段说明。回车移走应用警告，原授权仍在。MATE 后按 Esc，未出现新终端、文件变化或安装。|
|policy-late，12|403–430|抽屉内警告可见。超时后允许，0 → 863，`policy-late-success` 有一次绿色提示。`policy-late-ready` 为空，系统摘要未变，无预览。点击 Refresh 后仅出现原文件。首轮通过 LA-01 所述按钮开始该次授权。|
|policy-rejoin，13|444–473|超时后再确认，单一授权，0 → 873，两份文件有 policy 主名及别名。编辑器仍是旧两行，见 LA-01。|
|policy-denied，4|487–516|LXPolkit 独立探针 127。未超时的拒绝仅转手工终端，无额外全局红色消息，随后 0 → 537，映射有效。|
|policy-refused，6|532–559|LXPolkit 超时后拒绝，出现全局错误及 sudo 终端。手工安装前系统不变且无预览，之后 0 → 862，映射有效。此行段没有直接打印退出码。|

**系统与截图的边界。**

1. `desk340` 中 13 次 GUEST_DONE 均为 0，13 个不同场景均有完成标记和无残留授权进程标记。脚本 `787–848` 对完整来宾输出核顺序、计数、服务转换及映射，再给出 Verified。控制台只打印替换截图载荷后的尾部摘要。若某条独立标记不在允许读取的摘要内，只能从脚本条件与场景通过间接推断。特别是 `policy-allow` 的最初安装和 `policy-refused` 的独立退出码。126 和 127 来自各代理上另行启动、无应用操作的 true 探针。应用流程据窗口和真实效果判断，没有直接抄录该次应用子进程的退出码。
2. `verify` 要求新主进程非零、非原 PID，服务 active、enabled、属主 root，有 socket、policy、可读密钥。`stage_hosts` 在询问后移走旧预览、放入唯一测试站点。`has_mappings` 计数 IPv4 主域名与别名，未断言每条 IPv6 行或发布总次数。`absent` 检查无 sudo、pkexec、套接字、策略和已装二进制，没有枚举所有可能产生的临时文件。读回正文和不重放依据控制器路径、可见状态及前后文件检查，未逐次审计 RPC。
3. `tray_exit` 通过应用 PID 对应的 StatusNotifierItem 读取真实 D-Bus 菜单并向其 Exit 项发送点击事件。未操作物理面板。`finish_app` 仅在 policy-allow 和 policy-quit 点击确认、等待应用自退并核退出结果。其余 11 例用脚本发送终止信号，允许退出状态 143 或 0。成功安装的场景还检查退出前后服务 PID 一致。每轮最多轮询约 6 秒，要求无 sudo、pkexec 和 polkit-agent-helper-1。测试代理另行结束。此结果不涵盖进程树全量审计、授权完成后 root 脚本中途退出、宿主崩溃或服务安装到一半的恢复。
4. 从 Vue 层级、事件与词典核对正式 TSX。`policy-expired` 与 `policy-late-expired` 均可见 Warning、双段说明、单确认。`policy-refused-fallback` 顶部同时有红色通知，`policy-fallback` 没有。抽屉与主窗提示尺寸、字体及行距有差异。移动后的系统代理可挡住主窗边缘，LXPolkit 窗口一部分超出工作区。离线版本页的独立错误与本次安装消息分开。没有同机同状态旧 Electron Linux 全套图证，此处不认定像素级一致。小尺寸、暗色、中英文换行、不同桌面代理和最终色值仍需相应证据。

## 340 之后的定点复查

2026-12-28 08:02 UTC 重新核对工作区。`Controller.ts` 前缀 `7ac3fea186772574`，`Composition.ts` 为 `44268a4e2ad581a0`，桌面脚本 `5bfe95f6caa534c6`，消息测试 `bfee24561e73581b`，Linux 记录 `645e69578aa2f2e9`。**LA-01 生产入口已修，真实回归待验。**

- `Module.tsx:541–546` 仅 macOS 传入 dns.enableWriter。Linux 系统 Hosts 不再提供隐藏在通用组件中的额外安装按钮，也无法经其成功分支自动重读。`Composition.ts:123` 的 Linux 回调仍供 `Module.tsx:234–238` 在保存已提交、证书需要 Helper 时请求一次询问，未借此重做保存。`Controller.need:159–171` 已去掉 explicit。前台不空闲或真实授权尚在时一律不再弹问。LA-01 所述二次询问期间漏报晚失败的路径也随之移除。直接 `repair` 合并保留为共享接口测试。
- Linux 正式重试由起点已有的 Refresh 重新发起读取。`SystemHosts.tsx:90–115,211,226` 先取 writer 状态并请求手工 preview。H 的 `writer/unix.rs:104–127` 把状态失败折成不可用，手工读取经 `writer/transport.rs:69–80`、`split_dns/linux.rs:55–59` 检查业务对端，失败经桥上报。普通请求在授权占用时仍会返回读取错误，保留 `fork/Helper.ts:239–252`、`main/Application.ts:839–846` 和 `AppHelper.needInstall` 的询问门槛。原版重新打开抽屉亦触发读取。Refresh 本身是 Rust 存量差异。
- 当前脚本 `first_read:389–404` 改点 Refresh。`policy-pending:469–503,543–551` 替换 policy-rejoin，要求超时后再读仍失败、询问不重复、无预览及系统摘要变化、同一授权身份，取消后再次显式读取并确认才有新 PID。`756–778` 分别核对成功后未读、显式刷新后正文及映射行区域，增加 Linux 不应显示额外按钮的检查。`policy-late` 亦已更换授权触发入口。340 的成功记录 不能用于这两条新路径。复验可按 [桌面命令](../evidence/linux/helper.md) 在隔离环境选择 `--scenario policy-pending`、`--scenario policy-late`，核对真实错误、取消、重新确认、PID、两文件、映射正文及可见消息，保留首轮失败图的来源。
- 真实 macOS 晚同意或晚失败、Windows 授权、kdesudo、不同 CPU、Wayland、发行包及上述未覆盖退出时序单列待验。本报告没有给 HLP03 或更大工作包标记 VERIFIED 或 COMPLETE。

## 387 补审　Linux 授权期间再读与取消后恢复

**LA-01 的 Linux 实窗反例已闭合。** 2026-12-28 08:34 UTC，基线未变。再核原 `Host/Hosts.vue:21–39,92–102`、`AppHelper.ts:379–383,430–443` 与 `render/store/helper.ts:51–66,124–139`。当前 `src/modules/Hosts/Module.tsx` 前缀 `c678367f5b25bd52`，行号已移至 504–511。仍仅 macOS 获得 enable。`Controller.ts` 和 `SystemHosts.tsx` 沿用上节版本。Linux 通过起点已有的 Refresh 发起新读取，授权未结束时保留业务错误，不再询问。旧版通过重新打开抽屉触发读取。

- 仅核 `/tmp/flyhelper-desk387.log` 指定脱敏标记。13 个独立场景均有完成、退出码 0 及无残留授权进程记录。按脚本 `5bfe95f6caa534c6` 的 FRAMES 对照 `/tmp/flyhelper-shots387` 与[本次归档](../evidence/linux/helper/)，98 个 PNG 同名逐字节相同，1200×800，共 56 组内容。沿用上文清单算法得 `1b6ab74f4879ae24c971534594ba9908c4d57591967879342047cadcdd7fb6e2`。340 的 policy-rejoin 已退出当前归档，失败图仍见前述临时目录。
- `policy-late` 12 张，日志 403–430。取消初次读取提示后[界面无额外安装按钮](../evidence/linux/helper/policy-late-wait.png)。刷新引发失败及一次询问，确认后到第 302 秒复查原授权。关闭超时提示后同意，服务 PID 0 → 857，出现成功提示。三秒后编辑区仍空，[手工刷新](../evidence/linux/helper/policy-late-refresh.png)才见原两行。刷新前后系统摘要未变且无新预览，符合无前台等待者时只给成功消息。
- `policy-pending` 17 张，日志 444–473。第 302 秒后[再读失败](../evidence/linux/helper/policy-pending-read.png)，没有新询问、补写或手动终端。脚本 469–503 复查同一 pkexec PID、代理和窗口，按 Escape 后核原授权消失且未安装。[再次读取并确认](../evidence/linux/helper/policy-pending-again.png)后检查新 PID 不同。服务 PID 0 → 924。补写后[等待三秒仍为空](../evidence/linux/helper/policy-pending-ready.png)，[主动刷新](../evidence/linux/helper/policy-pending-refresh.png)才显示原两行和含主域名、别名的完整受管块。复算第 756–762 行两块深色像素，两个 ready 均为 0、0，late 刷新为 946、0，pending 刷新为 3777、2831，能区分上轮旧正文。画面可见 IPv6。第 310–315 行仅在两文件分别计数 IPv4 主名与别名各一次，未按文件验证 IPv6 次数。
- 日志 101–129、325–344、367–387。policy-allow 托盘退出先取消，保存后从侧栏确认退出，保留手工修改。policy-quit 在授权未回答时从托盘确认退出，未安装或补写。policy-timeout 晚取消也未安装。其余测试结束方式和进程检查范围沿用上节。未重跑系统操作，未将后续脚本修改、其他平台或发行验证纳入本结论。
