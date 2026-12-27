# module.hosts · 自动 SSL、说明与分域 DNS 独立后审

独立 reviewer `hosts-ssl-dns-independent-post`（/root/review）。结论 **APPROVED**，限 macOS arm64 的站点目标和直接消费路径。前审见 [S1–S9](module.hosts-ssl-dns-pre.md)，实际结果见[站点证据](../evidence/macos/hosts-ssl-dns/README.md)。下文 S1–S5 指该证据的场景。十条中六条复用、三条增量、一条新增。本次按实际实现与既有授权复核，未再次触发系统写入。

## 起点与审查方法

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，原九条延续 [793c0b0c 首次计划](module.hosts-pre.md)。本次 Rust `04ccca788108caaa42efe54207b26669638501bf` 至 `c3ed971c7ea91da8bedd93cc37fc26e130153749`。对照 /tmp/flyenv-ssl.vbxWFByi 的 start、start.diff 和实际提交，沿用前审所列原始摘要。排除 109 项已跟踪及两项未跟踪存量改动，尤其 Hosts/Module.tsx 和 Page.tsx 的加载状态。复核产品、驱动、旧版示例与契约差异，逐张比对归档 17 图和临时目录 orig、final-ui 及同名实测图，文件内容全部一致。

原版 Host/Edit.vue 和 SSLTips/index.vue 决定问号与两个操作，Host/Host.ts、Host/SSL.ts、helper-go/unix_ca.go 与 darwin_ca.go 决定自动签发、受限根和授权顺序。26f18f30 的 #700 并发保护、96a8f0bf 的固定权限与异常传播、02efa6f5 的查找条件仍适用。系统曾同时存在两张同名异证，按名称不能判定当前根受信。起点仅签发和查询。用户批准“按原版自动调用 Helper，仅保留系统要求的授权”和“允许实测并保留，我可以处理系统授权弹窗”，仅保留本机已确认默认根和相应 Helper。管理员域根信任适用于该根签发的证书，范围不限于截图域名。查询仍无写入，系统修改按 S8、S9 新计划单独签署。该计划的机器行是已完成文字前审的补录。

## 问题处置与双向复核

- 正式 UI 三处由 register 在 macOS 自动 SSL 保存时声明请求，缺省关闭。登记成功后才选用内部实际 ID。读回 revision，拒绝大小写歧义、隔离行、外来路径、材料不符与非自动站。复核 registered.rs 的目录、根指纹、标记、实际 SAN、链和密钥匹配。外部父站已有子行不能选根，本次 park 新增的托管子行可独立选择一次。保留首站、Web 应用和网络结果。允许原样保存修复存量未信任状态，失败不回滚登记，也不冒充 Web 应用失败。
- 复核 platform/paths.rs 的实际账户目录、helper.rs 的身份和缺失判定、split_dns/certificate.rs 的同根能力分流。异根、失联和未知能力不盲装，未绑定临时根仅用私有证书。安装仍沿用同名 v51 和受保护的安装链，网络能力 2 与证书能力 1 分开。Go 契约和说明已同步。旧接口继续只管原 server/CA。新 RPC 仅接指纹，按绑定目录限单张、大小、属主、链接、CA 约束、自签和有效期，重新编码公开快照后才交系统工具。
- 复查先入库但无法交互、调试宿主 -2070、重复导入权限失败三条历史反例。终版仅在已认证 Helper 的确切非交互拒绝、同 PID 和登记、相同 DER 已在库且明确未受信时进行一次图形补授权。内联 AUTHORIZE_ROOT 及执行者同在 implementation 的 platform/src/elevation/trust.rs，摘要随 JXA 变更失效。匿名 DER 经独立输入描述符交固定 osascript，受超时和回收保护。Rust 与脚本均保留 User、Admin 已有规则；原生解析比较 DER，Go 校验 CN，脚本再比对 CFData 与主题摘要。显式 TrustRoot 字典避免 JavaScript null 的桥接歧义。无额外命令拼接、口令输入或重复入库。拒绝、响应未知与其他错误不触发备用重放，最终以系统验证为准。
- 原问题是严格校验还发现缺少 AKI。终版只对 macOS Web 签发和复用判断生效，未改变 Tomcat 旧叶释放或其他平台的重签条件。原有两个系统根保留。另核实同根升级前若已开 DNS，install_helper 后先 refresh_locked 再进入信任申请，结束按 PID、域名与偏好合并刷新。此顺序经代码和条件测试核对；实际升级在前移恢复步骤之前，未重复安装测量授权等待期。
- S1 英文浅色与中文深色分别对照原版 1200×800、800×800。在相同 SSL 开启且端口 18443 的编辑位置，原版顶部帮助宽 480、高约 364 或 229，NSH 内容宽 454 加两侧边框与内边距后为 480。原版和原生均有标题、分段、底部两个小按钮与指向问号的箭头。字号与原生栅格、中文换行和说明措辞有差异，未观察到截断。点击或键盘固定后才显示原有诊断，实际 443 图可同时看到两项肯定结果。DNS 为既有 Native 扩展，无虚构的 Vue 对应页。改前平铺状态与长说明，改后运行端点、开关、规则按组显示；在冲突夹具和实机运行状态分别核对。

