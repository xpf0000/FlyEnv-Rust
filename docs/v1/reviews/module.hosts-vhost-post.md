# module.hosts 站点 Vhost 增量独立后审

独立 reviewer `/root/review`，标识 `hosts-vhost-independent-post`。批准本轮 macOS arm64 站点范围，限九项行为及其直接消费者。不代签引擎模块、其他目标、发行包或其他操作系统。

## 范围和依据

- [原计划](module.hosts-pre.md)的固定原版 `../FlyEnv` 为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，首次 Rust 起点 `793c0b0c920765683e463c1531a9408cc0525482`。[本轮前审](module.hosts-vhost-pre.md)起点 `98beb1cd7fd5fdffeb1e383da76070e2bd1dcbfb`。按 start、start.diff 和 Conf.before 区分 109 处已有修改与两处未跟踪内容，排除既有加载态和共享组件改动。复核到 `9eee6cd816ded9fbf6f2a2483bb90d5676318672` 的 43 个文件。生产改动截至 39f92ae6，其后两次加强实测计数和旧文档验证。
- 对照 [V01–V09](../evidence/macos/hosts-vhost/README.md)、[双向实测](../evidence/macos/hosts-vhost/checks.md)、固定原版调用及两次代码复查。此前独立签署的[主界面及系统证据](module.hosts-main-post.md)沿用未变范围。下文的日志名对应本轮临时目录 `/tmp/flyenv-vhost.dal5zt9o`。此审查读取实际产物，未重新启动 UI、引擎或系统服务。
- 用户要求四种单站配置对齐原版，明确“完全对齐原版, 不需要保护的阻止.”，并要求修复普通编辑丢第二段代理。本轮允许手写完整文档，包括改变监听、证书、路径、执行和代理指令。引擎可按自身权限访问这些资源，错误内容也能保存，运行时可能失败。这项授权不涵盖外来备份自动执行、绕过目标身份、服务提权或接管外部进程。

## 两次审查的问题与处置

1. **文件归属**。逐行操作以私有根、引擎、登记 ID 定位对应完整文件。核对大小写冲突、外改及替换文件、软链接、预览前后出现的孤立文件。冲突 ID 不共享正文，不将歧义内容随执行或导出传播。登记提交失败回退此次文件变更，既有文件保留。未把模板修订当作单站修订。
2. **生成与普通编辑**。按原版 Host.ts 与四引擎 Host.ts 复核，缺目标时才走补件，顺序为 Nginx、Apache、Caddy、FrankenPHP。新建为 Caddy、FrankenPHP、Nginx、Apache，普通更新为 Apache、Nginx、Caddy、FrankenPHP。关键文件缺失或 SSL 开关变化可整套重建，单缺 Caddy 有独立生成路径。普通更新按旧值、站点头及指令边界定位。复核尾注、附加根、手写上游、同前缀域名、嵌套块、独立站和未改字段。不能推导为任意语法的无损重写保证。
3. **分段代理**。原版 Caddy/Host.ts 与 FrankenPHP/Host.ts 新建分段，编辑整篇替换。V01 原版 row82 在 secure 各有两份，changed 各只剩首段。核实 tests.rs 使用原版真实 changed 再更新，检查两个段头及各自一份规则，去除反代块和空行后其余行相等，重复更新字节不变。V04 核对仅缺 HTTP、仅缺 HTTPS、不同旧块、多条规则增删、独立手写文档和不完整标记。仅对目标段识别块，不能跨段吞掉自定义，两个锚点分别为 file_server 和 php_server。客户端主动清空传 []，旧客户端省略字段的编辑保留原登记。查看或手写保存不执行普通更新修复。
4. **备份优先级**。V03、V07 的旧片段、归档和当前文件分别核实。原 flyenvArchivedVhost 不丢，首次可用归档位保存全文，已有旧档时 flyenvSavedVhost 保存当前 Nginx、Apache 全文，旁件优先用当前内容。外来两种全文保留为数据，旧 flyenvVhost 和 managed 片段仍走旧约束。未引入新的 Caddy 或 FrankenPHP 执行型附件。
5. **实际消费**。核实无登记端口的旧站可手写高端口，不能凭域名子串跳过全文。Nginx 识别 location ^~ /，避免重复默认根。按配置引用适配 FPM、私有日志与证书，沿用受管服务的归属和应用结果。原版 Service.ts 无参重载含 Tomcat、未列 FrankenPHP。Rust 继续使用站点已有四 Web 实例，未因手工编辑额外拉起 Tomcat 或 PHP。未运行的服务保留待应用含义，错误配置落盘后报告真实引擎错误并允许修复。
6. **旧站默认权限**。旧登记没有完整文档时不跟随后来修改的模板，Apache 延续 Options None 与 AllowOverride None。新建和显式重建采用原模板，FollowSymLinks、AllowOverride All 会影响链接及 .htaccess 行为。手写内容也会影响引擎执行范围。没有额外系统权限申请。
7. **模板与共享编辑器**。六个可编辑模板不扩为八个，FrankenPHP 有独立默认文档。旧短模板只在生成时展开，重开仍是原文。模板修改不重写已存在的单站。单站显式启用干净保存、定制工具栏和 INI 显示，普通配置、日志和模板路径另核。未增加前端文件访问和桥接方法。

