# 帮助程序通知、失败诊断与恢复独立补前审

## 范围与冻结依据

2026-12-28，北京时间。Reviewer 为独立前审 `/root/pre`。本次只核 `setting.FlyEnvHelper` 的 HLP02 与 `surface.helper` 的 HLP03、HLP04，覆盖公共通知和 Windows 选择控制器与这些行为的交点。首次核对先按固定原版入口、历史提交、现存和已删脚本提取断言，已先向实现方报告，再读 Rust 基线与并行开发中的工作区。此次是对通知改动的补前审，整包已经在开发中。本文不判定后审或平台验收结果。

- 原版 `../FlyEnv`，`master`，`c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，状态干净。以下 `src/` 和 `scripts/` 未标新版处均指该版本。
- Rust `main`，`a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。原任务起点 `/tmp/flyhelper.start` 共 111 行状态，含 `src/core/Notification.ts`、`src/modules/Hosts/Module.tsx` 等存量修改。起点清单记录路径，不能据此还原每个文件的起始字节。首次比对时工作区已有大量平行变更，本次观察不重置起点，也不把 HEAD 到现在的全部差异算作帮助程序改动。
- 验收主动作是普通用户在正式窗口执行依赖帮助程序的操作，未就绪时拒绝或确认安装，再查操作结果、提示及 Hosts 文件。关键反例是业务已经部分完成、连接报错、安装随后成功，只允许补写规定的 Hosts 内容一次，外层完成说明仍在，其他业务无重放。第二入口是设置维护，须区分预检、手工终端和图形修复。

## HLP03 业务失败、首次确认与公共消息

### 可触发提示的状态

1. `src/fork/Helper.ts:123–132,146–191,223–251,272–354,459–536` 区分派发前和可能已发送。Unix 派发前清掉旧状态，明确的 `helper_binary_missing`、`helper_key_missing`、`helper_key_invalid`、`helper_unreachable`、`helper_pipe_unreachable`、`helper_signature_invalid`、`helper_version_mismatch`、`helper_health_invalid` 才进入该通知分支。`HelperInstallRequiredError` 延用原 code，`message` 和 `toString()` 都是 `menu.needInstallHelper`，原因单独留给 cause 与调试。调用者若增加已完成说明仍要保留。不能从字符串命中倒推业务状态或授权。
2. 通知可以直接 `appHelper.needInstall()` 或经 `App-Need-Init-FlyEnv-Helper` 转发。`src/main/Application.ts:833–846` 的旧转发允许缺 reason，`src/shared/WindowsHelperState.ts:209–211` 只在明确收到 `helper_binary_missing` 时抑制首次确认。不能把所有无 reason 事件当成二进制缺失。`src/render/util/GlobalIPCOn.ts:80–86` 的数据目录事件另走连字符 `helper-binary-missing`，提示 `base.helperBinaryMissing` 或 `base.dataDirectoryRecoveryFailed`，不因该消息另开安装框。
3. Windows 生产权限 provider 有自己的 `helper/ready` 路由。`src/main/Application.ts:706` 起、`src/main/core/AppHelper.ts:393–409,460–480` 与 `src/shared/WindowsHelperState.ts:71–85` 表明交互准备复用正在执行的安装或同一准备任务，可对连接不可达尝试恢复已有任务并等健康至 10 秒。失败仍拒绝当前业务，明确不可用才附带通知，除上述八种还包括 key 不可访问、ACL 错误、任务异常、启动失败与启动超时。后台或关闭中只检查。Windows 有 provider 时 worker 的 `routeUnavailableHelper` 直接失效并透传错误，不套旧自动 UAC 分支，也不把所有 Windows 错误整句本地化。`appHelperErrorFromIPC` 读取 `errorCode/msg`，与安装回包的 `reason` 不同。
4. 已经发送、响应丢失、权限取消、签名验证失败的来源及业务部分成功需要沿原分支判断。仅凭普通错误文字不能自动发起提权、切换 UAC、重发 RPC 或重做先前业务。复用新版现有状态未知、身份变化、连接保护，需保留导致限制的真实原因。

