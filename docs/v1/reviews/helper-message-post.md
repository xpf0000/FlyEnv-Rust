# 帮助程序错误展示与恢复通知独立后审

## 审查边界

本篇承接[消息补前审](helper-message-pre.md)，限 HLP02、HLP03、HLP04 的错误展示、安装结果、受限操作失败和补写通知。核对了 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，旧库工作树干净。Rust 复核起点为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。`/tmp/flyhelper.start` 有 111 行起点状态，含通知和站点文件的既有修改，没有起点逐文件快照。已比对起点对象、跟踪差异和未跟踪的桥接适配、脚本及测试，不能将起点以来的全部行为归于通知工作包。

先读补前审，再查两端正式业务路径与现存证据。下文原版文件相对于 `../FlyEnv/src`，新版相对于本库。记录中的日志名均省略 `/tmp/flyhelper-` 和 `.log`。本审查只运行了轻量 Node 反例和数据核验，未启动 Rust、NSH、系统安装、提权、计划任务或实际文件写入。其他运行证据均为复核主线留下的记录。

## HLP03　何时询问用户，何时只改文案

### 业务失败与显示隔离

- 原版 `fork/Helper.ts:123–132,272–354` 将明确的派发前不可用与进程已接收后结果未知分开。Unix 的安装请求错误保留原 cause 和错误码，message 与字符串插值使用 `menu.needInstallHelper`。Windows 的正式 provider 先走 `shared/WindowsPrivilegeOperation.ts`，准备失败不自动转到另一种授权方式。原 `main/Application.ts`、`render/util/GlobalIPCOn.ts:80–125` 区分安装请求、取消、安装进度、状态广播和数据目录通知。
- 新版 `App.tsx:14–18` 注册窗口级处理器。`src/bridge/index.ts::request/nativeFailure` 只在交互入口首次转换 `helperUnavailable` 时通知。已有 BackendError 不二次通知。普通失败、`helperUncertain`、RPC 业务拒绝和仅有相似文本均不能因格式化安装服务。`FlyEnvHelper/WindowsController.ts::canRequestInstall` 要求有效 Helper 选择、非提升、控制器不忙且未销毁。`Controller.need` 合并占用中的交互并跳过明确 `helper_binary_missing`。确认框关闭、取消或销毁不调用安装。需要安装的决定并不持有原业务回调。
- Unix 桥对通用不可用、未安装及两条 Pure-FTPd 的完整前置原因建 `HelperInstallRequiredError`。已保存账户但刷新失败的长说明、Windows 带具体任务原因的文本、非归属目录和结果未知的内容按原错误保留。不能把本地化文本当成是否安装的依据。新版 `helperOperationError` 用独立的 certificateNeedsHelper 标记封装局部失败。`Hosts/Module.tsx`、`Tomcat/{Sites.tsx,Deployment.ts}` 先保留已提交的站点或已启动状态，再报告证书问题和发起许可范围内的提示。没有自动重做站点保存、再启服务或重新受信的路径。
- **M2，起初只留桥内原因。** 阶段 250 的 JS 测试断言了 code、message、String 与 cause。其输入是已经生成的桥错误。`crates/platform/src/helper.rs::secret/send/business_peer` 当时在部分 Linux、macOS 调用中把 key、签名、版本、身份或健康等不同原因合并为 `helperUnavailable` 和同一通用说明。`crates/modules/hosts/src/split_dns/linux.rs::authorized/publish` 是实际消费者。`helper/maintenance_tests.rs::rejected_versions_and_invalid_frames_do_not_all_request_repair` 还区分预检和业务的错误码。JS 保存的 cause 不能还原已在 Rust 丢失的细节。原版 Unix 路由的八项集合未包含 ACL，Rust 对健康或策略不符另有拦截，须保留已有保护，不能据桥测试声称两者完全等价。

### M2 补修及边界反例