## 十项行为

1. **hosts.nginx-sites**。复核自动登记、原版主配置接入和运行中重启。hosts-ui2 在 52937、52938 及 TLS 52939 建站、编辑和删除。默认根保存后 443 主进程变更，服务交付的叶与登记相符。未改已有主配置及监听保护。
2. **hosts.apache-sites**。hosts-ui2 的 52940 和具名 TLS 52941 服务同一目录，原有独立失败与回收边界仍成立。未扩大 Apache 目标验收。
3. **hosts.caddy-family-http**。沿用四引擎配置及重启证据，host_sites 再核登记、park 与多实例，不因系统信任结果改变 HTTP 路由或启动未运行实例。
4. **hosts.caddy-family-https**。沿用双协议修复、手工编辑与冲突保护，核对本轮 caddy_tls、host_sites 真实服务。Caddy 和 FrankenPHP 仍取各自配置，未把 Nginx 的浏览器证据套给这两者。
5. **hosts.system-file-preview**。沿用手工预览、旧快照拒绝和受保护块边界。SSL 帮助复制的是命令或路径，未获得任意文件写入口。本机 hosts 与基准相同。
6. **hosts.unix-writer**。旧 RPC、写入收据、退出清理和拒绝替换文件继续受保护。Hosts 测试包括迟到、失回执和 inode 替换，Go 新入口不开放通用命令。
7. **hosts.automatic-site-certificate**。原生保存后换发旧缺 AKI 叶，根、ID 与已有文件保护保持；旧叶单次更新、别名变更、缺密钥、手工及外部证书反例见 registered/tests 与真实签发重跑。三站新叶均通过严格验证。
8. **hosts.macos-ca-trust-query**。S1、S3 比对未生成、同名异证、实际已入库且已受信，系统成员与 SSL 评估独立。打开、定位、复制与检查不请求授权。拒绝自选路径。
9. **hosts.split-dns**。S5 现场端点 127.0.0.1:1053。三个 .test 共一规则，UDP/TCP 的 A 和 AAAA 返回 127.0.0.1 与 ::1。网络偏好、策略、plist、resolver 和 hosts 均逐字节一致。保留两模式独立失败、冲突、关闭与重试。
10. **hosts.macos-ca-trust-install**。S2–S3、out-trust.log、code-verify.log 交叉核实默认根 `2360c6988afac5a35d8a7daa7485d16bc819c7f30f40d0c548ff0996e5ae7ccc`、原两根仍在、管理员结果 1。初始同域名系统不信任，修复后 Chrome 空配置无隐私页、截图站与第二站 200，第三站目录 403 而临时文件 200 且正文一致并清除。三站实际 SNI、主机名与系统验证均通过。第三站正常保存另回填 phpVersionFull 8.7.0。提交后复存登记摘要稳定且无新增信任请求。未重演破坏性拒绝，按隔离反例判断禁止重放。

## 21 项专项与 EFFECT

依据验收索引逐项核对原始摘录和实际受影响面。沿用的 MAIN、WEB、NET、PANEL、V、R 编号见主界面、vhost 及重启证据。本轮更新抽屉、独立结果与协议。

core.entry H04-first-site R1、R4 的首站与已存在站点行为保留。S4 再验新站签发及实际响应，界面未加启动前置条件。

core.failure H01-registry-recovery MAIN11–12 初读失败可重试，刷新失败保留原列表。新查询缺登记不创建空登记。

