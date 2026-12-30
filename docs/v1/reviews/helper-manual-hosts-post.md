# 手工系统 Hosts 与帮助程序独立后审

## 审查范围和证据归属

2026-12-28，独立后审 `/root/privilege_post`。本篇复核 [M7](helper-message-post.md) 对应的手工全文编辑，按[补前审](helper-manual-hosts-pre.md) MH01–MH10 和[设计记录](../modules/helper-manual-hosts.md)双向核对 HLP04、HLP06 的这条消费路径。原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 为干净的 master。Rust HEAD 为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，本轮起点 `/tmp/flyhelper.start` 为 111 行路径状态，含 Hosts/Module.tsx、Page.tsx、公共消息和部分契约的存量变更，没有起点逐文件快照。

先读前审，再查两端入口、原版代码、HEAD 到当前跟踪差异、工作区新增的 writer/windows、Windows 权限控制器、PS、C#、Go、UI 探针和截图脚本。原版下文以其 src 为根，Rust 路径相对于本仓库，Hosts 模块后端位于 `crates/modules/hosts/src`，前端位于 `src/modules/Hosts`。日志名省略 `/tmp/flyhelper-` 与 `.log`。审查只读取项目、现存证据和比对截图数据。未重跑构建、界面、授权、服务或系统文件操作，未采集真实系统文件正文和密钥。运行记录来自主线，在结论中区分了平台、替身和直接系统验证。

## MH01、MH02　正式入口、定位和现有控件

- 原版 `render/components/Host/{Module.ts,Index.vue:51–102,177–209,318–322}` 在 PHP 与 Tomcat 共用顶栏打开 `Hosts.vue`。打开不要求有站点或写入开关开启，添加站点的许可证判断只作用于添加。更多菜单中的定位应用生成文件和复制映射是另外两个动作。新版 `src/app/Composition.ts` 创建站点模块，`Module.tsx::selector` 将 SiteToolbar 交给两个列表。`Toolbar.tsx` 的 `site-open-hosts` 直接改 `hostsOpen`，实际挂载 SystemHosts。与 HEAD 相同，页面编辑占用或开关处理中有额外禁用，属于原生既有互斥，旧版打开按钮没有此限制。在现有正文、站点条目、合并预览三页之间切换不提交全文，不另开一条编辑通道。
- 原版 `Hosts.vue:1–37,125–159` 右侧抽屉可由左标题区域关闭，底部两个图标依次为定位和保存。新版 `SystemHosts.tsx` 使用 75% 右 Sheet，标题和 X 同属关闭按钮。定位调用 `hosts.ext.revealSystemHosts` 空参。`module.rs` 只传平台固定路径，macOS `links.rs::show_in_finder` 用 open -R，Windows `reveal.rs` 用系统目录上一级的 Explorer 与 /select，Linux 用 xdg-open 打开父目录。Linux 未实现准确选中文件，其他平台也未见该批真正 Finder 或 Explorer 窗口的选中证据。此动作不申请权限、不读正文、不提交改动。
- 原生保留刷新、只读说明、可用时的安装动作、路径、预览、同步、清理、改稿关闭确认、忙时禁关与单次内容确认。保存中定位也禁用，原版保留可用。旧版未加载时点保存由方法返回，新版显示禁用，已有只读快照时不显示写按钮。新界面允许已加载且可写的原文不改直接保存。原版仅编辑器内 Ctrl/Cmd+S，新版使用抽屉内 `keymap.bind("mod+s")`，没有单独校验编辑器焦点。待验证焦点在工具栏及上层对话框时的键盘路由。
- 旧 `render/util/Editor.ts` 与 `render/style/index.scss` 的标题、工具栏、ini、行号和关闭软换行等在新版按原生组件适配。原版 openHosts、hostsTitle、conf.open、conf.save、hostsReadFailed、hostsSaveFailed 与新版 `lang.ts` 和 `src/lang/common.ts` 中英文相符，macOS 工具提示也保留原 Ctrl + s 文本。迄今的布局验证见后文。

## MH03、MH04　手动读取、首次请求和只读

### 调用和触发条件

