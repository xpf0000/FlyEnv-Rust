# Windows PHP 文件授权补审

## 结论与范围

沿用 [固定前审 PHW-01–09](helper-php-pre.md) 与 [首轮 F1–F9](helper-php-post.md)。本次核对原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、Rust 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 和实际工作树。起点脏清单 `/tmp/flyhelper.start` 中已有 PHP UI、版本及扩展改动。Windows 文件消费者、受限文件处理和新增测试以工作区跟踪差异及未跟踪文件内容为准。2026-12-28 09:17（北京时间）只读逐文件比较 `/tmp/flyhelper-stage173/new` 与仓库相应路径，34 份内容一致。该目录仅覆盖本次增量，其他依赖直接查仓库。以下 V 为当前行的安装目录。

**首轮多项问题已有代码修订，仍未达到 Windows 全部通过。** 查到同根不同 CGI 的授权绑定、重复函数取消一次的结果、首次选择前后普通尝试次数三项差异。未运行构建、UI、Windows 宿主或特权操作。本次只复核文件消费者，不扩展至通用文件选择、压缩预览、FPM 服务管理等独立工作包。

## 三条需明确处置的行为

### F5　多个 CGI 共用同一安装根

- 旧 `src/fork/Fn.ts:406–420` 取最近一层字面 bin、sbin 的上级。旧 `src/fork/util/Version.ts:61–72` 只按 bin 去重。`Php.win/index.ts:137,619–626` 用安装路径找 ini，传单独 CGI 探测。Rust `crates/platform/src/discovery/windows.rs:158–206` 支持 PATH 直接取 `V/bin/x64/php-cgi.exe`，也支持 `V/bin/x86/php-cgi.exe`。两个 bin 都可独立注册，V 相同。
- 阶段 173 的 `crates/modules/php/src/windows/documents/access.rs::fallback` 从受限路径回推 V，调用 `installed_row(|r| r.install_dir == root)`。`crates/core/src/windows_installations/projects.rs::installed_row` 对已验证集合取第一个匹配项。即使上游按 bin 正确解析，进入授权时也可能用同根的另一条启动器。点击排序靠后的行时，若前一条失效会错误拒绝当前有效行。目标 ini 确实在同一目录，此问题不代表跨目录写入。
- 复验应注册上述两条 CGI，分别让两行的配置、默认与日志进入受限回调，逐一断言收到点击行的 bin。替换无关行不应中断所选行，替换所选行必须拒绝。不能靠递归搜索同名程序或忽略启动器解决。

### F8　带重复值的勾选变更

- 旧 `src/render/components/PHP/DisableFunction.vue:30–48,430–441,476–489` 将数组绑定到 `el-checkbox-group`，按名称作为值。固定原版 `yarn.lock` 与已安装依赖都为 Element Plus 2.14.4、Vue 3.5.41。原版 `node_modules/element-plus/es/components/checkbox/src/checkbox.vue_vue_type_script_setup_true_lang.mjs:70` 走 Vue `vModelCheckbox`，`@vue/runtime-dom/dist/runtime-dom.esm-bundler.js:1642–1658` 对数组取消勾选时移除第一个匹配项。
- 补审起始 `src/modules/PHP/DisabledFunctions.tsx:128–131` 在取消时用 `filter(item => item !== name)` 移除全部同名项。示例 `exec,mail,exec` 取消一次后，原版保存 `mail,exec`，新版保存 `mail`。用户只点一次即可将原来仍会禁用的函数放开。只断言未点击复选时保存 `exec,exec` 无法排除此差异。
- 需同时验初开保序、点击一次移除首项、第二次移除最后一项、再次选中追加到末尾。候选编辑或删除仍不应自动更改已选值。

### F6　首次选择与已经选定方法的读取次数

旧 `src/main/core/AppNodeFn.ts:725,757` 普通读写失败后转 `src/shared/WindowsPrivilegeOperation.ts:164–269`，在业务根内再次尝试普通操作，再选择方法并直接交所选端。补审起始代码将普通复试放入 `access.rs::ordinary`。同一业务回调的尝试次数如下。

