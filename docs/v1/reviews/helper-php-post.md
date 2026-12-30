# Windows PHP CGI 文件与帮助程序独立后审

## 范围、版本和结论

按 [前审 PHW-01–09](helper-php-pre.md) 复核。原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。核对两端 HEAD、`git status --short --branch`、Rust 起点至工作区的差异及未跟踪文件。起点 `/tmp/flyhelper.start` 已列 PHP 扩展、发现、UI、Wire、抽屉和测试等改动，不能把整份差异归于本包。起点 PHP crate 仅 Unix，Windows CGI 发现、项目和 PATH 配套由前几个工作包引入。本包新增 Windows 正式文件消费者和受限文件传输。下文区分首轮快照、审查中出现的修订、既有保护及邻接功能。

**未关闭。** PHP 和 PHP-FPM 的 Windows 安装行都有源代码可达路径。配置、禁用函数和日志已接普通文件操作与限定的受保护分支。受限保存重复管理员读取已有红绿回归。初版存在定位提权、日志重新定位及重新生成、子目录 CGI、二次普通尝试、加载后直接写入等问题。首轮修订仅按实际代码和已有证据计入。Windows 宿主、两种授权端的真实应用回路和同状态视觉验收均未完成。

以下用 `P` 指原版 `src/render/components/PHP`，`C` 指其父目录，`W` 指 `src/fork/module/Php.win/index.ts`，`V` 指所点行安装目录。新版 `R` 为 `crates/modules/php/src`，`D` 为当前 Windows 用户默认数据根，`UI` 为 `src/modules/PHP`。源码行号对应初核时工作区，后续以函数名定位。本文只读交叉复核和查看既有证据，未代跑构建、UI、真实提权或任何系统写入测试。

## 需修复或复验的用户路径