1. 旧 `render/components/Host/Hosts.vue::getConfig` 与 `UnixHosts.ts` 在首次执行时开始读，配置已加载且容器可用才创建编辑器。Unix 走 `main/core/AppNodeFn.ts::host_readHosts` → `fork/module/Host/UnixHosts.ts` → 帮助程序固定 `host.readHosts`，Windows 走 `fs.readFileStrict`。新版在实际抽屉调用 `refresh → load`，并发启动 `systemHostsWriterStatus` 和 `systemHostsPreview({manual:true})`，页面等待状态和正文。只有具备快照才渲染正文，空串与未读取明确区分。可写且内容为空仍可创建编辑器，读取错误不进入正文，已卸载的回调不会重新创建原抽屉。
2. `ModuleClient.specific` 默认交互，桥仅在第一处 `nativeFailure` 收到 `helperUnavailable` 时告知 `App.tsx`。Windows 要求已选 Helper、非管理员、控制器就绪且不忙。Unix `helper.need` 只在空闲时进入一次确认。已明确缺少安装二进制、结果未知、一般拒绝和保存失败文字本身不会触发安装。`Writer.status` 将探测失败变为 `available=false`，不再发安装事件。状态探测与手工读可能各查一次健康，不能将一次确认解释为仅发生一次探测。只读状态也不代表首次读取已经成功。
3. 手动读失败在 `readFailed` 只发带真实系统路径的本地化公共错误，屏蔽未格式化诊断。macOS 与 Linux 有固定备用路径，Windows 从已显示快照或 `HostsWriterStatus.path` 取得实际系统目录，未假设 C 盘。若 Windows 路径查询或状态请求本身也失败且没有原快照，路径可能为空。读失败未确认安装、确认后安装成功以及安装后自动同步均不恢复旧手工请求。显式刷新和抽屉内的启用按钮才可触发新一轮加载。旧 `GlobalIPCOn.ts` 和 `fork/Helper.ts` 的状态通知与原操作相互独立。
4. `writer/unix.rs::preview` 和 `writer/transport.rs::editor_peer` 在系统端点选择签名读。macOS `split_dns.rs::editor_peer` 取业务健康，核版本、siteNetworkRevision 与登记根。Linux `split_dns/linux.rs` 校验签名版本及受控 policy 的属主、权限、登录账户和规范数据目录。当前健康实例不具备本站点能力或登记根不匹配时，保持普通只读预览。专用 Linux hosts-v1 仍按原生独立协议探测。实际端点不可达或签名读取失败直接传播，不用普通可读的正文伪装授权读取成功。版本在业务健康阶段不匹配可能直接走安装提示，不能把全部旧版本统称只读。
5. `system_hosts.rs::signed_snapshot` 校验固定系统路径、普通文件、单链接、大小、调用前后设备与 inode、时间、长度和收到的摘要，拒绝非 UTF-8、NUL 及重定向。签名读传零参数并固定 PID。`preview_from` 独立获取完整登记生成条目，登记有误仍可显示文件正文，由预览层报错。普通用户缺少文件读取权限时，Unix 替换准备和提交在普通快照仅因 permission 失败时仍可用相同 PID 的签名读取。元数据和路径身份仍须可核。
6. 抽屉内安装按钮与原版首次安装提示不同。macOS 保留 HEAD 的 `dns.enableWriter` 与 `installSiteHelper` 独立确认，可由用户明确重新登记。Linux 走 `helper.need`，Windows 由拒绝访问的动作请求方式选择。普通状态、打开其他登记根和全局安装后补写没有直接发出本站点重新登记的调用。已健康的其他登记根不会自动成为本窗口可写目标。

## MH05、MH06　确认、写入与保存期间继续键入

### 正式流程与保护

原 `render/components/Host/UnixHosts.ts:7–53`、`Hosts.vue::saveConfig` 以同一内容和摘要提交，已在保存则不排重试，成功即提示，仍存活才回读。原 `fork/module/Host/UnixHosts.ts` 的 pendingEdit 串行处理，旧 `helper-go/unix_hosts.go` 核对原摘要。新版沿用现有 Writer 保护，UI 与后端分别拥有本次提交及写入终态。

