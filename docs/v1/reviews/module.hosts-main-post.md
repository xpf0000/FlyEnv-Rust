# module.hosts 主界面与直接消费者独立后审

2026-12-27，独立 reviewer `/root/review`，标识 `hosts-main-independent-post`。批准 macOS arm64 站点九项行为和站点直接消费范围。以下依据包含正常路径、保护反例及用户明确决定。未对其他目标、正式签名发行或其他平台作结论。

## 基线与证据归属

- 固定原版 `../FlyEnv` 的 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。九项起点 `793c0b0c920765683e463c1531a9408cc0525482`，主列表增量起点 `815f8b584d15856becaa65f0896e33aee0be51bd`。继承[原冻结范围](module.hosts-pre.md)、[原后审](module.hosts-post.md)和[增量前审](module.hosts-main-pre.md)的历史、用户决定和起始工作区摘要。主列表增量不接收用户已有的 Hosts/Page、Hosts/Module、Tomcat/Sites 加载态改动或同工作树的其他目标。
- 核对提交到 `1dc1d5b6`，另核 `00e7578f` 的模板缓存初始化及测试夹具错误传播。`5c97d2e7` 收录证据。按[工作包](../modules/module.hosts-main.md)、[主记录](../evidence/macos/hosts-main/README.md)、[增量工作流](../evidence/macos/hosts-main/workflows.md)、[双向观测](../evidence/macos/hosts-main/behaviors.md)逐项反查入口、条件和断言。下文 MAIN、WEB、DATA、NET 编号指这组记录。临时日志名均相对 `/tmp/fe-hosts-main/`，用于追溯失败和复测。补核 5c97d2e7 至 6171eba9 的三个提交。逐项核实九份冻结计划的正反向引用、对应修订、直接影响和验收范围。目标清单落盘仍须由目标门禁验证。
- 原版列表 Electron 夹具只保留站点内容，测试登记与 App.tsx 私有根逐项对照时忽略根前缀。侧栏只用 MAIN07 单独展开的原版与新版整图。原生实窗、带真实业务组件的可控探针、应用路由、库级反例分开计。m22、m24 热重载及命令超时保留为失败记录。下述数值来自实测记录和截图复核，本轮没有重跑应用、编译或授权操作。

## 九项去向与反向核查

