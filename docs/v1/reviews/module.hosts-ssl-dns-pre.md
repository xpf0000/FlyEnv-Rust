# module.hosts · 自动 SSL、说明和分域 DNS 增量独立前审

独立 reviewer `/root/review`。先从固定原版自行提取 S1–S5，再反查 Rust 路径 S6 并交换主清单。**允许先做说明、DNS 界面和不改变系统信任的回归。** 首次授权方式、产品写入系统信任的条件和本机实测许可待用户选择，未在此批准。无后审签署。

## 起点、证据与任务

- 用户反馈“自动SSL不生效, 说明样式需要和原版对齐. DNS界面需要优化下, 现在基本没样式.”。范围限定站点正式页及证书与已批准分域解析的直接路径，macOS arm64。保持[首次前审](module.hosts-pre.md)的原始 Rust 起点 `793c0b0c920765683e463c1531a9408cc0525482`、九项行为和[主界面前审](module.hosts-main-pre.md)中的既有保护，承接[重启后审](module.hosts-restart-post.md)。本篇不重复声明 PARITY。
- 原版 `../FlyEnv` 固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，核实时干净。本轮 Rust `04ccca788108caaa42efe54207b26669638501bf`，`/tmp/flyenv-ssl.vbxWFByi/start` SHA-256 为 `069e9f78ffa52091e8665eba35ed8914068ddb21b3398dd94fa03997aa314fc7`，`start.diff` 为 `b9cfefa2e8d7c966a8c5f010d284bed967bdcc45a3cfffedeb59d7bf7eb88819`。保留 109 个已跟踪、两个未跟踪的原有改动，含页面加载态。按起始文件内容剥离用户增量。
- 主清单报告现场 443 返回的 SAN 与目标域名相符，指定当前私有根可验且 HTTP 200，系统 security verify-cert 带 SSL 策略及主机名失败，并已有两个同名异根。与旧 WEB04/07 所示风险吻合。本审查未另连用户站点、读取密钥、操作系统、开窗或执行构建。该诊断需要在后审对照真实前后证据，截图、显式 CA 或关闭验证均不能单独证明系统信任。

## 独立提取与对账

**S1 · 入口与说明。** 正式窗口→站点工具栏新增、列表编辑→右侧表单 SSL 分组。原版 `src/render/components/Host/Edit.vue:191–197,371,725` 在 SSL 开启时才显示自动管理开关与帮助，新建默认未选自动，手工成对输入路径。帮助在自动未开时也可见。`Host/SSLTips/index.vue` 在标签右侧留 5px、12×12 问号，顶部 hover，480px，标题 base.attention，正文 pre 保留分段和换行，16px 下隔后两个 small 按钮。src/lang/{zh,en}/host.json 中中文空行、英文 p 分段，说明自动信任与手工补救。复制命令仅到剪贴板，定位仅显示 CA/FlyEnv-Root-CA.crt。macOS 原命令在 CA 目录调用 sudo -S security add-trusted-cert -d -r trustRoot -k 系统钥匙串并指向公开 crt。没有点击即执行或在界面索取密码。

对账 ADAPT。起点 `src/modules/Hosts/Page.tsx:590–613` 为简短 hint 和自动开启后常显动作。`Module.tsx:257` 仅复制公开根路径。恢复浮层两项原动作，保留现有路径复制和只读检查为次级入口，采用实际专用公开根，命令需安全引用含空格、引号和 shell 元字符的路径。未生成、受保护路径拒绝、剪贴板失败不能报成功。点击和键盘提供原生等效进入，鼠标移入内容可达两个按钮，关闭与返回不切换开关、不提交、不丢编辑状态。保持共享外框、表单滚动、工具栏与开关位置关系，窄窗按实际空间避让，不能裁字或显示 HTML。核对原版与 NSH 同状态中英、明暗、滚动后开关、焦点返回和二次打开。