- `SystemHosts.write` 只接受可写、有效快照且未读写中的请求。点击与快捷键同路。提交时保留内容和旧摘要，先取单次计划，再显示针对固定路径的确认。准备期间可继续修改文本。确认前后若稿件不再等于提交时内容，不发送 commit，finally 释放尚未消费的票。关闭卸载同样取消未用票。提交期间 busy 防重，Unix 替换时按钮 loading。成功后停止 loading、发成功，再确认组件存活，最后更新正文及摘要。读回期间仍保持 busy，这比原版单独保存锁更长，沿用起点保护。
- `writer/unix.rs` 只保存一张本机确认票，根、会话、设备、inode、当前摘要、预览结果摘要、操作类型、有效期和精确替换内容分别绑定。确认限 90 秒，真正发出请求还受短时限约束。提交先消费票，复读复核，再经 `transport.rs::Session.apply` 比对授权进程和端点。专用旧协议之外，使用签名 `host.commitSiteHosts`。这是对原版 `host.replaceHostsContent` 的原生适配，保留更强的既有确认。请求没有任意系统文件参数。
- `helper-go/{darwin_sites.go,linux.go,unix_site_hosts.go,unix_hosts.go}` 在实际发布前核登记根、操作形状、原文件身份和期限、前后摘要及受锁的文件状态。替换正文不重生成站点列表。托管区更新和清理由独立动作处理。允许未改动提交并提示成功，真实改变后 macOS 才尝试刷新 DNS。DNS 或托管收据更新异常可成为独立 warning，原版 DNS 问题只记诊断。保留新版现有可见 warning，不撤回已写结果。
- 状态未知和明确未派发分开。只有服务明确拒绝签名时允许原有的一次重签，且约束于同一进程。写出后响应丢失或未能核对的回执不会导致票据重放或提示成功。`writer/unix.rs` 将已发请求的未知结果隔离为 `hostsUnknown`。容量、固定路径、单链接、受控授权根、已选通道和原子文件保护不因提示文案改变。原文满足本机 1 MiB 上限仍须能放入相应协议包，尤其 JSON 转义可能扩大载荷，未验证所有边界值。

### 草稿状态和本轮纠错

|提交后情况|已核实现|
|---|---|
|没有继续编辑，回读成功|采纳此次读到的内容及摘要，可能包含用户此刻可见的外部变化。|
|继续输入，回读内容等于提交值|保留后续文字，下一次提交使用已确认的新摘要。Windows 从受保护写回执获得该快照。|
|继续输入，盘面也被别人修改|保留最新草稿和旧摘要，不使用未见的外部内容作为下一次保存基线。下一次提交按冲突拒绝。|
|重读拒绝且无更新草稿|先显示保存成功，后显示读取失败。销毁可编辑正文，快捷键不再提交，不把读取失败翻成写失败。|
|重读拒绝且有更新草稿|保留最新稿用于复制，`invalid` 禁止再写，脏状态继续阻止无确认关闭或覆盖。这是对原版销毁所有草稿的保护性适配。|
|提交拒绝或用户取消内容确认|保留原快照和草稿，取消内容确认未发 commit。失败不排队重试。|

**本审反例。** 初值 A，提交 B，提交后撤销回 A，随后重读拒绝或盘面变为 C。阶段 297 的脏状态只比较旧 A 和草稿 A。拒绝时会清空新稿，外部变化时会误认为干净，从而允许未经脏稿确认关闭或用托管操作覆盖。已及时反馈。阶段 298 新增 `unverifiedDraft`，回读失败按本次提交值判断是否有新稿。外部变化且有新稿时独立标成未核准，同时保持旧摘要。

`manualui298-red` 的两个失败与此条件一致。修订后 `manualui298` 和 `manualui298m` 这两项均通过，跟随整组各 6/6。`tests/ui/HostsSaveRaceProbe.tsx` 以替身控制收据返回顺序，`SystemHosts.test.tsx` 在真实抽屉内继续输入、全选换回初始文字、检查脏状态。读取拒绝路径核禁存，外部变化路径核禁清除、继续按初始摘要拒绝。还用会抛异常的通知历史验证成功提示故障不阻止读回。不能据这一项断言所有 UI 框架异常均已模拟。