1. **hosts.nginx-sites**。原版 Host/Edit.vue、Host/index.ts、Nginx/Host.ts 和 util/Host.ts 对应 Hosts/Module、Page、SiteRows，Rust HostModule、store、nginx 以及应用注入的 Nginx、PHP-FPM owner。WEB06 的同根三站证明路径、查询串、静态文件与邻站隔离。WEB08–10 反查首次保存直达受管监听，真实 PHP 8.4.23 和登记副本一致。明确清空普通编辑的重写后旧路径回到 404。WEB15 证明配置冲突时登记已提交且保留重试。后续模板扩展须连同 WEB17–18、MAIN28–30 复用，早期七条 PHP 预设单独无法覆盖新增目录。
2. **hosts.apache-sites**。原版 Apache/Host.ts 和站点端口、证书、PHP 选择进入 Apache 独立配置及已登记 FastCGI。WEB01 的 50820、50821 验名称和证书，同根两站分别改索引和删除。WEB03 验两套 PHP-FPM。WEB09 首轮静态 60082、PHP 60273，WEB10 复测静态 60832，来自 web-httpd71 与 web-httpd75 两个根。WEB16 原路径替换证书和私钥后不改编辑字段保存，Nginx 49422、Apache 49424 均返回新叶，登记值相等。普通菜单不再常驻第七项后，原生站点仍可通过保存重新应用。
3. **hosts.caddy-family-http**。原版两引擎 Host 生成器、util/Service.ts 分别对应独立 owner 和站点路由。WEB02 的 53888、53889 与 WEB12 的 63848、63849 均有真实请求及配置响应。首站选择 Caddy 后端口占用不改选，编辑不当首次启动。刷新及同根重开后冲突链接仍不可用，FrankenPHP 可访问，旁进程不受影响。逐次打开核对实例绑定，不能由 URL 文本推断所有权。
4. **hosts.caddy-family-https**。Host/Edit.vue 的开关与两引擎端口分别进入私有 TLS 计划。WEB02 的 51814、51815 及 WEB03、05 证明自动与手工证书、同端口关闭一站 TLS 后旧别名失败而 HTTP 和邻站 SNI 保留。Caddy 2.8.4 延后生成 TLS 策略曾使默认配置无法通过运行前检查。runtime.rs 仅在符合条件的私有 TLS 计划、已导入站点且有既有全局块时提前明确自动 HTTPS 设置，保留用户显式设置及后续验证。WEB13 记录 FrankenPHP 1.12.2 一次退出 139 和界面恢复，WEB14 为 1.10.1 的 64065、64066 完整 TLS 验证。保留版本异常，不能称 1.12.2 该次重启成功。
5. **hosts.automatic-site-certificate**。原版 Host/SSL.ts、Edit.vue 到站点串行保存和证书实现。WEB04、05、07 对照 SAN 变化、缺叶、缺钥、签发恢复与根不变，实窗 Nginx 59416、Apache 59418 校验证书。手工路径、无证书对的本地 park 子项与外部备份隔离。导入不能用本地子站标记越过证书复核。WEB16 补原样保存，不把真实换叶等同于重签根。
6. **hosts.macos-ca-trust-query**。Host/SSL.ts 和 helper-go/darwin_ca.go 中的查找与写信任分开。正式路由仅核对应用公开根，固定系统钥匙串查询按 DER 比对，独立检查信任。WEB04、07 系统有同名异证，当前私有 CA 仍为未受信；路径重定向拒绝且原目标不变。缺失、命中与命令异常的分支测试不冒充系统信任变更。无自动导入、删除或提权。
7. **hosts.system-file-preview**。原版 Host/Hosts.vue、HostsSettingsController.ts 对应 SystemHosts、system_hosts 和固定目标读取。DATA03 的系统文件 inode、mtime 和内容保持，登记损坏时仍能看原文，修复重试、空表及重开可用。MAIN05 取消确认没有进入安装。MAIN20–21 核对应用私有 app.hosts.txt 和剪贴板各自的结果。这里只确认系统读取，不以预览替代手工写入、自动同步或退出清理。

8. **hosts.unix-writer**。Host/Task.ts、HostsSettingsController.ts 和原版 Helper 的托管块对照 HostModule、split_dns、darwin_sites、darwin_hosts。手工编辑经确认后使用一次性票据复查源和结果摘要。自动写入使用已绑定的 UID、数据根与旧块回执，保留并发冲突。NET11–14 实际区分新绑定、冷启动、取消和明确同步，托管块外的手工注释可增删。NET16–18 在默认根只留下一个符合原边界的块，核对已启用的 IPv4 和 IPv6，登记不变。
9. **hosts.split-dns**。按用户授权由同一 Go Helper 处理登记域名和别名，非原版局域网 DNS 服务迁移。NET10–14 核对仅分域、改名、关闭 IPv6、并用、正常退出、重开、仅 hosts 和删除末站。NET15–18 单独核实原 test 冲突、管理员特许、真实接管和恢复，详见下文。没有新增上游、全局 DNS、通用文件写入或远程监听。

## 从新增行为反查边界和修复

### H01、H02、H08 列表和菜单

Index.vue、ListTable.vue、Tomcat/ListTable.vue、Link.vue、Sort、Logs、VhostTmpl 和 CreateProject/new.vue 决定分组、菜单、行序与事件。NSH 用共享 SiteTable、SiteLinkDialog 和 Toolbar，项目切换保存原分组。搜索按名称与备注，过滤后再挂父节点。确认快速编辑按 ID 保存，重复名和完整表单异端口规则分开。未激活且全表已达三条时添加转许可证，后端仍校验。保留读刷新和失败重试，分域入口来自用户决定。

