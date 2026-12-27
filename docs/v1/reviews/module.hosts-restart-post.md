# module.hosts · 站点登记后的重启与反馈独立后审

独立 reviewer `/root/review`，标识 `hosts-restart-independent-post`。本轮范围为 macOS arm64 站点的四项增量和五项共享实现重审。其他服务目标、Windows、Linux、发行签名和公证均不据此验收。

## 基线、授权与证据归属

- [九项原计划](module.hosts-pre.md)的原版为 `../FlyEnv` 的 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 首次起点 `793c0b0c920765683e463c1531a9408cc0525482`。[本轮 B1–B8 前审](module.hosts-restart-pre.md)起点 `ee88b36566c4aa1b03f7676a33cc184a7fa6ab1a`，产品与测试冻结在 `322b634cd34c976ad3e17aaa7fd955c06232976c`。对照提交间 24 个文件，含新增 site_restarts.rs。按 start、start.diff 排除已有 109 处跟踪修改及两个未跟踪文件，尤其 Module.tsx 和 Page.tsx 原有的加载态。
- 用户要求移除截图中的提示，站点添加、编辑、删除后自动重启已启动的 Web 服务。核实四项审批的原话、适用引擎和原有审批链。保留真正失败、原有启动条件及系统操作边界。此次没有要求修改服务的安装、版本选择、监听范围或权限。
- 独立核对[实测 R1–R6](../evidence/macos/hosts-restart/README.md)与 `/tmp/flyenv-site-refresh.OEg3WRRe` 下实际驱动、窗口、日志和进程记录。对比[站点主界面](module.hosts-main-post.md)、[四引擎文档](module.hosts-vhost-post.md)和[旧配置及端口后审](module.hosts-nginx-include-post.md)。此前验过且本轮行为不变的证据按原范围沿用。审查未重复启动系统服务、发起提权或重测默认端口。

## 双向核对与问题处置

**B1、B5 · 操作和界面。** 固定原版 Host/Edit.vue、ListTable.vue 经 handleHost 到 render/util/Host.ts，登记成功后发起服务操作并更新列表，原版有普通成功消息，无强制启动指导。起点 before.log 复现首行 172 pt 和英文提示。Page.tsx 删除单引擎及多引擎共用的提示行，Module.tsx 删除项目回填后的同义通知，SiteVhost.tsx 保存成功只用普通 saved，词典同步移除旧消息。没有删除 staged 返回字段或把待应用解释为服务已启动。错误重试、DNS、hosts、静态站确认、丢弃和删除确认均有独立路径。

逐张核对 13 张归档图与原始 PNG 的字节及画面。compare1 使用相同登记和 1200×800 窗口，英文浅色端口 59773，中文深色 59793。固定原版表头结束及首行开始 y=136.1953125，原生为 136。单引擎和启用 Apache 端口后的图可完全相同，驱动另验登记文件中的端口、PID 文件及重新绑定。删一行后无空白占位。原版为目标模块夹具，其余侧栏、已批准的 DNS 与刷新不用于本轮几何判断。失败图有受管目录错误及 Apply to Nginx，重试图保留同一登记且无启动提示。运行中新增和编辑图均显示两服务已运行。web2 因 rebuilt App.tsx 不计通过，另以 windowFinal 中的 web3 复核。

**B2–B4 · 运行实例。** 原版 Service.ts 的 reloadWebServer 向运行中且空闲的 Apache、Nginx、Caddy、Tomcat 异步发起，不检查配置是否有变。045c01f7 的首站选择、f84aed13 的停止失败保护仍适用。Rust 沿用按现有服务链串行校验与汇总，首站例外不扩为所有服务冷启动。用户要求覆盖已有 Web 服务，故独立的 FrankenPHP 也在内。原版该函数没有列出它。PHP-FPM 未成为普通登记的重启对象。

**B6、B8 · 调用范围。** 站点 saveSite 和 removeSite 在互斥锁内先提交，快编、普通编辑和 park 复用该入口。失败写入、排序、模板、导入和刷新不新增重启。applySites、单站手工配置、MkCert 的内部 save_site 不走新增的同配置重启。Nginx 的原有应用路径可在重试时重启。MCP 及其他建站调用按登记入口消费，不增加页面的第二份重启逻辑。Tomcat 沿用 Web 登记后的修订检查，未把同一回调复制到其他写入。site-state 以正式模块和可控依赖核对重复提交、取消、迟到结果、离页、排序与项目交接，真实 Tomcat 另以 tomcat2 的 PID 59363、59626、59744、59884 及 JSP 响应验证。取消删除保持原进程。