## MH07、MH08　Windows 正常权限、首次选择及恢复

旧 `render/util/NodeFn.ts:239–247,293–306`、`main/core/AppNodeFn.ts:700–756`、`shared/WindowsHelperState.ts` 对应严格文件读取、明确写成功和权限失败分类。手工保存成功不走 Unix 读回或 DNS 刷新。以下为新版正式代码与分段测试的交叉核对。

1. `windows_helper.rs::hosts_path/open_hosts` 使用系统 API 的实际系统目录。普通打开先走 Windows 原生文件访问，核重解析点、文件类别、最终路径、链接数、卷和文件索引，持有拒绝共享写入或删除的文件句柄。权限控制器只在普通打开返回 PermissionDenied 后介入。共享冲突、格式、读取过程失败、已尝试写入或未确认回执不换通道。普通写入需要先读回原身份及摘要，成功要求写完、截断和刷新。失败时尝试恢复原字节，恢复也失败明确报错。
2. `writer/windows.rs` 在成功读取后保留该固定目标的 `shown`。替换准备中普通打开成功则比较原显示内容及身份，若只是被拒绝访问则使用已核对的快照准备，不再先申请一次读取授权。提交时 `writer/windows/file.rs::replace` 在真正写句柄上再次核对，即使看似不需改变也要确认。成功返回 `HostsApplied.saved`，带确认过的内容、摘要、路径和相应预览。前端直接使用收据，不在提交后发起额外受保护读取。旧客户未提供 shown 的请求可能仍需读取，不能把手工路径的授权次数推广到所有动作。
3. `crates/application/src/windows_privilege.rs::hosts_access` 只给正式数据根装配授权回调，隔离配置没有该写能力。已经提升的令牌遭拒不会换方式。未选择时仅返回选择 ID、受保护读或写动作和系统真实目标，不把文件正文、摘要或脚本传入原因说明。选择持久化后 `WindowsController.hosts` 才恢复该动作。取消或关闭不保存选择。首次选择 Helper 由挂起动作准备，不另发修复。切换 UAC 之后旧服务停用失败只警告。Helper 准备可恢复已有实例，仍不可用则原操作失败，安装与原操作互相独立。
4. 只有 `windowsHostsChoice` 可以在真正写出前把同一张计划交还给 pending，保留原过期时间，选择后仍须复查条件。手工 commit 失败由 Module.tsx 尝试取消尚存的同一张票。确认已派发但未收到结果的票不能再次使用。这里的“恢复”特指被拒访问后的权限选择，不等于安装成功后自动重写。
5. `windows_helper/{runner.ps1,health.ps1,broker.ps1,HostsFile.cs}` 与 `helper-go/{main.go,windows_hosts_windows.go,utils/whitelist.go}` 各从系统目录派生固定文件，普通 Hosts 载荷没有通用文件角色或自选路径。受保护读只接受规定的读取协议，写入绑定旧文件身份与摘要，UAC 和签名程序在实际句柄上复查。返回值要与预期改变状态一致才成功。无权、未确认、过期、路径及摘要变化都不报写成功。未实际操作 Windows 文件、任务或授权窗口，本结论不覆盖实机 UAC 弹出次数和不同账户路径。

## MH09　通知与本轮发现的两处尾文

旧 `render/util/Element.ts` 对公共消息替换指定连接片段并保留外层说明。新版 `SystemHosts.tsx` 在抽屉挂载 `MessageLayer modal`，使用窗口通知并通过 `showHelperNotice` 隔离提示故障。新 `src/components/UI/MessageLayer.tsx` 仅最内层挂载者显示消息。文件失败、站点预览失败、系统授权、安装成功及安装后补写是独立终态。