**S2 · 触发与顺序。** 原版 `src/fork/module/Host/index.ts:231,362,378`、`Host/Host.ts:95`、`src/fork/Fn.ts:233` 在启用 SSL 与自动证书时按自动值变化、排序去重后的主名和别名集合变化、缺证书或私钥字段或文件触发。已有完整叶的普通重存不会重查信任。`Host/SSL.ts:18–57,137–195` 先准备根，再查找和按需信任，再签 CA/<id>/CA-<id>，SAN 含名称与 127.0.0.1。缺产物可返回 false 导致自动值关闭，macOS 异常上抛。26f18f30 的 #700 队列保护首根、序列号和批量 park，失败不阻断后续任务。96a8f0bf 收紧权限及异常传播，02efa6f5 在签发路径先按固定名称查找。复核重试不能把已生成文件解释为已受信。

**S3 · 权限。** 原版 `src/helper-go/{unix,darwin}_ca.go` 只接收策略 DataRoot/server/CA 及固定名称，互斥，单张公开 CA、普通文件上限 256 KiB、临时快照、固定 /usr/bin/security 与 /Library/Keychains/System.keychain。查找未命中 44 与工具失败分开。`unix_ca_test.go` 有任意路径、名称和无效数据拒绝断言。按 CN 命中不保证同一证书或已信任。保留新版 DER 比较和 SSL 信任检查独立结果，查询不得写入。旧根、其他应用同名根、手工证书与外部文件均不替换、不删除、不作为本次导入材料。

**S4 · 实际消费者。** 原版 Nginx、Apache、Caddy、FrankenPHP 的 fork/module 各 Host.ts 消费站点证书和私钥，Tomcat/Site.ts、ServerXML.ts:111,276 还处理主站和多宿主及缺件重签。保留现有签发、手动切换、park、站点保存后运行服务更新及失败保护。按实际受影响引擎核验 SNI、SAN、证书链和响应，区分未运行、服务仍持有旧叶、错误域名、私有根验证、系统信任和浏览器实际表现。不得从一个引擎的成功推断全部；不新增启动、DNS 或导入副作用。

**S5 · DNS。** 固定原版 Host 没有此分域抽屉。用户明确要求优化已有站点 DNS 界面，沿用现有权限及主界面前审 M4–M6。以站点右侧表单和公共主题为基准，起点 `SiteDns.tsx:16–145` 右 Sheet 宽 min(480, 窗宽减 20)、55px 顶栏、关闭和刷新、滚动内容。按 Helper 可用性与安装、设置、运行状态及回环端口、登记域、已安装规则和冲突分组，长域名可读，空态、错误和待同步可分辨。保留 `SiteNetwork.ts` 确认与状态所有权、版本及其他根提示、三个开关与 revision、任一模式开时 IPv6 可见、冲突和待移除时恢复、空集合不误报、独立失败、错误去重、忙态防重入和关闭后迟到结果处理。刷新、打开、滚动和换主题不触发安装、配置或接管，不扩展常规 DNS 服务或改动默认值。

**S6 · 起点冲突与待决。** `crates/modules/hosts/src/store.rs:601,967–984,1025`、`certificates.rs:66–134,143–188` 使用 hosts 所有者下 certificates/authority，按根指纹和域名复用或暂存叶，部分外部证书对也可复用。`store/legacy.rs:282` 对旧自动站点保留待复核。`certificates/macos.rs` 只读比对系统条目 DER 并独立验信任。Go v51 原 RPC 仍指向 server/CA，两者不能直接互换。既有前审明确不增加自动系统信任。与主清单一致，后续若获准只考虑同一受管数据根、明确的自动叶、匹配的专用公私钥及经验证的公开 DER 指纹，保留旧 RPC 限制与客户端兼容。防路径替换、快照调包及并发，不能拷贝覆盖旧 CA 或授权任意证书。首次交互、重复保存修复、拒绝和失败的终态、是否实机写入及保留，待用户选择后另补前审。现阶段不批准由打开、查询、预览、批量导入或后台启动改变信任。