## 逐项双向复核

1. **hosts.nginx-sites**。V01 两份模板及三组生成逐字节对照，普通编辑与原版样本一致。V02、V06 中 TLS 独立 index、真实 FPM、监听和根代理均有响应。非法配置确实保存，实际应用失败，修复后重建 AppContext 仍能访问 /hand。V03 的歧义登记不读写共享文件。
2. **hosts.apache-sites**。同样核对两模板、三种生成与普通编辑。DirectoryIndex 仅改变目标站，Alias 在 HTTP 和 HTTPS 均命中，日志能读出真实 GET。real1 暴露 combined 名称问题，补齐后 frozen-host 通过。旧站权限单测和非法配置恢复分别覆盖不同风险。
3. **hosts.caddy-family-http**。两引擎 HTTP 模板及三种生成按原版样本核对。实窗 encode gzip 有解压后正文，保留端口冲突时另一个实例仍能访问。别名请求核对 first、改名仍 first、换成 second、删除后 404。未把全文中另一个手写站或片段当作插入点。
4. **hosts.caddy-family-https**。两份 SSL 模板、证书与实际 SNI 独立复核。故意删除 HTTPS 块后两个实例各自 HTTP 为 first、HTTPS 为 404，普通编辑后均恢复。换目标、重复保存、显式清空及重建服务后检查响应和旧目标计数。未触发系统信任写入。
5. **hosts.automatic-site-certificate**。继承 WEB04、05、07、16 的 SAN、缺叶、缺钥、原样保存换叶、根不变及手工 park 约束。V02、V06 验证四引擎实际 TLS 消费。未以手写文件内容替换站点自动签发条件，未让备份绕过手工证书复核。
6. **hosts.macos-ca-trust-query**。固定系统钥匙串、公开根 DER 匹配及独立信任检查保持。WEB04、07 同名异证和路径重定向反例仍适用。TLS 连接成功不代表系统已信任，未增加导入、删除或授权。
7. **hosts.system-file-preview**。原 Host/Hosts.vue 与 Rust SystemHosts 路径未由单站文档替代。DATA03、MAIN05、20–21 仍区分系统只读预览、取消、损坏登记下读取、私有映射与剪贴板。单站打开缺件时生成的仅为私有配置。
8. **hosts.unix-writer**。原 Host/Task.ts 自动同步与手工确认分别保留。NET11–14、16–18 的绑定 UID、根、旧块回执及一次性摘要复核仍适用。单站手工保存未新增系统写入入口，外部改动仍需复核。
9. **hosts.split-dns**。沿用用户决定及 NET10–18 的同名 Go Helper、登记和别名双协议回环、独立失败及关闭恢复。此前临时根 UI 安装与默认根特许部署分别取证，后者保留 v51，新版默认根、本机 test 原件 21 字节及端口 53 的备份还原仅限原授权。此轮未新增 resolver 路径、远程监听或更改 Helper 身份。

## 同状态 UI 及运行证据