- Unix 主进程传 String(error)，旧请求层再包装 Error，明确的帮助程序业务拒绝尾文有两级错误名。未就绪的 `HelperInstallRequiredError` 仅插入本地化安装说明。Windows 文件 IPC 根据已知错误码重建 AppHelperError，首次方式取消和 UAC 取消在手工保存时仍报保存失败。若取消的是全文确认，则不走业务错误。新版 `saveFailure` 为手工替换重建这一层次，读取失败单独报告，错误消息不直接送给编辑器。
- **首次权限选择取消。** 原 `main/core/WindowsPrivilegeCoordinator.ts:105–110` 明确用 “Windows authorization selection was cancelled”。新版共享 `WindowsController.authorize` 抛 `windows_choice_cancelled` 和本地取消按钮短文本，初审的手工保存会显示 AppHelperError 加 Cancel 或取消。已反馈。当前 `saveFailure` 只对 Windows 手工替换的该错误码恢复旧句，未改变共享选择器。新增 `WindowsSystemHosts.test.tsx` 注入这一错误并检查保留稿件。
- **原文冲突。** 旧 `helper-go/unix_hosts.go` 在内容变化时返回 `hosts changed; reload before saving`，文件被替换时有独立说明。初审的 `writer/unix.rs` 在真正发出前已统一报通用站点冲突，丢失两类诊断。已反馈。当前 `file_conflict` 只对全文 Replace 保留两种原说明，继续返回原生 `hostsChanged`，不放松 inode 和摘要。手工错误尾文还原为 `Error: AppHelperError: hosts changed; reload before saving` 等。其他托管动作仍用本身的冲突文案。
- 不能把这些反例外推成每一条 OS 消息逐字一致。Windows 的原生错误和明确未确认结果有不同内部分类，显示层对部分代码按名称前缀适配。诸如文件被重定向、过期票据、授权身份变化的原因在旧 API 中无一一对应的文本。处理原则是保留已有拒绝及诊断，不为了统一文案自动换方式或重复请求。

## MH10　自动补写、手工票与退出

- 旧 `render/store/helper.ts` 及 `render/util/Host.ts` 在确认就绪后用现有配置另发同步，全文编辑没有登记待重试任务。新版 `Composition.ts::onHelperInstalled` 在资料目录可用时才调用 `syncAfterHelper`。模块按当前配置核对登记和托管块，仍不可用时改外码为 siteNetwork，不再进入第二轮安装。macOS 遇其他登记根直接返回，释放网络状态锁后再进入 `writer.after_install`。这条流程不消费或替换待确认手工票，也不会把手工稿当作补写载荷。实际文件变化后，旧票会在提交时因前提已变而拒绝。
- `module.rs::shutdown` 与正式提交共用 mutation 锁。Unix Writer 在提交期间保有状态锁，drain 标记关闭并清理未派发票。已经开始的提交结束后才处理托管块，不能把编辑过的第三方内容当作所拥有的块。替换对 macOS/Linux 的托管回执按是否仍保留原管理块来处理。Windows 的发布或退出重新比对原登记块，清理失败不重放手工内容。Windows 退出不会请求首次方式选择，Helper 退出路径只用已有健康实例。已选择 UAC 的退出路径与 Helper 不同，不据本轮审查推断实机上绝无系统提示。
- 旧 `96a8f0bf` 的专用 Unix 文件通道、`548e4c52` 的继续输入保护、`f84aed13` 的 Windows 严格读写、`1a276797` 的系统路径、`02efa6f5` 的父目录适配及 `3e4f3833` 的托管换行属于本路径历史依据。另查旧 `043533fa:scripts/{unix-hosts-dns-test,unix-generic-hosts-write-test}.ts`，原有断言包括 DNS 出错不能撤销或重放、无变化不刷新、失败不刷新、普通泛型写不能代替带原摘要的编辑器。新路由保持固定目标，未借此扩展任意文件写入。未穷举本库每一条其他文件 API。

## 证据与边界

### 协议与实现测试