**B7 · 失败、恢复与一次性重启。** 新增 SiteRestarts 对已变计划立即独立应用，同签名且需重启的运行实例暂存至各计划通过后。原 Service::operation 和 RestartSaved 仍检查 bin、代际、实际运行和手动操作优先。旧实例已停止、被抢先操作或换代时，延迟请求不能启动错实例。独立日志清理警告不会当作配置拒绝来否决全部补重启。真正的计划失败保留未变化兄弟进程，已接受的独立变更继续生效。重启请求自身的实错进入反馈。

初次复核发现只记两份登记摘要会遗失重复失败记录，也会把旧代豁免误用到新实例。twice-red 在再次保存失败后撤销，预期 PID 41679，实际 41719。修订后 FailedEdit 在互斥锁内保留变更前后修订，按引擎、bin、generation 及当前计划相同核对。重复失败保持记录，精确撤回仅豁免原实例，下一次普通同值保存恢复重启。twice-fix 与 isolated 核对重新启动 FrankenPHP 后撤回，只有替代实例需要重启。Caddy 冲突并伴随 FrankenPHP 别名改变时，后者正反两个方向都实际应用。退役日志被替换为软链接的场景保留外部文件和告警，另一端独立清理。

## 九项行为逐项复核

1. **hosts.nginx-sites**。R1–R4 正常保存和删除无启动指导，已运行的 Nginx 仍执行原重启路径，主域、别名、子站有实际响应。未运行多行编辑保持停机。过期修订未改变服务，失败仍可重试。旧配置补验 63169–63171 和 63175，原通配和默认副本保留。
2. **hosts.apache-sites**。R3 不给该站 Apache 端口，新增后 45589，备注编辑 45646 至 45923，删除后 46439。停机不启动，手动重试没有给同签名 Apache 增加重启。核对错证书、占用端口、原服务及恢复保护。web3 共用目录时 HTTP 63074 和 HTTPS 63075 可访问。
3. **hosts.caddy-family-http**。R3 未分配此站监听的 Caddy 和 FrankenPHP 也各自重启。显式停止 FrankenPHP 后删除和 park 仅重启剩余三种服务。R5 检查冲突、重复失败、同代撤回、替代实例和下一次同值保存。独立窗口 60701、60702 的冲突链接与其他实例的可访问性分别验证。
4. **hosts.caddy-family-https**。R5、R6 保留两协议独立响应。原版缺段修复、切换上游、重复保存和移除后，旧、新上游计数分别停在 10、8。错误私钥、别名不足、链接替换仍被拒绝，恢复后请求及原 PID 另核，手动 applySites 不扩大同配置重启。
5. **hosts.automatic-site-certificate**。共享 Page、Module 和旧导入测试改动未改变签发条件。复核原别名变更、叶证书或私钥缺失时重签、根不变、手工材料和导入边界。web3 和旧配置均验真实证书链，未把网页可达当作系统已信任。
6. **hosts.macos-ca-trust-query**。共享页面和 HostModule 未新增信任操作。沿用固定系统钥匙串、公开根 DER 及同名异证反例，保留独立查询和拒绝路径重定向。本次没有自动导入、删除或提权。
7. **hosts.system-file-preview**。preview.log 的系统预览、历史登记、损坏输入重试、空项和重开通过，原文件元数据和内容检查不变。页面删提示没有合并读写入口。
8. **hosts.unix-writer**。HostModule 锁内增加的是应用失败记录。旧手工票据、回执、归属、受控写入、退出清理不变。原 NET10–18 中临时根与默认根证据各自沿用。单测与本轮只读窗口均不作新的系统 Helper 部署证明。
9. **hosts.split-dns**。实际调用仍在提交后刷新，结果由独立状态报告。dns.log 核对未启用设置、私有映射随增改删及退出变化。既有 v51 默认根和本机单条 test 的受控恢复决定未变。未改变解析协议、授权范围或安装生命周期。

## 21 项及两项界面效果

起点与当前 acceptance 比对，仅 core.entry 和 core.scope 更换证据。其他 19 项复核沿用范围，历史编号对应[主界面记录](../evidence/macos/hosts-main/checks.md)和[配置记录](../evidence/macos/hosts-vhost/checks.md)。