- 当前 `crates/shared/src/error.rs` 与 `contracts/bridge.json` 增加可选静态分类 `causeCode`。`src/bridge/Wire.ts` 已有对应可选类型。Unix 的明确密钥、连接、身份变化、签名、版本和健康等失败在改写为通用业务码时可带原因。已发请求后结果未知保持独立。探测版本遇根策略拒绝保留 `helper_acl_invalid`，不会询问安装。另一个 health 阶段拒绝仍按 `helper_health_invalid` 分流，与旧 `shared/AppHelperCheck.ts:305–311` 一致。密钥 ACL 不合规仍属于无效密钥。没有开放新的路径与提权。
- 新版桥对允许的 causeCode 或已核准的完整旧句生成安装错误，外码仍为 helperUnavailable 或 siteNetwork，内层 cause 采用原分类和收到的说明。补写只改外码，不请求安装。测试 `cause266-red` 有三项 Rust 原因码失败，`messages266-red` 有一项渲染失败，`cause267` 复核 platform 为 8/8，Pure-FTPd 为 6/6，shared 为 2/2。`messages267` 为 11/11。
- 本审又用实际 `nativeFailure` 注入通用授权句。阶段 267 若存在 `causeCode=helperUnavailable` 或 `missing` 就跳过旧句兜底，中英文均显示原始英文且丢失 cause。对应 `secret` 读取异常和 Linux `key_mode` 查询异常。阶段 270 已改成两条独立匹配条件，`messages269-red` 失败，`messages270` 为 11/11。两种语言 × 两种外码 × 十种原因独立复跑，40 组均本地化并保留约定内码，只有交互业务询问一次。
- 这里核实的是安全的分类与传至桥的说明。不同 socket 失败可折叠为同一不可达分类，业务的通用说明未保存原始每一段 OS 文本。已成功但证书处理失败的收据仍走专有布尔标记及错误字符串，不带这套完整 cause。没有依据将其写成所有错误可逐字还原。

### 公共替换与语言

旧 `render/util/Element.ts:5–35` 与 `shared/WindowsHelperState.ts:145–155` 对最终错误、警告和安装信息框诊断中的特定连接字样做替换。新 `src/core/Notification.ts::formatHelperConnectionError` 同样全局、忽略大小写并支持 Unicode。只替换指定的两个 socket 和 32 位十六进制后缀的 FlyEnv 管道，保留外层已完成说明和标点。消息内容按安全文本显示。普通错误与警告不按诊断的 1024 单元截断，成功通知不做替换。该替换不改 Error 对象。窗口通知历史保存的是展示文本，原始内部原因另看业务错误和后端。历史 `notify/fail` 活动提示和内联字段不自动走此函数，具体调用方必须单独验证。

本审在 `tests/architecture` 借用 `helper-messages.mjs` 的 Node 导入钩子，动态导入旧版实际 `shared/WindowsHelperState.ts` 及新版格式函数。对中英两种语言、三种外层前缀、三种连接码、五种端点和十三种尾部分隔组合，共 1170 次新旧输出逐字相同。包含嵌套 Error、混合大小写、换行、引号、逗号、分号、EACCES、短管道、其他 socket、点、冒号、连字符及子路径。另逐项读取原版中英文 base、host、menu、setup 词典，安装、预检、确认、取消、超时、Hosts 失败、Helper 就绪和 UAC 停用失败等 15 项共 30 个值相同。此处未校验全站词典。

## HLP02、HLP03　结果所有者及异常