原先同行下方重复 Nginx/Apache 按钮且逐行打开可绕过低端口保护。MAIN17–19、WEB12–14 已将访问合并到逐行操作。主链接图标是否激活不决定能否点击。Nginx 无运行前置，Apache 保留平台、低端口限制，复制不受影响。Caddy 和 FrankenPHP 是独立受管入口，运行中且绑定匹配才可打开。相同 URL 的不同引擎行仍分别保留。Tomcat 站点主 URL 与 127.0.0.1 项目地址不同。缺 projectPort 时原版和起点均有 undefined 地址问题，未代填其他端口，保留为存量限制。

5ede1da4 曾以 phpBin 缺键识别旧格式，增加常态应用入口。用户明确所有登记均只留六项。d09f23ff 删除 commands 的第七项、SiteList 推断、Wire 与契约字段。ops-old-format137 的旧预期已替换。MAIN25、ops-old-format204 和两张更多菜单图核对旧格式及混合行的顺序与唯一性，打开不写 Web，原样保存 101 后生成配置，相邻行不变。ops-retry198 以真实目录冲突验证列表仅一处重试，更多没有重复入口。刷新同一修订和切组不清除失败，再试仍失败时仅一条提示。排除冲突成功后入口消失。未把旧格式、服务未启动或只读刷新当作失败。

同名不同端口按 ID 保存。导出保留完整行快照，老备份才按名读三个旁件。重复名不能用最后一条覆盖另一站。导入继承预览、一次性令牌、私有文件、重读摘要、冲突隔离与合并保护，未照搬原版直接整表覆盖。旧自定义片段保留原文，不因映射失败而执行。取消不提交。排序、复制、定位和退出清理不重建应用映射。

### H03、H05 编辑与重写

按 Edit/nginxRewrite.vue、rewrite.ts、static/rewrite 和 #700 核实。手工目录递归列入，按完整路径区分同文和同名模板。初始无反选，动态分组和筛选可用。模板进入可编辑草稿，应用前和渲染时都要求编译文本。原始 36 份保留空格、尾换行及内容相同的不同项，独立于 PHP 建站七份预设。新增或重建时识别框架，普通编辑显式清空不回填。park 子站重新识别并校验实际根。旧客户端省略字段保留登记。任意新增指令拒绝且可继续编辑，已存在的未识别正文不被替换或自动激活。

原始 Livewire 前缀与 Filament 正则会影响受管脚本匹配。运行时保留隐藏文件、PHP socket 和非执行后缀保护的优先级，解除 Livewire 前缀对正则保护的抑制。catalog150、web150、oldrules151 分别覆盖语法、真实请求与旧数据。WEB18 验证选中 PHP、未选 PHP、隐藏文件、非执行后缀、静态资源和邻站。没有改写原模板文件来通过语法检查。

第一轮重开测试先删旧文件，无法证明旧来源不回滚已存模板。重测保留 101.conf，来源戳只抑制已见的同一版本。先改草稿再出现空文件不会覆盖选择，随后外改、取消、清空保存和等待后重开见 MAIN28–29、rewrites167、rewrites171。101、102 同名异端口和歧义文件分别核对。旧域名和 ID 双向相撞时拒绝借名读邻站，按 ID 的托管文件只在明确打开时创建。

第二轮 red169 先复现 60 轮读表 60 次和相撞记录改写文件。修正后未变登记及不允许编辑、修订过期的空候选同样缓存，元数据变化后可重读。192 个模板的稳定轮询不重传整个目录，轮查最多 128 个文件及目录元数据，选择时重新核验并读取正文。目录很大时原地变化可能跨多轮才更新标签。保存再次检查修订和归属，macOS 删除时保留大小写仅有差异的存续登记文件。green169 两项反例恢复。editor167 卸载后 2.3 秒读取计数不再增加。00e7578f 改为成功扫描后插入目录缓存，夹具按 Result 传播失败，未改命中逻辑。