core.entry H04-first-site R1、R4 正式空目录首次保存，未先开服务页。Nginx 61890 返回 PHP-FPM 8.4.23，Apache 61850 静态站及 Caddy 62344 返回 200。Caddy 冲突后仍能看到登记，普通编辑没有冷启动。已有两站停服时两种语言下无提示。

core.failure H01-registry-recovery MAIN11–12 损坏的 JSON 初读和重试均只显示一条错误，未被替换为空表。已有行刷新失败保留内容，修复后刷新取新值。

core.scope H04-web-consumers R2–R5 counts 串行检查四实例的 bin、PID、运行状态和全局代际。新增 12–15、别名 16–19、备注 20–23、同值 24–27，每步四次。重试原路径及手动停止占用 28、29。删除 30–32，三站 park 33–35，每步三次。旧修订删除未改变服务。核对 Tomcat 自己的 JSP、Web 联动及取消后的 PID，未当成一次跨进程全链请求。

ui.frame H02-window-geometry MAIN01–02、07–08、15–16、30。1200 常态与 800、960、961、1440 对照，检查折叠、整窗、弹出、返回。抽屉 500 pt，800 中文深色和 1440 英文浅色编辑区按钮及正文可见。原版内容夹具侧栏留白，侧栏另取真实可见样本。 上述 500 pt 指普通站点编辑，单站配置改按 V05 的 75% 实测。 R1 补核原版与当前站点表头至首行，已去除 36 pt 的启动提示行。

EFFECT icon H02-window-geometry 独立核验 original-en-aside.png 与 native-en-aside.png 的 SHA-256 均匹配候选。英文浅色、选中站点、展开侧栏，2 倍整图分别取 [54,286,76,90] 与 [54,234,76,90]。按主背景通道差大于 55 测得前景 335 与 346 像素，边界均 x=14..45、y=30..59，实际 32×30 px 即 16×15 pt。屋顶、两侧和门洞可辨，四周均有留白，无贴边截断。不同栅格边缘不改变外框或宽高比。

ui.controls H02-conditional-toolbar MAIN11–12、15–17、27。核对加载、空表、满行、无结果、读取失败、重试和忙态，两个开关按状态显隐。空表仍可添加及导入，导出禁用。输入过滤清空后恢复，按键选择另见 MAIN28。 R1 的单、多引擎和删除后均可继续操作，无重试占位。

EFFECT labels H02-conditional-toolbar 按中英文整窗的实际文字核对 PHP Projects、Add、更多三点、Open hosts file、Enable、可选 IPv6、DNS 和刷新图形。中文对应 PHP项目、添加、打开hosts、启用。关闭写入时无 IPv6，开启后紧随启用。800 宽两开关与 DNS、刷新同在 y=46，DNS 热区从 x=716.5 起宽 32，刷新从 x=750 起宽 28，无互相覆盖。表头 Site、Search、PHP Version、Comment、Action 对应站点、搜索、php版本、备注、操作。空表为 No Data 或暂无数据。弹窗 Site Links 或站点链接，行末 Copy、Open 或复制、打开。按实图和点击结果核对三点与刷新，不以控件 ID 或无障碍名称替代。

ui.extras H01-menu-scope MAIN01–05、18–19、23–25、27。两组更多依次为导出、导入、复制、定位、模板、新建。无引擎 Web 行为打开、编辑、子站、链接、日志、排序、定时任务、删除。四引擎可用时链接后依次插入 Nginx、Caddy、Apache、FrankenPHP。Tomcat 仅打开、编辑、链接、日志、排序、删除。逐个打开六个模板和四种项目，关闭重开保留语言。旧表、混合表与新表同为六项，原有刷新、失败重试和新增 DNS 分开归因，链接按各引擎保护，未发现额外右键或页脚入口。 V05、V06 另核四个单站入口与六个模板的不同动作组。 R1、R4 常规成功无重试或同义启动指导，失败按钮仍可操作。

interaction.nested H08-link-scroll MAIN02、03、17–19。八条链接在 800×600 缩窗实滚，列表高 300，末行复制 y=414 高 32，剪贴板取回对应地址。关闭提示不关闭弹窗。排序预览与提交分开，反复切回初值不落盘。

