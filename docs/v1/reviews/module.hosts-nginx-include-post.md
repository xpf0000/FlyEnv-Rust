# module.hosts · macOS Nginx 站点接入与默认端口独立后审

独立 reviewer `/root/review`，标识 `hosts-nginx-include-independent-post`。本轮核对 **hosts.nginx-sites** 和 **hosts.automatic-site-certificate**，其余七项沿用[上轮站点后审](module.hosts-vhost-post.md)的原有范围。不签其他目标、平台或发行包。

## 基线和方法

- 继承[原计划](module.hosts-pre.md)起点 `793c0b0c920765683e463c1531a9408cc0525482`。从固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 独立提取行为后交换方案。对账见 [A1–A7](module.hosts-nginx-include-pre.md) 和 [A8](module.hosts-nginx-ports-pre.md)。Rust 本轮从 `42860e25c7cde910e2bc54b6238a401fa6054d66` 至 `5c33d71c4c8eb36da20b557627eb2fe533c399d9`，再至 `1f38d30538af926f26abbaa04ad7666ac68a5e2c`。两笔共 14 个文件。以 start.diff 和 start-low.diff 区分已有变更，未把站点加载态、共享 UI 和其他目标改动算作本轮修改。
- 核对[本轮证据及复现步骤](../evidence/macos/hosts-nginx-include/README.md)、临时目录 `/tmp/flyenv-auto-include.5auAZ4hG` 中前后驱动、日志和图片。before、after、desktop-blocked、desktop-saved、desktop-running 与 ports2 对应八张归档图，逐张比对文件内容并查看同态画面。现场主文件来源取主窗口报告，独立验证 Git 内两代安装包、驱动和隔离根结果。此次审查未接触用户真实站点，未另行打开服务或运行构建。

## 实际调用与双向结论

**A1、A5 · 主配置。** 原版非 Windows MakeServerDir 到 SetupNginxConfig 仅在缺文件时按包初始化，已有文件可能仍为旧版。Nginx/index.ts 的 _fixConf 又能产生启动变体。首次原生运行的错误不是站点登记失败。起点中原通配路径无法读到新增私有旁件，未识别为出厂文件时 Apply 返回 siteInclude，进而阻止首站。早期包与固定包内的主配置分别为 1460、1493 字节，独立读 zip 核对 SHA-256 与前审一致。两处包差异涉及 keepalive_timeout 和 client_max_body_size。修复无需把旧参数升级为新值。

**A6、A7 · 识别及数据保护。** prepare.rs 按当前根展开，核对整份未启动文档、当前账号及五个临时路径的 Native 和移除注释的 Electron 形式。sites.rs 仅在内容非空、无已用引用和既有旁件、完整候选及主文件原始字节一致时补引入。主文件沿用修订保护，旁件排他发布，主文件写入失败时按原规则清理本轮内容。没有删除原通配、替换手写监听或接管用户主动移除引用后的同名文件。保留了启动时原有的临时路径准备。

前审指出默认副本经过解码会丢失 BOM 的区别。module.rs 现在传整份 ConfigFile，restore_template 先核对原始 revision 和文本字节摘要。主配置当前仍在 http 直接启用受管引用时才给符合条件的预览稿带回一份。核对 site_nginx_upgrade.rs 两模板三形态均实际设为主文件和默认副本，另有错误账号、路径、改字、注释、主副本 BOM、缺副本、软链接、过期修订、只读失败和重试。检查预览不写回、删除引用不重加以及重复应用幂等。真实检查先行与直接启动两条路径分别以 57396 和 57392 取 HTTP 正文，恢复保存、重启后仍可访问，末站移除后清空旁件和释放监听。

**A2–A4 · 正式入口及直接消费者。** 站点完成登记后才应用，主界面保留真正失败时的重试。无修改用户操作、常态菜单或服务选择。首站优先级和已运行实例的生命周期沿用原规则，未因修复自动启动所有 Web 引擎。原版无参重载未列 FrankenPHP，现有 Native 对其直接应用保持。Apache 使用私有运行配置，Caddy 与 FrankenPHP 保留导入与明确禁用边界。services 的 57164–57169 覆盖独立 Apache 和 Nginx、TLS 及两个 FPM，四引擎完整文档在无效指令后恢复。Caddy 与 FrankenPHP 切换及清空反代后的旧上游次数停在 10、8。未因此认定 FrankenPHP 1.12.2 的历史间歇退出已修复。