独立核对 final、oe-final、oz-final 与归档的 16 张图逐字节相同。原版 Vue 夹具读同一行同份文本，侧栏简化。英文浅色 1200×800 抽屉 x=300 宽 900，中文深色 800×800 为 x=200 宽 600。两者顶部 55、正文高 685、底栏 60。左内边距 20，两按钮 52×32，起点相距 51。仅定位和保存，通用标题，遮罩不关，未增加独立导入、导出、默认或刷新。原生折叠箭头、字体、链接装饰、滚动条和概览呈现有差别，不能声称像素完全一致。nui6 核四引擎两种语言的重开，首个引擎另验原文保存和长文滚动，英文 Finder 四个实际路径。核实按钮及快捷键保存、查找、关闭和关闭后快捷键释放。未存关闭确认另据 SiteVhost.close 的 dirty 分支核对。

unit8z、app4、clippy5z 对照实际测试及实现，V01 的外部样本测试单独执行。frozen-host 的六项通过，用时 184.76 秒，首对为 FrankenPHP 1.10.1 与 Caddy 2.9.1。frozen-112 的 1.12.2 与 2.11.2 单项通过，用时 81.23 秒。两轮上游请求分别止于 10 和 8 次。tls-reverse 双版本单项通过，用时 14.67 秒。AppContext 重建验证配置持久化，未冒充系统重启。web3、uichttp、uichttps 另验正式窗口。保留 V09 的失败，尤其 1.12.2 曾退出 139 和 134，涉及恢复失败。不能从成功轮推断根因或声称稳定性已修复。未通过产品重试隐藏失败。

补核冻结实窗 frozen-http 的 50455、50456 及 frozen-https 的 50547、50548。两轮均验证冲突后 Caddy 链接在刷新和重开后仍禁用，FrankenPHP 保持可达，退出回收。frozen-web 的 Nginx 50654、50655 与证书校验 TLS 50656，Apache 同目录 HTTP 50657 与命名 TLS 50658，核对修改、移除、稳定 ID 和服务释放。

## 21 项验收

与本轮起点比较，五项更换证据，其余十六项及两项效果记录按原范围复用。每项核对实际观测、引用和受影响路径。原编号见[主界面记录](../evidence/macos/hosts-main/checks.md)。

core.entry H04-first-site WEB08–09 从空登记正式入口保存，未先开服务页。HTTP 与真实 PHP 返回版本可读，修改和删除后请求目标改变，退出回收。

core.failure H01-registry-recovery MAIN11–12 损坏的 JSON 初读和重试均只显示一条错误，未被替换为空表。已有行刷新失败保留内容，修复后刷新取新值。

core.scope H04-web-consumers WEB03、08–10 两个 PHP-FPM 与真实引擎按登记 bin、站点 ID 和监听验证。Tomcat 运行态查询及实窗 JSP 分开验证，未声称为一次 MCP 到 UI 链路。

ui.frame H02-window-geometry MAIN01–02、07–08、15–16、30。1200 常态与 800、960、961、1440 对照，检查折叠、整窗、弹出、返回。抽屉 500 pt，800 中文深色和 1440 英文浅色编辑区按钮及正文可见。原版内容夹具侧栏留白，侧栏另取真实可见样本。 上述 500 pt 指普通站点编辑，单站配置改按 V05 的 75% 实测。

EFFECT icon H02-window-geometry 独立核验 original-en-aside.png 与 native-en-aside.png 的 SHA-256 均匹配候选。英文浅色、选中站点、展开侧栏，2 倍整图分别取 [54,286,76,90] 与 [54,234,76,90]。按主背景通道差大于 55 测得前景 335 与 346 像素，边界均 x=14..45、y=30..59，实际 32×30 px 即 16×15 pt。屋顶、两侧和门洞可辨，四周均有留白，无贴边截断。不同栅格边缘不改变外框或宽高比。

ui.controls H02-conditional-toolbar MAIN11–12、15–17、27。核对加载、空表、满行、无结果、读取失败、重试和忙态，两个开关按状态显隐。空表仍可添加及导入，导出禁用。输入过滤清空后恢复，按键选择另见 MAIN28。