## 后审双向断言

1. 增量核对 hosts.automatic-site-certificate、hosts.macos-ca-trust-query、hosts.split-dns。查询继续只读。若许可新的写入行为，须在实现前单列授权来源、触发、正反例和门禁归属，不用查询通过代替写入证据。
2. 核对 hosts.nginx-sites、hosts.apache-sites、hosts.caddy-family-http、hosts.caddy-family-https、hosts.system-file-preview、hosts.unix-writer 共享引用与实际 diff。沿用未变保护，实质变动逐项补验，不签其他模块。
3. 读取过 SiteEditor.test.tsx、SiteDns.test.tsx、verify-host-sites.py、verify-packaged-site-tls.py 的相关断言。入口移动要由真实浮层进入，保留未签发、已签、同名异根、工具失败、重开、同步重试与权限反例。核对 verify-site-dns.py、verify-site-helper.py 中受影响定位和操作，不以删除原断言通过。保留未授权系统测试边界。正式窗口分别追到可操作控件，记录前后同态图、实际服务和系统结果、未验平台。反向检查无新增外部请求、私钥外发、隐式授权或无来源操作。

## S7 · 补审通过的只读准备范围

本段独立反查的是站点登记及材料辨识。允许实现内部只读判定、隔离夹具和失败反例，**不授权发布系统写入路径、改变首次交互、触发安装或进行本机信任实测**。以下判定只证明本次读取的登记、文件与系统结果，不能充当后续写入凭据。

1. **限定调用范围。** `src/modules/Hosts/Module.tsx` 完整保存、Page→SiteRows 行内快编、已有行 park 及表单 park 都可到 saveSite。`module.rs::save_registration` 调 save_from_editor 成功后还会 apply，可能已经登记但服务仍未更新。按真实提交的 revision 和该次保存实际分配的 ID 核验；既有行沿用其 ID，新增和 park 由登记端识别主行与本次创建的子行。不能取第一行、按域名猜测或顺带处理早先登记的其他行。子行在 store.rs:1023 后前插，父子证书各自判定，共用同一根时一次判信任即可。旧请求可能省略 autoSSL 并由 store.rs:871 继承，故不能靠草稿布尔值。快编未变化、取消、登记失败和迟到旧回执不可产生本次成功结论。独立的只读重试重新取当前登记和材料，不能借 applySites、重新保存或补签完成查询。
2. **限定数据身份。** 沿用已有站点目录和锁，`Sites::read_for_preview` 在缺失时不创建 host.json；普通 read/list 可能建文件。用实际文档验证 revision、合法且唯一的 Web ID，参照 `store/vhost.rs::ambiguous_vhost_ids` 拒绝 macOS 大小写碰撞。仅接受非隔离且 useSSL 与 autoSSL 均为真的登记，排除 Tomcat、未确证的旧导入、手工、手工 park 空对、外来路径和旧自动登记复用的外部对。复用 `SiteDraft::names` 的有序去重语义。先限制路径再读取，不让查询参数指定文件、证书、工具或数据根。只读检查专用公开根的旧 siteCertificateStatus 继续独立可用，不能强制其先有可用叶。
3. **核实实际材料。** 核对所属目录内 certificates/authority 的固定 crt、key 与 certificates/sites/<实际 ID>/leaf-… 同级 site.crt、site.key、certificate.json。以当前根 DER SHA-256 和名称集合比对标记；标记仅是索引。`public_authority` 检查公开根、单证书、CN、CA 及大小，`key_file` 检查私钥模式，`checked_private_file` 检查边界、规范路径和硬链，`SiteCredentials::read` 提供有界普通文件快照、公私钥匹配、固定工具及超时。按这些边界复用，避免路径重新打开导致读到不同材料，不能将私钥或原始凭据传到 UI、Helper、日志。校验根自签及有效期、叶由该根签发且适用服务器、有效期、真实 DNS SAN 与登记集合、IP 127.0.0.1。仅用 `unchanged_leaf` 无法证明真实 SAN 或根私钥匹配；仅有相同 CN、文件名、标记、可打开的密钥对或默认系统链均不够。既有签发复用逻辑不因本探针增加阻断条件。
4. **区分结果。** `certificates/macos.rs::inspect` 对同一公开 DER 独立执行 System.keychain 成员查询和本地 SSL 策略 verify，保留命中、同名异证、缺失、真实已信任/未信任和工具失败的区别。根信任不能确认某端口实际交付的叶或浏览器结果。Go `darwin.go:40` 下旧 sslFindCertificate 只看固定 CN，sslAddTrustedCert 能改变系统；本次均无须调用。不触发 Helper 升级、信任申请、DNS 刷新、站点重启或回执消费。不改动原登记错误、FailedEdit、服务和网络独立结果。固定工具只用受控临时快照并清理，无持久写入。避免对列表、打开、渲染、周期刷新逐行启动证书进程。
5. **反例。** 隔离验证新增、编辑、快编、park 多行及复查重开；同名异根、根或叶错配/过期、伪标记、异站同根叶、SAN 不符、证书或钥匙缺失、链接与路径替换、重复 ID、旧 revision、查询失败/超时与取消、无登记目录，均不得误判为可操作或已受信。用测试替身记录调用次数与参数，校验无特权写入及未改变文件。实际首次授权、系统变更失败与撤销的产品行为待另行核对。