- `src/modules/Hosts/{contract.json,Wire.ts}`、`module.rs::HostsView`、`writer.rs` 和 `crates/application/tests/wire/hosts.rs` 已对应。systemHostsPreview 新增可选布尔 manual，空对象默认 false，拒绝附加目标参数。Unix 旧调用仍为普通预览。Windows 的 Rust 起点没有完整预览，当前两个请求形状均走 Windows 的固定目标快照，不能用 Unix 的被动预览证据断言 Windows 拒绝读取时也从不询问授权。状态增加可选 path，提交增加可选 saved，确认票和摘要仍由后端掌握。`wire297` 末行匹配 84 个 DTO/枚举及 650 个模块方法。应用 wire 样本为 manual=false，真实 Linux manual=true 另见客机记录。
- `hostpreview294` 的 flyenv-hosts 为 116 通过、3 忽略。读取边界、标记冲突、未初始化登记、身份及摘要、提交与失联、另一进程或替换 inode、并发单次消费、退出等待、托管块所有权都有对应通过记录。Unix 的多项写测试使用私有模拟端。Windows 分支在 Unix 测试配置下复用 Writer、临时文件和权限回调替身，包含读写均拒时按读与写各请求一次、无变化也核对、授权前的选择可继续、结果未知消耗票，及文件替换冲突。不能据此声称原生 Windows 成功。
- `suite294` 的隔离 Linux 客机中，`tests/parity/verify-helper-linux.py` 配合 `crates/application/tests/helper/linux_web.rs::linux_private_manual_hosts` 先确认普通用户及旧预览不可直接读，再调用真实手工请求、确认提交，检查同一票不可再用、保存后新摘要、原文不变提交、旧摘要拒绝、恢复原文和读权限仍未放宽。没有为此次操作创建站点登记。另有 `writer::linux_test::installed_linux_helper_site_sync_editor_and_shutdown` 与启动开关检查。日志结束为 `GUEST_DONE status=0`。这是隔离客机内的正式后端与已安装服务证据，没有经过 GTK 手工键盘输入。
- `rustpreview296` 两项通过。`livehosts296` 为真实 macOS App.tsx 三段步骤通过。`tests/ui/verify-system-hosts.py` 从正式空列表站点页打开只读预览，检查当前文件、包含历史站点的条目及合并页，坏登记后正文仍可访问，空登记和重开，写按钮不可见。测试按调用前后设备、inode、mtime 和内容摘要检查系统文件未变。没有用生产系统文件试写，不能把此记录当作真实签名写成功。
- `manualui296` 的五项来自无界面运行器。`manualui297m` 在 macOS 正式宿主上 3/5，旧延迟读取未能等到新抽屉，且 Windows 标记未切换宿主路径。阶段 298 先等通知层消失，拆出 Windows 专项。无界面和 macOS 宿主各 6/6，另 `manualwin298` 为 Windows 标记的无界面 1/1。该用例以非 C 盘模拟检查真实路径显示、拒绝写后保留输入及成功后不再申请读取。上述 298 结果早于 MH09 的末次尾文修订。

### 同状态界面

[原版与原生截图](../evidence/macos/helper/manual-hosts/)共 12 对，覆盖 800×640 暗色中文、1200×800 及 1519×934 浅色英文。在固定提交上用 `tests/parity/original-renderer/manual-hosts-{renderer.mjs,adapters.mjs,captures.cjs}` 挂载 Hosts.vue、原版样式、Monaco 和消息层。外层应用、IPC、文件和定位为隔离夹具。新版 `tests/ui/ManualHostsCapture.tsx` 与 `verify-helper-manual-hosts.py` 挂载正式 SystemHosts，替换通向系统的读写和定位回调，脚本答复保存对话框。

|场景|读取、定位或提交的次序|状态|
|---|---|---|
|ready|readHosts → reveal|正文可见，定位没有额外读取或写入。|
|read|readHosts|读失败提示带本机路径，正文不可用。新版禁用保存，快捷键无写入。|
|write|readHosts → replaceHosts|替换被拒，保留正文，显示保存失败及原始原因。|
|reload|readHosts → replaceHosts → readHosts|先发成功，再发读错误。没有新稿时正文消失，仍可关闭抽屉。|