### H04、H07 直接消费者与生命周期

原版 App.vue、util/Host.ts、Service.ts、Host/Task.ts、MCPTools.ts、TomcatSiteSaveOperation 和帮助程序控制器分别提供启动、变更与清理依据。站点先提交登记，Web 应用、网络与已保存结果分开。ops-retry134 刷新后丢失失败按钮，135 修复同修订刷新和切组后仍有一个重试，冲突移开后只重新应用，不重做登记。登记成功后服务错误不能抹去已提交结果。

项目成功回执使用真实组件和 Rust 保存，Composer 成功由夹具提供。handoff131 的 Tomcat 分组缺 Web 编辑器在 136 修复。handoff141 复现首站发现被刷新取代后下一次 Tomcat 保存修订过期。cf56fc49 将交接收尾和共享登记重读放在首站异步发现之前。142、143 和 handoff157 核实回填 public 及 Laravel、取消、保存、同一分组紧接着添加 Tomcat。此路径没有证明从原生面板导入后立即新增。

启动或登记变更成功后共享快照。系统写入开启时先尽力更新私有文件，关闭且有待清理块时等待该块成功清理。坏登记不覆盖旧预览，未绑定数据根不因生成预览获得系统权限。私有文件按站内排序和全表首次出现去重，过滤 localhost 及子域等保留名，IPv4 后可选 IPv6。复制按每站一行仅 IPv4，保留别名次序，不重写预览。服务端授权、按账号与数据根绑定及原托管块身份另见 NET10–18。

## L2 直接影响

- **安装观察与首站启动**。Apache、Nginx、Caddy、FrankenPHP 的 Module.tsx 新增 installed 只查当前安装数组。PHP 的 runningVersions 按二进制对应的实际状态筛选；版本显示不改变运行时身份。Composition.ts 经模块可见性和站点 owner 取值。SiteEngines 在未初始化时按各模块已存目录批量请求 application.installed 的 load，目录读取失败不扩大扫描。没有为行菜单调用自动选版的 initialize。Rust 原有安装发现可能准备公用目录、缺省页、配置或缓存，不能承诺完全无磁盘副作用。MAIN09、27 证实真实安装可见、菜单顺序正确，未代选或启动。
- **运行实例**。FirstSite.ts 先取首个可见已安装的 Caddy、Nginx、Apache，检查端口、登记、当前代次、忙态和已占用实例。首次保存才准备 owner，运行前复核，启动失败不偷偷改选。FrankenPHP 有运行与访问入口，不增加首站回退。PHP 只匹配已登记 bin。WEB08–10、12–16 的真实监听、响应及退出比仅检查状态字段更强。composition.rs 的 site_services 只查 registry.loaded 和 held PID、phase，未打开 Tomcat 页也能识别已持有实例，不为查询初始化冷 Tomcat。真实 JSP 三次响应与冷页反例分别计。
- **Tomcat、Cron、语言项目**。两个列表共享工具栏和链接弹窗，独立分组和 owner。WEB10、MAIN03、19、22、26 覆盖切组、树、项目链接、重启和交接。原版 Cron 的省略、0、站点 ID 区分所有、全局、站点。MAIN06 验相同域名的数字和字符串 ID 及各自目录，固定范围返回未串行，未把禁用任务发布到系统。MAIN10、24 的四种语言只由 PHP 回传目录和重写，安装项目与回执夹具分开。共享 ChoiceField 新增可选 triggerClass，未传入的消费者保留原尺寸、边框、禁用和背景分支。
- **应用路由及数据库**。MCPTools 的创建、更新、删除由同一 HostModule 串行提交，随后只查网络状态。NET01 确认已关闭或成功时没有多余的手工确认提示，网络异常和脱敏 Web 错误分别保留。MySQL、MariaDB 共用 AdminSite，NET03 在现有下载、实例选择和确认保护下验证 phpMyAdmin 取消与成功。创建后只读状态，不重复登记、提权或重放下载。没有借此改变数据库 owner 或系统调度。
- **跨文件失效**。gate172 在 module.apache 的 apache.foreground-service 处报告旧独立后审失效。affected170、changed170 是当次影响筛查，列出 51 条、12 个目标，其中 Nginx 38 条共享路径。Apache/PHP 等被动观察改动会改变整文件摘要，不能据此判定安装、配置、包或启动组行为全部回归。反过来，Caddy TLS 适配、风险绑定、Tomcat 共用登记及应用组合并非纯机械改动，已按以上站点消费路径实测。ClickHouse、HTTPServer、PostgreSQL、RustFS、ImageCompress 等还命中组合文件，未发现站点为其新增专属外部操作。该统计不是新 HEAD 全局通过结果。未替其他目标重签，未用站点 L2 代替旧目标完整后审。默认检查仍须另记实际结果。