## S8 · 授权补充与自动调用前审

用户答复“允许实测并保留，我可以处理系统授权弹窗”“按原版自动调用 Helper，仅保留系统要求的授权”。**批准在以下边界内实施与验收。** 取代本篇 S1–S7 中等待选择的限制和旧前审针对本项的只读限制。保留 S7 只读判定、既有查询的无写入语义和其他所有保护。产品仅在明确的站点保存链路自动执行，不增加产品确认或要求用户执行命令。本机授权限默认数据目录当前公开根 `2360C698…E5AE7CCC`，必要时升级原同名 Helper 并保留，已有同名证书和 DNS 维持原状。主清单核实的完整 DER SHA-256 为 `2360c6988afac5a35d8a7daa7485d16bc819c7f30f40d0c548ff0996e5ae7ccc`，实测前后须按完整值复核，不匹配即停止该次实机变更。不得将本机常量写成通用产品策略。

**调用来源与实际材料。** `src/modules/Hosts/Module.tsx` 的正式保存、快编和 park 到单次 saveSite 内部的登记结果。旧客户端、`MySQLSite.ts:44` 和 `crates/application/src/composition/mcp/sites.rs:108,127` 也调用同名方法，不能以 saveSite 或 SiteApply::registration 作为充分条件。按交换方案由上述三处显式传 SaveSite.trustCertificate，可选布尔缺省不触发，MCP 不透传，合同、生成类型与正反桥接断言同步。同次 save_registration 在 apply 前通过内部不序列化字段取已保存实际 ID。正式父子提交范围按 S7 识别，不能由调用方指定根、证书、材料路径或外来登记。排除普通查询、启动、打开表单、删除、导入、列表、独立应用重试、手工配置、Tomcat 与外部证书。登记未成功不申请信任。对已登记且证书有效的自动站点原样重存可修复当前未信任状态，这一适配解决原版只在重签时查询导致的存量遗漏。父站已确认受管时足以识别共享根。注意父站复用外部自动对而新 park 子站单独签发的组合，此时需核实本次实际受管子行，不能沿用外来父证或取无关旧子站。同一根一次提交最多处理一次。已受信跳过安装和导入，同名异证不能代替目标，查验出错不能当成未受信。