core.scope H04-web-consumers R2–R5 复核四引擎与 Tomcat 联动，host_sites 验证按次登记重启。信任结果不设置 Web 失败回执。

ui.frame H02-window-geometry MAIN01–02、07–08 及 S1，同状态比较顶栏、侧栏和站点编辑抽屉关系，英文宽窗和中文窄窗均保留端口操作区。

EFFECT icon H02-window-geometry 重新核对 original-en-aside.png 和 native-en-aside.png 的 SHA-256 与验收项一致。选中站点的 2x 图分别取 [54,286,76,90] 和 [54,234,76,90]。沿用已审像素边界 32×30，即 16×15 pt，核对屋顶、门洞和留白。未把新 DNS 图标误作侧栏目标。

ui.controls H02-conditional-toolbar MAIN11–17 的筛选、空表、读取重试、IPv6 显隐与 S5 三开关独立状态相符。待同步与冲突不替代运行状态。

EFFECT labels H02-conditional-toolbar 按 MAIN 中英文整窗、S1 及实际运行图核对文字和顺序。PHP Projects、Add、…、Open hosts file、Enable:、可选 IPv6:、DNS、刷新图形，对应 PHP项目、添加、…、打开hosts、启用:。表头 Site、Search、PHP Version、Comment、Action 与站点、搜索、php版本、备注、操作一致。空表 No Data 或暂无数据，Site Links、Copy、Open 对应站点链接、复制、打开。IPv6 在开启后紧邻启用，三点与刷新按图形和动作识别，未用 testID 代替可见标签。

ui.extras H01-menu-scope MAIN01–05、18–19、27 保留六项更多与各引擎条件菜单。新增帮助内原两项动作，固定浮层显示旧诊断。无额外应用入口。

interaction.nested H08-link-scroll MAIN17–19 八链接缩窗实滚和复制仍适用。新浮层收起不连带关闭站点编辑器。

files.write H01-backup-files V03、V07 的同名异端口旁件与独立 ID 整份文档未变，证书路径不会变成任意写入口。

files.collision H01-import-snapshot V03、V07 的旧快照、替换、链接及孤立文档冲突仍拒绝，输入路径不授权系统信任。

batch.mixed H01-batch-companions V07 同名两条跳过歧义旁件，独立行仍成功。重导不触发系统写入。

panels.native H01-native-panels PANEL01–08 的文件选择和取消保留。新增显示文件仅定位通过校验的公开根，未复用用户输入路径。

messages.error H03-stale-save MAIN13 的外改登记不覆盖，保留编辑器。登记后信任失败单独反馈，不引导重复新增。

messages.lifetime H03-error-retry MAIN11–14 复核提示关闭和重试，帮助关闭时清理结果代次，迟到查询不更新已关闭浮层。

dependency.cold H04-cold-priority MAIN09、WEB08–09 的冷启动发现与首站优先级未变。旧客户端和绑定外临时目录不主动安装证书服务。

drawer.overlay H03-drawer-state S1、S3 英中浮层内部实测 454×337、454×203，未裁切。问号悬停与固定诊断分开，Escape 返回编辑器。DNS 的停服、冲突和运行各有图证。

config.persist H08-template-revision V01、V03、V06 旧模板、修改重开及修订保护不变，模板读取不触发自动信任。

config.effective H08-vhost-response V02、V05、V06 及 S3–S4 对照实际服务响应和 SNI，不用磁盘证书代替真实交付。

logs.rotate H08-log-follow MAIN09 追加、轮转、切换与确认清空继续适用，日志入口与登记无新耦合。

tasks.owner H07-ticket-owner NET04–05、WEB15 既有单飞与迟到保护保留。新请求绑定进程，匿名输入与控制管线独立，取消和超时回收受监督进程组。

tasks.partial H07-independent-results S2、S5 已入库未受信的实际失败保留登记及网络结果。核对 Helper 同根升级、失败重试、关闭不启监听，区分真实升级和前移恢复的条件测试。

wire.contract H07-protocol S4 匹配 82 个类型和 635 个方法。可选 trustCertificate 与 certificateError 不破坏旧请求，拒绝非布尔及定位参数。Go 另列指纹操作与能力，MCP 和 MkCert 直接回归通过。

## 13 项排除