|入口条件|可在源码确认的结果|
|---|---|
|首次普通成功、非权限失败、外部目录、没有特权适配器|只做一次普通业务尝试，无权限请求。禁用列表和日志定位初次读取 ini 时只尝试普通读取，不申请提权。|
|范围内第一次拒绝、第二次成功|第二次普通成功即可返回。没有选择、UAC 或 Helper 调用。|
|已确认方式、两次均拒绝|未提升进程分派一次所选方法。已提升仍拒绝不再弹 UAC。提交后的读取失败在重试逻辑之外。|
|首次未选择、两次均拒绝、用户取消|用户没有批准，控制器拒绝，不分派特权调用。|
|首次未选择、两次均拒绝、确认后仍拒绝|`WindowsController.file` 收到 `windowsFileChoice` 后重新调用整个 `operation()`。若权限持续不变，可能前后各两次普通尝试，然后分派一次所选方法。原版两次普通尝试都失败后直接使用所选方法。这里不能据控制器的 “ordinary” 记录声称总共只有两次系统访问。|

本表按业务尝试而非底层 open/read 系统计数。最后一种情形在等待期间普通权限改变时也可能改走普通路径。未发现该控制器对不确定的已派发写入自动重放。若调整首次确认后的逻辑，应保留安装身份、文件预览版本、过期和取消检查，不能仅依赖渲染端指示跳过普通读写。

## F1–F9 各路径修订核对