**Helper 与目录边界。** 使用 `Sites::application_root` 的实际规范目录。默认安装路径见 `crates/platform/src/paths.rs`，仅凭 HOME 推导或路径后缀不足以证明真实用户目录，不能把临时 HOME、未绑定 FLYENV_POC_HOME 或测试根当真实默认根。非默认根仅在正常 Helper 已明确绑定同根时才有产品路径，本机实测只用上述获准默认根。`platform/src/helper.rs::Endpoint::health` 复用版本、策略 UID、进程与 socket 身份检查，向同一 PID 调用，核实 siteRoot 与独立 CA 能力。保持 v51、旧 CA 操作和 siteNetworkRevision 的语义。旧 `split_dns::site_capability` 先检版本再判绑定，Outdated 不保证同根。对异根或无法证明当前已有绑定的异常服务，不能自动覆盖。仅在同根旧 Helper 缺能力或真实默认根确需首次安装且无其他绑定时走既有 `elevation::install_helper`，不得凭连接超时断言不存在。串行复核绑定，保留生产签名、开发摘要、私有暂存、ACL 和系统授权流程，安装后重新验健康、目录、能力和待处理证书。不得切换其他目录、静默降级或反复弹窗。

**Go 最小授权。** 既有 `darwin.go`、`unix_ca.go` 的固定 server/CA 操作保留。新增 Darwin 能力只接受必要的固定格式材料标识，使用认证会话和安装策略 DataRoot 下的专用公开根，不能由 TSX 指定文件、系统工具、命令参数或导入内容。检查请求与实际绑定及完整指纹一致。可复用 `unix_policy.go::openRegularFile` 的逐级拒绝链接、非阻塞普通文件、单硬链、有界读取，核实所有者和真实根约束。仅单张公开自签、有效且有 CA 签发用途的预期证书，拒绝额外 PEM、私钥、错指纹、换文件、参数越界和过期材料。只对同一验证快照在 root 私有目录执行固定 `/usr/bin/security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain`，结束清理临时文件，不能重新打开用户路径，不删除其他根。调用返回后重查实际目标及 SSL 信任，超时或响应丢失不能盲重放。区分已完成、拒绝、未知与仍未信任。

**独立结果和服务连续性。** 已登记、Web 应用和 DNS 状态各自保留，信任失败不能伪装成登记回滚、Web 重启失败或产生额外 Web 重试。保留错误反馈及原说明中的手工补救，再次保存先重新核验。原 `module.rs::apply` 在 Web 处理后调用 dns.refresh。平台 helper/flyenv-helper-init.sh 会 bootout 并启动同名进程，Go 的 `darwin_site_dns.go` 监听器在内存中。升级要照顾前后 PID 以及现有 DNS 启用状态，利用同次保存正常同步或等价恢复，不能只看 resolver 文件或 Helper 健康。避免直接复用带网络开关副作用的安装操作。实测核对升级前后的设置、hosts 托管归属、resolver 内容与备份、已启用时原回环 UDP/TCP 解析及关闭时不擅自启用。升级过程和信任失败须保留原有网络结果与真实错误。

**验收。** 隔离覆盖 S7 及同根旧版、已具能力、异根或未知归属、换代、材料调包、授权取消、重复保存、并发 park、已信任跳过、失败后恢复、UI 与旧客户端和 MCP 分流。用正式站点页和本机获准材料核实先前失败的域名及实际 443 叶，保留现有同名根，复核目标 DER、系统 SSL 主机名校验、无额外指定 CA 的 HTTPS 和响应，重开后再查。浏览器只按真实观察记录，不能用指定 CA、-k 或单独的根查询代替端到端证据。本节是授权后前审，未实施安装或变更，未提前签署完成。

## S9 · 后台无交互与旧叶兼容补审

