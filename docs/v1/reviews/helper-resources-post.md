# 帮助程序受保护资源独立后审

## 范围、依据与结论

**OPEN。** 本次复核站点 CA、受保护文件、系统 hosts、数据目录、PHP 与相关协议。普通站点在三个平台已有显式保存后的信任路径。Tomcat 签发后的系统信任、Windows 其他文件在访问拒绝后的授权回退及原机验收仍有缺口。不能据此宣布帮助程序、站点、PHP 或涉及的各工具完成一比一迁移。

- 按[受保护资源前审](helper-resources-pre.md)的 CA-01…04、IO-01…05、PHP-01、RPC-01 独立追踪。原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，2026-12-28 的在改工作区。原版路径通常省略 `src/`，Vue 页面省略 `render/components/`，原业务省略 `fork/module/`。下文行号为本次取证位置，可按符号复核。
- 两仓核对 HEAD 与状态，原版固定提交查正文、分派、历史和测试，Rust 用 `git diff a8715b64` 并逐一打开未跟踪的证书、Windows 权限、Windows 文件、Linux 接入和测试源。`/tmp/flyhelper.start` 111 条，SHA-256 `db4b2c323675798b948d5882a7c14ae4aa5a5d73e365aef288d4963957c70c46`。桥契约、Wire、Conf、Log、PHP 扩展、Hosts、Tomcat 和 LanguageProjects 等已有脏路径。名单不能还原各自起始内容，仅按可定位的接入点判断，不把整份改动计作本轮成果。
- 复查证据来自主实现者的测试日志和现有证据目录。本后审未运行构建、GUI、安装、系统读写或授权。独立的 PowerShell 项目安装、环境变量、进程工具、安装控制器另审。Linux 服务、开关和启动关联见[业务消费者后审](helper-consumers-post.md)。本次只追到这些入口实际调用的资源边界。

## CA-01 普通窗口、确认和提示

原版 `Host/Index.vue` → `Host/Edit.vue:1–36,182–245,705–789` → `render/util/Host.ts`，Tomcat 另见 `Host/Tomcat/Edit.vue`。新版 `src/app/Composition.ts` → `src/modules/Hosts/{Toolbar,Page,Module}.tsx`。核实普通新建的 SSL 与自动开关初始均关闭，开启 SSL 后才显示自动选项和端口，手动证书对仍须填写。`Page.tsx:505–573` 保留右侧 500px 窗口上限、遮罩不关闭、返回/标题/保存、忙时禁用、滚动内层 p-3 与 p-5。`supportsAutoSsl` 已与 Caddy 的平台条件分开，Windows 显示自动选项。Tomcat 自有表单不带问号。普通新建未选 PHP 的二次确认在现有正式接线仅限 Mac，旧业务的确认及目录等待不能由控制器夹具推至所有平台。

- 原版 `Host/SSLTips/index.vue` 仅复制或定位，不执行命令。新版 `SiteSslTips.tsx` 仍是 12px 问号、上方最大 480px 浮层和两个小按钮。保留起点的固定浮层、复制路径及 Mac 诊断。`SiteCertificates.ts` 分流 security、certutil 和两种 Linux 工具的剪贴板文本。Linux 目标补齐 .crt，含空格和引号的路径作为单个参数。此修正与原复制文本有别，原版实际安装使用固定 crt。Windows 使用盘符路径。未增加自动执行剪贴板脚本。
- 原版文件定位与复制可在根文件生成前操作。新版 `Module.tsx:289–303` 先取 `siteCertificateAuthority`，显示文件走 `certificates/reveal.rs`，限现有受管公开根。Windows 用资源管理器选中，Linux 打开目录，不能保证选择到文件。诊断、无根时的反馈和非 Mac 简化说明 `lang.ts:25–29` 与原版仍有差异。`trustSaveFailed` 原先跨平台误报 Mac 且建议重存，已改为已保存、未确认信任、从问号找根或复制命令，两种语言都已检查。
- `Module.tsx:186–223` 通过普通新增、编辑、快速编辑和 park 的 register 指定 `trustCertificate`，条件为 SSL 和自动均开且该平台有接入。授权结果与站点快照分开，注册成功后更新列表并处理 DNS。Linux/Windows 普通保存异步发起同步，Linux 缺 Helper 时仅提议维护，不重存、不重放导入。Mac 原有等待及 Tomcat 运行态处理另有顺序。原版普通页对错误字符串仍可能关窗，新版捕获异常后留错。本轮未见新版三平台 SSL 开关、浮层、文件缺失及失败后窗口的成套同状态截图，源码结构与控制器断言不能证明视觉相同。