## 验收场景逐项复核

按正式入口反查 plan173 的 13 个必需组。以下 21 条只对应列明的实测条件。已核对 5c97d2e7 收录的文件与实际运行图，抽查 m138、m139、ops-retry135、handoff142、m169、m170、rewrites171 的原图与归档字节相同。

core.entry H04-first-site WEB08–09 从空登记正式入口保存，未先开服务页。HTTP 与真实 PHP 返回版本可读，修改和删除后请求目标改变，退出回收。

core.failure H01-registry-recovery MAIN11–12 损坏的 JSON 初读和重试均只显示一条错误，未被替换为空表。已有行刷新失败保留内容，修复后刷新取新值。

core.scope H04-web-consumers WEB03、08–10 两个 PHP-FPM 与真实引擎按登记 bin、站点 ID 和监听验证。Tomcat 运行态查询及实窗 JSP 分开验证，未声称为一次 MCP 到 UI 链路。

ui.frame H02-window-geometry MAIN01–02、07–08、15–16、30。1200 常态与 800、960、961、1440 对照，检查折叠、整窗、弹出、返回。抽屉 500 pt，800 中文深色和 1440 英文浅色编辑区按钮及正文可见。原版内容夹具侧栏留白，侧栏另取真实可见样本。

EFFECT icon H02-window-geometry 独立核验 original-en-aside.png 与 native-en-aside.png 的 SHA-256 均匹配候选。英文浅色、选中站点、展开侧栏，2 倍整图分别取 [54,286,76,90] 与 [54,234,76,90]。按主背景通道差大于 55 测得前景 335 与 346 像素，边界均 x=14..45、y=30..59，实际 32×30 px 即 16×15 pt。屋顶、两侧和门洞可辨，四周均有留白，无贴边截断。不同栅格边缘不改变外框或宽高比。

ui.controls H02-conditional-toolbar MAIN11–12、15–17、27。核对加载、空表、满行、无结果、读取失败、重试和忙态，两个开关按状态显隐。空表仍可添加及导入，导出禁用。输入过滤清空后恢复，按键选择另见 MAIN28。

EFFECT labels H02-conditional-toolbar 按中英文整窗的实际文字核对 PHP Projects、Add、更多三点、Open hosts file、Enable、可选 IPv6、DNS 和刷新图形。中文对应 PHP项目、添加、打开hosts、启用。关闭写入时无 IPv6，开启后紧随启用。800 宽两开关与 DNS、刷新同在 y=46，DNS 热区从 x=716.5 起宽 32，刷新从 x=750 起宽 28，无互相覆盖。表头 Site、Search、PHP Version、Comment、Action 对应站点、搜索、php版本、备注、操作。空表为 No Data 或暂无数据。弹窗 Site Links 或站点链接，行末 Copy、Open 或复制、打开。按实图和点击结果核对三点与刷新，不以控件 ID 或无障碍名称替代。

