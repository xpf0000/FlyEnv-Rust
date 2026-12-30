# Windows 站点和 Tomcat 文件链独立补审

**OPEN。** 2026-12-28，`/root/consumers_post`。针对 [独立前审](helper-windows-service-pre.md) 与 [187–194 后审](helper-windows-service-post.md) 的 WTS-03、05、06、08、09 复查。已从正式入口追到文件、进程和证书库调用，增加了 Debian 隔离环境的真实系统信任及 Mac 双安装证据。Windows 没有原机、窗口同态或真实 NTFS、UAC、常驻 Helper 结果。下文将旧判断更正、代码修正与平台验收分开。

- 按 AGENTS.md、flyenv-migration 核两仓 `git status --short --branch` 和 HEAD。原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 干净。Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，沿用 `/tmp/flyhelper.start` 区分起点。原有普通配置、日志、托管目录、保存后重启和 Unix 受管实例等保护不删除。用起点 diff 和未跟踪文件一起核查，特别是 `src/modules/Tomcat/{Deployment,Files}.ts`、`documents/{observe,windows}.rs` 及子目录、`crates/core/src/files/windows.rs`、`coordinator/documents.rs`、PHP Windows 实现、Go 规则与测试。
- 以下原版路径 `C` 指 `src/render/components`，`F` 指 `src/fork/module`，`S` 指 `src/shared`。新 `T`、`H`、`P`、`A` 分别指 `crates/modules/tomcat/src`、`crates/modules/hosts/src`、`crates/platform/src`、`crates/application/src`。日志短名对应 `/tmp/flyhelper-<短名>.log`。本次只查实际源码、历史、指定日志，没有运行编译、测试、GUI 或系统操作。

## WTS-03　更正前次关于 #700 的判断

**不能按实际 Tomcat 端口与 Web 端口比较。** 前次把 `F/Host/index.ts:192–228` 的同协议比较简写为跨类型端口检查，容易推导出“同域 Web 80 + Tomcat 80 必拒绝”。此推导错误，现以实际 payload 更正。

1. `C/Host/Index.vue:328–334` 的 Tomcat 新增不传旧行。`Tomcat/site.ts:38–55` 深拷贝，缺 port 才给 `{tomcat:80,tomcat_ssl:443}`，编辑保留已有 port 对象。`Tomcat/Edit.vue:212,283–326` 仅取 Tomcat 列表，URL hostname 与同类规范名重名校验，表单不会补其他端口。`TomcatSiteController.ts` 深拷贝原样发往 `F/Tomcat/index.ts::saveSite`，继而 `Host.handleHost`。`F/Host/HostFile.ts` 读时解析原列表，不补全缺失端口。
2. `C/Host/Edit.vue:376–387,416–429` 普通新增默认含多引擎及 Tomcat 的完整字段，普通表单只比普通行。后端新增先查许可，新增或编辑再找既有 `!h.type || h.type === 'php'`、主名严格相等且 id 严格不等的行。只比较双方的 nginx、apache、caddy、frankenphp 回退 caddy，任一相等即冲突。双方 useSSL 均真才另比对应 *_ssl。既没有 tomcat 和 tomcat_ssl，也没有别名、跨协议配对或全类型禁重名。删除不走此门。Tomcat 专有验证、签发在其后。
3. 语义用例如下。表中同名指不同 ID，满足其余许可、部署和名称条件。这里只判断原版预检，实际起服务仍可能端口占用。

|场景|原版外部结果|
|---|---|
|完整普通行 + 新增同名 Tomcat，无论都用 80 还是 Tomcat 改 8081|普通行四项有值，Tomcat 对应字段均为 undefined，#700 放行|
|既有普通行缺 apache，新增同名且没有 apache 的 Tomcat|`undefined === undefined` 拒绝，即使两个实际 HTTP 端口不同。若只缺 frankenphp 而 caddy 已有数值，回退后这一项不相等|
|仅普通行 apache 为显式 null，其余完整，Tomcat 对应字段缺失|该项 `null !== undefined`，不能把 JSON 的 null 都当作未提供。FrankenPHP 自身才按 ?? 回退|
|普通行只缺 apache_ssl，Tomcat 同样无此项|两站均用 SSL 才因缺失相等拒绝|
|编辑旧 Tomcat 的 port 曾含 Web 字段，该字段与普通行相等|可拒绝，编辑仅改备注也会进同一检查。反向普通表单新增只筛已有普通行，Tomcat 不作为比较对象|
|Tomcat 同类不同端口同名，或快编跨组重名|同类表单与 `F/Tomcat/Site.ts` 对大小写归一后唯一性另有限制。`Tomcat/ListTable.vue:330–369` 快编比较全表精确重名，空或重名恢复旧名，其他字段若变仍可能送 edit|