**既有 Mac 验收边界。** [自动 SSL 与系统信任](../evidence/macos/hosts-ssl-dns/README.md) S1–S3 对应 `c3ed971c`，本次重算 17 张 PNG 摘要均相符。旧报告有 1200×800 英文浅色、800×800 中文深色的 Vue 和原生表单、说明对照，记录 480 宽和 44 行距及中英文换行、文案差异，也有一次真实图形授权和 Chrome、443 验证。旧 S2 还明确覆盖升级前已签但未受信的站点。旧 `store.rs` 在 Mac 保留受管叶时也可指定根，此次依原版收窄为新签，原样重存不再有该补救效果。`docs/v1/migration/site-certificates.json` 中既往实测不能覆盖此变化或新增平台。

## CA-02 触发面与归属

| 用户动作 | 原版依据 | 现状和边界 |
| --- | --- | --- |
| 自动新增、编辑、切换模式或域名 | `Host/Host.ts:95–117` 仅双开后按原自动值、主名与别名集合、证书/密钥字段及文件缺失决定。无变化不查询 | `crates/modules/hosts/src/{store.rs:1022–1109,1226–1255,certificates.rs:189–264}` 以已存记录核对外部对、归属和名称。仅有新暂存受管叶才能指定系统信任。此次复验已移除普通复用时的重复查库。手动对、旧客户端无显式请求或无变更均不导入。仅清空编辑草稿的 cert/key 未必重新签，实际取旧记录 |
| park 和同一根 | `Host/index.ts:72–249` 父站后一级子目录，独立 ID，跳过同名，子站可有失败后部分副作用 | 新版以一次保存为单位，暂存到注册成功，最多选一张新受管叶。外部父站不授权，新签的受管子站可指认根。原版逐叶排队查询、个别子站失败可留父站的结果不等同于整次提交。测试仅覆盖选择和身份等分支 |
| Tomcat | `Host/index.ts:229–236` 单独更新，`Tomcat/ServerXML.ts:276–288` 再核，`Tomcat/index.ts:278–307` 快照、恢复和按拥有者清理 | `Composition.ts:138` 的替代页仅 Mac，`src/modules/Tomcat/Sites.tsx` → `crates/modules/tomcat/src/site/controller.rs` → `crates/modules/hosts/src/store/tomcat.rs:114–146` 生成 `LeafProfile::Tomcat` 后保存路径，未见把新叶交给系统信任。全新根可能只在本地可用。`crates/application/src/composition/tomcat.rs` 的 release 走 `release_tomcat_leaf`，核 revision、其他引用、代次与私有文件后仅删受管叶、密钥和标记。写 hosts 失败保留站点、阻止随后重启的顺序须单测，不可由普通页成功代推 |
| 非交互和工具 | `main/core/MCPTools.ts` 默认双开，可覆盖。`Host/Task.ts` 示例关，phpMyAdmin 依已有根。`AI/Task/CreateSite` 默认关。`MkCert/MkCertStore.ts` 跳过成对者。`Tools/SSLMake` 仅文件 | `crates/application/src/composition/mcp/sites/fields.rs`、`src/modules/Hosts/MySQLSite.ts` 有默认或根判断，未见同样的显式信任请求。`composition/mkcert.rs` 关自动、保留提供的证书对。原版部分非交互路径也会经过信任步骤，Rust 保留仅显式 UI 保存可申请的既有保护。不能为对齐自行让 MCP、启动、诊断、导入或单独制证触发授权 |
| 删除、重建和故障 | 原普通增量与重建顺序不同，重建可先清旧 VHost 和 CA/id。删除依次清四类 VHost，尽力清叶目录，不卸系统根。`initAllConf` 不签发 | 新版注册后另做服务 apply，受管代次、失败回执、引用及旧文件保护沿用 Rust。不能将一次信任成功推断为四类 VHost 顺序、清理与回滚均等价。未发现删除站点即删除系统根的新动作 |

## CA-03 签发、错误和历史回归