**新反例与范围。** 主清单报告 23:45:25 同名 Helper 自动安装，原同名根与 DNS 保留，当前根进入 System.keychain，后续 trust settings 失败，明确错误为 `SecTrustSettingsSetTrustSettings: The authorization was denied since no user interaction was possible.`。独立复查临时目录 verify-current.log 仍为 CSSMERR_TP_NOT_TRUSTED，sni.log 的 Python 3.15 严格 TLS 校验另报 Missing Authority Key Identifier。两者分别是应用系统信任和叶兼容问题。S8 已批准的用户、目录、当前根完整 DER 指纹与实测后保留范围不变。**批准针对这两个反例的限定适配**，系统弹窗仍由用户处理。此处未操作系统。

1. **同次保存的系统交互。** 保持 S7、S8 的全部限定，先由同根同 PID 的认证 Helper 处理 `host.trustSiteAuthority`。仅其明确拒绝且可确认来自固定 security 工具的上述完整无交互错误时，才考虑在当前应用的图形登录会话补完同一项授权。优先类型化结果，兼容既有 Helper 时严格核对 `unix_tool.go::runFixedTool` 固定前缀、退出失败和完整错误，不能靠包含 denied 或仅有错误尾句。用户取消/拒绝、超时、丢回执、版本/进程/目录变化、其他工具错误、非本次调用均不得转入补授权。重新检查仍为同一有效登记、专用根及不可变 DER，系统条目按该 DER 精确命中且 SSL 明确未信任。仅有同名异证、查验失败、证书缺失不补弹，已受信直接结束。异证与目标并存时只操作精确命中的目标。
2. **平台依据。** 本机 macOS SDK Security.framework/Headers/SecTrustSettings.h:223–261 明确 Admin 域和只读 System 域不同。对已验证的自签根使用 SecCertificateCreateWithData 及 SecTrustSettingsSetTrustSettings(cert, kSecTrustSettingsDomainAdmin, NULL)，与原版设置为始终信任的范围一致。NULL 是不限用途的根信任，且会覆盖该证书同域旧设置。注意现有显式拒绝、受限设置和查询失败不能当成从未配置，SecTrustSettingsCopyTrustSettings 可区分 errSecItemNotFound。不得删证、改其他根或写入用户域兜底，不再执行导入命令，不接受其他 DER 来源。只允许系统所需的交互，不增加产品确认或接收口令。释放 CF 对象，避免阻塞 UI 或取消后迟到任务再弹。一次提交最多一次图形补授权，拒绝后不再自动重试，独立保留登记、Web 和 DNS 结果。调用后按同一 DER 重验真实信任，OSStatus 成功也不能替代重验。
3. **叶兼容。** 原版 `src/fork/module/Host/SSL.ts:161` 扩展含 `authorityKeyIdentifier=keyid,issuer`。起点 certificates.rs 已生成带 subjectKeyIdentifier 的根，旧叶无对应 AKI。新签按原版补齐，在明确自动保存时将缺少该标识的受管旧叶走现有暂存、签发、提交与服务加载流程。验明 key identifier 对应当前颁发根 SKI，主名、别名与回环 SAN 保留。根与密钥不换，手工、外部、未选中行、只读查询和启动不因此重签。有效叶重复保存继续复用，失败保护原引用及运行进程。留意 `store/tomcat.rs:123,156–207` 分别调用 leaf 和 unchanged_leaf，后者在新 JVM 启动后用于释放原受管文件，不能因旧叶缺 AKI 破坏原清理或回退条件。
4. **验收。** 隔离覆盖精确错误与相似错误、拒绝/超时、替换材料、同名不同 DER、仅目标存在与多根并存、已受信、设置失败、成功但复验失败及第二次保存无重复交互。旧受管叶建立严格校验先失败的反例，保存后核对实际在服叶 AKI 与根、SNI、主机名及严格验链成功，重存无额外换叶。系统信任另以真实 macOS 主机名验证和用户所见浏览器证据确认，同步核对旧根与 DNS 不变。指定私有 CA 的严格验链可单验 AKI，不能代替用户环境信任测试。