**新版反查。** `src/modules/Tomcat/SiteValidation.ts` 与 `SiteRow.tsx` 分别处理同类、快编。`T/site/mod.rs::Ports` 只传两个 u16。`A/composition/tomcat.rs` 编码后送 `H/store/tomcat.rs::save_tomcat`，原始行中的 Web 端口仍可经递归 merge 保留。`H/store.rs::into_row` 对 Apache 等可选字段只在有值时写，旧客户端缺字段有实际可能。截止本次检查，未见这里完整模拟原 #700 对旧行的字面比较。若按序补判，需要对照库内原始列，不能由有默认值的 DTO、读取缺字段一律为 null 或 UI 快编替代。`H/store.rs` 普通 Web 既有检查还涉及别名、混合协议，属于独立现状。此处不建议削弱原有保护。

## WTS-03、05　签发意图、领取和共享修订

- **来源。** 原 `F/Host/Host.ts:95–117` 按开关、别名集合或缺对签发，`F/Tomcat/ServerXML.ts:272–290` 保存后整表和单独启动均遍历自动 SSL Tomcat，故编辑或删除 A 可以补签 B。原 `F/Host/SSL.ts` Windows 先查固定 Subject，缺才信任，再签叶。`C/Host/Tomcat/TomcatSiteSaveOperation.ts` 区分提交失败、已提交有警告、hosts 失败跳过重启和实际运行版本重启。
- **真实入口。** `src/modules/Tomcat/Sites.tsx` 新增、编辑、快编和删除均带 trustRepairs。非删除且当前自动 SSL 才带 trustCertificate。`H/store/tomcat.rs` 区分本次签发与其他登记实际补对，不能把普通 try_exists 访问错误视作缺失。`T/site/controller.rs` 先提交，释放动作与文档锁后按当前新签优先、否则获授权的首个补签项，调用 `Registry::trust_issued`。Windows 翻译为同一登记、类型、共享 revision、根指纹的单次票据，UI 经 `Hosts/SiteCertificates.ts` 处理。旧客户端不带选项、仅打开、手工或完整对复用无新签动作。保存成功后信任拒绝不重存，hosts 同步是独立结果，跳过重启时保留新登记。
- **启动。** `T/service.rs` 发布重整后只给该 Launch 留下实际补签 ID 和修订。监听归属达到就绪判定时以 bind_once 绑定 generation。`trustDeployment` 在 Running、同一代和当前 active 条件下取走一次，离锁后按同一登记重新核查。`Deployment.ts` 包装 control、startVersion、restartSaved。交互启动成功且页面有效才申请，关闭页面、停止及自动静默启动不主动执行。组冷启动与切换传交互标志，失败恢复不为老计划重新授权。选择 A、运行 B 的 restartSaved 保留 B 的 bin 与 generation，拒绝复用旧重启回执。
- **回读。** `Hosts/Module.tsx::workflow` 在尝试联动重启后于 finally 回读，JVM 已写入补对却启动失败亦可取新修订。`afterTomcatRestart` 修订相同保留原对象。修订变、普通 Web 行内容相同且无新 applyError 时保留原 applyError 和 staged，外部修改用新表。`Tomcat/Sites.tsx` 也只在仍为本页、仍持有本次修订时替换，失败单独报告。`tests/architecture/helper-tomcat.mjs` 有前后台意图、失败不重启、同修订、兄弟补签和外改断言。本轮未见窗口切换或连续保存的全路径实跑。
- **保护与差异。** 新版保存事务后或运行成功后信任，原版按每条签发前请求。取消后本地叶和 XML 可已存在，下一次正常复用不会补做授权。多站共用根只取一个 ID。后台静默是调用端限制，领取端核实的是运行代次和登记。默认用户目录限制、同名异证、按精确指纹复查等沿用前审，不能把 Debian 的真实成功等同 Windows 同名搜索、导入或拒绝。