原版 `Host/SSL.ts:19–199` 的顺序是单队列等前项结束，按需生成根，按固定名查库，缺失才导入，然后删除旧叶目录并签发。命令 cwd 独立。缺期望 crt 返回 false，普通站点可能关闭自动开关。Unix 和 Windows 类型化授权异常上传，Windows 另有普通异常返回 false。旧 Mac 回归要求拒绝后留根且未签叶，再次操作复用根。依据原仓 `26f18f30`、`f84aed13`、`96a8f0bf`、`02efa6f5` 与删除脚本前 `043533fa41973ca81e9bb3863a99314fb637bbe3:scripts/macos-certificate-trust-test.ts:84–123`。Tomcat 清理历史另见 `361e0a02`。

- Rust `module.rs:270–325` 持有变更锁，`certificates.rs` 根为 `hosts/certificates/authority`，站点使用 ID 与受管代次目录。根文件在而密钥不符时拒绝，不静默换根。Unix 用独立 OpenSSL 目录，Windows `certificates/windows.rs` 用 Rust RSA 与证书库，避免外部包启动，保留私有文件创建边界。RSA 2048、SHA-256、主名/别名和 127.0.0.1，独立随机序列号代替共享 .srl。根和 Windows 叶有效期 3650 天，Unix 叶沿用起点 365 天，区别于原版 3650 天。过往 Web 叶可按签发者标识更新。旧外部证书链和 PKCS#1 密钥仅在匹配时可保留，不为此放宽受管文件格式。
- 现有 Rust 保护要求已登记身份。先签发并提交，再由 `certificates/registered.rs` 校验 revision、ID、代次、名称、证书链、密钥与 DER 指纹。Unix 先处理信任再送 Web apply。Windows 先准备一次性请求，返回 UI 后处理。失败可带 `certificateError` 继续保留站点与新叶，和原版拒绝时无新叶明确不同。原样重存不会再次尝试信任，需从说明操作或下一次确实重签。此项是可见的失败顺序差异，不能以防重放测试替代原始回归，也不应绕过登记身份。

## CA-04 平台系统边界

- **Mac** 保留 Rust v51 的 `certificates/{macos,trust}.rs`、`split_dns/certificate.rs`、`platform/src/elevation/trust.rs` 和 `helper-go/darwin_site_ca.go`。原 `helper-go/darwin_ca.go` 在 System.keychain 以 CN 判存在，命令未找到与执行失败不同。现按登记的 DER 和实际信任判断，固定 Helper PID、能力与公开证书。同名不同证书不能证明受信任。只有已验证的该次非交互导入遇到指定不可交互错误才可请求图形授权。丢失回包只能查验，不能重放。本轮未重做真实钥匙串写入。
- **Linux** `certificates/linux_trust.rs` 与 `split_dns/linux.rs` 核对已登记数据根、UID、版本、进程和签名端点。对同一 PID 以目录、固定 CN、DER 指纹查库，命令失败停止。确认缺失才复核注册、固定文件名导入一次、查生成包印证结果。`helper-go/{site_ca,unix_site_ca,linux_site_ca,linux_ca}.go` 限受管目录，公开单张 PEM ≤256 KiB，自签名 CA、固定名、有效期、签发用途、pathLen=0 和指纹检查，工具只读核过的公开快照。四个系统包各限 16 MiB，固定 Debian / RHEL 工具与锚目录，不覆盖无关同名锚。已有同一锚但包未更新时可在下次申请重新更新。安装、健康检查不写信任。
- **Windows** `certificates/windows_trust.rs` 只在默认受管根、显式新签时给出随机 ticket，绑定站点 revision、ID 和指纹。待选方法时释放调用锁。`completeSiteTrust` → `src/components/FlyEnvHelper/WindowsController.ts` → `trustSiteCertificate`，取消、离页、过期注册、换证或未知结果不复用该次写。只有派发前的授权选择可继续，同一修改锁内重验。票据随下次保存替换，未见按时钟自动过期。`crates/application/src/windows_privilege.rs:340–358` 已调整为普通查询成功无须令牌检查，仅权限拒绝后分流。导入是机器操作，可用当前提升令牌，否则按已确认方式选 UAC 或 Helper。`crates/platform/src/windows_helper/{certificate,health}.ps1`、`helper-go/site_ca_windows.go` 指向 LocalMachine/Root 和固定公开证书。查询本身不依赖磁盘 PEM，业务先核对已注册身份。导入只用复核过的公开内容，回读同一 DER。原普通查询按 Subject，原 Go Windows 查询分支并不完整。现有严格布尔回执与指纹是保护差异，未见新任意路径或脚本参数。没有 Windows 原机证据。