**A8 · 受控监听变化。** 对照 Host/Edit.vue、macOS/nginx.vhost、nginxSSL.vhost、Nginx/Host.ts 及[用户明确批准](../approvals/module.hosts-nginx-ports.json)。low-red 原先缺少裸监听，low-before 实窗保存第三站后显示端口 80 的 EACCES。原版普通用户通过前台 master 启动。macOS 不使用 Linux 的低端口流程，此次未改防火墙、Helper、系统解析或进程权限。

- hosts/src/nginx.rs 仅在 macOS、匹配登记的 HTTP 80 裸指令或有效 TLS 443 ssl 裸指令保留原版 IPv4 通配。现有默认站点再次应用也可能向局域网开放。手写显式 IP、参数及非登记行不被改成通配。与登记生成行完全相同的手写行没有独立标志，沿用相同语义。关闭 TLS、反用 443/80、81/444、1023/1024 和普通高端口均有反例。
- 内部从端口号集合改为 SocketAddr 集合。经 composition.rs 交给 Nginx owner，service.rs 在启动前校验，旧服务在校验通过后才停止。sites.rs 对 80、443 不仅凭历史缓存跳过，按实际端点尝试绑定，地址占用时按本实例 master PID、TCP 监听地址族和地址核对。显式回环不能认领为通配。原有按行解析及非默认端口、主机名的回环预检仍有局限，不能概括为支持任意 Nginx 语法。语法检查和实际启动分别核实，不能以 nginx -t 单独认定成功。
- high 的 28080/28443 为对照。desktop-low 中 NSH 56955 的三条 PHP 8.7 登记无重试，随后实际启动 Nginx、PHP-FPM。主进程 11742 的 IPv4 监听为 *:80、*:443。one.test、two.test、third.test 通过两个协议各返回自己的域名和 8.7.0-dev。按回环客户端 Host/SNI 请求并校验证书，不宣称另一台设备已访问。
- ports2 的旧通配站先用 80，外部测试进程持有 443，冲突时旧 master 12241、原响应和主文件均未改变，无新旁件。释放后重试，登记未重写，12375 持有两个端口。手动停启并新增同端口站后核对 12599。删除 TLS 站后 443 释放，另一站可用。末站移除后旁件清空，12875 仍服务外部 existing.test，原通配字节不变。正式退出后检查监听释放。早期驱动使用 SO_ACCEPTCONN 失败，最终以独立 PID 和 lsof 验证。

**证书联动。** 本轮改变了 nginx.rs 的实际 TLS 消费，不改变签发、信任及外部证书策略。核对 host_sites.rs 中主名固定 private.test，别名从 one.private.test 改为 new.private.test，叶证书变化、ID 及根不变。分别移走叶证书和私钥，重签并再次从 HTTPS 读到 certificate fixture。恢复默认预览和实际保存重启后亦有 HTTPS 断言。另在真实窗口将 first.test 改名为 renamed.test 并加入 alias.test，验证自动签发和 443 的专属首页、关闭释放。未把请求客户端传入 CA 解释为新增系统信任。

## 验收专项复核

与上轮对照，21 项验收仅 core.entry 更换证据。以下限两条行为的对应观察；其余专项与 13 组不适用条件按前次记录沿用。旧编号见[主界面](../evidence/macos/hosts-main/checks.md)及[完整文档](../evidence/macos/hosts-vhost/checks.md)。

core.entry H04-first-site before 的 54777 保存后出现 Add include 和 Apply to Nginx，实际测试失败。after 的 56478 保存时只有正常的静态站确认和暂存提示，Nginx 启动后提示消失。56471、56473 未先开服务页即返回 HTTP 及证书校验的 HTTPS，56472 运行中加入。56477 旧站仍响应。A8 第三站完成后另由用户动作启动 Nginx 和 PHP-FPM，三站六次响应逐一核实，不把这次计为首站自动启动。

core.failure H01-registry-recovery MAIN11–12 损坏的 JSON 初读和重试均只显示一条错误，未被替换为空表。已有行刷新失败保留内容，修复后刷新取新值。