### S9 补充 · 图形会话授权的等价执行方式

临时证据 trust-log.txt:7,10,13 中 authd 对同一 NSH 调试宿主 PID 报 failed to create code ref，宿主随即记录 -2070。该调试进程直接调用 SetTrustSettings 未能进入系统认证。核对本机 `/usr/share/man/man1/security.1:1298–1320`，add-trusted-cert 接受 DER 或 PEM，-d 指定 Admin 域，非 root 可由系统要求管理员认证，-r trustRoot 和 -k 固定根信任及钥匙串。

**允许替换 S9 第 2 项的直接写 API**，不在 API 失败后叠加第二次尝试。仍由同根 Helper 先执行，保留 S9 第 1 项精确错误、同一 PID 和登记、同一 DER 已入系统且确实未信任、当前任务有效的全部条件。保留 SecTrustSettingsCopyTrustSettings 对用户与管理员已有规则和查询异常的保护，实际申请前再次核实。仅此分支在图形会话一次运行固定 `/usr/bin/security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain /dev/stdin`。不得用 -2070、一般错误或用户拒绝触发备用操作。命令本身也可导入证书，故不能放宽已在系统钥匙串中按 DER 命中的条件。

输入仅为本次验证过的同一公开 DER 匿名快照，建议使用可定位的只读普通文件描述符，从偏移 0 读取，不能假设工具支持管道或重新打开用户路径。现有 `crates/platform/src/command.rs::supervised_output` 的 Unix 监管脚本占用 stdin 作为父进程存活控制通道，实际命令重定向到 /dev/null。须验证真实子进程收到的内容与 DER 字节相同，保持控制通道独立、固定参数、环境隔离、取消、超时、进程组回收和描述符释放。拒绝、工具异常、超时或迟到结果不再重放。验收区分未送达、系统认证和最终受信，保留前述同域保护与终端复查。手册只确认命令语义，/dev/stdin、真实弹窗和系统信任效果仍以实测为准。

### S9 再补充 · 仅完成信任设置

现场反馈非 root 图形会话的 `security add-trusted-cert -k` 先尝试再次添加，再报 `SecCertificateAddToKeychain: Write permissions error`，未到达需交互的信任设置。前一方案的钥匙串写入与“仅补完设置”不等价。**批准将图形会话的那一次写操作替换成系统签名宿主调用原 API**。前述两种失败方式仅作历史反例，不串联为回退链；本次权限错误本身不构成弹窗理由。S8 和 S9 的先行 Helper、精确无交互错误、在库同一 DER、明确未信任、同一绑定与登记、系统要求的图形授权及独立复验条件全部保留。

- `crates/platform/src/elevation.rs` 已有固定 osascript 可执行文件及编译常量边界。本项只在当前图形用户会话使用 `/usr/bin/osascript -l JavaScript -e` 单一编译常量，不走其中的管理员 shell 包装，不拼接脚本，不接受额外参数、文件路径、动态代码、口令或 UI 提供的证书。复用 command.rs 的 isolated_file_input 受监督匿名快照和取消、超时、回收；受控 stdin 只传已核实的单张公开 DER。禁止 Apple Events 自动化、额外工具及其他钥匙串写入。
- 仅用 Security 桥接完成原有受限操作。本机 SDK SecCertificate.h 的 SecCertificateCopyData 和 SecCertificateCopyCommonName 支持按 CFEqual 确认解析后公开数据与完整输入一致并确认 CN。无效对象、尾随数据或名称不匹配直接失败。原生和图形脚本均须在写前保护 User、Admin 已有设置。SecBase.h 确认 errSecItemNotFound（-25300）、errSecNoTrustSettings（-25263）代表缺失；成功读到空数组也是显式规则，其他查询失败不得尝试设置。仅在两域均未配置时调用一次 SecTrustSettingsSetTrustSettings(cert, Admin, NULL)，不重复导入。
- 防止脚本仅打印非零 OSStatus 却以 0 退出。桥接异常、拒绝、取消、超时、状态未知均不得盲重放。隔离验证上述输入、已有规则、异常和真实匿名 DER 传递，实机核对操作前后公开根集合、同一目标信任、实际服务与 DNS。JXA 调用成功仍以系统信任和实际 SSL 主机名复验为准。本补审仅核实方案与本地 SDK、平台代码，未执行脚本或系统写入。