- `man-nat297` 三档完成。脚本按原版事件名、实际消息内容及是否存在编辑器核对。另取 `man-orig302/manual-hosts-renderer.log` 与 native 日志独立比对 12 组头部、正文、底栏、定位及保存，共 60 个矩形。四个分量 x、y、宽、高的最大绝对偏差依次为 0.25、0、0.25、0 个逻辑像素，无隐藏或裁剪标记。原版 1519 宽时左端及宽为 379.75 和 1139.25。三档均有 55 高标题、60 高底栏，两按钮均为 52×32，正文高度 525、685、819。脚本容差为 1.125。这里度量的是容器及控件，不包含每个图标、字形、消息或光标边缘。
- **字体勘误。** 前审记录的 Menlo 等回退是 Monaco 配置项。原版 `render/util/UI.ts` 会按界面和代码字体设置 CSS，`render/style/index.scss` 对 Monaco 子元素指定实际字族。与 [F2 字形探针](../evidence/macos/original/settings-ui.md) 和 `src/store/Editor.ts::editorFamily` 对照后，代码字体、界面字体、系统回退的优先顺序有依据。286 截图未完整应用 AppUI。修订夹具后，302 的实际正文 token 全为 Menlo，其余日志字段与 286 逐项一致。12 张原版归档与 302 结果逐字节相同，其中 6 张有正文的图较旧夹具有变化。297 在 286 下检验的事件、消息和布局预期不受影响。
- 抽查 800-ready、800-reload、1200-write 两端画面。更新后主体文字宽度接近，行号偏移、字重、原生阴影和图标笔画仍有差异。原版 Monaco 的小地图与当前行边框未同样呈现。英文两行报错保留写失败和后缀，中文写后读取失败仍有上绿下红两条消息。原生顶部额外显示三项视图和刷新，底部还有路径、应用和清除按钮。读失败时保存按钮的可用外观亦有差异。上述比较支持主结构、通知次序和已测操作，不能据此判定全界面逐像素一致，或覆盖真实安装与权限选择窗口。

## 结论及后续复验

MH01–MH10 均可从当前正式入口或明确的平台分支追到实现。逆查发现的额外确认、预览及文件限制主要源于 Rust 起点既有防护，Windows 路径增加的权限恢复和回执适配有严格文件访问及保护依据。MH06 撤销到原文的两处丢稿风险已有先失败后通过的证据。MH09 的 Windows 选择取消与 Unix 两类冲突错误尾文在当前源码已分别修订。仍有下列未验项，本审不签署整个帮助程序或所有平台完成。

1. 截至北京时间 13:56，`manual-suite301` 仅见 frontend start，不能把 298 早期通过数计到末次 MH09 变更。复核 `writer/unix/tests.rs::manual_save_distinguishes_changed_text_from_a_replaced_file_before_dispatch`、`SystemHosts.test.tsx` 与 `WindowsSystemHosts.test.tsx`，同时对照两套前缀、保存拒绝后的正文及失败后的下一次保存。
2. `desk300` 是旧 ELF 定位界面坐标的记录，该程序不接受新手工参数，不能作为首次失败验收。新 GTK 构建 `ui-gtk299` 尚未提供此次交互终态。需从正式站点入口在隔离系统上分别检查首次无服务、拒绝安装、接受安装、服务仍失联，以及健康但登记根不同。核实实际确认次数、读错误、只读降级、安装后只自动处理登记块，用户明确刷新才重读全文。
3. Windows 仍需隔离普通账户进行实际 ACL、UAC、服务与任务身份测试。分普通读写、读可写拒、读写均拒三组，核对首次选择取消、已选 UAC 取消、Helper 失联、回执丢失时的系统提示次数、最终目标及业务文案。另测非默认系统盘、跨账户和 Explorer 实际选中。macOS 待在隔离且已登记的环境验证真实签名手工读写、替换冲突和 DNS 刷新失败。Linux 仍有定位到父目录的差异。
4. 尺寸更小、长路径和自定义字体、输入法合成、焦点移到工具栏或上层对话框后的 Ctrl/Cmd+S、抽屉关闭与重新进入、已受理写入期间退出以及真实权限弹窗覆盖消息仍应单独复验。已有组件或后端回归只覆盖部分组合。

## 2026-12-28 14:25 补审（北京时间）

沿用上述起点，补充 13:56 记录第 1、2、4 项。只读复核源码、测试和现有结果。

### MH05、MH06　让既有二次确认可见