|原版决策|新版正式路径与后审结论|
|---|---|
|设置预检|旧 `render/components/Setup/FlyEnvHelper/setup.ts` 对 Linux 直接打开终端，macOS 先查健康。新 `src/components/FlyEnvHelper/Controller.ts::fix` 只在 idle 进入，健康成功或明确缺二进制走不带关闭按钮的短提示，其他错误进终端。新版 `crates/application/src/helper.rs::helper_check` 成功只编码 true。原版 `shared/AppHelperCheck.ts:326` 的显式随包缺失判断仅在 Windows。模拟缺失不能当作 macOS 实际预检产生了此码。|
|图形安装|旧 `render/store/helper.ts:31–98` 在排队前显示可关闭、持续的安装中提示。新 `repair` 复用同一 Promise，`install` 才发起一次调用。进度关闭只影响提示。健康或恢复成功也会触发独立同步。Unix 图形成功发安装成功文案。Windows 仅本次实际安装且并非设置控制器持有时由此层提示。选择 Helper 的设置动作先保存方式，再以 `repair(true)` 的成功为条件提示就绪。首次授权选择不附加第二次安装。切至 UAC 后停用旧服务失败只显示警告，保留已经生效的 UAC。|
|失败与超时|两种原版授权取消均静默。新版保留本地 cancelled、helperBusy 保护。任意 Windows 错误、各平台结果超时和 macOS 签名、版本、ACL 错误分流至信息框，macOS 开发版校验失败 helperChanged 另保留保护。另一些 Unix 错误只进手工终端。信息框先选超时、Windows 失败、一般失败正文之一，再加两换行与非空诊断。先 trim 和本地化，再用 JS slice 取 1024 个 UTF-16 单元。界面本地等待 300000ms 后采用与正文相同的诊断，保留重复。迟到完成不补写、不另发成功。|
|手工终端|旧 `render/components/FlyEnvHelper/setup.ts`、`main/core/AppHelper.ts:411–458` 以退出及后置验证共同决定终态。新版 `helper_terminal` 固定 settings/flyenv-helper 的 PTY 和安装程序，受安装租约与终端所有者约束。`TerminalSession` 以 finished 及明确退出码为界。失联只按 resumeOnly 重新附接已存在的对象。非零或后验失败清理 PTY，不补写。成功先启动补写，再给修复成功，输出保留到关闭。未确认关闭时保留可重试会话，不把丢回执当作已回收。|
|终端或补写失败文字|对可用的终态原因，`reportFailure` 用对应前缀、冒号空格及 new Error 的字符串，再交公共替换。空串构造的 Error 不附尾冒号。真实终端退出码保留 `Terminal exited with code N`，中文环境也不翻译该段。强制关闭、原生视图挂载和桥错误的传播仍需按各自来源验证。|

**M1，通知异常影响业务，已有修复。** 本审将 `windowMessages.update` 的第 1、2、3 次分别改为抛错，使用真实 createHelper 和模拟安装、同步。修订前依次出现未发安装而卡在 installing、安装成功却跳过同步并开终端、已经同步却拒绝 Promise 并卡在 installing。与原版创建和关闭时各自捕获异常、成功通知独立于请求终态相违。阶段 258 增加 `showHelperNotice` 包裹进度、成功、关闭、设置短提示及部分失败等通知，先释放 installing，再尝试关闭。询问界面不可用也以 finally 清状态。`messages257-red` 的三处通知及显示不可用反例，已在 `messages258` 通过。不能把窗口提示抛错当作权限失败。

本审又独立执行 2 种语言 × 3 个平台标记 × 11 种错误，核对 66 组返回值、信息框正文与诊断、阶段、安装和同步次数。输入含已知连接串及超过边界的双 UTF-16 单元字符。另以是否实际安装、是否从设置发起组合检查 24 组成功分支。均符合控制器条件。部分组合只用于控制流反例。运行环境为 Node 24.14.0，模拟平台和桥，未生成系统对话框。另在真实 `createWindowsPrivilege` 上为两种语言、两种授权方式、有无首次 choice 和后续成败共 16 组同时点击两次，模拟原生请求。每组只保存一次。首次 Helper 选择不装，设置动作成功才提示就绪，UAC 停用失败保留所选方式及包含本地化连接原因的警告。

**M6，空终态与异常断连。** 本审将 Node 钩子指向真实 `src/components/Terminal/Session.ts`，模拟 open、read、close。退出码 0 配合空或非空 postprocessError 均应失败，只有无后验错误才可补写。初审时断连事件的 reason 为 undefined 会被 `finish(undefined)` 当成成功。模拟两次 open 都拒绝 undefined，可观察到错误地调用同步一次。正式 Provider 的 request 通常将桥异常转为 BackendError，此处属于注入异常，并非已在客户机见到。阶段 264 已改成显式失败对象，并让 terminal 的空 message 不再回退成整段 JSON。复跑得到空后验错误显示以 `Error` 终止的提示，明确错误显示 `Error: bad policy`，两者同步 0、关闭 1。打开未获终态时同步 0，无误报成功。裸字符串抛错现仍会先包装 Error。旧版视图挂载抛字符串时用原字符串，须区分挂载和真正 IPC 结果。未证明原生窗口会实际抛出裸字符串。

## 诊断、可信结果与平台差异

### Windows