ui.extras H01-menu-scope MAIN01–05、18–19、23–25、27。两组更多依次为导出、导入、复制、定位、模板、新建。无引擎 Web 行为打开、编辑、子站、链接、日志、排序、定时任务、删除。四引擎可用时链接后依次插入 Nginx、Caddy、Apache、FrankenPHP。Tomcat 仅打开、编辑、链接、日志、排序、删除。逐个打开六个模板和四种项目，关闭重开保留语言。旧表、混合表与新表同为六项，原有刷新、失败重试和新增 DNS 分开归因，链接按各引擎保护，未发现额外右键或页脚入口。

interaction.nested H08-link-scroll MAIN02、03、17–19。八条链接在 800×600 缩窗实滚，列表高 300，末行复制 y=414 高 32，剪贴板取回对应地址。关闭提示不关闭弹窗。排序预览与提交分开，反复切回初值不落盘。

files.write H01-backup-files DATA02、05 核对独立目标 JSON 和三份按 ID 的配置，换根恢复可读。登记及源配置逐字节不变，当前受保护根内另存被拒，未新增文件。此处结论限文件路径和内容，面板操作另列。

files.collision H01-import-snapshot DATA02、04–05 预览后修改、移除、链接替换和重复令牌均不能覆盖新状态。完整快照中缺项以登记为准。最终 UTF-8 超过 5 MiB 时在写附件和替换旧备份前失败。

batch.mixed H01-batch-companions DATA05 核对 ID 11、12 同名异端口及 13 独立站点。首次旁件一成两跳过，再次三项跳过并保留已改文件。两个歧义项计入未输出旁件，三条内嵌数据都能读回。

messages.error H03-stale-save MAIN13 过期修订保存失败，顶部 y=16，一条本地化提示，旧副本零。关闭未点穿，草稿及磁盘上更新的备注各自保留。

messages.lifetime H03-error-retry MAIN11–14 核对手动关闭及第二次自动消失，再等 2350 ms 无重弹。模板错误只在对应抽屉显示。WEB13 提供服务异常反馈及恢复观察，网络异常仍由独立状态持有。

dependency.cold H04-cold-priority MAIN09、27、WEB08–10 冷站点页可看到已安装未选的配置入口，日志初选命中 Caddy。缺失时无该配置，隐藏由 isVisible 排除，明确刷新或离页使旧观察失效。真实首站 HTTP 200，端口冲突不启动替代服务。

drawer.overlay H03-drawer-state MAIN08、13、30，WEB07。核对抽屉重开、滚动、添加修改移除代理、无效输入阻止保存、放弃确认取消后仍可编辑。顶层错误可关闭，正文和下层页面没有接收该点击，证书连接另有实际握手。

config.persist H08-template-revision MAIN04、14、24。Nginx 普通模板 Cmd+S 写入并恢复默认字节，六个模板打开均有非空文本。软链接读取拒绝，替换后在原抽屉重试，取消未改旁文件。另存边界限实际提供的操作。

config.effective H08-vhost-response WEB01–02、07、12、14。站点专属索引或压缩指令写入后重读实际响应，核实邻站独立。重启冲突和用户停止引擎的待应用状态不当作已在线生效。

logs.rotate H08-log-follow MAIN09 与 ops-logs40。核对 verify-site-operations.py 的日志步骤，101.log 追加、改名和重建后读到新内容，取消清空保留，确认只清活动文件，101.log.1 和错误日志保留。切换后偏好匹配，登记未改。长行、多字节及定位由共享读取探针补充，未把一次 UI 轮转外推到所有引擎。

tasks.owner H07-ticket-owner NET04–05、WEB15、MAIN26。可控传输核实同一 owner 单飞、取消、旧响应迟到、释放期间不发授权。私有端点异根票据无效，第一目标挂起时第二目标能完成，各只同步和清理一次。同目标并发只消费一次。交接失效与重试实窗另验。此条不证明系统 Helper 实际安装。

tasks.partial H07-independent-results NET04–06、DATA04、WEB15。模拟单侧失败时另一侧结果仍在，重试不重复安装或重做成功的清理，刷新警告独立保留。真实登记成功、Web 失败和未绑定网络失败各有反例。Go 回环与可控端点未代替系统 resolver。