## IO-01 至 IO-03 普通文件、授权与可达性

逐行重查 `../FlyEnv/src/render` 中四个 fs 方法，剔除 NodeFn 包装层。与前审末表按文件、行号和方法对应，共 62 文件 107 处，普通读 56、严格读 3、文本写 43、二进制 5。该表是调用索引，不能据 107 次命中认定 Windows 都可达、都合法或都已迁移。

| 原版触发与失败结果 | 当前映射、差异和未决 |
| --- | --- |
| `main/core/AppNodeFn.ts:700–763`、`render/util/NodeFn.ts` 普通失败可返回空串，严格失败抛错，文本写只认 true。`fork/Fn.ts:283–340`、`main/utils/index.ts` 普通尝试后进固定路由。`shared/WindowsPrivilegeOperation.ts` 仅真实拒绝才可升级，ENOENT、验证、其他错误不询问。普通读去 BOM，Unix 同名入口也无任意 root 权 | `src/components/{Conf,Log}` 走模块 provider。`crates/core/src/files.rs:24,301–397,647,707` 有受管根、类型、修订、游标与清空校验，读错不能当空白后覆盖。保留重启、默认、自选、另存、清空等各模块所有者。当前仅系统 hosts 可定位到专用 Windows 读写回退，未查到其他文件等价的已接授权链。原 Log 的旧二次 fork 调用在 Tool.win 没有同名实现，也不能据此重放授权 |
| 严格读三处为系统 hosts、`LanguageProjects/Project.ts:395–432` 的现有 .flyenv 和 `Setup/MacPortsSrc/Controller.ts:80`。前者读失败不得写默认内容，项目文件需保留其他行、版本有效且写成功后才注册，MacPorts 有平台限制 | 系统入口见 IO-04。另两项独立业务不能据共同方法判已完成。未证实 Windows 项目配置的拒绝后路径，MacPorts 不提供 Windows 依据 |
| `AppNodeFn.ts:538–566` 二进制先普通写，外层异常才在 Windows 进 `writeBufferBase64ByRoot`，旧客户端可能把 false 当完成。`fs.remove` 仅普通删除 | `ext/flyenv-native/src/{lib,tomcat}.rs` → `crates/application/src/lib.rs` 的 `export_media_snapshot` → `crates/core/src/files.rs:254–292`，站点、Tomcat、HttpServe 三条共用二维码，工具 Base64、普通二维码、Wi-Fi 二维码。第七条图片压缩另走 `Tools/ImageCompress/Controller.ts`、`crates/modules/tools/src/image_compress/mod.rs:262`，预览与批量分开。取消不写、普通目标和原权限保护、同目录暂存，受管根导出被禁。未见二进制拒绝后 Helper/UAC 路径，原版 false 不能算落盘 |
| `shared/WindowsHelperFallback.ts`、`helper-go/utils/whitelist.go` 以实际 roots 和精确系统例外约束，拒绝越界、歧义、敏感区、安装区和跳转链，等待后重验。`tools.rm` 有打印错误仍返回成功的旧缺陷 | 导出路径由对话框选中并不授予写系统文件的权限。旧授权白名单可能和当前可导出范围无交集。Go case 或合同存在不等于有正式调用，不恢复任意文件特权桥、删除整个数据根或把失败变成功。需要按具体已迁文件判定原版能否升级、Rust 是否受保护，合法且可达的拒绝恢复仍 OPEN |

**授权提示。** 原 `WindowsPrivilegeReason.ts`、`GlobalIPCOn.ts`、`Setup/WindowsElevationMethod/Choice.vue` → Rust `windows_privilege` 原因快照与 `src/components/FlyEnvHelper/Windows*.tsx`。核对 UAC/Helper 卡、原因目标、长内容滚动、宽度上限 640 和边距 16、取消/Helper/UAC、掩码和省略数、关闭结算。只显示路径或名称等授权上下文，不传 PEM、脚本或文件正文给详情展示。`Reason.ts` 限 32 条和单条 4096 长度，`windows_privilege/reasons.rs` 的 PATH 详情按 UTF-16 计数。方法选择可以合并，具体资源各自重新校验。授权窗截图与注入夹具不能代替 Windows 权限拒绝、锁占用和用户切换的实测。

## IO-04 系统 hosts、DNS、退出