|编号|触发与旧版依据|工作区行为、影响及处置|
|---|---|---|
|F1，PHW-01/04|只打开配置，不按“默认”。`C/Conf/setup.ts:108–128,297–313` 先看存在性，点击才读。|最初 `Conf/index.tsx` 挂载立即调用 `tools.defaults`，可先于主文件生成读取或触发多余提升。已见修订，`loadFile` 结束后经 `documentState` 只查 .default 元数据，点击再走 `defaults`。初始失败及新断言见证据表。仍需真实首开、生成失败、删换模板和拒绝读取验证。|
|F2，PHW-01/07|受保护日志首次读或刷新被取消，随后保持文件不变。原版 `C/Log/setup.ts:47–86` 文件变化才跟读。|最初 `Log/index.tsx` 每 850ms 无条件 `p.read`，即使光标相同也在特权正文返回后才去重。已见 `observe` 在读前比较路径、文件标记、长度和修改时间，失败也消耗本次变化，手刷另外执行。关注已有文件不变、真正变化、拒绝和主动再试各自次数。|
|F3，PHW-01/07|首次解析日志后用户改 error_log、删除 ini，或删 ini 后在禁用函数面板点保存。`P/ErrorLog.vue` 只定位一次，`P/DisableFunction.vue:476–488` 保存只重读已取路径。|首轮 `documents/{logs,observe}.rs` 的读取、观察、清空都再走 `log_path → ini_text → initialize`，可能切换到另一文件，删 ini 后轮询还会生成 ini 并更新 .default。`save_disabled` 同样先初始化才比较 previous，冲突返回前已有写入。须测已开的抽屉保持原目标且除首次取路径外不重新生成，失败保留现有默认。|
|F4，PHW-01|已确认 UAC 且普通读取被拒，成功读后点击定位。原版仅 `shell.showItemInFolder`。|`ModuleClient.ts:85,94` 经 `ext/flyenv-native/src/lib.rs:435–456` 到 `crates/application/src/lib.rs:624–638,669–685`，获取路径实际调用 `read_log` 或 `read_target`，会重新读取正文、提升或生成缺失的 ini。首次选择异常也未通过文件选择控制器处理。定位应只核当前合法目标和存在性，无正文读取或授权。|
|F5，PHW-01/03|扫描 `D/app/type/v2/sbin/php-cgi.exe` 后编辑 `V/php.ini`。`W:137,619` 目标由版本路径决定。|`discovery/windows.rs:195–205,271–314` 的正式规则和测试将 V 取为 v2。首轮应用协调器、`HostsFile.cs:81` 和 `windows_hosts_windows.go:52` 却均要求 `V/php-cgi.exe`。普通读取可用，受限路径失败。需核实 bin、sbin 及更深的已验证启动器，不能因兼容而允许随意指定父目录。|
|F6，PHW-01|第一次 EACCES/EPERM，短暂拒绝消失。原版 `AppNodeFn.ts:725,757` 后，`WindowsPrivilegeOperation.ts:164–269` 对通过边界检查的目标再试一次普通操作，仍拒绝才用所选方法。|首轮 `documents/access.rs::read_checked/save_checked` 一次拒绝直接 `fallback`。保存过授权方式会直接提升，未选择时先询问，再由 TSX 重入。后者不能代替询问前的普通复试。只适用于明确提交前的拒绝，不能重放已提交或结局不明的写入。|
|F7，PHW-04|加载默认或自定义以后立刻保存。`C/Conf/setup.ts:166–176,297–342` 以加载的文本更新比较基线，继续编辑后才写入。|共享 `Configuration.loadDraft → DocumentController.replaceDraft` 只变草稿，与磁盘基线不同即 dirty。直接保存会改写 ini 并可能提权。另存建议名用当前文件名，原版为 `apache-custom.conf`。这是 Windows 新消费共享逻辑带来的行为差异。|
|F8，PHW-06|无模板或普通读拒绝仍可维护候选。ini 中 `exec,mail,exec` 初开和未编辑保存保序。`P/DisableFunction.vue:274–285,430–436,476–488`。|初版整组 `ini_text()?` 失败会禁掉候选，TSX 还按 Set 去重。审查中已见 `FunctionList.iniAvailable` 将候选与可存性分离，TSX 保留选中数组并按名称及位置区分行，缺 ini 禁止保存。仍需核失败回退、重开、勾选重复名称及真实桥类型。|
|F9，PHW-01/08|受保护正文接近 1 MiB，切换不同的已选授权方式。|Rust、C#、Go 都限制受保护文件为 1 MiB。Helper 另受 `main.go:743–757`、`health.ps1:124` 整个签名请求 1 MiB 上限约束，约 768 KiB 正文经 Base64 加外层 JSON 已超限。UAC 走单独 1500000 字符行上限。须按实际边界提示，保留协议限制，不能借失败切换凭据或方法。|

## 双向核对

### PHW-01　普通操作、授权和回执