- 原版 `Hosts.vue::saveConfig` 没有此确认。Rust 起点 `SystemHosts.tsx` 已在准备后要求确认，改稿关闭及刷新也询问。Debian GTK 客机 `shots308` 的 manual-confirm、manual-keyboard 均为抽屉前景，看不到确认框，工具栏已忙。回车后 manual-applied 显示成功，`desk308` 有手工标记验证记录。`lin309red` 的无界面用例找不到 hosts-approve，遮挡另有实窗证据。
- 对照 NSH 0.8.1 `nsh-platform-linux/src/system.rs::show_dialog` 的默认动作、取消及方向键。`HostsConfirmation.tsx` 将 Dialog 挂在 Sheet 同级，显示在抽屉上方，宽度上限 340。Confirm 初始聚焦，方向键切换，Escape 拒绝，点遮罩不关闭。非 Linux 保留原确认。按对象单次应答。写入的 busy 和 current 拒绝重入，确认后仍核存活与稿件。卸载拒绝待答问题，清理与 finally 取走 pending，避免重复取消同票。
- `lin309` 和 `manuallin314` 各 1/1。无界面 LinuxSystemHosts 核 Escape 取消一次、取消关窗保留稿件、确认保存仅提交一次、确认刷新丢稿而不提交。

### Linux 正式窗口与文件效果

`tests/parity/verify-helper-linux-desktop.py` 在隔离 Debian ARM64 客机以 UID 1000 进入 GTK 窗口，核帧序和确认、读错误、正文显隐。像素阈值限 1200×800 浅色英文。`shots314` 与[仓库归档](../evidence/linux/helper/) 56 图逐字节相同。

1. policy-allow 从站点顶栏进入。点保存一次、按 Ctrl+S 三次，确认画面均有替换标题、目标、Cancel 和 Confirm。前三次依次 Escape、Tab 加回车、左箭头加回车。每次均回到草稿，客机文件摘要未变。第四次回车成功。首行符合编辑值，删去首行后的摘要等于原文件，预览摘要及服务 PID 未变。manual-return 先关闭抽屉，manual-quit 再从侧栏确认退出，进程正常结束，托管域名与别名已去除，手动首行及独立原记录保留。
2. policy-lost 在正常安装和补写后由客机内独立控制进程停止服务，再首次打开手工编辑。outage-prompt 同时有一次可见安装确认和本地化读失败。取消后无正文，无授权进程，服务仍停，文件摘要未变。独立重启服务换 PID，等待帧仍为空，点击刷新才恢复正文，摘要仍未变。此例证实失联后取消与显式恢复，没有统计每一个底层探测。
3. `desk314` 九例均有状态 0 和 Verified。坏登记与只读挂载两例验证安装后补写失败、系统文件不变，后者另核本地预览成功。代理取消无安装。未据此验收手工写拒绝。超时及其他初装细节另审。

### MH06、MH09　冲突、拒绝和证据边界

`manual-suite301` 和 `manual-suite314` 均结束。无界面与 macOS 宿主 SystemHosts 各 6/6，模拟 Windows 1/1，Rust 117 通过 3 忽略。

- `hostpreview314` 含前述 `manual_save_distinguishes_changed_text_from_a_replaced_file_before_dispatch`。准备后分别从外部改动正文、更换内容相同的 inode，命中 `hostsChanged` 的不同原版原因，均无派发且外部内容保留。对照旧 `src/helper-go/unix_hosts.go:74,95,131,141`。UI 的继续输入、撤销回原文、通知故障及重读失败回归通过，确认按旧摘要再保存时显示内容冲突双重错误前缀。文件替换后缀实测在 Rust 层。
- `manualwin314` 的探针在第四次 commit 注入 `windows_choice_cancelled` 及短文 Cancel。真实抽屉显示原版 `AppHelperError: Windows authorization selection was cancelled`，稿件仍在。从开窗到四次提交结束只读两次，含首次失败及刷新。实际首次选择弹窗、UAC 和设备身份仍待 Windows 验证。
- `man-nat314` 三档完成，12 张原生归档与本轮结果字节一致。独立复算对 `man-orig302` 的 60 框最大绝对偏差仍为 0.25，无隐藏裁剪。Linux 退出只证实先关闭抽屉的路径。托盘退出仍经 `Tray.ts → Composition.ts → UI/confirm.ts`，脏稿抽屉未关时的确认可见性尚未验证。