tool N/A 站点是独立侧栏模块，没有工具箱卡片、收藏和搜索入口。

dynamic N/A 站点表格和编辑器使用滚动容器，无按输入大小切换占位高度的工具结果控件。

service N/A 站点不注册独立服务版本行、托盘或启动组。Web 由引擎持有，Helper 的启动、同步、退出另有联动和实测。

database N/A 无数据库接管或数据目录初始化。phpMyAdmin 建站仅验证站点调用及返回状态。

installations N/A 站点只查询已有的引擎和解释器安装信息，不提供安装列表或选版入口。

versions N/A 站点没有软件版本目录、下载源选择或版本卸载。Helper 的身份核验另测。

static N/A 站点没有静态软件包下载和传输进度控件。创建项目和 phpMyAdmin 沿用各自的下载入口。

packages N/A 站点不管理包管理器配方、tap 或信任。

upgrade N/A 站点不参与包版本升级预览或操作。Helper 安装独立检查。

sql N/A 站点不提供 SQL 端点配置、备份或恢复。数据库模块建站后查询仅验证实际连接。

project N/A 站点的创建项目菜单转到语言模块。只验证入口和 PHP 回填，不接管项目运行时或虚拟环境管理。

terminal N/A 站点没有独立 PTY 会话。定时任务入口按原登记身份交接。

cache N/A 无独立的跨进程版本扫描缓存。站点列表、分域状态及偏好重开分别核对。

## 签署范围与限制

checks.log、host_sites.log、hosts-final.log、hosts-ui2.log、orig.log、code-verify.log 和配套记录相符。Hosts 95 项，host_sites 9 项（268.43 秒），Caddy TLS 1 项，MCP 7 项，MkCert 1 项，Go 普通、竞态及 vet 通过。驱动受热重载影响的首轮不计，串行重跑通过。末次范围收窄后真实生成与换别名重跑通过。系统授权首测的等待超时通过重新附着核实，未重复申请。未测其他平台或本轮 L3 发布包。audit2 为零错误、231 警告。额外全 wire 严格 Clippy 在已有 ai_cli.rs:255 失败。全仓另有 module.apache 的旧独立摘要问题，仅核对本模块门禁，不替其他库存签署。

PARITY module.hosts hosts.nginx-sites hosts-ssl-dns-independent-post APPROVED a9372f2dd5d5365795020737ad5fef3c73f531634a693dac72d0e17afc04774f
PARITY module.hosts hosts.apache-sites hosts-ssl-dns-independent-post APPROVED c50f3c9e56004f6e0c04f58e666bfd3e74e59297d4be2ba13aadd9fba326b8fd
PARITY module.hosts hosts.system-file-preview hosts-ssl-dns-independent-post APPROVED 4210134691122542b9a2bee1b82e21d16709175daaba1fc1340516588bb7d916
PARITY module.hosts hosts.caddy-family-http hosts-ssl-dns-independent-post APPROVED ce56cc11cfdb05226e708720b0865f149d09ffa4fa5b78358bb5b7f9985fc99e
PARITY module.hosts hosts.caddy-family-https hosts-ssl-dns-independent-post APPROVED fa8ed71cb32184964a453c67f42c9cbf408e466e7d143174589fabdf0b56050c
PARITY module.hosts hosts.automatic-site-certificate hosts-ssl-dns-independent-post APPROVED e2b8e2bf2148c916575e27fa636ed0ee9e6305664b84ee710a56e2fec0ff9a31
PARITY module.hosts hosts.macos-ca-trust-query hosts-ssl-dns-independent-post APPROVED ec73d3c6dddf6da7d82b6f19e9f310b41fd7b5caf2df59cc984eaec714978709
PARITY module.hosts hosts.macos-ca-trust-install hosts-ssl-dns-independent-post APPROVED f47ec921108d4d7d0080afca3ea97bd8a1773fcabe6c552bfb287f78d3a78017
PARITY module.hosts hosts.unix-writer hosts-ssl-dns-independent-post APPROVED e6355c7f22c573f9b34d390f8c85470b225332f5c2ab0ebcb55624cb9c1ee370
PARITY module.hosts hosts.split-dns hosts-ssl-dns-independent-post APPROVED 292d04096a55d1cfc01f737bc36c813864e6b640fec19ac9b10ce80d1fc8e098