ui.frame H02-window-geometry MAIN01–02、07–08、15–16、30。1200 常态与 800、960、961、1440 对照，检查折叠、整窗、弹出、返回。抽屉 500 pt，800 中文深色和 1440 英文浅色编辑区按钮及正文可见。原版内容夹具侧栏留白，侧栏另取真实可见样本。 上述 500 pt 指普通站点编辑，单站配置改按 V05 的 75% 实测。

EFFECT icon H02-window-geometry 独立核验 original-en-aside.png 与 native-en-aside.png 的 SHA-256 均匹配候选。英文浅色、选中站点、展开侧栏，2 倍整图分别取 [54,286,76,90] 与 [54,234,76,90]。按主背景通道差大于 55 测得前景 335 与 346 像素，边界均 x=14..45、y=30..59，实际 32×30 px 即 16×15 pt。屋顶、两侧和门洞可辨，四周均有留白，无贴边截断。不同栅格边缘不改变外框或宽高比。

ui.controls H02-conditional-toolbar MAIN11–12、15–17、27。核对加载、空表、满行、无结果、读取失败、重试和忙态，两个开关按状态显隐。空表仍可添加及导入，导出禁用。输入过滤清空后恢复，按键选择另见 MAIN28。

EFFECT labels H02-conditional-toolbar 按中英文整窗的实际文字核对 PHP Projects、Add、更多三点、Open hosts file、Enable、可选 IPv6、DNS 和刷新图形。中文对应 PHP项目、添加、打开hosts、启用。关闭写入时无 IPv6，开启后紧随启用。800 宽两开关与 DNS、刷新同在 y=46，DNS 热区从 x=716.5 起宽 32，刷新从 x=750 起宽 28，无互相覆盖。表头 Site、Search、PHP Version、Comment、Action 对应站点、搜索、php版本、备注、操作。空表为 No Data 或暂无数据。弹窗 Site Links 或站点链接，行末 Copy、Open 或复制、打开。按实图和点击结果核对三点与刷新，不以控件 ID 或无障碍名称替代。

ui.extras H01-menu-scope MAIN01–05、18–19、23–25、27。两组更多依次为导出、导入、复制、定位、模板、新建。无引擎 Web 行为打开、编辑、子站、链接、日志、排序、定时任务、删除。四引擎可用时链接后依次插入 Nginx、Caddy、Apache、FrankenPHP。Tomcat 仅打开、编辑、链接、日志、排序、删除。逐个打开六个模板和四种项目，关闭重开保留语言。旧表、混合表与新表同为六项，原有刷新、失败重试和新增 DNS 分开归因，链接按各引擎保护，未发现额外右键或页脚入口。 V05、V06 另核四个单站入口与六个模板的不同动作组。 A8 的 443 真实冲突才有 Apply to Nginx。成功接入后无此操作。

interaction.nested H08-link-scroll MAIN02、03、17–19。八条链接在 800×600 缩窗实滚，列表高 300，末行复制 y=414 高 32，剪贴板取回对应地址。关闭提示不关闭弹窗。排序预览与提交分开，反复切回初值不落盘。

files.write H01-backup-files V03、V07 分离原片段、归档与当前正文。同域异端口按 ID 再读，源登记未写，重导入没有运行归档或最新全文。原保护根限制仍适用。

files.collision H01-import-snapshot V03、V07 同 ID 孤立文件分别在预览前、确认前出现，均未归入外来站。文件被换、软链接、修订过期时拒绝覆盖，原 DATA04–05 的令牌及整包大小保护仍适用。

batch.mixed H01-batch-companions V07 中 11、12 名称相同，13 唯一。首次一份旁件成功，两份跳过，第二次不覆盖已改旁件，三条内嵌内容按各自 ID 核实。

messages.lifetime H03-error-retry MAIN11–14 核对手动关闭及第二次自动消失，再等 2350 ms 无重弹。模板错误只在对应抽屉显示。WEB13 提供服务异常反馈及恢复观察，网络异常仍由独立状态持有。 retry 的 56528 另验登记保留，受管路径冲突在刷新与项目切换后仍可重试。ports2 的真实端口冲突在恢复后重试入口消失。