EFFECT labels H02-conditional-toolbar 按中英文整窗的实际文字核对 PHP Projects、Add、更多三点、Open hosts file、Enable、可选 IPv6、DNS 和刷新图形。中文对应 PHP项目、添加、打开hosts、启用。关闭写入时无 IPv6，开启后紧随启用。800 宽两开关与 DNS、刷新同在 y=46，DNS 热区从 x=716.5 起宽 32，刷新从 x=750 起宽 28，无互相覆盖。表头 Site、Search、PHP Version、Comment、Action 对应站点、搜索、php版本、备注、操作。空表为 No Data 或暂无数据。弹窗 Site Links 或站点链接，行末 Copy、Open 或复制、打开。按实图和点击结果核对三点与刷新，不以控件 ID 或无障碍名称替代。

ui.extras H01-menu-scope MAIN01–05、18–19、23–25、27。两组更多依次为导出、导入、复制、定位、模板、新建。无引擎 Web 行为打开、编辑、子站、链接、日志、排序、定时任务、删除。四引擎可用时链接后依次插入 Nginx、Caddy、Apache、FrankenPHP。Tomcat 仅打开、编辑、链接、日志、排序、删除。逐个打开六个模板和四种项目，关闭重开保留语言。旧表、混合表与新表同为六项，原有刷新、失败重试和新增 DNS 分开归因，链接按各引擎保护，未发现额外右键或页脚入口。 V05、V06 另核四个单站入口与六个模板的不同动作组。

interaction.nested H08-link-scroll MAIN02、03、17–19。八条链接在 800×600 缩窗实滚，列表高 300，末行复制 y=414 高 32，剪贴板取回对应地址。关闭提示不关闭弹窗。排序预览与提交分开，反复切回初值不落盘。

files.write H01-backup-files V03、V07 分离原片段、归档与当前正文。同域异端口按 ID 再读，源登记未写，重导入没有运行归档或最新全文。原保护根限制仍适用。

files.collision H01-import-snapshot V03、V07 同 ID 孤立文件分别在预览前、确认前出现，均未归入外来站。文件被换、软链接、修订过期时拒绝覆盖，原 DATA04–05 的令牌及整包大小保护仍适用。

batch.mixed H01-batch-companions V07 中 11、12 名称相同，13 唯一。首次一份旁件成功，两份跳过，第二次不覆盖已改旁件，三条内嵌内容按各自 ID 核实。

messages.error H03-stale-save MAIN13 过期修订保存失败，顶部 y=16，一条本地化提示，旧副本零。关闭未点穿，草稿及磁盘上更新的备注各自保留。

messages.lifetime H03-error-retry MAIN11–14 核对手动关闭及第二次自动消失，再等 2350 ms 无重弹。模板错误只在对应抽屉显示。WEB13 提供服务异常反馈及恢复观察，网络异常仍由独立状态持有。

dependency.cold H04-cold-priority MAIN09、27、WEB08–10 冷站点页可看到已安装未选的配置入口，日志初选命中 Caddy。缺失时无该配置，隐藏由 isVisible 排除，明确刷新或离页使旧观察失效。真实首站 HTTP 200，端口冲突不启动替代服务。

drawer.overlay H03-drawer-state MAIN08、13、30，WEB07。核对抽屉重开、滚动、添加修改移除代理、无效输入阻止保存、放弃确认取消后仍可编辑。顶层错误可关闭，正文和下层页面没有接收该点击，证书连接另有实际握手。

config.persist H08-template-revision V01、V03、V06 原模板、手写全文和旧短模板重开比对。新登记采用保存过的模板，原站不改。旧修订拒绝，读取失败在原抽屉重试。MAIN04 的恢复默认仅适用于模板。

config.effective H08-vhost-response V02、V05、V06 四个实际 owner 分别验证监听、站点响应、错误后修复，在新 AppContext 中 /hand 保留各自标识。另用实窗核对 TLS 首页、gzip 和邻站隔离。

logs.rotate H08-log-follow MAIN09 与 ops-logs40。核对 verify-site-operations.py 的日志步骤，101.log 追加、改名和重建后读到新内容，取消清空保留，确认只清活动文件，101.log.1 和错误日志保留。切换后偏好匹配，登记未改。长行、多字节及定位由共享读取探针补充，未把一次 UI 轮转外推到所有引擎。