|编号|工作区与原版对照|复核边界|
|---|---|---|
|F1|旧 `Conf/setup.ts:108–128,297–313` 初次只测存在。新版 `src/components/Conf/index.tsx:71–74,119–149,184–185,337–343` 先取主文件，再经 `PHP/Files.tsx` 的 `defaultAvailable` 查询 `documentState`。保留草稿的再次打开也查存在性。Windows 不会执行通用挂载预读，按默认才读 `php.ini.default`。|初始失败轨迹 `default-read php:ini` 已有后续通过记录。缺失、不可读正文和可读元数据均有分支。元数据本身被拒时默认禁用，未实测真实 ACL。|
|F2|旧 `Log/setup.ts:47–86` 监听文件，变更才跟读。现 `documents/observe.rs` 读取路径、文件标记、长度和修改时间。`src/components/Log/index.tsx:89–187` 在正文读取前记住观察值，取消或失败后相同值不再自动请求正文，手动刷新可重试。清空成功回传光标，元数据确认空文件后沿用该光标。清理时停止 850ms 定时器。|模拟探针有未变化、拒绝后稳定、之后变化、手刷。未见清空后元数据拒绝反例。若状态只能给出 `empty=false`，清空后的 `pendingReset` 会触发主动重读，可能再出现权限请求。普通光标在 Windows 依据创建时间，换名和同时间戳替换需实测。|
|F3|旧 `PHP/ErrorLog.vue` 只在打开时调用 `Php.win/index.ts::getErrorLogPathFromIni` 定位。现 `PHP/Files.tsx` 传 `errorLog:true`。`documents.rs::target` 首次普通初始化并取得日志，按行及路径摘要保存标识。`logs.rs::log_path` 对观察、读取、清空和定位都校验该标识，不再每次查 ini。旧无标识请求只读解析。`save_disabled` 已去掉保存前生成。|Rust 用例确认修改指令后原页面仍读原日志，删除 ini 不会重建或改 .default，再次选择新日志后旧标识失败。每 CGI 保留一份选择，两个页面选择冲突时旧选择不会跟写新文件。|
|F4|旧 `shell.showItemInFolder` 仅定位。新版 `crates/application/src/lib.rs` 经 `config_path_for_reveal/log_path_for_reveal` 调用 PHP 专属实现，检查行和文件归属，不再调用可能提升的正文读取，也不在定位时初始化。其它 provider 保留其默认方法。|Rust 用不可普通读的文件验证定位，在删文件后拒绝。没有真实 Explorer、网络盘或重解析目录实测。|
|F5|`launcher_in` 复算 V 和确切相对启动器，`windows_helper::managed_document` 将相对启动器放入请求。C# `SelectedCgi` 和 Go `phpSelectedLauncher` 接受 V 直属、bin/sbin 及其更深位置，包括 bin/x64，禁止再次经过更近的 bin/sbin、上溯和非 CGI。没有高权限递归搜索。|首轮“深层目录都拒绝”的结论过时。单一深层启动器规则有程序与测试支持。多个同根启动器进入分流的差异见上。|
|F6|已有授权的受限 ini 按打开快照写入，不再为一次保存强制管理员重读。只有无快照的恢复会话需要重建。禁用函数保存前重读当前 ini 再合并，和写入分别依权限处理。|单测模拟受限回调为打开 read、保存 write，再次保存 write。禁用保存单独为 read、write。不能将这两个独立需求当成重复授权，也不能用该结果替代首次选择分支的完整普通次数验证。|
|F7|旧 `Conf/setup.ts:166–176,297–342` 改比较基线。Windows PHP 的 `compareWithImported` 经 `DocumentController.replaceBaseline` 同时更新文本和草稿，保留原始路径、revision。直接保存因未编辑返回，后续编辑仍按磁盘原版本提交。另存建议名恢复为 `apache-custom.conf`。|TSX 探针用默认文本直接保存，检查没有 ini-write。原生自定义导入及预览另行验收。后续编辑后真实磁盘写入和外部修改冲突仍需联测。|
|F8|`disabled` 首次普通读取失败时 `iniAvailable=false`，仍取共享候选。TSX 拆开顶部保存与候选维护，保留重复选中数组，用名称和位置作行键。共享候选保存带 previous 对照，保存前拒绝重建和覆盖未知内容。|已有 169 项、普通拒绝不提权、无模板能保存候选、再次读取、未编辑重复项保序和只禁用顶部保存的证据。初始候选存储损坏仍会使整组加载报错，原版 localForage 读取失败保留初始项。旧存储的兼容性仍有差异。|
|F9|PHP 的 Rust、C#、Go 读写最大正文均为 1 MiB。Helper 签名后的 UTF-8 JSON 仍受 `helper-go/main.go:743–757` 和 `health.ps1:130` 整包 1 MiB 限制。超限报文现明确指向编码后的请求。UAC 独立管道，不把已选方式失败转到另一路。|768 KiB 正文单是 Base64 就有 1 MiB，再加路径、角色、启动器、摘要及签名后必超限。精确阈值随内容和路径而变。检查在创建本次业务 RPC 流前，位于检查 Helper 可用性和构造请求之后。未见两端临界值真实写测，不能声称 Helper 可写完整 1 MiB 文本。|

## 可选启动器、已安装版本和失败保护

- `helper-go/contract/helper-contract.json` 把 relativeCgi 标为可选。`health.ps1` 将其放在 args 末尾，签名包含该值。新客户端配合新服务端的 PHP 读为四个参数，写为五个。旧三参读、四参写仍在 Go 和 C# 各自限定的 V、bin、sbin 范围内回退。系统 hosts 另有分支，保留历史方法，未把配置入口推广到任意文件。
- `windows_hosts_windows.go` 对有启动器的请求只验证指定路径，失败直接拒绝。旧形式仅在完全没有附加启动器时使用。C# 同样走 `ExecutePhp` 的独立验证。PHP 角色约束仍为指定 ini 可读写、默认仅可读、直接 var/log 下 .log 仅可读或写空。Go 和 UAC 都核普通文件、最终路径和快照，写入只承认 changed/unchanged。超时不改用另一种方式。Rust 未确认写入标记按目标、角色、预期和内容区分，两个 CGI 共用同一目标不应允许相同写入绕过待确认状态。
- 兼容方向有别。新 Go 支持旧请求，仍需确认较早的开发版 v52 支持新参数。`health.ps1` 核对已安装文件与实例记录、协议及健康状态。未见用当前随包摘要强制匹配旧的同协议实例。若曾安装尚不支持 launcher 的阶段 v52，需在升级实测时覆盖。这是开发环境兼容风险，未见已正式发布的旧 v52 证据。