## WTS-06　从 Windows 真实用户动作到授权

**普通权限是首选。** 原 `src/main/core/AppNodeFn.ts:700–774` 先普通文本打开或写入，Windows 只在 EACCES、EPERM 发送 tools/readFileByRoot 或 writeFileByRoot。`S/WindowsPrivilegeOperation.ts:32–68,169–213` 按 main 确认的根和动作重校验，用 Node 再试。权限拒绝才到已选 UAC、Helper 或首次选择，已提升时不二次提升。原 `S/WindowsHelperFallback.ts:1945` 取已验固定路径，Go `src/helper-go/module/tool.go:169,543` 还可能用缓存文件复制。原通用 IPC 能触及的范围比当前私有文件策略宽，不能借此解除已有文件、目录和数据保护。

**入口和名称。** `src/app/Composition.ts:118,142–145,194` 只在 Windows 把 windowsPrivilege.file 注入服务页和站点抽屉。`src/modules/Tomcat/{Module.tsx,Files.ts,SiteRow.tsx}` 以 documentTarget 的 server、web、consoleLog 或已登记的 site:id:name 发起标准 configRead、configDefault、configSave、logs、logClear。`A/composition.rs:111,792–808` 在真实注册时注入 tomcat_access，`T/lib.rs` 和 `documents/windows/{config,logs}.rs` 用同一模块实例的 ConfigProvider、LogProvider。documentState 用独立的 kind，拒绝额外 path 参数。无从 renderer 输入管理员路径或给任意目标继续写入的标准操作。

| 原版用户动作 | 当前实现与边界 |
|---|---|
| `C/Tomcat/Config.vue` 取当前 bin 的 base，两页均用 Conf。`C/Conf/setup.ts:105–175,275–337` 普通查默认文件是否存在，点击才读。打开编辑器不是保存 | 索引先从当前安装和目录身份生成。`documents/observe.rs` 仅读元数据、可取得的 ID、大小和修改时间，默认缺失或拒绝元数据时不使能，绝不替计时器申请内容权限。`Conf/index.tsx` 用 defaultAvailable，点击才读。默认是相邻 server.xml.default、web.xml.default，不自动生成、不写。揭示位置只校验文件再打开，不替用户请求内容 |
| 载入自选文件先 stat，超过 5 MiB 拒绝，取消无效果。默认和自选内容均成为比较文本。另存建议 apache-custom.conf，筛选 conf | `ModuleClient.configTools` → `SelectedFiles.ts` 和 `ext/flyenv-native/src/lib.rs` 独立原生选择器。普通导入及既有选中文件续作仍属选择器，未沿 XML 获得写权限。`Files.ts` 传 apache.conf，由导出器拼一次 -custom，后缀 conf。另存选中的目标有既有应用数据保护。未证实任意另存路径权限拒绝后可继续写，不应把原生导入续作当作另存提权 |
| `C/Tomcat/Logs.vue` Windows 页面打开时固定当地日期，非 Windows 是 catalina.out | `documents.rs::documents/pinned_console` 把 profile 标识和本地日期绑定为 kind，按这个日期读 catalina.yyyy-MM-dd.log。跨午夜打开的页面还指向前日。旧无日期键按当日兼容，错误 profile 和非法日期拒绝。可请求合规日期的本 profile 文件，不只限今天。服务自身另写的 catalina.out、localhost_access_log*.txt 不在此提权名单 |
| `C/Host/Tomcat/{ListTable.vue:276–285,Logs.vue}` 75% 抽屉，用 `vhost/logs/<name>-tomcat_access_log` | `SiteRow.tsx` 传登记 ID 和小写名，`documents.rs::log_target` 复读实表，要求仍为对应记录，再在 site-logs/ID 找最近合法日期的 `<name>-tomcat_access_log.yyyy-MM-dd.log`，否则取无日期 .log。未把旧固定名称强行解释成 Windows 日志轮转，实际路径和后缀有差异 |
| `C/Log/setup.ts:39–131` 文件存在才读，watch 更新，打开位置、手动刷新、清空各自独立 | Windows 服务和站点日志均经 `Log/index.tsx`。显式读或观测到变更才读内容，850 ms 轮询遇同一 stamp 不重复提示。读取失败可显式重读。只显示末段，清空需要确认及显示时的 cursor。已清成功先设空内容和新游标，后续元数据已知非空才再读。原版读非 strict，错误可能表现成空字符串。清空失败还有 fork/Tool 再试甚至吞错路径。新版保留明确失败和原内容，无此重放，确认及日志截断显示仍为差异 |