drawer.overlay H03-drawer-state MAIN08、13、30，WEB07。核对抽屉重开、滚动、添加修改移除代理、无效输入阻止保存、放弃确认取消后仍可编辑。顶层错误可关闭，正文和下层页面没有接收该点击，证书连接另有实际握手。

config.persist H08-template-revision V01、V03、V06 原模板、手写全文和旧短模板重开比对。新登记采用保存过的模板，原站不改。旧修订拒绝，读取失败在原抽屉重试。MAIN04 的恢复默认仅适用于模板。 A6 的主配置默认副本另核，不混同单站模板。

logs.rotate H08-log-follow MAIN09 与 ops-logs40。核对 verify-site-operations.py 的日志步骤，101.log 追加、改名和重建后读到新内容，取消清空保留，确认只清活动文件，101.log.1 和错误日志保留。切换后偏好匹配，登记未改。长行、多字节及定位由共享读取探针补充，未把一次 UI 轮转外推到所有引擎。

wire.contract H07-protocol MAIN25、28–30、NET01。核对已移除 hasLegacyWebSites、保留可选 rewriteStamp，新旧负载、siteRewriteFiles 和 siteRewriteTemplate 实际路由及越界拒绝。wire193 匹配 82 类和 634 方法。arch193 拒绝依赖反向、环、私有导入及错误声明，保留发现、标准及专属操作的边界。注册基础设施和热切换机制没有扩展，任务排空见 NET05。 V08 复查当前契约，82 类与 634 方法仍一致，沿用 hosts.ext。 本轮只变更进程内监听地址集合，未新增桥接方法。

panels.native H01-native-panels 核对[面板记录](../evidence/macos/hosts-main/panels.md)及 6171eba9 中限制进程和私有目录的 Swift、Python 驱动。PANEL01–06 打开与保存均验证两次取消、原件不变和随后确认。项目根、证书、密钥见 ops-paths210。ops-finder225 选中 app.hosts.txt、项目根及显式创建的 101.conf。ops-qr-panel230、tc231 的两张 300×300 PNG 解码含端口，Finder 选中及下次目录一致。PANEL07–08 及 ops-quick211、tc222、tc224 核对跨组重名回滚、焦点移出只存当前行、遮罩不触发下层启动组。 本轮 V05、V07 分别验证四引擎配置定位和真实导入导出面板。

## 验证边界

冻结补测 final-legacy 的 57598、57599、57600 和原站 57604，以及 final-fresh 的 57670–57672、Apache 57673–57674 均通过。核对正常退出和独立实例释放。services 八项通过，耗时 202.68 秒。low-hosts 普通测试 83 项，pin 另两项，未重跑 Vision。low-nginx 的库 16 项和工厂两项通过。未将全仓既有 Apache 摘要或 module.nginx 的 ConfigActionsReview 失效计入通过，本轮批准边界仅为站点及列明的直接消费行为。

## 门禁复核与结论

核对正式归档与预览之间的变化。最终证书案例已明确 new.private.test 是别名，两轮窗口端口与实际日志一致。核实 scripts/check-migration.py 的资源约束。本次只允许 hosts.nginx-sites 在登记 prepare.rs 时纳入两份固定的 macOS 模板。files.rs 的新配置创建和 prepare.rs 的兼容判定均已登记。原重写目录仍独立要求 nginx.rs 和 SiteRewrite.tsx，模板与目录的读取者不能互相代替。未开放通用 .in 后缀或更改 Helper 的输入条件。核对 test-check-migration.py 的缺失任一对应读取者反例和 bind.log 的 54 项通过结果。

独立核对本站点 21 条标记的归属、13 组沿用理由和两项效果记录。两条本次行为共对应 15 条专项，其他六条仍归各自先前签署的行为。根据以上实际差异、明确授权和正反证据，批准本轮两条行为。其余七条按各自已有摘要校验，不在此重复签署。

PARITY module.hosts hosts.nginx-sites hosts-nginx-include-independent-post APPROVED 5d5236eef7654745d295276b8beb476074df5856b5724553043b0b80c0a2f03b

PARITY module.hosts hosts.automatic-site-certificate hosts-nginx-include-independent-post APPROVED e90259a8a54ff938dfc15be2d4eaa986030333af0e1308f17753282098e2a7d5