### 显示层替换

`src/render/util/Element.ts:5–35`、`src/shared/WindowsHelperState.ts:145–155`。对公共 `MessageError` 与 `MessageWarning` 的最终文案全局替换，安装信息框的诊断也使用同一函数。成功提示、内部错误、日志及已保存的业务结果不做该项替换。原版正则由两段 raw 字符串拼接，标志 `giu`。

~~~text
(?:(?:AppHelper)?Error:\s*)*connect\s+(?:ENOENT|ECONNREFUSED)\s+(?:\\\\\.\\pipe\\FlyEnv\.Helper\.[a-f0-9]{32}|/run/flyenv-helper/helper\.sock|/private/var/run/flyenv-helper/helper\.sock)(?=$|[\s'"),;])
~~~

替换值通过函数返回 `menu.needInstallHelper`，中文“FlyEnv需要安装帮助程序”，英文“FlyEnv needs to install a helper program”。保留外层说明、后缀标点及其他诊断。实际消费者可从 `src/render/components/Host/Hosts.vue:143`、`Host/HostsSettingsController.ts:45–71`、`ServiceManager/EXT/store.ts:283` 或 `Setup/WindowsElevationMethod/Controller.ts:143–145` 验证。例如 Hosts 已生效、保存偏好失败发 warning，保留已生效状态，不能用安装提示覆盖整段说明或重新写 Hosts。

- 正例 `已保存。刷新失败 (Error: AppHelperError: connect ECONNREFUSED /run/flyenv-helper/helper.sock)` 显示 `已保存。刷新失败 (FlyEnv需要安装帮助程序)`。再用大小写混合、私有 macOS 路径、Windows 管道名后 32 位十六进制、多处命中及换行验证。
- 反例包括 `EACCES`、其他服务 socket、路径多一层、管道尾部位数错误、末尾紧接点、冒号或横线。原文不动。命中前可以重复 `Error:` 或 `AppHelperError:`，命中后只允许结尾、空白、单引号、双引号、右圆括号、逗号或分号。普通公共错误与警告没有 1024 的安装详情截断上限。

`src/render/style/index.scss:367–389` 的 `app-el-message` 内容宽度随文本，外框上限 70vw 和 70vh，正文上限 `70vh - 30px`，自动滚动、可选择、预换行、长词换行、行高 18px，图标与关闭按钮居中。公共成功、错误用 `wapper` 包裹，警告直接传文案，均显示关闭按钮，层级 99999。NSH 用安全文本还原可见内容，不用 HTML 解析外部诊断。设置预检的简短 `ElMessage` 与这些公共提示分开核对。

### 确认、进度及通知归属

`src/render/main.ts:31,71`、`src/render/util/GlobalIPCOn.ts:88–125`、`src/render/store/helper.ts:13–98,124–195`、`src/main/Application.ts:784–820`、`src/main/core/AppHelper.ts:276–295,379–443,482–542`。

| 入口或载荷 | 用户看到的结果与后续动作 |
| --- | --- |
| `code=1`，无 status 或 `needInstall` | 终端未打开且未加载、无安装结果等待或手动窗口打开中、没有既有确认框，且 reason 允许时只弹一次。警告框标题 `host.warning`，正文 `base.needInstallHelperTips`，保留两个语言版本中的换行及原有用词，按钮 `base.confirm` 和 `base.cancel`。拒绝或关闭只清除显示状态。 |
| 用户确认或设置修复 | `repair()` 共享同一 promise。立即给可关闭、持续时间 0 的 info `menu.helperInstalling`，覆盖排队与预检，随后 `APP-FlyEnv-Helper-Install`。关闭提示不取消安装，提示创建或关闭抛错不能改变操作终态。 |
| `code=2` | 安装中的 `installing` 对已有本地进度提示去重，其他警告走 `MessageWarning(msg)`。`installed` 虽映射 `menu.waitHelper`，当前生产安装只给内部 state 赋值，未广播该状态，无依据新增“正在启动”气泡。 |
| `code=1, status=installFaild` | 保留原拼写。仅全局已初始化、无手工终端显示或加载且没有本地结果等待或手动窗口打开中时，先 `MessageError(msg)` 再按 reason 和 `stderr 或 msg` 分流。当前确认发起的请求由自身终态处理，不能同时显示广播失败和结果失败。 |
| `code=0` 状态通知 | `MessageSuccess(msg)`，来源为 `checkSuccess` 对应 `menu.helperInstallSuccessTips`，不会由广播补写 Hosts。Unix 图形安装确认后即使预检已健康也能发成功。Windows 仅真实安装过且健康才由主进程广播成功。 |
| Windows 过滤 | 管理员、未选 Helper、选择版本无效、授权控制器忙时忽略该类广播。两种授权取消码在所有平台先过滤。设置选 Helper 成功后才修复，成功由控制器单独显示 `setup.windowsPrivilege.helperReady`。首次选择已有挂起业务持有准备流程，不再跟一次 repair。见 `src/render/components/Setup/WindowsElevationMethod/Controller.ts:115–161`。 |

`src/main/core/IPCHandler.ts:833–870` 对 Windows 管理员安装直接回成功，未确认 Helper 拒绝 `windows_authorization_required`。排队后重新检查选择并在 finally 释放权限租约。与 `:933–954` 不碰密钥和任务的健康轮询 `code=0,data=false` 分开验证。明确安装入口才可从检查或恢复失败继续安装。先 `needInstall` 再 `installing`，执行固定平台命令，等待健康，执行就绪回调，通知 `checkSuccess`，最后回复请求。主进程图形并发复用，终端和图形互斥，恢复 normal 不依赖窗口能够收到事件。

### 同一故障在各层的载荷

- `src/shared/WindowsHelperState.ts:185–207` 的 `buildHelperCheckResponse` 对成功回 `code=0,data=true`。类型化错误回 `code=1,data=false,reason=error.code,msg=error.message.slice(0,4096)`，`stderr` 先 trim 非空才取前 4096。普通异常用 `helper_execution_failed` 和 Error.message 或 String(error) 的前 4096。接收端是 JS 字符串切片，按 UTF-16 单元计。失败广播则用通用 `menu.helperInstallFailTips` 作 msg，reason 为错误码，随附的诊断来自 `error.stderr ?? error.message`，不能混同请求结果。
- `src/main/core/AppHelper.ts:94–142` 保留已有类型化错误、Sudo 取消与 WindowsSudoError。macOS applet 的 `Command failed: <command>\n` 前缀被剥离后提取 stderr。普通异常只把字符串视作 stderr，取 `stderr ?? message` 的首个 `FLYENV_HELPER_INSTALL_ERROR:([a-z_]+):(.*)`，匹配不区分大小写，码仍须在七种白名单内。二进制缺失、签名、版本、ACL、任务无效、任务启动失败及执行失败可识别。msg 取该行说明 trim，stderr 用原 stderr 或从标记开始的诊断。未知标记保留普通执行失败。此处空串不等于缺失。
- `src/shared/Sudo.ts:155–174,280–324` 区分 macOS 授权状态缺失、Linux pkexec 未出现启动标记即退出 126 的取消，以及有标记后程序真实退出 126 的失败。取消不弹第二次安装。`src/main/core/AppHelper.ts:51–92` 仅对 `helper_unreachable` 与 `helper_pipe_unreachable` 继续健康检查，从 250ms 倍增到每次最多 2 秒，总时限 30 秒。超时为 `helper_start_timeout`，保留 `Timed out waiting for FlyEnv helper health: ` 与最后消息、stderr。其他错误立即终止。
- `src/main/core/WindowsHelperInstaller.ts:15–16,101–229` 等首份经身份、nonce 与字段校验的可信结果，限制 128 KiB。真实非零退出先拼 stdout、换行和 stderr 再 trim。读取单行标记，二进制缺失、ACL、任务无效、任务启动失败与执行失败可识别，其余归执行失败。msg 用标记说明或 `Helper installer exited with code N`。有标记的 stderr 是标记整行加换行再加完整诊断，可能重复。原生启动取消 1223、结果管道被阻止、明确启动失败和无可信结果分别分流。后者为 `elevation_status_timeout`，安装可能仍在执行，保留结果通道等迟到结果或最长 10 分钟，无授权删除文件或自动发起第二次请求。
- `src/main/core/AppHelper.ts:519–540` 和 `src/shared/WindowsHelperIdentity.ts:315–353` 仅在 Windows 安装脚本已选中、错误并非 UAC 取消时尽力追加同一用户的诊断。顺序为原 message、任务及启动日志摘要、原 stderr，略空以换行连接。任务报告 `Task state=…, LastTaskResult=…`、缺失或不可访问，查询抛错时原因最多 512。`startup.log` 仅读末尾最多 3072 字节并标路径。诊断本身失败不得覆盖原错误或影响对成功的判断。保留本仓库对身份、链接、敏感信息及输出规模的保护。
- 图形请求忽略 `code=200`，终态清定时器、移除回调，finally 关闭自己的提示并释放任务。IPC 启动或订阅异常转 `elevation_launch_failed`，诊断取 `error?.message`。300000ms 本地超时移除监听，回 `elevation_status_timeout` 且 msg 为 `setup.flyenvHelperInstallTimeout`。不把 UI 等待超时当作进程已经退出。
- 图形结果非零先取 `res.stderr || res.msg` 再处理。`elevation_cancelled` 和 `elevation_uac_cancelled` 不显示失败。任意 Windows、任意平台 `elevation_status_timeout`、macOS 的 `helper_signature_invalid`、`helper_version_mismatch` 和 `helper_acl_invalid` 均用 info 框，标题 `host.warning`，单个 `base.confirm`。正文优先超时 `setup.flyenvHelperInstallTimeout`，再 Windows `setup.flyenvHelperInstallFailTips`，再 `menu.helperInstallFailTips`。诊断先 trim，替换已知连接错误，再 `slice(0,1024)`，若仍非空在正文后加两换行和诊断。原版本地计时器会产生正文及同文诊断两份，外部超时可携独立详情。不随意去重。真实 IPC 对纯空白 stderr 预先剔除，直接注入 renderer 的空白 stderr 因取值顺序会压过 msg。
- 其余 Unix 图形失败只打开一次手工终端，含普通启动失败与 `helper_start_timeout`。加载手工窗口失败显示 `menu.helperInstallFailTips` 加 `: ` 和异常字符串。不能因 Windows 文案建议重试就自动触发重试，也不能因为取消弹出终端。

## HLP02 设置与手工终端

`src/render/components/Setup/FlyEnvHelper/setup.ts:7–35`、`src/render/components/FlyEnvHelper/index.vue:1–62` 及同目录 `setup.ts:17–106`、`src/render/style/index.scss:753–765`、`src/main/core/IPCHandler.ts:909–954`、`src/main/core/NodePTY.ts:195–260`、`src/main/core/AppHelper.ts:411–450`。

1. 设置行防重复进入。Linux 即使健康也直接开终端，允许显式维护。macOS 先普通检查，成功用简短 `setup.flyenvHelperFixSuccess`，明确缺二进制用简短 `menu.helperInstallFailTips`，其他失败开终端，含图形安装失败会进信息框的签名错误。普通检查无补写。
2. 标题 `menu.helperInstallTitle`，只在 Linux 显示 `setup.linuxHelperScope` 与底部间距，接终端，底部主按钮 `base.confirm`。共享安装样式覆写 600px 声明为宽高 75%、最小宽 600px，正文内距 5px 10px。遮罩不关闭，忙时禁 Esc、隐藏 X，主按钮 loading 且禁用。关闭只结束显示。挂载后绑定或重挂同一终端，正在运行时卸载不另起一份。
3. `APP:FlyEnv-Helper-Terminal-Install` 绑定指定 PTY。`code=200` 仅更新 command。Linux 固定命令加 sudo，macOS 走原固定命令，保存退出码、等待后以原码退出。主进程持有实际退出及后续健康验证。不可用终端为 `Terminal process is unavailable`，非零为 `Terminal exited with code N`。退出零仍须健康与就绪回调成功，不另发图形修复或重复轮询。
4. 终态移除 IPC 并置 end。非零用 `new Error(res.msg ?? res.reason ?? 'Helper installation failed')`，无视 stderr。公共错误为 `menu.helperInstallFailTips` 加 `: ` 和异常的字符串形式。例如 `帮助程序安装失败。: Error: Terminal exited with code 7`。空 msg 的 `new Error('')` 字符串只有 `Error`，缺 msg 才回退到 reason。异步加载或挂载本身若抛字符串，保留其原始字符串形态。拼接后仍走公共连接替换。失败 stop 并销毁 PTY，成功先派发补写再 `MessageSuccess(setup.flyenvHelperFixSuccess)`，保留输出到关闭。失败的清理不得制造成功。

## HLP04 就绪与补写

`src/main/Application.ts:689–703`、`src/main/core/AppHelper.ts:445–458,515–516`、`src/render/store/helper.ts:100–132`、`src/render/util/Host.ts:32–46`。

- 就绪前置回调在 Unix 尝试恢复数据目录并通知可用，回调异常单独记录。Windows 在现有授权租约中直接返回，避免嵌套等待。保留新版数据目录可用、同根、受控 Hosts 写入及自动 SSL 保护。
- 图形请求成功一次，含已健康及旧任务恢复成功，或手工终端成功一次，才触发当前配置的 `app-fork:host/writeHosts`，参数为 `setup.hosts.write` 与 `setup.hosts.ipv6 ?? true`。关闭开关仍要交给原业务判断清理，不擅自把 false 当作跳过请求。兼容 `verifyHelperReady()` 是独立检查后补写入口，其失败回退 `Helper is unavailable`，正常终端已验证，不再额外执行。
- 补写异步独立。非零取 `new Error(res.msg ?? 'Failed to write hosts')`，经 `MessageError` 显示 `base.hostsSaveFailed` 加 `: ` 与异常字符串。例如 `系统Hosts保存失败, 请查看文件是否存在, 文件权限是否正确: Error: Access denied`。已知连接片段继续按公共函数本地化，前缀仍在。不得改写已成功的健康状态、自动重装、重复原业务、绕过已有授权或把失败伪装成整个安装失败。

## 反向核对与处置

原版词条以 `src/lang/{zh,en}/base.json`、`host.json`、`menu.json`、`setup.json` 为准。`helperInstalling`、`helperInstallSuccessTips`、`flyenvHelperFixSuccess`、`windowsPrivilege.helperReady` 分属不同时间和入口，不能共用同一成功文案。确认标题为“提醒”或“Warning”，确认按钮为“确定”或“OK”。

| 行为 | Rust 入口及选择 | 补前审发现与待复验点 |
| --- | --- | --- |
| HLP03 | ADAPT，`App.tsx`、`src/bridge/index.ts`、`src/core/Notification.ts`、`src/components/UI/MessageLayer.tsx` | HEAD 公共消息以 ` · ` 连接并取 Error.message，`crates/platform/src/helper.rs` 含通用英文 helperUnavailable。首次观察到公共错误与警告缺已知端点替换、诊断局部替换、业务提示与本地化分离。已反馈。后续并行工作区可见公共格式函数与超时文案修改，仍须核整句外层说明、成功不变、不同调用方是否进同一入口，及显示参数、选择滚动与可关闭性。 |
| HLP02、HLP03 | ADAPT，`src/components/FlyEnvHelper/Controller.ts`、`crates/platform/src/helper/maintenance.rs`、`crates/platform/src/elevation.rs`、`crates/platform/src/helper/linux.rs` | Rust 可把 native 错误整合为单条详情，但须在丢掉字段前区分终端 msg 与图形 stderr 优先级。并行观察中字符串拼接对空消息多出冒号的风险已反馈。独占、已发生副作用后的不确定状态和同一终端安全重接须保留。`helperBusy`、`helperChanged` 属于本仓库约束，需单列冲突及反例，不推广到所有普通失败。 |
| HLP03 | ADAPT，`crates/platform/src/windows_helper.rs` 和 `crates/platform/src/windows_helper/{broker,health}.ps1` | 并行快照中 broker 发现标记仅保留短说明，缺标记仅取 stderr，health 在其后追加摘要，有丢失 stdout、标记行和原诊断顺序的风险。已反馈。应核未知标记、无可信结果、任务缺失及日志不可读，禁止用日志替代可信安装结果。 |
| HLP04 | REUSE 既有受控写入，ADAPT `src/app/Composition.ts`、`src/modules/Hosts/Module.tsx` 与 Helper 控制器 | 原有 `messageError(error,key)` 会丢 `Error:` 并改变分隔符。并行工作区已见改用独立失败拼接，待结合正式受控同步失败验证。核不可用数据目录没有外写、同根以外不放权、不能因补写再走首次安装或绕过 SSL 确认。 |

这里列的是源码观察及需逐项复验的处置，未据并行文件状态判定问题已关闭。没有授权新增安装入口、自动重试、原业务恢复队列、第二次系统授权、后台探测或新的持久化标识。

## 历史依据及复验计划

`git log -- <路径>`、`git log --all -S <符号> -- <路径>` 及 `git show` 核对到 `c3e32496` 避免重复提示，`1a276797` 就绪回调与安装后补写，`96a8f0bf` 主进程持有终端安装，`02efa6f5` 安装失败标记，`69db0aa6` 有界任务及日志诊断，`f84aed13` Windows 成功广播限定真实安装，`6fe1e4df` 立即显示安装进度、去重与已知端点替换。历史脚本与 HEAD 不一致时以固定提交的正式调用为准。

- 现存 `scripts/windows-helper-confirmation-test.ts:73–153` 断言健康与恢复不安装，准备失败或通知异常不提权，并发共享，用户确认后才安装。`scripts/macos-helper-installer-test.ts:133–173` 核安装材料与私有暂存清理，未覆盖公共文案。
- 删除提交 `885e2c2b` 的父提交 `043533fa41973ca81e9bb3863a99314fb637bbe3` 仍含 `scripts/helper-install-failure-test.ts:10–30,82–99`、`helper-install-hosts-retry-test.ts:19–54`、`helper-terminal-install-test.ts:29–83`、`linux-helper-install-flow-test.ts:338–393,419–508`、`windows-helper-renderer-controller-test.ts:80–136`。复用真实 stderr、失败分流、不设待重试标志、互斥至健康、退出 126、挂载失败、重复请求单次补写、取消、IPC 抛错、超时解绑及再次修复的断言。旧用例的超时包含匹配不能证明文案次数和顺序。
- 计划在正式中英文窗口同尺寸、同主题、同数据比对首次拒绝与确认、关闭进度后继续、重复点击和跨页重挂、手动终端忙碌与成功保留、失败后关闭、Windows 信息框和长诊断滚动。核鼠标、Esc、焦点、终端输入与关窗清理。对比安装次数、健康次数、提示内容及顺序、补写请求和最终 Hosts 字节。持久化范围只承接既有偏好，安装进度、会话和延迟回调无新增跨启动状态。
- 同一失败给不同 msg 与 stderr、空串与缺失、纯空白、UTF-16 边界、真实 exit 非零、健康启动超时、结果超时、晚到成功、未发送与已发送连接失败。至少在 Hosts 与第二个公共警告消费者核成功文本不变、上下文保留、无重复安装及无业务重放。原版检查可用 `git -C ../FlyEnv show c39c72df:src/render/store/helper.ts` 和 `git -C ../FlyEnv show 043533fa:scripts/windows-helper-renderer-controller-test.ts` 复查。

本次只读源码、Git 历史及测试文本，未运行原版脚本、Rust 或 NSH 测试，未启动实际 UI、截屏、授权、安装、写 Hosts 或操作系统服务。macOS、Linux、Windows 的真实通知、进程退出、权限弹窗、可信结果、补写效果和同状态截图均留给执行与独立后审验证。