### WTS-06a　文件归属、普通重试与延迟授权

1. `T/documents.rs`、`base.rs` 用经过探测的分发版、bin、版本、base 和五个子目录身份绑定目标。默认 `tomcat/profiles/tomcat<主版本>` 有 base-owner 对应 webapps 身份。原生选择的其他 base 另在 bases.json 留存目录身份，不能与受管树和安装路径重叠。自选目录可走普通动作，不因此获管理员权限。站点日志的登记来自共享站点表，不依赖当前选中版本。更改站点、日志轮换和撤销安装须在各自边界重新判定。
2. `T/documents/windows.rs::FileRole::allows` 只允许 profiles/tomcat数字/conf 下 server.xml、web.xml 读写，两个默认只读。同 profile 的日期日志或 site-logs/数字 下合法访问日志可读、只能以空内容写。拒绝其他脚本、context.xml、非日期日志、父级跳转或其他数据根。`A/windows_privilege.rs::is_default_root` 还要求没有 FLYENV_POC_HOME，root 对应原用户 LOCALAPPDATA/FlyEnv-Native-PoC。`coordinator/documents.rs` 去 Win32 verbatim 表示，检查 proof 必须等于 root/tomcat，再判角色。实际选择目录或日志表自身的读取失败不会转换为对整个目录的授权。
3. `ordinary` 先执行普通动作，仅在 permission 且确属授权范围再试一次。重复拒绝后才可能 `after_denial`。链接、内容无效、冲突、缺失、系统非权限错误、已提升进程或隔离目录不应产生新选择。`crates/core/src/files/windows.rs` 对平台返回的人工 PermissionDenied 记 ownership，避免扩大操作。读取首次元数据也拒绝时可以尚无物理 ID，只凭固定目标和后续系统端句柄确认。写入不能靠此绕过打开时的 ID 与摘要。
4. `coordinator/documents.rs::managed_access` 无已确认方式时返回 windowsFileChoice，只有共享选择 id、单次 ticket、操作及净化所需原因。`components/FlyEnvHelper/WindowsController.ts::file` 等待现有选择器，持久化成功才取票。拒绝时撤票，已派发故障不再发原请求。`A/windows_privilege/coordinator/picked.rs` 共享选择的各份请求仍须各自票据。`picked/native.rs::resume_selected_file` 先取走票再释放协调锁，再执行原生闭包。业务目标、内容、修订及恢复步骤没有从 UI 重传。真正派发受 `Access::acquire` 队列约束，执行前再查偏好和关闭状态。
5. 等首次选择时不占用文件锁或强持有 Tomcat 实例。恢复后取弱引用、重新锁定并解析当时的 kind、role、root、path，比较可得 ID。改选安装、替换文件、撤销站点或出现更新的日期文件时不能把请求改投新对象。继续的是原拒绝步骤，已通过的普通阶段不重跑。若选择时无方式但保存前需要恢复编码，先恢复受限读取并核原修订，再普通保存，仍拒绝才请求受限写。已选方式直接执行时及恢复中仍持有该模块文件锁，不应把异步等待首个选择等同于整个系统授权期间不阻塞同模块。
6. **受保护写入。** Windows 修订由 kind、卷与文件索引、原始字节摘要组成，编辑表另留 BOM 和换行。保存前重新校验目标，server.xml 走监听约束，web.xml 走 XML 校验。普通保存先复核并在同目录临时替换，再读回新 ID 和内容。新回读失败用 readback 报错，不能转成再写。受限写端复验原文件和摘要，原生按 changed 或 unchanged 回执及已提交字节构造新快照，不额外读取一遍。无文件时不因打开 XML 请求新建。模板不改当前编辑修订。
7. **日志清空。** `files/windows.rs::log/clear` 和 `P/windows_private.rs::file_identity/selected_stamp` 用真正的卷号、文件索引、单链接与实际打开句柄核对，修正上次只看创建时间的问题。普通 cursor 校验物理对象。受限读 cursor 还含摘要，普通权限恢复时同样检查摘要。普通读成功而写拒绝则从同一 ID 取摘要。无 ID 的旧式普通清空仍可按原接口执行，但拒绝后不能升级为受限清空。正式两处页面均要求 cursor。不得将普通清空的身份限制描述成任意并发追加均会被拒绝。