files.write H01-backup-files V03、V07 分离原片段、归档与当前正文。同域异端口按 ID 再读，源登记未写，重导入没有运行归档或最新全文。原保护根限制仍适用。

files.collision H01-import-snapshot V03、V07 同 ID 孤立文件分别在预览前、确认前出现，均未归入外来站。文件被换、软链接、修订过期时拒绝覆盖，原 DATA04–05 的令牌及整包大小保护仍适用。

batch.mixed H01-batch-companions V07 中 11、12 名称相同，13 唯一。首次一份旁件成功，两份跳过，第二次不覆盖已改旁件，三条内嵌内容按各自 ID 核实。

messages.error H03-stale-save MAIN13 过期修订保存失败，顶部 y=16，一条本地化提示，旧副本零。关闭未点穿，草稿及磁盘上更新的备注各自保留。

messages.lifetime H03-error-retry MAIN11–14 核对手动关闭及第二次自动消失，再等 2350 ms 无重弹。模板错误只在对应抽屉显示。WEB13 提供服务异常反馈及恢复观察，网络异常仍由独立状态持有。 本次 retry2 在刷新、切换项目后保留真实错误，成功不再出现待启动建议。

dependency.cold H04-cold-priority MAIN09、27、WEB08–10 冷站点页可看到已安装未选的配置入口，日志初选命中 Caddy。缺失时无该配置，隐藏由 isVisible 排除，明确刷新或离页使旧观察失效。真实首站 HTTP 200，端口冲突不启动替代服务。 R4 原生首站、冷启动冲突及过期检查另核。

drawer.overlay H03-drawer-state MAIN08、13、30，WEB07。核对抽屉重开、滚动、添加修改移除代理、无效输入阻止保存、放弃确认取消后仍可编辑。顶层错误可关闭，正文和下层页面没有接收该点击，证书连接另有实际握手。

config.persist H08-template-revision V01、V03、V06 原模板、手写全文和旧短模板重开比对。新登记采用保存过的模板，原站不改。旧修订拒绝，读取失败在原抽屉重试。MAIN04 的恢复默认仅适用于模板。 R4 四引擎英中八个实窗案例未改保存动作，仅保留普通成功反馈。

config.effective H08-vhost-response V02、V05、V06 四个实际 owner 分别验证监听、站点响应、错误后修复，在新 AppContext 中 /hand 保留各自标识。另用实窗核对 TLS 首页、gzip 和邻站隔离。 本轮手写配置沿用按需应用语义。R4、R5 有真实请求反例。

logs.rotate H08-log-follow MAIN09 与 ops-logs40。核对 verify-site-operations.py 的日志步骤，101.log 追加、改名和重建后读到新内容，取消清空保留，确认只清活动文件，101.log.1 和错误日志保留。切换后偏好匹配，登记未改。长行、多字节及定位由共享读取探针补充，未把一次 UI 轮转外推到所有引擎。

tasks.owner H07-ticket-owner NET04–05、WEB15、MAIN26。可控传输核实同一 owner 单飞、取消、旧响应迟到、释放期间不发授权。私有端点异根票据无效，第一目标挂起时第二目标能完成，各只同步和清理一次。同目标并发只消费一次。交接失效与重试实窗另验。此条不证明系统 Helper 实际安装。

tasks.partial H07-independent-results NET04–06、DATA04、WEB15。模拟单侧失败时另一侧结果仍在，重试不重复安装或重做成功的清理，刷新警告独立保留。真实登记成功、Web 失败和未绑定网络失败各有反例。Go 回环与可控端点未代替系统 resolver。 R5 中 Caddy 失败不妨碍发生变化的 FrankenPHP 计划。

wire.contract H07-protocol MAIN25、28–30、NET01。核对已移除 hasLegacyWebSites、保留可选 rewriteStamp，新旧负载、siteRewriteFiles 和 siteRewriteTemplate 实际路由及越界拒绝。wire193 匹配 82 类和 634 方法。arch193 拒绝依赖反向、环、私有导入及错误声明，保留发现、标准及专属操作的边界。注册基础设施和热切换机制没有扩展，任务排空见 NET05。 V08 复查当前契约，82 类与 634 方法仍一致，沿用 hosts.ext。 R6 协议仍为 82 类和 634 方法，新增 SiteApply 仅在进程内传递。