1. 原 `Host/Hosts.vue:75–159` 读不成功销毁编辑器，保存与 Ctrl/Cmd+S 同路。纠正前审措辞，原版保护针对读取失败或未初始化，成功加载后用户主动清空并无一律拒绝的判断。新版 `src/modules/Hosts/SystemHosts.tsx:45–128,144–202` 沿用起点 75% 抽屉、当前/计划/合并、预览确认、清理和放弃修改确认。`mod+s` 同保存，只在当前可改、已修改且非忙时执行，提交后重读，保留尚未确认的编辑。`Module.tsx` 给 reveal 的接线仅 Mac，Linux 和 Windows 欠原版打开文件按钮。额外确认源于 Rust 存量保护。
2. Windows `crates/modules/hosts/src/{system_hosts.rs,writer/windows.rs,writer/windows/file.rs}` 限实际系统路径。普通打开被拒才使用专有授权，旧快照、文件标识、摘要、站点 revision、90 秒时限和计划均复核。无变化不写。派发前选择保留原截止时间，改名、过期、变化或未知回执不重放。覆盖错误有恢复原内容路径，仍须原机验 ACL、只读、共享锁和恢复失败。手工替换不自动刷新 DNS，自动同步和清理有变化时才尽力刷新。
3. `Host/index.ts:395–456,552–606`、`Host/SystemHostsBlock.ts` 与 `Host/UnixHosts.ts` 对应 `split_dns/hosts.rs`、`writer/{unix,windows}.rs`。自动同步与手改分路。开启先更新预览，再写系统，关闭先清再更预览，提交成功后才发布偏好。Rust 保护归属、无有效记录时的退出边界、重复或冲突块拒写，与原 Windows 可移除全部完整块存在差异。退出等待或阻止新增写，不能暗中再弹一次方法选择。Unix 按摘要和受管动作签名，通用文本写不代替专用操作，Mac 变更后的 DNS 刷新不授权重写。原 `DNS/index.ts` 每逾 60 秒读取的独立消费者未据此判迁完。
4. `Composition.ts`、`StartupSync.ts` 让 Linux/Windows 首次同步收尾后再释放自动组。Tomcat 的 persist → 列表 → 等同步 → 必要时重启须独立保留，失败时不要撤销已保存列表。现有普通页和夹具证据不足以证明真实 Tomcat 新证书、hosts 失败和重启的组合。

## IO-05 目录、运行状态和删除

- 原 `main/utils/{ServerPath,ServerDirectory}.ts` 遍历目录，访问拒绝才合并恢复，同根成功后重试，窗口就绪再处理交互和等待者。新版 `Composition.ts:142–163` → `WindowsController.initialize` 共用请求，`crates/application/src/windows_privilege.rs:249–278` 限未指定 `FLYENV_POC_HOME` 的 `LOCALAPPDATA/FlyEnv-Native-PoC`。普通请求创建文件和目录的访问权，不创建探测文件，根缺失检查父目录。`windows_helper/recover.ps1` 限固定根和原用户。尚无根可创建但子目录单独拒绝、跨 SID、二次失败及各调用者逐个恢复的原机证据。根级检查不能直接覆盖旧版逐目录 mkdirp。
- `Base/index.ts:337–394,413–418,482–484` 和 `ClickHouse/index.ts` 原有共享 server/pid 先普通探测、尝试 chmod、Unix 固定零参修复或 Windows rm 再探测。`fork/Fn.ts:357–403` 在文件缺失或允许空重试时等待，实际读错直接返回。服务、语言项目和自定义模块各自调用。Rust 起点和当前未见同一共享目录前置与同名调用，按受管服务的记录及所有权处理。Go 固定动作存在不能证明该恢复面已覆盖，也不能据此删除其他服务记录。
- Apache、Caddy、FrankenPHP、Nginx、Tomcat 的旧 VHost、日志、rewrite 和证书清理，旧别名、junction 迁移各有独立失败条件。部分是尽力删除，Caddy 初始化和部分旧 junction 删除失败会阻断后续。Unix 包装为普通操作。Rust 现有所有权、链接和删除结果校验不可取消。未定位这组 Windows 受保护删除的通用授权替代，逐业务既有项仍待查，尤其普通删除获拒且原策略确实允许的情形。

## PHP-01 平台分派和遗留动作