## 证据时间线与勘误

日志均为 `/tmp/flyhelper-<名称>.log`，仅计入日志实际覆盖的版本。当前工作区有并行修改，先前的通过不能归到稍后增加的断言。

|名称|补审核对结果|
|---|---|
|`php-red163`、`php-green165`、`php169`|第一次拒绝保存的多余受限读取已有红绿记录。首审封存时 169 仍在等待构建锁，现在 12 项通过，含普通二次尝试、禁用候选、观察和定位、拒绝保存、旧标识失效、UTF-16 保留。该测试用 macOS 的临时 CGI 和替身回调。阶段 173 后续改了回调参数，不能以这 12 项宣称已测多 CGI 筛选。|
|`wcmd-red166`、`wcmd167`、`wcmd168`|首开模板预读和按墙钟计数都有先前失败，168 六项通过。当前 `WindowsPhpProbe.tsx` 是单行模拟端口，`WindowsCommand.test.tsx` 使用 Windows 平台参数驱动正式 TSX。此证据不包含真实 UAC、Go 或 Explorer。|
|`nsh167`、`nsh170`|先前探针 row 缺 inPath、aliases，现已补。170 记录 checked 与 built flyenv-native，未再显示之前的类型错误。|
|`wire169`、`cross176`|协议检查拒绝漂移，匹配 84 个 DTO/枚举和 648 个模块方法。09:16 初读跨平台检查为等待锁，09:19 已显示 Finished dev，耗时 3m16s，有未用项警告。没有由此确认目标机运行。|
|`phpui173`|日志明确连接 macOS，8.3.32 与 8.4.23 通过私有 FastCGI、保留选择并回收。只能作为共享界面和 Unix 服务回归。|
|`ps176`|PowerShell 及 C# 片段编译、命名管道传输、签名、丢回执、40 个混合场景及 Go 三包有通过记录，Go 显示 cached。`verify-helper-windows.ps1:47–82,244–248,310–321` 包含临时目录实际 bin/x64、拒绝无效启动器以及签名 PHP 读写的参数断言。其中有多类业务，尚缺 Windows 文件句柄端到端验证。|

**首审数字勘误。** 此前记录 UAC 输入行上限 1500000 字符，当前 `broker.ps1` 的共享输入上限已是 8388608 字符。PHP 仍受 `HostsFile.cs` 单独的 1 MiB 正文校验约束，不能把共享管道容量当成 PHP 可写大小。初版的三参读、四参写仍为兼容格式，当前常规路径带相对启动器。

### 09:23 补核进度

`WindowsHelper-176` 仅显示 Rust crate 构建完成，`WindowsCommand-176` 当时尚无结果。较早的 `WindowsHelper-158` 有 17 项通过，包含选择后只调用一次模拟写、取消及丢失回执。不能替代新的 176 结果。阶段 177 的准备文件中可见 F5 按当前行传入 bin 并复核版本和目录、F8 用 splice 移除一个值的修改方向。该时间点对比仍未全部出现在工作树，`f5red` 也在等待构建锁，不能据此关闭。

### 尚需复验

- 真实 Windows 使用正常测试用户和两个同一根目录的 CGI。分别测方法未选、已确认 UAC、已确认 Helper、已提升、取消和异常回执，记录具体选择目标、请求的启动器、普通尝试、受保护正文次数和最终磁盘内容。
- 对日志分别测无配置、已打开后编辑指令、替换文件、元数据不可用、确认清空、另一个抽屉换目标和退出清理。定位、等待及取消不得新增后台写入。确认空结果和失败时是否产生额外权限请求。
- 同一版二进制和正式界面验证默认模板按钮、重复项勾选、无 ini 时的候选增删改，以及 Helper 报文和 UAC 正文边界。保留同状态两版 Windows 图。此前 macOS 和模拟 Windows 记录均不能替代这些结果。

## 阶段 180–186 定向补审