## S8–S9 授权范围的机器化补录

按迁移清单“每个可独立失败的效果单列”，本次 module.hosts 仍为 DELTA，其中系统信任写入单列 NEW。既有签发和只读查询可成功，入库也可成功，但授权与实际受信仍独立失败。新增项仅机器化补录事先完成的 S8、S9 限定前审与用户授权，未回填为实施前已存在机器行。九项历史计划仍用首次起点，本新增项沿用本次任务开始时的 04ccca78。dirty 各摘要按本篇开头已冻结的 start.diff 原字节计算，取对应路径从 diff --git 行至下一文件前或末尾的完整片段，含换行。正向核对正式自动保存到 Helper、必要的系统交互与真实受信，反向核对无关入口、目录或证书不符、已有设置、拒绝与失败后不重放。原版顺序和本次适配差异见 S2、S8、S9，不在此签后审。

PARITY {"target":"module.hosts","behavior":"hosts.macos-ca-trust-install","platform":"macos","reviewer":"hosts-ssl-dns-independent-pre","categories":["WORKFLOW","UI","DATA","FILESYSTEM","PERMISSION","PLATFORM","PROCESS","LIFECYCLE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Host/SSL.ts","expected":"原版在自动签发时通过 Helper 查询固定名称，未找到则将 FlyEnv 公开根加入系统钥匙串并设为受信根，macOS 授权异常向调用方传播","scope":"macOS 站点正式保存触发受管自动证书根的系统信任","forward":"hosts.macos-ca-trust-install.forward","reverse":"hosts.macos-ca-trust-install.reverse","start":"04ccca788108caaa42efe54207b26669638501bf","dirty":{"src/modules/Hosts/Module.tsx":"6ff6f75a99ed51eba64d7a59f72209ec0cc5a8b8fdbe9cb249b2968c8d1893c3","src/modules/Hosts/Page.tsx":"46b4e892151ca0317cdcb4b39c5483cd1aff7524ad906b86b4c11739a231d45b","contracts/bridge.json":"8b871a3166c03064e3576bc26ee584730c2396517f545ccc411f056f3425c107","src/bridge/Wire.ts":"7b3ef796bcb6a81ad8d693195d6d266f26e17ea8c2cfdc3146ca26a5323e0ae0","src/components/UI/Buttons.tsx":"8718451e4f56175a835c91f03cf275d04fe0354ba96fae31bb5f2fe92c9fbc81","src/components/UI/FileSearchRefresh.tsx":"47e18e2767f6b963938516809fe5253dad1969e69272a80fed8ff85a9955ba09","src/core/Notification.ts":"bb2d3f2d5852058397349c9831f5ea1d4fce564d87af9076c817c6f1949b45d0","crates/application/tests/wire.rs":"3514f737e17b8e3f6b709db7e7e0186532b288a63f33733270bca6362934cd21","docs/v1/UI-BASELINE.md":"2566c8f4742594d68f1646e407882c82434032bc315b8478ae97b609640af115","AGENTS.md":"13c1e4cb5c0f90c910b3bb9d9279dc0418b47b0f9397f5d832d298a91faf83a6",".agents/skills/flyenv-migration/SKILL.md":"ce8c5a80f6ed253bfabcbd1c7c895facc033bb9c9bf7f00dd3ea699157e3d735"}}