### WTS-06b　两条 Windows 执行路径

**共同契约。** `P/windows_helper.rs::managed_document` 按读写选 tools/readFileByRoot 或 tools/writeFileByRoot。`helper-go/contract/helper-contract.json:78,150` 记 Windows 私有 Tomcat 变体。读为 path、固定 role、tomcat-v1，写为 path、role、Base64、24 位卷和索引与 64 位 SHA-256 的组合。Tomcat 不接受 PHP 的 launcher。升权侧不信任渲染器授权或任意可写目标。应用层管登记、已装版本、XML 语义和修订。执行端独立管账户根、现存路径形状、角色与读写、实际文件和原内容。后者没有再次读取站点表、验证 JVM、重新解析 XML 或取得调用方显示过的日志游标，不能把层间分工误作每层都做了全部检查。

**Helper 出口。** `P/windows_helper/{runner,health}.ps1` 做维护及健康检查、按预期顺序序列化、签名后送管道。`helper-go/main.go` 读三参、写四参转 checkedWindowsDocument，和系统 hosts、选择器、PHP 分流。`site_ca_windows.go::windowsDataDirectory` 取已认证桌面连接 peer.PID 的令牌，核对 ExpectedUserSID，取其 KnownFolder LocalAppData。`windows_tomcat_document.go` 对相对路径和日期、角色、读写形状复查。`windows_hosts_windows.go` 还走 `utils/whitelist.go` 的业务根、系统敏感文件、重定向等检查。打开现有目标，核验最终路径、类型、重解析标记、单链接、卷序列及索引。对写入再核摘要及规范 Base64，拒绝写非空日志。写回、截断、同步，失败尽力恢复。原通用两参写或单参读是其他旧协议，不作为本业务失败回退。

**UAC 出口与 198 定点修正。** 197 的 `HostsFile.cs::ExecuteTomcat` 在提升进程读取 LocalApplicationData，原用户 A 选择 UAC 后用管理员 B 的凭据，会以 B 的目录拒绝 A 的路径。已向主任务反馈。198 复查如下。

- `health.ps1::Get-FlyEnvIdentity` 取普通进程 WindowsIdentity。`broker.ps1::New-FlyEnvDesktopBinding` 在 RunAs 前取本地已知目录，核盘符、路径形状、与 plan.root 的关系以及 SID 格式，按固定脚本嵌入 local、sid、broker PID。角色对应的文档消息不能另设该根。`ActionPipe.cs::Authenticate` 在原进程按子进程所在会话、镜像和实际提升令牌核实连接，允许另一管理员账号。子端在已连接管道上用 GetNamedPipeServerProcessId 校验服务端与绑定 PID 相同且不为零。SID 来自原进程，并未把子端管理员 SID 当作原用户，也不能描述成对子端另开原进程令牌复核。
- `HostsFile.cs::ExecuteTomcat` 现收预绑定 local，核相对路径、合法日期、固定角色、只读默认和日志只许清空，再经 Checked 验父链、实际句柄、最终名、单链接、长度和摘要。只打开既有文件，失败尝试还原。ExecutePhp、ExecutePicked 一并使用同一桌面根，仍有各自 launcher、选择快照或预览约束。固定系统 hosts 不依赖这个角色根。
- `certificate.ps1` 仅导入才从绑定根构造固定公开 CRT，验证单个 PEM、DER 指纹、CN、自签发属性、用途和有效期，按名或按指纹纯查询不要求读本地文件。已提升的本地导入不用子管道。与 Go 的文件句柄检查有实现差异，不能把 C# 文档的每一项校验移述给证书脚本。脚本测试验证了目录和服务端 PID 选择，异账户真实 RunAs 未验。