tasks.owner H07-ticket-owner NET04–05、WEB15、MAIN26。可控传输核实同一 owner 单飞、取消、旧响应迟到、释放期间不发授权。私有端点异根票据无效，第一目标挂起时第二目标能完成，各只同步和清理一次。同目标并发只消费一次。交接失效与重试实窗另验。此条不证明系统 Helper 实际安装。

tasks.partial H07-independent-results NET04–06、DATA04、WEB15。模拟单侧失败时另一侧结果仍在，重试不重复安装或重做成功的清理，刷新警告独立保留。真实登记成功、Web 失败和未绑定网络失败各有反例。Go 回环与可控端点未代替系统 resolver。

wire.contract H07-protocol MAIN25、28–30、NET01。核对已移除 hasLegacyWebSites、保留可选 rewriteStamp，新旧负载、siteRewriteFiles 和 siteRewriteTemplate 实际路由及越界拒绝。wire193 匹配 82 类和 634 方法。arch193 拒绝依赖反向、环、私有导入及错误声明，保留发现、标准及专属操作的边界。注册基础设施和热切换机制没有扩展，任务排空见 NET05。 V08 复查当前契约，82 类与 634 方法仍一致，沿用 hosts.ext。

panels.native H01-native-panels 核对[面板记录](../evidence/macos/hosts-main/panels.md)及 6171eba9 中限制进程和私有目录的 Swift、Python 驱动。PANEL01–06 打开与保存均验证两次取消、原件不变和随后确认。项目根、证书、密钥见 ops-paths210。ops-finder225 选中 app.hosts.txt、项目根及显式创建的 101.conf。ops-qr-panel230、tc231 的两张 300×300 PNG 解码含端口，Finder 选中及下次目录一致。PANEL07–08 及 ops-quick211、tc222、tc224 核对跨组重名回滚、焦点移出只存当前行、遮罩不触发下层启动组。 本轮 V05、V07 分别验证四引擎配置定位和真实导入导出面板。

## 13 项不适用范围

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

## 审签结论

V08 的 ConfigActionsReview、ConfigScrollbar、LogReader 分别覆盖共享动作、概览滚动和日志，另核站点实窗。未把公共探针当作运行生效证据。技术检查记录为 84 项通过，审计 0 错误、231 警告，依赖重复版本仍有 32 项。经 9 项、18 个方向及本轮可见行为反查，现有证据足以批准上述范围。保留手写配置执行影响、原生渲染差别及 1.12.2 间歇退出限制。以下摘要按当前工作树和冻结计划独立复算。

PARITY module.hosts hosts.nginx-sites hosts-vhost-independent-post APPROVED c33c893e41fbdf81fad1854e7d8f997fde8750561a4460f7922b18ed65dd0815

PARITY module.hosts hosts.apache-sites hosts-vhost-independent-post APPROVED 269649d5241b70ac271fc2d2c0e496de31067c8a4a570df8b8a017d00efe6511

PARITY module.hosts hosts.system-file-preview hosts-vhost-independent-post APPROVED 71ca131ef0bdffde348edbbedb4cd084000d3ecec9f9617d82f2d7dc0acdbe64

PARITY module.hosts hosts.caddy-family-http hosts-vhost-independent-post APPROVED 17b6ace64d4d0821a3cbcd95755936829ced7cef2f1eeae74230971f07935108

PARITY module.hosts hosts.caddy-family-https hosts-vhost-independent-post APPROVED 16e474764018c1ae00965be29e6d070b462d34f7bd45c40c7ba3129074725d56

PARITY module.hosts hosts.automatic-site-certificate hosts-vhost-independent-post APPROVED e164693bc2b7feb3fe9c150013a9757e84022d7561a00fb2a332e35111bf83aa

PARITY module.hosts hosts.macos-ca-trust-query hosts-vhost-independent-post APPROVED 353fb30b5418a4c35cf3cf90c679a4a0e93f7436d1b9bdcd8b3e555619251dcb

PARITY module.hosts hosts.unix-writer hosts-vhost-independent-post APPROVED f360ca4190c7026d8b1844303a4db71f1a976efe892f941a05302dccd8da2af3

PARITY module.hosts hosts.split-dns hosts-vhost-independent-post APPROVED f2ab24dd9dbb3ebcb31329519dc9ded0d84f24c0dacbc08e35a9af2769b540be