1. 原版 `main/core/WindowsHelperInstaller.ts:101–229` 等首个可信终态，`main/core/AppHelper.ts:482–540` 在真实选定 Windows 安装并失败时附加诊断。新版 `crates/application/src/windows_privilege.rs` 先看已确认选择和令牌。普通用户且 Helper 已选才能请求受管修复，靠串行租约复查。`crates/platform/src/windows_helper/runner.ps1` 区分检查、恢复、业务和显式 repair。普通业务先查打包程序、任务与健康。连接不可达可恢复原任务，约 10 秒等健康。仍失败就拒绝本业务。只有显式 repair 才安装并等约 30 秒。健康或恢复已有任务的 changed 为 false，不能据此认定失败，也不发“已安装”。
2. `broker.ps1::Invoke-FlyEnvAction` 在 RunAs 前创建带 nonce 的结果管道，认证连接后才写 READY。安装结果按 131072 的界限读取，核对 nonce、整数退出码、stdout 和 stderr。返回第一份可接受结果。无确认结果不等同取消、已安全回滚或可重新写入。明确未启动且 1223、明确启动失败、结果管道受阻、启动后无回执各走独立错误。取消不追加诊断。真实非零结果走 `New-FlyEnvInstallFailure`，按 stdout、换行、stderr 合并后 trim。首条标记仅识别二进制、ACL、计划任务、任务启动及执行失败五类。非法码归一般执行失败，不能注入取消。短说明或退出码兜底、标记整行及原完整诊断分别保存，保留原版标记可能重复的行为。
3. `health.ps1::Confirm-FlyEnvReady` 在安装分支失败时按原消息、任务与启动日志、安装器详情的次序追加。诊断失败不覆盖首因。任务只读走 `Get-FlyEnvTaskDiagnostic`，克隆身份，禁启动，`task.ps1` 先做安装路径及 ACL 校验再查状态。缺失或无权访问另有提示。查询异常保留 Error 前缀，原因限 512 个字符。启动日志只取对应实例普通文件尾部至多 3072 字节，包含路径，拒绝末级重解析点。读失败跳过。这些内容不能证明安装成功。未实测 Windows 文件锁、目录 ACL、任务服务、跨账户或实际签名端点。
4. **M3，健康等待超时丢末因，已修。** 初版 `Wait-FlyEnvHealth` 只识别管道不可达，超时抛固定短语。现按首个冒号拆开，接受 `helper_pipe_unreachable` 和 `helper_unreachable`，保留其余冒号及最后说明。与旧 `AppHelper.ts:51–92` 的 FlyEnv 健康等待前缀一致。签名错误立即返回。重试从 250ms 增至单次最多 2 秒。`ps259-red` 有丢末因反例，`ps260` 以 0 秒期限加测试替身核对两种不可达、签名错误和只调用一次，不能推断真实计时及系统行为。
5. `windows_outcome.rs::run/timeout` 区分等待者和后台结果通道，repair 的未知终态保留原有“安装可能仍在完成，未移除文件”的说明。非安装动作不借用这段文案。工作线程有 600 秒宽限期。超过前端等待时间时不向原调用者发布第二次结果。应用层超时、已明确连接或解析失败而关闭管道和 UI 的 300 秒计时器不是同一事件。未验证 Windows 迟到连接本身能否完整匹配旧版保留管道逻辑。
6. **截断适配。** 旧 `shared/WindowsHelperState.ts::buildHelperCheckResponse` 分别限制 msg 和 trim 后的非空 stderr 各 4096 个 JS 单元。新版子进程与 runner 保留有界输出，runner 将错误码和组合说明组成一个字符串再截至 4096，Rust 取首个冒号后的详情，控制器才做 1024 的展示截断。常规多行诊断已覆盖，但不能据此证明超长输出、首尾空白、代理对边界或两字段各自最大值与原版完全一样。脚本保留身份、体积和结果确认保护。

### macOS 与 Linux

`crates/platform/src/helper/maintenance.rs` 将图形与终端安装置于单一租约，验证后调用 `crates/application/src/helper/data.rs::after_ready`。普通健康检查不补写。Linux 设置维护绕开预检。图形调用在 `helper/linux.rs` 区分 Polkit 启动标志出现前的 126 和实际程序 126，后者保留失败。macOS `elevation.rs` 的 -128 进入取消，随包脚本中签名、版本、ACL 的明确标记进信息框，其他失败按当前分支引导手工安装。Rust 健康等待按同一退避规则限时。

原版 `AppHelper.ts:94–142` 用七种有效标记处理字符串 stderr 或消息，分离首因与详情。新版 Mac 对三个影响分流的固定标记逐项判断，Linux 另处理认证代理、启动标记及 stderr。没有逐字实现所有旧载荷形态。尤其多个混合标记、大小写、空 stderr 和消息并存、macOS 原生脚本错误前缀的结果均不能仅靠模拟错误码证明。需以正式脚本可能产生的内容复验，不能为此削弱开发签名校验或自动重试授权。