**终态和可见边界。** `P/windows_outcome.rs` 对写入绑定根、角色、路径、修订和提交内容，拒重复进行中的同一变更。认证写回只认 changed 或 unchanged。读取只接受固定 ID 与有界字节，不能以布尔值代替实际内容。超时或无回执不自动重放。受限读写原文件及新内容有 1 MiB 上限。`health.ps1` 对签名后的整个请求又限 1 MiB，内容经 Base64 膨胀，约 768 KiB 的纯文本就可能无法经 Helper 送出，即使 XML 本身能通过 1 MiB 检查。UAC 和普通保存也不能由此推断相同边界。正在追加的日志在 C# FileShare.Read 和 Go FILE_SHARE_READ 的受限打开中还可能遇共享拒绝，需要在真实 JVM 运行时测试。对已有保护仅记录影响，不建议放宽句柄权限或更换授权方式重试。

### WTS-06c　载入后保存与权限触发

197 复现路径为打开 A → 点击不同的默认或自选内容 B → 不改文字按 Ctrl+S。原版 `C/Conf/setup.ts` 载入时更新 config.value 再 initEditor，保存比较相等即返回。初版 `Tomcat/Files.ts` 缺 compareWithImported，`Conf/index.tsx` 走 replaceDraft，以 A 比较产生写入、可能提权和重启。198 已设 `compareWithImported: true`，共用 `DocumentController.replaceBaseline` 以 B 为当前文本但保留 A 的磁盘修订，未改不写，继续改动才按 A 的修订提交。`tests/architecture/helper-tomcat.mjs` 增加选项断言。不得把早于此修改的 nsh197 当作该修正已验证。待在新窗口另验载入后不改、修改后保存、保存期间继续输入及重开页面。

`Module.tsx` 用 `list.saveWithRestart(files.save)` 先捕获所选运行实例。`ModuleInstalledItem.ts` 仅确认保存且修订变化后交 `ConfigRestarts.ts`，800 ms 调度、同实例代次、失败至多补试一次，切换选择或所有者失效跳过。原 `Conf/setup.ts` 在保存完成后判断运行状态，重启中的后续写有追加判断。新版先捕获实例并检查 generation，旧版的连续点击定时器和所有竞态未证明相同。配置成功、重启失败、授权拒绝均不应导致重写配置。旧模板或 XML 原生导入若编码不适合启动时 `read_source` 的 UTF-8 限制，编辑器可解码不代表 JVM 一定能部署。

## WTS-08、09　服务与 PHP 回归边界

- `T/service.rs::plan` 快照、启动前部署、配置读取和 CATALINA_BASE 准备仍用普通权限。服务本身不借 XML 授权启动，运行中只允许受管实例。默认控制台与站点日志身份检查的修正不会给 PID 注册、运行树、setenv 或修改安装脚本增加系统写权限。前审列出的启动条件、已有原厂式 XML、联接、Job、共享 PID 差异仍需 Windows 验。编辑器能提权读，不意味着普通启动器能读同一个受限文件。
- `crates/modules/php/src/windows/documents/{access,logs,resume,observe}.rs` 共用文件身份、普通写校验与受限执行。PHP 仍按经过验证的 php-cgi.exe 安装选 php.ini、只读 php.ini.default 和本人安装 var/log 中的 error_log。迟到选择按原安装、版本、角色和路径续作，合并禁用函数、默认文本、编辑器保存和日志清空分支分开。`src/modules/PHP/Files.tsx` 的默认、载入基线、另存建议名及 ini 筛选与 Tomcat 各自声明。普通读取、打开位置、默认状态查询不可顺带创建配置或触发授权。
- **仍需关注。** 本次检查时 PHP 的 observe 使用 `files::file_id(meta)` 加大小和修改时间，Windows 这里用创建时间。相同时间戳与等长替换可能无法在轮询时触发重新读取。实际读及确认清空使用新的物理 ID，旧游标不应改写替代文件。另请核对手动刷新、目录只读和切换安装。`F/Php.win/index.ts` 的 FastCGI 启动、worker 和停止不是这条文件链负责的业务。当前证据没有在 Windows 拉起 FastCGI，也不产生把普通服务改成提权服务的授权。

## WTS-12　回归证据与尚缺的原机复验

**历史约束。** 已核 `26f18f30` 的 #700、`f84aed13` 的 Windows 分流、`71fc75d5` 的 Tomcat 日期日志和 `ade8411f` 的清空路径。查 `043533fa41973ca81e9bb3863a99314fb637bbe3:scripts/windows-privilege-{choice,routing,edge}-test.ts` 中普通成功不查 Helper、含特殊字符与大内容、不存在直接 ENOENT、重新校验、首次选择等待与取消。旧测试查源未重跑。普通成功不经 Helper 的断言不证明受限大文档也能跨消息边界成功。