本节更新上文 09:23 的阶段结论。原版与 Rust 起点的 HEAD 保持不变。本轮复查了固定原版、相对起点的跟踪差异、未跟踪的 PHP 文件模块、授权协调器、桥和测试，以及下列现存日志。未运行编译、桌面应用或授权命令。F2、F5、F6、F8 的上轮反例均已有相应实现和定向证据。另存过滤和授权中断各发现一处缺口，已回查后续修订。其余 PHW 项、跨版本兼容及 Windows 实机缺口沿用上文。

### F2　清空确认后区分空、非空和未知

1. 原版 `src/render/components/Log/setup.ts:47–129` 清空成功后立即清屏，另从文件变更和手动刷新读取。新版 `crates/modules/php/src/windows/documents/observe.rs` 的 `empty` 为可选值。普通元数据可用时取真实长度。获取元数据时被拒的日志保留路径标记、`exists=true`，不发出 `empty` 字段。未配置、丢失或非普通文件返回缺省状态。观察不传正文，也不请求权限。`src/modules/PHP/{contract.json,Wire.ts}` 与 `VersionDocuments.tsx` 均保留字段可缺省的语义。
2. 普通清空经 `files.rs::truncate_log`、受限清空经 `documents/logs.rs::protected_log` 都返回清空后的光标。正式 Windows PHP 路径经 `Files.tsx → VersionDocuments → Log/index.tsx:89–187`。确认成功先用返回光标，在观察前取消强制重读。仅 `change.empty === false` 主动读取清空后已有的新正文。未知或已空时记下标记，下轮不变就跳过。手动刷新仍可再试。此前将未知当作非空的差异已修。
3. `WindowsPhpProbe.tsx` 在清空后返回只有 exists 与 stamp 的状态，第二轮观察写入 no-metadata。`WindowsCommand.test.tsx` 断言清空前后正文调用均为四次。覆盖稳定未知和此前拒绝、变化、手刷。没有实际关闭 Win32 目录元数据权限，也未覆盖清空后立即追加、时间精度碰撞或观察本身返回其他错误。元数据始终拒绝时，后台无法判别同一路径内容变化，仍需手动刷新。

### F5　同根不同 CGI

旧 `src/fork/Fn.ts:406–420` 确定安装根，`src/fork/util/Version.ts` 按启动器去重。同一 V 可保留多行。当前 `documents.rs::bin/resolve` 由所选 bin 或含 bin 摘要和版本的 kind 取行。`access.rs::fallback` 以这行的 bin 调用 `installed_row`，复验规范路径、指纹和依赖，并核对版本及 V。ini 与默认取文件上一级，日志取上三级。调用适配器时传原行的确切 bin。等待后再次走该检查。`coordinator/documents.rs::launcher_in` 再核父级和相对启动器。没有按 V 取第一行的分支。

`f5red` 在点 x86 时收到 x64。反例 `a_shared_php_ini_authorizes_only_the_cgi_selected_by_the_user` 建立 V 根和两个子目录共三条记录，对受限 ini 依次断言 x64、x86。绿色记录见下表。此例走 Unix 临时目录、CGI 替身和模块回调。默认与日志共用修正的转发路径，但未见同样的双行回归、等待中替换启动器或真实 Windows 双端文件打开用例。

### F6　只续接被拒步骤

原版 `src/main/core/AppNodeFn.ts:713–762` 只将 Windows 的 EACCES、EPERM 转给 `src/shared/WindowsPrivilegeOperation.ts:164–269`。后者核实范围、再试普通调用，仍拒绝且未提升才选择方法。两次均拒绝后，选择不会再触发一轮普通调用。现 `documents/access.rs` 保留作用域内两次普通业务尝试，`WindowsController.file` 不再重新执行传入函数。普通首次成功、第二次成功、冲突、已提交后读回失败、无适配器或已提升拒绝等边界未见本轮放开。次数统计按业务动作，不能等同具体句柄或系统调用次数。