## HLP04　部分成功与二次 Hosts 操作

- 原版 `render/store/helper.ts:100–132` 在本次请求成功时发独立同步，`render/util/Host.ts:32–46` 读取 write 和默认为 true 的 ipv6。结果非零另报 `base.hostsSaveFailed`，不得将成功安装翻为失败。旧 `verifyHelperReady` 兼容入口与实际终端后验分开。新版 `Controller.sync` 独立捕获并报告，`src/app/Composition.ts::onHelperInstalled` 在数据目录可用时才进入 `src/modules/Hosts/Module.tsx::syncAfterHelper`，没有原业务重放队列。被拒操作的授权选择与安装确认分属不同决定。
- `crates/modules/hosts/src/module.rs` 在 mutation 锁下调用对应平台，遇 helperUnavailable 改成 siteNetwork，桥展示仍可使用安装文案，避免再触发一次安装。Linux 的 `split_dns/linux.rs` 读取当前选项和注册行，核对登记目录、既有托管块及摘要。macOS 的 `split_dns.rs` 与 `writer/unix.rs::after_install` 不强占手工全文确认，不重新登记其他目录。Windows `split_dns/hosts.rs` 与 `writer/windows.rs::sync_with` 沿用当前选项和受控写入。write 为 false 仍进入原业务判断清理。有些平台缺少可识别的既有回执或登记根不同会受保护地跳过，不能承诺每次都实际改写。补写不会重跑自动 SSL。
- 业务部分成功的测试见 `tests/architecture/site-state.mjs`、`helper-tomcat.mjs`。前者保留站点保存和 SSL 失败说明，后者保留启动结果及代次，不重复启动。两者采用模拟通知或回调，不能证明实际全窗口文案、提示层级和系统副作用。独立的 `helper-messages.mjs` 断言了修复成功与同步失败两条消息、关闭进度仍继续、超时丢弃晚到成功、一条 rejected operation 无重放。这些测试分段覆盖，没有完整串联一次高权限业务、确认、故障、安装与真实补写。

### M4　独立 Hosts 开关的警告，已补修

这条用户操作与安装后补写相邻，失败处理不同。旧 `render/components/Host/Index.vue:73–101` 的两个开关共用 `HostsSettingsController.ts:45–71`，系统写失败不改开关，保存偏好失败保留已生效的开关并显示 warning，完全成功才报 success。Rust 起点已有 macOS 开关。加入 Linux 和 Windows 后，早期新版 `src/modules/Hosts/Toolbar.tsx` 仍走 `notify/fail`，实测替身给出原始英文连接串及 “Operation failed”，已写成功的偏好失败仍是普通红色错误。

阶段 265 查 `split_dns/hosts.rs::change_hosts`、`split_dns.rs::persist`、`src/modules/Hosts/{Wire.ts,contract.json,SiteNetwork.ts,Toolbar.tsx,lang.ts}`。先校验 revision，写成功才提交设置。保存失败保留有效选项和原因，状态增加可选 `preferencesError`，旧 `error` 保持兼容，未新增磁盘标记。macOS 有独立 DNS 错误时仍优先报告该错误。新工具栏分开处理原写入错误、已生效但持久化失败、完全成功。中英文分别为“系统 hosts 已更新，但设置保存失败：{error}”和 “System hosts were updated, but saving the settings failed: {error}”。错误和警告都走公共替换。失败只重读状态，不重写。

`toolbar262-red`、`hostwarn264-red` 分别留下前端和后端失败。复核 `hostwarn265` 为 9/9，其中有真实偏好失败后的序列化反例，网络写入计数由闭包模拟。`toolbar265` 为 2/2，`tests/ui/SiteToolbar.test.tsx` 挂载真实开关，用 NSH 平台标记核英文 Linux 与中文 Windows 的 socket 报错、Disk full 警告、保存成功，逐次核勾选、关闭和计数，三次点击三次变更。macOS 用例另核忙时互斥和重载。无实机拒绝磁盘写入或二次系统授权的结论。

### M7　手工全文编辑仍用既有内联错误