|指定证据|实际支持的结果|不能外推的部分|
|---|---|---|
|`ps195`、`ps198b`|固定名与指定 DER、错误和导入回查的内存证书库。PowerShell 生成操作编译回环、管道帧、签名与丢回执、40 个业务组合。ps195 另有三个 Go 包通过。`tests/parity/verify-helper-windows.ps1` 现有 Tomcat 角色和三参读、四参写、布尔假成功及丢回执断言。198b 记录原用户目录绑定、错误 PID 和错误根拒绝|198b 在 Mac 重写 Get-FlyEnvDesktopLocal 和 PID 查询做受控判断。Win32NT 条件内的原生 GetNamedPipeServerProcessId 分支、真实 UAC 和 Windows 服务未在此运行。未把聚合日志解释为逐个真实文件都已执行|
|`core196`、`php196d`|stage196 临时副本分别筛选 8、18 项通过。覆盖同内容替换、其他硬链接、已授权游标后普通权限恢复、PHP 指定 CGI、默认和禁用函数、取消、过期与后续保存|测试逻辑在 Mac 上运行，核心文件身份走 Unix 分支。不能证明 Windows 文件 ID、DACL 与 sharing 条件|
|`tc197d`|stage197 的 22 项通过。日期跨年、非法日期、跨 profile、角色、CRLF、普通替换、链接、轮转、取消登记、弱引用、过期配置，以及在 Mac 用真实 chmod 拒绝普通请求后用替身恢复|测试构造已验证安装，Broker 记录调用，恢复前改变文件模式。不能证明首次选择 UI、管理员令牌、标准用户目录、NTFS 访问和管道动作|
|`tcx197e`、`xapp197e`|stage197 临时副本 Tomcat 与 application 跨平台 dev 检查完成，有警告|未执行 Windows 二进制，也非 198 后工作区全量检查|
|`wire197`、`nsh197`|当前仓库 84 DTO 或枚举、650 个模块方法匹配并拒绝错误字段类型等漂移，原生扩展检查及构建完成。`src/modules/Tomcat/{contract.json,Wire.ts}` 包含 documentState、trustRepairs、trustDeployment|无对应 Windows 截图和真实交互，均早于 198 绑定及比较基线修正|
|`tomcat194`、`tomcat197`|当前仓库 Mac 实测 `crates/application/tests/helper_tomcat.rs`，194 一项、197 两项。临时安装和实际 HTTP，另选 A、重启 B、拒绝旧代次、停服后按归属释放。新增独立协议用例检验未选版本和任意 path 拒绝、无待修复时领取为空等|独立根，保存未要求系统导入。Windows 专属断言在 Mac 无效。documentState 的正常返回样本有默认值构造，不能当成实读成功|
|`suite195`|隔离 Debian arm64，GUEST_DONE status=0。签名端口探针和 HTTP 200，Tomcat 为 uid 1000、端口 86。`crates/application/tests/helper/linux_web.rs` 对 save、sibling、launch 各自验证系统锚点与 HTTPS SNI。删除 A 自动补签 B、启动补签后错误代次不生效、同代领取与再领、系统信任下 curl 不加跳过验证并核正文。日志有 ca-certificates.crt 聚合文件 rehash 提醒，三案均通过|验证 Linux 受限 Helper 和真实系统信任。调用来自正式应用路由的测试客户端，没有 Windows LocalMachine、Windows Job、桌面弹窗或用户点击证据|

**结案前操作。** 在 Windows 默认用户目录分别测 UAC 同账号、标准账号加另一管理员凭据、已选 Helper、已提升、独立根与外部 base。对两种 XML、两个默认、两类日志及受影响 PHP 文件逐项检查普通直通、无权限后首选与取消、共享选择、偏好变化、清空前后原字节、硬链接、换代、重命名、跨午夜、写入后丢回执、JVM 持续追加和大请求。保留用户与管理员两套目录的前后摘要，核对未操作的账号、文件及站点不变。按同语言、尺寸和主题补窗口步骤及图证。再测真实 Web 与 Tomcat 联动的失败回读及 #700 旧行矩阵。Windows 原机未验、旧路径和普通 Web vhost 范围差异继续开放，不能据此关闭完整帮助程序、PHP 服务或全站点迁移。