wire.contract H07-protocol MAIN25、28–30、NET01。核对已移除 hasLegacyWebSites、保留可选 rewriteStamp，新旧负载、siteRewriteFiles 和 siteRewriteTemplate 实际路由及越界拒绝。wire193 匹配 82 类和 634 方法。arch193 拒绝依赖反向、环、私有导入及错误声明，保留发现、标准及专属操作的边界。注册基础设施和热切换机制没有扩展，任务排空见 NET05。

panels.native H01-native-panels 核对[面板记录](../evidence/macos/hosts-main/panels.md)及 6171eba9 中限制进程和私有目录的 Swift、Python 驱动。PANEL01–06 打开与保存均验证两次取消、原件不变和随后确认。项目根、证书、密钥见 ops-paths210。ops-finder225 选中 app.hosts.txt、项目根及显式创建的 101.conf。ops-qr-panel230、tc231 的两张 300×300 PNG 解码含端口，Finder 选中及下次目录一致。PANEL07–08 及 ops-quick211、tc222、tc224 核对跨组重名回滚、焦点移出只存当前行、遮罩不触发下层启动组。

backup209 实际导入及重开成功，随后成功浮层挡住再次打开菜单，整轮失败。对照导入、预览、重启截图与驱动断言，两条旧登记和定时任务引用仍在，取消预览无登记。backup218 仅续验导出和 Tomcat 交接。导出 51 的 JSON 与独立 Nginx 附件后再开仍定位 Host-Export。Tomcat 分组导入两条 Web 记录后直接新增 after-import.test，无需手动刷新，前两条及源文件未改。未将两段合报为一次全通过。

## 不适用组及边界

以下限站点主模块。PHP 下拉是站点现有运行时绑定，安装列表指软件安装管理页。服务类排除只涉及独立服务版本行，不能排除本工作包的 Helper 或直接引擎联动。缓存类指版本扫描跨进程验收，模板缓存另验。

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

## 验证等级与结论

- [公共探针记录](../evidence/macos/module.hosts-probes.json)与 probes30、plan173 对照。ConfigActionsReview 两项、ConfigScrollbar 一项、LogReader 六项，回执退出码均为零，计划无失效项。核实共享配置动作、滚动及读取器的应用范围，站点专属入口另用 MAIN04、09、14、24 和 WEB01。不能以通用滚动条测试代替站点实际日志轮转或原生文件面板。
- hosts172 在 1dc1d5b6 的 72 项含 Vision 和 Nginx 语法通过，nsh172 构建完成，保留原字体与 Tokens 警告。00e7578f 的 files174 九项和 lint174 通过。audit174 扫描 997 个文件，错误 0，警告 226；不宣称全仓零警告。末次只读复核没有重跑以上命令。
- f25f5d9d 的临时授权修复与本机接管分开复核。elev175 两项，gofinal194 竞态测试通过，保留 LC_DYSYMTAB 警告。d09f23ff 的 hlib193 仍为 72 项。libs232 完成，audit232 报告 0 错误、226 警告。以上为日志复核，未在审签中重新执行系统操作。

### 系统证据与授权边界

核对[网络记录](../evidence/macos/hosts-main/network.md)、实际截图、生产调用及失败日志。NET10 的界面原生安装先遇 Desktop 读取拒绝。elevation.rs 调试路径改为普通用户在 /private/tmp 排他创建随机 0600 文件，持有到授权命令返回并清理。相较前审建议的私有目录，实际由私有文件权限、临时目录防跨用户替换、编译期摘要与 root 私有副本双检保护。固定脚本从 / 启动，正式包的双签名检查未放宽。

l2 在安装及首次分域查询通过后因通知遮挡超时。l3 续测旧块保护、重新确认和 IPv6 切换。更名后手改前后摘要前缀由 8934c506 至 4524ac61，撤改、清空再同步回到原值。正常退出清块、撤路由，重启不重装。rootcargo176 经真实 Helper 核实异根拒绝及分域冲突时 hosts 可独立成功。临时根测毕恢复 v50。上述 UI 安装使用当时的调试中转修正，尚无本机特许，不能单独证明最终 Go 产物。