原 `render/components/Host/Hosts.vue:90–145` 对读取错误显示带路径的 `base.hostsReadFailed`，保存异常用 `base.hostsSaveFailed`、冒号和插值后的异常，再走公共错误通知。实际 `src/modules/Hosts/Module.tsx` 的 `SystemHosts` 是另一条系统文件消费路径，涉及受控预览、准备、明确确认和提交。`src/modules/Hosts/SystemHosts.tsx::refresh/write` 的 catch 仍沿用 Rust 起点的内联 `cause.message`，未自行附上原版前缀或调用公共替换。若桥已把上游错误转为安装文案，仍可看到该短说明。其他原始连接文字则可能直接显示，已生效但重读失败也需要与实际提交失败分开。属于存量组件的显示差异，新增可达平台亦受影响。不可用前述开关和自动补写回归推断全文编辑已等价。既有文件摘要、确认和草稿保护应继续保留。

## 通知外观及同状态对照

- 旧 `render/style/index.scss:367–389` 和 `render/util/Element.ts` 对应 `src/components/UI/MessageLayer.tsx`、`src/core/Notification.ts`，帮助程序弹窗 `Index.tsx`、`Windows.tsx` 挂载弹层。标准通知在顶端 16，支持关闭、预换行、文本选择和超长滚动，宽高上限为窗口 70%，正文高度再减 30，行高 18。非等待提示约 3 秒，悬浮暂停，等待消息须主动结束。设置的健康与缺失短提示不用标准关闭按钮，宽度按窗口减 32，行高 14。源码具备这些分支，未逐个实测悬浮计时和选择复制。
- 同状态材料来自 `tests/parity/original-renderer/{helper-renderer.mjs,helper-captures.cjs}` 和 `tests/ui/{HelperCapture.tsx,verify-helper-messages.py}`。见[截图目录](../evidence/macos/helper/messages/)。800×640 中文深色、1200×800 与 1519×934 英文浅色各含 pending、healthy、missing、installed、repaired、interrupted、sync、warning、long 九态，另有三张新版滚至 end。逐一读取 PNG 尺寸。27 张旧图与 `/tmp/flyhelper-orig239` 对应文件内容相同，30 张新版均有对应窗口尺寸。这套捕获以固定数据和注入消息构造同态，不能从画面反推实际执行了安装。
- 本审用 Node 重新比较 `/tmp/flyhelper-orig239/helper-renderer.log` 和 `native-msg247` 的窗口坐标。27 对画面中，外框、正文、图标及存在的关闭按钮共 102 对矩形，x、y、宽、高绝对最大差依次为 0.754、0.102、1.008、0.203 逻辑像素，均在脚本 1.125 容差内。1200 的 sync 外框均为 (180,16,840,60)，800 为 (120,16,560,60)。长文外框高度约为 442、554、648。原生捕获九组通过。
- 实际目检了 800 警告、长文及新版滚动末行，1200 补写失败。警告外层说明、图标和顶端位置可对应，红色补写错误保有两行，长文可见滚动条及末尾 “Last line”。字形粗细和滚动条形状仍有差异，800 的背景页签在两边不完整相同。该比较只覆盖通知层。Windows 系统弹框、安装失败信息框、焦点、键盘操作、跨窗遮挡和不同字体回退均不能由此组截图判定。

## 运行记录及适用范围

|已复读的证据|能支持的结论|
|---|---|
|`message237b-red`、`message238`、`helper-messages-249-red`、`site-state-249-red`、`helper-tomcat-249-red` 与对应 250 记录|端点替换、同步失败前缀与本地超时从 1/4 到 4/4。增加业务局部失败与 cause、补写不重问后转绿。`arch250` 列出的 32 个脚本当时退出码为 0。它不覆盖 250 以后的每一处改动。|
|`ps244-red → ps246`、`ps251-red → ps252`、`ps253-red → ps254`、`ps259-red → ps260`|分批覆盖诊断正文和次序、拒绝不安全任务路径、取消与未知回执分流、健康超时末因。`tests/parity/verify-helper-install-errors.ps1` 与 `verify-helper-windows.ps1` 读取实际脚本，以替身或临时目录注入任务、身份、等待及日志。绿色输出含 40 项混合场景、日志有界读取及成功与失败回执。运行环境并非 Windows。|
|`outcome256`、`check256`|Rust 8 项结果时限测试含普通业务未知状态及回执等待。该轮 NSH 检查和本地库构建已有记录。|
|`desk261` 与 `tests/parity/verify-helper-linux-desktop.py`|六个独立 Linux 客机以 GUEST_DONE status=0 完成。中断无安装，重试服务 PID 0→489，维护 489→623，核对 retry.invalid 与 maintenance.invalid。另有首次确认、图形允许、不可写、取消和拒绝。写失败时服务已运行且系统 Hosts 保持原内容。pkexec 126 未安装，127 经手工路径恢复并核对 policy.invalid。此为该批次 Linux 系统证据，未据此证明后续开关、目录和诊断修订已在客机重测。|