## 199–202 定点复审

沿用上述两仓起点。前文是截至 198 的判断，本节替代三个待验项。新增 `H/store/tomcat/ports.{rs,json}`、PHP observe 和下列两个探针均已按未跟踪文件复核。

**WTS-03，#700 旧端口反例已修。** `A/composition/tomcat.rs` 把单站校验交回登记事务。`H/store/tomcat.rs::save_tomcat` 先核修订、动作、ID 和新增许可，编辑先把表单的两个端口合入原始 port 副本。`ports::conflict` 比较主名、异 ID、普通行、同协议 Web 列，保留缺值、null、字符串与数字的区别、零和 FrankenPHP 双向回退。两方开 SSL 才查 HTTPS。冲突先于当前站校验、签发和发布，删除跳过。`Sites.tsx` 接 samePort 后按原中英文提示报错，编辑表单未关闭，busy 释放。原有 legacyReview 隔离仍生效。非规范 type、useSSL 字段的 JS 真值兼容未证明。

`tests/parity/verify-helper-tomcat-ports.mjs` 从固定提交抽取实际判断，18 行各测 PHP、无类型、同 ID、异名、Tomcat。90 次比较见 [Mac 记录](../evidence/macos/helper.md)，指定日志未含独立 Node 输出。`ports199b` 是 stage199 的 23 项 Rust 测试。仓库 `rs200` 中同表及登记测试均过，含正常同名增改、编辑旧 Tomcat 时保留 apache 参与冲突、普通行缺列时拒新增、冲突时不调用验证和发布且无证书目录、原表字节不变及允许删除。90 次比较只覆盖判断式。

**另见同类重名顺序差异，OPEN。** `F/Host/index.ts:229` 在 updateAutoSSL 前调用 `F/Tomcat/Site.ts:174`，按 trim 和小写拒同类重名。新完整表单已防。双击自动 SSL 的 bar.test 快编成另一登记 foo.test 的大写 FOO.test，`SiteRow.tsx:65–77` 精确比较后由 `Sites.tsx:360` 直接保存。`change.validate_edited_site` 只验自身，登记事务先走签发和兄弟缺对修复，再由 `T/site/mod.rs::prepare` 按规范名判重。依代码可先报证书错误。导入无根的旧登记还可能留下 `H/certificates.rs::initialize` 创建的本地根，临时叶随失败回收，不会提交登记或进入系统信任。建议在锁内过 #700 后、签发前判其他有效 Tomcat 的规范名，补拒绝时不创建根和不补签兄弟的测试。此项为源码推演。

**WTS-06c，默认文本基线在 Mac 实证。** `tests/ui/verify-helper-tomcat-documents.py` 用独立安装和配置，在 App.tsx 实窗从 Tomcat 进入 server.xml 和 web.xml。`xml202` 两项通过。分别载入内容不同的 .default，点保存并按 mod+s，未出成功提示，目标 inode、纳秒修改时间与字节不变。粘贴标记保存一次，内容为默认加单个标记。切服务页再返回，点保存无写入，另一 XML 与默认文件不变。已目检 `/tmp/flyhelper-xml202/{server,web}-loaded.png`，英文窗口对应页签、编辑区示例与脚本一致。未覆盖自选文件导入、并发输入、运行中重启、权限弹窗或原版同态。

**WTS-06、09，PHP 观测已修。** `windows/documents/observe.rs` 对可取属性路径加入 `selected_id`，`P/windows_private.rs::selected_stamp` 以属性句柄取卷号和文件索引，无正文、无提权。`rs200` 同路径等长同修改时间换文件的观测反例通过，非 Windows 走本机文件 ID。属性权限不足时仍可能漏报，需显式刷新。清空仍须校验实际读游标。

`rs200` 应用、核心、Hosts、PHP、平台、Tomcat 各 24、14、27、19、19、14 项通过。`nsh199` 检查通过。`tomcat199`、`tcs199` 各 2 项通过。`suite200` 隔离 Linux 上 86 端口 HTTP 200，保存、兄弟、启动修复后系统信任 SNI 通过。`x199`、`x199b` 为 stage199 交叉检查，含警告。Windows 原机及前文未覆盖的保护和流程差异继续 OPEN。