- 来源为 `src/main/core/AppNodeFn.ts`、`src/fork/Helper.ts`、`src/shared/{WindowsPrivilegeOperation,WindowsHelperFallback}.ts` 和旧 Go 的两项文件方法。普通优先，权限错误才进入分流。旧版读错误有降为空串的路径，写失败不能显示成功。现有 Rust 保护在读取失败时拒绝覆盖。初次禁用函数解析、日志读取 ini、初始化模板、候选列表存储都不应获得提权。
- 正向追踪 `composition.rs → composition/windows_projects.rs` 注册 `Projects<Php>` 外层 `windows::PhpModule`。经 `application/routes.rs` 标准 config、logs 与 `UI/{Wire.ts,contract.json}` 专属操作进入 `R/windows/documents.rs`。项目用的其它目标继续交给 workspace。Windows 不允许选择 fpm 文档。命中已核实 CGI 才可由 `Projects::installed_row` 重检规范路径、指纹和依赖。键含 CGI 路径摘要前 16 个十六进制字符、版本和角色，不接受渲染端自报的 ini 绝对路径。不依赖同目录一定有 php.exe。
- 反向追踪 `documents/access.rs` 先检查归属、文件、大小，`windows_private.rs` 检查句柄、非目录、非重解析点、单链接及卷号和文件编号。拒绝合成的非法身份错误不能经该分支提升。仅 `permission` 且在受管 app 子树内才可尝试 `windows_privilege/coordinator/documents.rs::php_access`。隔离根、外部安装和已提升进程不获此授权。限定 ini 可读写、默认只读、直接 `var/log/*.log` 可读或写空串。比原版业务根 D 更窄，合法的自定义安装仍限普通权限。不能把选择文件、设置 error_log 或选择版本当作资源授权。
- 选择提示只给动作与目标。共用 `Coordinator.choice` 和有序租约，持久化确认后才恢复，`WindowsController.file` 只识别派发前的两类文件选择，其他失败、取消或结果不明不会自动重放写入。首次选择会重新调用上层业务操作，选择弹窗去重并不意味着多个请求只发生一次读写。多页并发、等待时切换路径或方法和关页后的结果仍待验。
- 受限读取返回 24 位十六进制文件标识及 Base64 字节。写入附打开时身份、原始字节摘要和新内容。`IniRevision` 保存身份、摘要与编码换行，现用会话避免为一次受限保存再提权读取。恢复会话没有快照时重建并核 revision。正常保存经 `save_private_config_bound` 防止已知冲突，写后直读失败不重复提交。普通大小限制沿用 8 MiB，受限上限另见 F9。
- `platform/windows_helper.rs::managed_document` 复用有界文件传输。`runner.ps1 → broker.ps1 → child.ps1 → HostsFile.cs::ExecutePhp` 用经认证的原用户 UAC 管道传固定动作。C# 从 LocalApplicationData 独立求根，拒绝设备名、冒号、歧义路径、重解析点、多重链接和最终路径偏移。Go 侧 `main.go:468–506,816,872–890,931–945` 经过客户端检查与签名验证，`health.ps1:100–125` 的参数顺序包含路径、角色及读标志，或内容与预期版本。三参数读、四参数写交 `checkedWindowsDocument`。旧一参数读、二参数写和 hosts 两个变体未替换。
- Go `site_ca_windows.go::windowsDataDirectory` 复核管道客户 PID 的令牌 SID，取该用户 LocalAppData。`windows_document.go` 限角色和相对路径形状，`windows_hosts_windows.go` 另用 whitelist、已存在句柄、最终路径、单链接和摘要校验。两端都只改已开文件，失败尝试恢复原内容，不允许写默认或向日志写正文。Go 的路径形状测试只验证第一层规则，不能证明客户令牌和最终句柄验证运行成功。
- 两端已确认更改或无需更改才返回成功。PowerShell 的签名拒绝仅在明确未执行时按既有逻辑重取一次。未确认写入由 `platform/windows_outcome.rs` 按根、角色、路径、预期及内容登记，同一请求换授权方法仍共用记录。落盘后由本次写入值构造返回，未独立从磁盘再次验证受保护结果。普通文件公用 `files::file_id` 在 Windows 取创建时间，普通日志光标并非卷号与文件编号，不能从 macOS 换名测试推定 Windows 同创建时间轮换已覆盖。

### PHW-02　入口与 UI

`P/{Index,VersionActions,List}.vue`、`C/PHPFPM/Index.vue` 对应 `UI/Module.tsx → ServiceManager/CommandModule.tsx → UI/Files.tsx`。两个侧栏入口共用 php 实例和扫描。PHP 项目之后为服务，FPM 以服务为首项且不显示备注。`CommandMenu` 进菜单刷新 PATH，点击行开目录、配置、禁用、错误日志，再接 PATH 和别名。Windows 的 `dialogs(false)` 排除 Unix 池配置、常规 FPM 日志与慢日志。禁用函数可在同一行叠开配置，返回保留面板。目录和标题绑定点击行。配置与错误日志右侧 75%、55px 标题条、遮罩不关闭，禁用函数有独立顶栏保存和关闭阻断。原版右侧 padding、返回 hover、标题及文字像素尚无 Windows 同环境配对截图。