原 `BaseManager.ts` 分派 `Php.win` / `Php`，配置页面的 `PHP/{List,VersionActions,Config,DisableFunction,ErrorLog}.vue` 共用 Conf 和 Log。Windows 也能打开 php.ini、禁用函数、错误日志，FPM 专属编辑和日志限非 Windows。禁用函数先读旧 ini，仅改 PHP 段的列表，保存依赖通用文件写。`Php.win/index.ts:122–237` 的 ini 初始化本身走普通权限。`Tool.win/path.ts:559–577` 在成功设置路径后还可初始化。`Php/index.ts:89–145` Unix 在版本副本存在或完成复制后返回，随后旧 `php.iniFileFixed` 调用并非正式可达动作。`548e4c52`、`96a8f0bf` 的本地副本保护应保留。

- Unix `src/modules/PHP/{Module,DisabledFunctions,VersionDrawer}.tsx` 与 `crates/modules/php/src/{disabled,document}.rs` 使用版本归属、修订和最近选择校验，避免旧读取失败后清空覆盖。不因历史 Go case 开放通用特权修复。
- Windows `src/modules/PHP/Module.tsx:75` 返回 commandModule 和共享安装条目的 php-fpm。`crates/modules/php/src/windows.rs` 按 php-cgi.exe 识别，区分 php.exe CLI。`crates/application/src/command_env/windows.rs:180–196` 在成功应用路径后通知 provider。已有 ini 则不写，缺失按 development、production 选择模板，找不到报错。根据 DLL、扩展目录和既有配置规则写 ini、.default，CA/cacert.pem 仅在缺失时提供。它是 PHP 出站 TLS 材料，不触及 FlyEnv 站点根。文件使用普通权限和私有文件校验。后处理失败不重复写机器路径。
- 当前 Windows 未见正式 php.ini 编辑、禁用函数、错误日志等同等菜单和拒绝后的授权路径。`probe96`、`rows80` 只证明扫描及初始化夹具。PHP 整体迁移、扩展和配置页不能由帮助程序后审代关。

## RPC-01 反向来源及协议复核

原版 `helper-go/contract/helper-contract.json` 39 项，Rust 起点与当前均 42 项。新增的三个名字 `host.trustSiteAuthority`、`host.commitSiteHosts`、`host.siteNetwork` 均已存在于起点。与起点比较有变体或字段改动的为 `host.commitSiteHosts`、`tools.{readFileByRoot,writeFileByRoot}`、`host.{sslFindCertificate,sslAddTrustedCert}`、`service.launchLowPort`。最后一项另见业务后审。

- 早先合同仅列 Linux 证书变体，Windows 查询 `health.ps1:76–79,170`、`site_ca_windows.go:88` 已要求三个参数和布尔结果。反馈后复核 `contract/helper-contract.json` 的 `nativeVariants` 与 `contract/README.md` 已补齐。两平台均固定目录、CN 或文件名、DER 指纹。查库 Linux 回 execResult，Windows 回 boolean，导入两者回 boolean。Windows hosts 变体另限固定路径与快照。保留旧签名便于核对，不能从旧声明推出新宿主允许任意路径。
- `src/modules/Hosts/{contract.json,Wire.ts}` → `SaveSite.trustCertificate`、`SiteList.certificateError/certificateNeedsHelper/certificateRequest` 和 `trustSiteCertificate`，旧客户端可不带选择。Rust 请求只按既存登记和票据提交。`wire113` 核对应用桥，不负责验证 Go 数组、PowerShell 或原机行为。
- 原先 11 个 legacy-disabled 仍未恢复，分别为 `tools.{processList,chmod,ln_s,runScript,removeLoginItemMac}`、`mariadb.macportsDirFixed`、`mysql.macportsDirFixed`、`redis.logFileFixed`、`php.iniFileFixed`、`mailpit.binFixed`、`rabbitmq.initPlugin`。原 Unix 服务分派的 root 早退、Windows .win 分派和历史辅助代码不足以授权新增业务入口。未以统一特权脚本替代受管操作。
- 本次检索未见用健康探测、启动或只浏览列表来新增信任导入的请求。新增可观察行为的主要来源为原版分平台站点、Windows 目录恢复和系统 hosts。显式登记、DER、私有根、受管文件、预览和回执限制的依据是 Rust 起点与项目数据保护。重签时机、签发后信任、非交互及拒绝恢复差异仍需在主清单保留，不把这些实现选择当作用户要求修改流程。

## 实测证据与复验顺序