|被拒的步骤|接续时核实的内容和返回值|
|---|---|
|`Next::Editor`|已有快照时只续接其写，打开文件时只续接其读。写保留文件身份、原摘要与已编码字节。两者均经 opened 更新版本并返回 ConfigFile。|
|`Default`|只续接选中行的默认文件读取，返回解码字符串。普通文件缺失的原路径仍可返回空值。|
|`Log`|再次确认缓存中的 kind 与路径。读取沿用原光标，清空保留原身份、摘要及空正文，返回 LogChunk。切换后旧目标不匹配就拒绝。|
|`Merge`、`Disabled`|保存禁用函数所需的重读若被拒，续读一次、核旧选择并合并。有变更才执行新的独立写步骤。若拒绝发生在写步骤，直接续写并返回布尔值。|
|`Restore`|无打开快照时先续交恢复所需的读，复核 revision 和格式，再走独立写并登记新快照。|
|`Final`|不再生成同一步的等待回调。分派前失去授权时终止。|

- `documents/resume.rs` 仅在未选定方法且适配器调用 suspend 时保留回调。路径、版本、参数及必要正文在 Rust 内保存。`coordinator/documents.rs::file_choice` 返回共用选择 ID、单次票据、操作名和路径说明。界面没有把正文、旧版本或新文件名作为续办参数送回。配置、日志、字符串和布尔值经同类 serde 序列化，与 `routes.rs:292–321` 和模块专属接口的返回形状一致。
- `windows_privilege.rs::select` 在设置写入后按选择 ID 确认。未指定 ID 的设置变更不能批准原文件。`coordinator/picked.rs::Selections` 将 16 字节随机数编码为 32 位十六进制票据，每个请求持有独立的 `Job::Document`。取消按选择或票据移除。未确认不能取出，同一票据只能消费一次。`picked/native.rs::resume_selected_file` 先经过应用关闭检查，再取出工作并释放协调锁，最后调用 FnOnce。即使失败或回执不明也不能再取。实际分派仍检查业务范围、方法、角色、已提升状态和串行租约。
- `Windows.tsx::ChoiceDialog` 的取消、关闭按钮和允许的 Esc 走同一个取消处理。`WindowsController.ts` 的保存失败或等待终止会拒绝未确认操作。文件包装器取得有效票据后，授权失败走 `resumeFile(ticket,true)`，批准走 `resumeFile(ticket,false)`。后者无回执或解析失败均不重新调用业务入口。`src/bridge/SelectedFiles.ts` 接 `ext/flyenv-native/src/lib.rs::resume_selected_file`，错误只在桥边界转换。没有为这条路增加文件选择器。
- `choosing_a_method_does_not_redo_the_ordinary_read_or_write_when_access_changes` 在读、写被拒后暂存回调，将临时文件权限改回可读写，再续办。两种情形均观测到 choice、dispatch，保留原磁盘内容并更新模拟结果对应的编辑版本。若重做普通读会得到原文，重做普通写会改盘。协调器另测选择前拒绝、取消旧票据、回执不明多取失败。界面探针中 ordinary 表示一次调用包装函数，无法单独证明 Rust 内部次数。其余续办分支主要有代码路径证据，尚未逐一实跑取消、恢复与写冲突。

### F6　中断时释放所有者

复核中曾见 `pause` 克隆整个 PhpModule。即便 php_access 只弱持有协调器，仍存在另一条强引用路径。`Access.control → picked.waiting → Job::Document → PhpModule.projects → workspace.windows.start → shell_access 捕获的 Access`。见 `composition.rs:109–113`、`composition/windows_projects.rs`、`windows_installations/projects.rs::with_windows_shell` 及 `coordinator/shell.rs:37–45`。普通取消或消费会拆开该路径，若退出前撤销未送达，仍可能持有项目和草稿。

阶段 185 的 `resume.rs::pause` 对 projects、files 和 access 均降为弱引用，各回调先 reopen。任一所有者已结束则报 expired，不进入分派。正常使用期间 `registry.rs::get` 缓存模块。新增用例构造编辑请求后释放 fixture，确认项目、文件状态均无法重新取得，旧票据调用返回 expired。此处确认的是模块释放，不能等同仅关闭抽屉就销毁注册模块。仍无真实强退、窗口切换、取消桥消息丢失和多页面同时申请时的端到端凭据。