原版扩展页内的配置入口、扩展菜单、FPM 独立服务列、FastCGI worker、重启、版本管理及删除等属相邻功能，当前 Windows 这条菜单没有完整复刻。Windows 的 FPM 别名只显示本地表，没有提供真实 FPM 服务管理。不可据本包认定所有共享入口或重启动作完成。`FrankenPHP` 原有专属模板与缓存也未由本包覆盖。

### PHW-03 至 PHW-05　生成、编辑和常用设置

1. `W:122–237` 与 `R/windows.rs::initialize` 均复用已有 ini，缺失优先 development 再 production，模板读取失败不以其它模板掩盖。仅首次替换 extension_dir，按存在性追加 DLL，xdebug 单独使用 zend_extension。独立提取核对两份有序数组，35 项相同。CA 仅使用现有或内置文件，`git hash-object` 与旧版 `static/tmpl/Windows/cacert.pem` 的对象均为 `0bf312fe5cc8c49d1791c220e13e1b7cf21539e9`。六项初始化依次为空、120、120、256M、200M、200M。主文件先发布，默认后发布。后者失败不会回滚已存在的主文件，重新打开也不补齐默认。
2. Windows 初始化在模块自有 `D/php/CA`，原版为 `D/server/CA`。常用设置和模板应引用同一真实文件。开配置单独发 `initCaCert`，不等待，旧版吞异常，新版会提示失败。无证书下载或系统信任写入。分类缓存从旧 `php:K`、裸 K 路径的 ConfStore 改为按可信行重新定位，其中 K 是 phpBin 或安装路径。现有缓存删文件不重建的旧版分支未完全保留。正常扫描不创建 ini，加入 PATH 后才有独立初始化，失败不应撤销已经提交的 PATH。
3. `VersionDocuments`、`Configuration`、`DocumentController` 维护每行草稿。干净抽屉重开读取，脏草稿保留，刷新确认丢弃，异步导入守护当前编辑会话。缺失和读取失败不会当作空白文件覆盖。旧版自定义文件有 stat 和 5 MiB 限制，普通读取失败若在合法业务根仍可能走 Helper。新版原生选择器走 `import_config_snapshot` 普通读取，不提供该提升。另存为走现有 8 MiB、根内禁写及覆盖检查。保留这些限制，未开放任意对话框路径的特权写。旧版在保存后仍可能按当前选中行重启，Windows 这里没有对应运行中的 FPM 服务。保留版本绑定，不模拟跨行重启。
4. `P/Config.vue:105–372` 与 `UI/{Ini.ts,PhpSettings.tsx}` 及 `Conf/CommonFields.tsx` 对照，17 项默认值、Off/On、0/1、三项文件选择、PHP-CGI 和两个 CA 分区、2 至 5 列布局有实现。旧版 500ms 防抖重新序列化整组，新版 TSX 逐字段改草稿，按节名保护其它指令、复杂引号和注释，保留 BOM、编码和换行。无后台直接写盘。重复键、跨节、即时保存、含引号或带空格的路径仍需在真实编辑界面复验。

### PHW-06　禁用函数

- 将原版 `P/DisableFunction.vue` 初始候选与 `R/disable-functions.txt` 逐项比对，169 个函数和顺序相同。新版 `R/disabled.rs` 经受管偏好保存在共享的 `disable-functions.json`，不按版本拆分。原 localForage 的既有自定义内容未见迁入依据，候选文件异常时新版会报错，旧版读取失败仍可使用默认值。
- `ini::directive` 优先 [PHP]，空值也覆盖顶层。逗号切分、去空白、丢空项。勾选在前，剩余候选按原顺序。双向包含、不区分大小写的搜索已实现。新增、改名、删除只更新候选，校验标识符、严格大小写去重、原名不变关闭。ini 独有名的编辑和删除点击无动作。旧版改名先变视图后回滚，新版等待存储成功，失败保留原数据。共享写入带 previous 比较，两安装同时修改不能默默覆盖。
- 顶部保存重新读 ini，保留其它字段，比较先前选中集，修改有效键，更新失败一律不关闭或误报成功。单独保存候选不触碰 ini。只在保存时，重读和写入可各自遇到权限拒绝，两次独立需求不同于配置保存无故多读一次。原版初次拿不到路径保存直接返回，新改动把顶部保存禁用。普通失败仍可维护候选和嵌套打开配置。