panels.native H01-native-panels 核对[面板记录](../evidence/macos/hosts-main/panels.md)及 6171eba9 中限制进程和私有目录的 Swift、Python 驱动。PANEL01–06 打开与保存均验证两次取消、原件不变和随后确认。项目根、证书、密钥见 ops-paths210。ops-finder225 选中 app.hosts.txt、项目根及显式创建的 101.conf。ops-qr-panel230、tc231 的两张 300×300 PNG 解码含端口，Finder 选中及下次目录一致。PANEL07–08 及 ops-quick211、tc222、tc224 核对跨组重名回滚、焦点移出只存当前行、遮罩不触发下层启动组。 本轮 V05、V07 分别验证四引擎配置定位和真实导入导出面板。

## 13 组不适用的边界

站点直接依赖引擎，仍须核验进程联动和真实请求。下列排除只限未在本站点提供的独立能力，未排除已有 Helper、DNS 或站点配置消费。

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

## 冻结结果与审签范围

核实最终 R3 中新增前的进程依次为 45522、45534、45546、45555。R5 的代理验证为变更一次上游后再同值保存、随后清空。quality 和分项日志显示站点库 86、Apache 6、Caddy 11、Nginx 与工厂 18、MCP 站点 7、MkCert 1 项通过。未将未运行的在线下载算作通过。archruntime 核实边界反例及运行时发现。冻结提交提取的前端通过类型和状态检查，真实窗口和下列摘要针对本轮实际工作树，未声称其他人的既有改动也已提交。

FrankenPHP 1.12.2 存在已记录的间歇退出。核对 crashes.summary 和对应失败轮次。PID 45203 在手动换代后失败，恢复到 45207。fullsites 与 fullsites2 均为 8/9，在撤销失败登记后的同值保存退出 139，分别恢复到 47627、55104。TLS 初始启动的 53304 退出时无旧实例可恢复。报告中的 SIGSEGV 不能证明根因。此次未修改上游二进制或新增生产重试，不宣称已解决该稳定性问题。

复跑记录分别审查。fulltls2 单项通过，14.02 秒。isolated 的双版本冲突场景通过，37.68 秒。counts 独立串行通过，38.05 秒。最终 fullsites3 的同套九项全部通过，零忽略，265.91 秒。新增至同值保存的代际为 167–182，删除与 park 为 185–190。后两项各仅启动三个实例。失败轮次没有并入通过次数。结合真实恢复、反例和成功轮次，未见上述范围还有需阻止签结的未处理差异。

按原计划和当前文件复算九项、十八个方向。21 条专项、两个 EFFECT 和 13 组排除已逐项核实。批准本次站点范围的四项增量和五项共享文件复核。其他目标既有摘要失效仍由对应工作包处理。

PARITY module.hosts hosts.nginx-sites hosts-restart-independent-post APPROVED 61db547142be503e3a2bf3e69a7c6027288368b1599541f87ce1cfde7781379e

PARITY module.hosts hosts.apache-sites hosts-restart-independent-post APPROVED 78fc791bd92ff36d950d2649cf8a620793ccf51d34232027dd09dfe953e6a1dd

PARITY module.hosts hosts.system-file-preview hosts-restart-independent-post APPROVED fa52155c9c23e75cc38de3bd714dcc1063bbd88fcc70a72da20f761374029ae3

PARITY module.hosts hosts.caddy-family-http hosts-restart-independent-post APPROVED 74d518d9ee2cbe8e038682c459cde32b12c38a36082cd0552c5b24a3a3610e7b

PARITY module.hosts hosts.caddy-family-https hosts-restart-independent-post APPROVED 3adeb3224c2b776296868a93801e3d0a0ce7fc084ab26e7b553bbde63b7427cf

PARITY module.hosts hosts.automatic-site-certificate hosts-restart-independent-post APPROVED 2c776f7f14132cf615d67e087bfbd857877b3c508d7435aaeca96c94682aeb7c

PARITY module.hosts hosts.macos-ca-trust-query hosts-restart-independent-post APPROVED 50f29d11981e358ff9d4e79df7fac3ab7e77a0d46a0919cd73293fe65863bbbd

PARITY module.hosts hosts.unix-writer hosts-restart-independent-post APPROVED 2a5fbdfa391d5884161986db5909935110c5a25944f7faa7d20554b810039e1d

PARITY module.hosts hosts.split-dns hosts-restart-independent-post APPROVED b51140967d4f70889f1c5f6a5fb213afedc35c678eee6c3731116229b32463af