### F7、F8　另存名称与重复勾选

- 原版 `PHP/Config.vue:25` 传 ini 给 `Conf/setup.ts:201–224`。建议名为 `apache-custom.conf`，筛选扩展名独立为 ini。上文只确认建议名。阶段 184 看到 `Files.tsx` 传 apache.conf 未传第三参，原生层会回退到 conf 过滤。后续已见显式传 ini，`ModuleClient.ts` 原样传递，`export_config` 在 Windows 用 stem 加 -custom 和原扩展名，筛选器取第三参。取消原生另存返回 false，不触发保存。模拟探针更新为核对 `export-apache.conf/ini`。真实系统对话框的最终显示、用户改名、覆盖及拒绝写入仍需实机核验。
- 原版 Vue 复选数组行为见上文 F8。`DisabledFunctions.tsx:128–138` 已按名称查首个索引，只移除一次。仍选中同名值时继续保持勾选。再次取消删除最后一个，重新选中则追加。模拟探针显式点击第二个 exec，未改先保存 `exec,mail,exec`，点击一次后保存 `mail,exec`。后两步仅代码核对。未见本增量将候选增删绑定成禁用项自动改写。候选存储损坏的兼容性差异仍在。

### 证据勘误与边界

以下均为只读核对的 `/tmp/flyhelper-<名称>.log`，截至 2026-12-28 09:53 北京时间。分组数字按各次日志记录，重复执行不累加。

|记录|核对结果|
|---|---|
|`WindowsHelper-176`、`WindowsCommand-176`|上文排队的记录已结束。前者 19/19。后者 5/6，PHP 用例有两个同名可点击节点且未指定位置。该失败只说明探针选择不唯一。|
|`f5red`、`f8red`|前者 0/1，出现 x64 与预期 x86 不符。后者已点指定行，0/1，保存轨迹从 exec,mail,exec 变为 mail，确认确有产品行为缺口。|
|`php180`、`cargo182`、`cargo183`|PHP 组各 14/14，含双 CGI 和权限恢复时不重做普通动作。后两次应用授权组各 20/20，含请求绑定和未知回执。|
|`WindowsHelper-182`、`WindowsHelper-184`|各 20/20。模拟首次选择、取消、首次错误与续写后回执不明均有相应记录。只模拟 TSX 与控制器，未接真实 Windows 文件。|
|`WindowsCommand-180`、`WindowsCommand-182`、`project184`、`WindowsCommand-184`|180 为 6/6。182 的 PHP 条目通过，整组 6/7，另一个 project profiles 探针五秒无渲染。后者单独 1/1，184 整组 7/7。184 仍只核另存名入参，不能证明 ini 过滤。|
|`nsh184`、`wire184`|前者有 flyenv-native 检查与构建完成记录。后者包含类型反例拒绝，结尾匹配 84 个 DTO 或枚举、648 个模块方法。未据此推断 Windows 原生续办端已执行。|
|`php185`、`cargo186`|应用授权组各 21/21，PHP 组各 15/15，含新增的释放后过期用例。其余混合组不作为 PHP 证据。|
|`WindowsCommand-186`、`cross183`、`cross186`|最新模拟界面 7/7，含更新后的 PHP 筛选参数、重复取消与未知状态观察。两次交叉检查日志均出现 dev 完成，仍有警告，未执行 Windows 二进制。|

**仍不据此关闭 Windows 验收。** 本轮没有 Windows 宿主实录，也未取得同版本、同数据、同尺寸及主题的 Windows 双端截图。优先以两个共用 ini 的真实 CGI 分别验证 UAC 和 Helper 的等待、关闭、修改文件、确认及取消，记录实际写入次数与最终身份。随后对日志清空、默认文件、禁用函数合并和恢复草稿重复这些反例，再检查系统另存框的名称和筛选。前文 F9 两层容量限制、旧存储差异与其他独立工作包维持原有边界。