### PHW-07　错误日志

`W:240–253` 的初次定位为普通权限，实际日志读取和清空才能在范围内请求权限。现有 `documents/logs.rs` 对 error_log 先查 PHP 再顶层，不依赖 log_errors。空配置不构造伪默认文件。传入目录必须是 V 私有 var/log 的直接 .log 文件，相对路径按 V/var 解。外部、跨安装、上溯及脱离身份的目标不开放。保留现有数据隔离，旧版配置原字符串可指向的其它位置因此不全可用。

普通增量读沿用光标和尾部显示上限，受限读从有界全量快照构造带身份和摘要的光标。无确认的 clear 拒绝。已有用户确认和代次保护继续生效，清空只截断，不删除。权限切换、轮换与日志追加可能产生冲突，用户应看到失败。原版 Windows 失败后另发的 Tool.win 缺失方法没有被当成第二次提权能力。未核实真实 Win32 文件占用、文件系统时间精度、重命名并发、清空成功后自动刷新会否再弹 UAC。

## PHW-08/09　现有证据能说明什么

下表均指本次读取的 `/tmp/flyhelper-*.log`。代码在并行修订，不能将先前日志套用到稍后新增的断言。

|证据|核对结果及边界|
|---|---|
|`php-red163`、`php-green165`|红例断言实得 read、read、write，应为 read、write。绿例 9 项通过，含恢复会话 UTF-16 LE/BE 和 CRLF、拒绝保存使用已有快照、CGI 更换、普通日志确认与轮换、禁用函数合并。测试仅在 macOS 创建模拟 CGI 脚本和临时目录，chmod 拒绝与受保护回调替身不能证明 Windows ACL、UAC 或 SYSTEM 结果。|
|`wcmd162`、`WindowsHelper-158`|分别 6 项、17 项通过。前者 PHP 用例通过 `WindowsPhpProbe.tsx` 直接装配 `windowsPhpFiles(port)` 及单行假 provider，覆盖禁用函数嵌套配置和日志入口，排除三项 Unix 操作。后者控制器覆盖首次选择、取消及不确定回执不重放。均未在 Windows 宿主联测两个侧栏、安装扫描、授权控制器和文件读写。|
|`php-go153`、`ps159`|Go 主包、module、utils 通过。PowerShell、.NET 测试中有 40 个混合业务和维护场景。`verify-helper-windows.ps1` 检查 C# 相对路径、签名 PHP 读取和写入参数顺序、管道与不确定回执。真实 Windows 句柄、目录令牌、UAC 及 Go Windows 构建标签内实际 I/O 不能由此证明。|
|`cross165`、`wire166`|交叉编译日志显示 flyenv-php 和应用检查完成，存在警告。协议检查拒绝漂移，匹配 84 个 DTO/枚举和 648 个模块方法。仅对应当时版本。|
|`phpui165`、`php-ini-159`、`php-visibility-159`|桌面脚本末尾确认 macOS 两个 FPM 版本 8.3.32 和 8.4.23 的 FastCGI 及释放。对照 `verify-php-fpm.py`，有嵌套配置、跨行禁用函数不串写、常用设置等断言。抽查 `/tmp/flyhelper-phpui165/php-disable-ini.png` 可见 8.4.23 的 macOS 用户目录、右侧抽屉及工具栏。设置、可见性脚本各有 PASS。只能说明原有共享 UI/Unix 业务回归，缺同状态原版 Windows 对照图。|
|`wcmd-red166`、`php166`、`wcmd167`、`wcmd168`|先有 `default-read php:ini` 的失败轨迹，Rust 回归 10 项通过，含观察不读受保护正文。其后 TSX 的日志定时断言曾实得 4、预期 3，后续 6 项通过。当前探针区分未变、拒绝后未变、实际变化和主动刷新。新增 F7/F8 的具体断言在初审期间仍有调整，需按对应版本重核。|
|`nsh167`|类型检查失败，`WindowsPhpProbe.tsx` 的行缺 Installation.inPath 和 aliases。上述 UI 测试运行成功不能证明此类型错误已消失。|