下表短名代表 `/tmp/flyhelper-短名.log`，由实现者执行，后审只读。归档摘要见 [Mac](../evidence/macos/helper.md)、[Linux](../evidence/linux/helper.md) 和 [Windows 待验](../evidence/windows/helper.md)。

| 证据 | 证明范围和限制 |
| --- | --- |
| `certificate114` | Mac 宿主证书测试 13 过、92 过滤。含原样复用不再提名、缺密钥重新签、外部父站与新子站、旧叶更新、链与密钥、Windows 旧 PKCS#1 外部对匹配与错配、同名异证、丢回执及图形授权条件。未涉及三个平台信任库实测 |
| `certificate112`、`goca101`、`wincross106` | Rust 协调器等 10 项、Windows CA 3 项、Windows 回执 4 项。Go 本机 helper-go 通过，module 和 utils 为缓存。Windows 交叉检查成功早于后续修改，均不能证明 Windows Go 服务运行 |
| `ps104`、`ps115` | 内存证书库验证查询、异常、公开根、篡改与畸形拒绝、只加一次及读回。另有模板、实例、授权回执和失联用例。未实际请求 UAC、写系统库或变更 ACL |
| `site108`、`ticket108`、`wui113` | 站点控制器涵盖 PHP、快速编辑、park、取消及迟到回调。票据覆盖注册、取消、离开、未知结果、只复制命令。Mac 宿主的 Windows NSH 夹具 13 项均过，含已提交站点拒绝或丢失导入回执。所见归档旧摘要写 12 项。已有授权窗对照，本轮未见同状态站点 SSL、系统 hosts 和 PHP 截图 |
| `host17`、`wire113` | Hosts 97 过、3 忽略，含 Windows 拒绝读回退、普通/自动/退出、过期与改名、授权前后回执。应用契约 84 DTO/枚举、646 模块方法并拒绝漂移反例。不能从中推导所有 Go 分派和外层 UI |
| `suite34` | vfkit Debian 13 ARM64 真来宾中 `linux_guest_site_automatic_certificate_trust` 通过且 `GUEST_DONE status=0`。当时先私有签发再原样重存就会导入，早于 `leaf.staged.is_some()` 的限制。已指出旧断言与新门槛冲突，并复核 `crates/application/tests/helper.rs:318–395` 改为原样重存仍无锚，增加别名后重签、导入、验证新域名并再保存。未见改后 guest 终态，旧成功不可移作新回归 |

复现本地断言可在 Rust 仓库运行下列命令。前两项使用对应版本的 Node 与原仓现有 TypeScript。其余按开发手册准备宿主。下列为复验入口，本后审没有执行。

```sh
node --experimental-transform-types tests/architecture/site-state.mjs
node --experimental-transform-types tests/architecture/site-certificate-trust.mjs
cargo test --offline --locked -p flyenv-hosts --lib certificates::
cargo test --offline --locked -p flyenv-hosts --lib writer::windows
cargo test --offline --locked -p flyenv-php --lib windows_reports_cgi_and_initializes_ini_once_after_the_write
nsh test tests/ui/WindowsHelper.test.tsx --target macos
```

仍需下列针对性复验，受保护写入只在可还原的隔离环境进行。

1. 按 Linux 证据页从当前工作区重建受影响的 guest 测试及 Helper，确认私有保存、同名复用、增删别名、签发查库、一次写入、原地重复、更新程序失败与恢复。保留生成包、证书指纹、锚和无关文件的前后值，避免已有受信任根掩盖遗漏。
2. Mac 和 Windows 各用全新根、已有同名异证和被拒提权场景，从普通、park、Tomcat、MCP 与 phpMyAdmin 入口分别记录查库、签发、导入、落盘、应用和提示次序。覆盖并发两站、前项失败、授权期间换证、Helper 失联、取消与二次操作。比对明暗、中英文和窄窗下的 SSL 提示、遮罩、忙态、快捷键与错误终态。
3. Windows 在原用户、提升令牌、UAC 和 Helper 下分开验证合法目录、子目录单独拒绝、敏感区、越界、重解析、锁占用、BOM、严格读、二进制、删除和未确认回执。比对普通成功零询问、拒绝后允许动作一次、系统 hosts 手改/自动/清理、退出无新询问和 DNS 刷新失败。逐个记录原目标、无关文件、注册结果与权限，不能用缺失的独立模块菜单替代受保护资源验证。