## M5　Windows 启动数据目录

旧 `main/utils/ServerPath.ts:28–60` 区分恢复成功、文件缺失、帮助程序不可用、其他失败。旧 `ServerDirectory.ts:72–111` 仅对不可用请求窗口就绪后统一处理。其余提交 `main/Application.ts:775`，由 `render/util/GlobalIPCOn.ts:80–86` 使用缺文件或恢复失败专用词条。目录通知本身不发起安装。注意主进程交互准备的“需要安装”与目录结果是不同的事件，不能依赖单一英文原因句猜测分类。

新版 `src/app/Composition.ts::desktopVisibility.read` 在业务初始化前等待 `WindowsController.initialize`。由 `windows_privilege.rs` 和 `coordinator/directory.rs` 仅对拒绝访问的已选数据根恢复，再探测可访问性。若请求前已恢复，原生 `false` 表示无须写入。不可写和未选择继续阻断依赖项。早期 `recover` 异常直接冒泡，使错误恢复页有失败但没有原版的目录专用提示。本审在 Node 加载实际 WindowsController、请求桥和窗口通知，注入两种语言及七种失败，连续调用两次 initialize。修订前每组读取快照及恢复各一次，目录保持不可用，缺文件、恢复权限失败等均未生成对应专用消息。`messages271-red` 和 `ps271-red` 分别复现抛出原始诊断及准备时的签名拒绝被改写成一般不可用。

阶段 272 的 `health.ps1::Confirm-FlyEnvReady` 仅对 recoverHelper 的签名失败直接保留原码。WindowsController 捕获恢复失败时按明确分类显示一条错误，目录仍为不可用。helperUnavailable 由交互桥处理，未授权和取消首次选择不另报目录错误。目录恢复的 UAC 取消会产生恢复失败提示，安装自身的 UAC 取消仍静默。目录可用前不运行后续服务和安装后补写。

`messages272` 12/12，覆盖同一请求合并及随后明确重试成功，`ps272` 的 40 个组合及独立诊断、回执检查均通过。本审再次注入相同 14 组输入，两个并发调用均返回 false，未错误放行。直接签名错、权限拒绝、未知结果等均与旧版词典逐字相同。仍手工注入旧的嵌套 `helperUnavailable:helper_signature_invalid` 会触发安装提示，这正是修订在正式脚本保留原码的必要性。未直接验证 Windows 实机 ACL、令牌、目录创建和可写性复查。

## 结论与复测

截至 2026-12-28 13:03 北京时间，M1、M2、M3、M4、M5、M6 有针对性修订及反例回归。消息格式、故障隔离、有限诊断、明确取消、部分成功及补写分流可按上述证据确认，范围限已观察到的路径。M7 的手工编辑提示留给该入口另审。本结论不关闭整个 Helper 迁移门禁，未作全平台或完整 UI 一比一通过裁定。

- 轻量回归可在仓库根执行 `node --experimental-transform-types tests/architecture/helper-messages.mjs`，结合 `site-state.mjs` 与 `helper-tomcat.mjs` 检查部分成功。正式 Windows 需从普通用户在缺包、签名错误、拒绝、可信回执丢失、服务恢复以及补写失败下记录提示次序、实际安装与业务次数，并核 Hosts 前后字节。
- 最新 `wire267` 读到的仍是等待构建锁。已见合同及生成类型，未据此判协议全量验证完成。最新 Windows 交叉编译、NSH 与 Rust 全套未取得覆盖全部本轮修改的结束证据。需把最终批次与本报告中的阶段性结果区分。macOS 需用实际打包程序核图形取消、真实诊断与手工终端重挂。Linux 需在最后修订重新运行前述客机用例，并把首次提示与成功、拒绝的系统痕迹对应起来。