### 初审核对期间的修订快照

表中 F1–F9 记录的是发现时的行为。以下变更在初审结束前已出现在工作区，不能将旧问题直接当作修订后的失败，也不能把新源码视作已经跑过新反例。

- F1/F2 已增加普通元数据观察，未变化时跳过正文。清空回执带光标且元数据确认空文件时，复用光标而不再读正文。F3 的正式 TSX 已在选取日志时传 `errorLog: true`。Rust 仅在选择时生成或定位，缓存该行的路径和标识，观察、读取、清空按标识取固定目标。旧调用兼容分支只普通解析。禁用保存也移除了再次生成步骤。后续要检查同一行再次选取另一日志导致旧标识冲突、切换安装和清空后的刷新。
- F4 已见 `AppContext` 改走 provider 的 `config_path_for_reveal/log_path_for_reveal`，Windows PHP 实现只校核所属路径。F5 三端改为接受 V、直接 bin 或 sbin 下的 CGI。若 PATH 指向 `V/bin/x64/php-cgi.exe`，当前安装根算法仍取 V，而这三项不含更深目录。保留为范围差异，不能靠递归寻找任意同名文件扩张授权。
- F6 已见 `ordinary` 在范围内权限拒绝后再尝试一次，未允许提权的初取分支仍直接普通读取。F7 已见 Windows 专属 `compareWithImported/replaceBaseline` 和建议名覆盖，保留原文件 revision。F8 当前代码保留选中项重复和无 ini 时的候选。F9 已见 PowerShell 超限消息明确指出编码后请求的 1 MiB 限制。以上仍需相应版本的工作流和边界回归。
- `nsh167` 指出的样本字段已见源码补齐。`go169` 显示 Go 三包通过及 x86-64 Windows PE 构建，`ps169` 有 40 个混合场景和安装器回执通过记录。二者都没有在真实 Windows 上执行本次受限文件流程。封存时 `php169` 仍显示等待构建锁，不计作通过。

### 补审所需的最短核验路径

1. 复查 F1–F9 当前生产代码、新增未跟踪文件及相应红绿断言。对同一修订重核桥、类型、Go Windows 构建、PS、Rust 和 NSH 结果。
2. 真实 Windows 普通账户、新建隔离测试资料及专用默认根样本。分别从 PHP、PHP-FPM 打开同版本不同路径行，覆盖直接 CGI、bin/sbin、无 CLI、无模板、只存在 production、模板或 CA 失败。比较两版相同语言、窗口、菜单、配置、禁用、日志及授权状态截图。隔离根不应提升。
3. 每条受限路径记录普通尝试、首次选择、UAC 或 Helper 调用和最终文件身份/内容。覆盖仅第一次拒绝、持续拒绝、拒绝后取消、已提升仍拒绝、共享锁、不可确认回执、长度边界、空文件和替换链接。核对定位、后台观察、关闭和未编辑保存不得带来额外写入或请求。
4. 抽屉打开期间删除 ini、替换 .default、改日志路径、轮换同名日志，再取消或确认清空。复验重复禁用名、共享候选失败和空候选持久化、嵌套编辑冲突、两个版本与两个抽屉同时等待。完成上述缺口前不作 Windows 一比一通过结论。