本机特许可从 root 保护的凭据绑定到单一 owner、目录及原件身份。darwin_site_test_route 和 resolver 核对授权内容、权限、ACL、单链接、原文、大小写和目录身份。固定同卷交换 test，保留真实原件，缺失公开条目时排他恢复。预览不交换。核实 scope189 两个反例的修复，其他绑定不得补占丢失的槽位，闲置外部改动不阻止无关域。补核恢复中同名异大小写冲突及无 cgo 时拒绝。测试夹具以相同 21 字节验证未授权仍冲突，未将此例外推广。

NET16 的本机一次性部署复用安装脚本并单独建立受保护备份与授权。初版脚本过早释放回滚包，最终脚本延至运行器摘要、默认根与鉴权健康核对后。default205–208 见同名 v51、revision 2、PID 2848。仅 DNS 时系统文件不含该站，系统解析、UDP A、TCP AAAA 命中回环。关闭还原原 inode、21 字节、属主、0644 和默认端口 53，1053 双协议可再绑定。再开两个开关，IPv6 保持，登记未变。按用户决定最终保留 v51 绑定新版默认目录，原件在启用期间备存。未将这次单独部署记为界面第二次安装，未将临时根的退出观测重复计为默认根退出。

### 独立后审摘要

按冻结的九项和十八个方向复核来源、原版保护冲突与用户决定。21 条验收、13 组排除和两条 EFFECT 对应当前站点范围。核对后未见阻止本站点行为通过的未结问题。下列摘要只覆盖本站点清单，跨目标历史摘要失效及正式发布不据此签结。

另核 inputred234 先复现嵌入资源无法登记，inputok235 两项通过。比对 nginx.rs、SiteRewrite.tsx 共同读取的 contracts/site-rewrites.json 及 elevation.rs 的安装脚本、初始化脚本与启动 plist。check-migration 仅在指定行为及读取者同时登记时接受四个固定路径，未开放同后缀文件。当前摘要含四项内容。按实际候选重算，核对生成的观测与原证据逐字一致。

PARITY module.hosts hosts.nginx-sites hosts-main-independent-post APPROVED 714278144f2297aa60c112c44fee07c86f7f43ff43e88de0969acc43ed492d52

PARITY module.hosts hosts.apache-sites hosts-main-independent-post APPROVED 038c3aef8e60a04804fbd45140bfba4f63e5a93bc133cbe49036473591e4e550

PARITY module.hosts hosts.system-file-preview hosts-main-independent-post APPROVED 108cbbbeefed37ee8e5f710de0775b4f8407557f1b13f805aa1db8d1dbf81177

PARITY module.hosts hosts.caddy-family-http hosts-main-independent-post APPROVED 6ff682450bb51d528fedd1465c9021d237da95265ef5c39e80c5c5d2c4771aff

PARITY module.hosts hosts.caddy-family-https hosts-main-independent-post APPROVED de7d6cc7242b2f5ee30b3e62e5f60c03e7802a23ebe5257808200b0ca0116452

PARITY module.hosts hosts.automatic-site-certificate hosts-main-independent-post APPROVED 5e0017161cc5478fefc7926f3ea63bf5f608ccee72fa4546082d611226dadce8

PARITY module.hosts hosts.macos-ca-trust-query hosts-main-independent-post APPROVED 8f469f0be0c823e20a39164221820cfc6966fb0798633f6cab925348f7b29efa

PARITY module.hosts hosts.unix-writer hosts-main-independent-post APPROVED faea52bd6c4ac67fc53a239156a657be6184d2206cb1639302639b1e08ec5e02

PARITY module.hosts hosts.split-dns hosts-main-independent-post APPROVED 42a33115e6cb95f2a116ba00c39b9e8532af51a211fac0a710e8876110996fd7
