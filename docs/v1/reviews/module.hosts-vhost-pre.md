# module.hosts 四引擎站点 Vhost 增量独立前审

独立 reviewer `/root/review`。平台 macOS arm64。**前审允许进入生产代码改动**，范围为单站四引擎配置、相应模板和实际消费路径。未作实现后签结，未执行编译、服务或窗口测试。

## 冻结与交换

继承[九项原前审](module.hosts-pre.md)首次迁移起点 `793c0b0c920765683e463c1531a9408cc0525482`、最初脏树和各行为的正反向断言。保留[主界面前审](module.hosts-main-pre.md)与[已验基线](module.hosts-main-post.md)的既有决策，以下仅变更本次授权部分。不增加重复计划或给其他目标签结。

- 原版固定在相邻仓库 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，核实时 HEAD 一致，工作区干净。此次 Rust 起点 `98beb1cd7fd5fdffeb1e383da76070e2bd1dcbfb`。起点记录在 `/tmp/flyenv-vhost.dal5zt9o`，以下均为 SHA-256。
- `start` 为 `e6a621c067d32f497447b4932fc06e9ca97c91e1787f3d03be26f6d12557711f`，109 项已跟踪文件修改、2 个未跟踪文件。`start.diff` 为 `fa7feffebc38bb2248d6c8bd13c1ca635a444bebbfe24e21b731b24533c050e8`。保留用户已有 Hosts/Module.tsx、Page.tsx 与 Tomcat/Sites.tsx 加载态、Conf/index.tsx、Notification.ts、共享协议和其余工作区修改。后审只从实际起始内容算本轮变更。
- 按迁移技能先从原版提取行为和历史，再对照 Rust，首轮 `pre-findings.md` 为 `c350743978fe58653574283dd101c74cb2603c749ab57d670e6f942ea52e8630`。交换主清单 `plan.md` 为 `e57124e7486f0f45713463acb272a8147ed1431222f706ab743782a1ab6d1206`。双方 V1–V7 均有去向。首轮对整篇手工配置保留白名单的意见被后续用户答复明确取代。

用户原话“站点vhost配置需要对齐到原版. nginx/apache/caddy/FrankenPHP的站点vhost配置,都需要对齐到原版.”。针对手工保存涉及监听、路径、证书和脚本的限制，用户明确答复“完全对齐原版, 不需要保护的阻止.”。据此，四个单站文档和原有六项模板均允许完整手写内容保存，不再以指令名称、参数或是否超出旧片段来拒绝。文件本身由应用按登记或模板身份定位，与文件内手写的引擎指令分开。没有授权让外来备份隐式执行、给服务额外提权、替换外部进程或放开任意文件操作。

## 原版必需行为

- V1 真实入口。src/render/components/Host/ListTable.vue:146–171、236–261、527。Web 行更多菜单在链接之后插入 Nginx、Caddy、Apache、FrankenPHP，图标 13、间隔 ml-3，配置文件加引擎名。各自 showItem 不为 false 且 installed 非空，非运行、非当前版本也可开。仅传 flag 和行，不用外部路径。切换过滤、同名异端口仍按 ID，不给 Tomcat 增设。
- V2 抽屉。Host/Vhost.vue 对照 style/index.scss:527、light/dark 和 util/Editor.ts。右侧 75% 全高、无默认头、禁止遮罩关闭，关闭销毁。55 高导航 pl-3 pr-5，左侧整组可点，关闭图形 24 内缩 3、悬停 #fdab1f，ml-3 后仅 base.vhostConTitle，英文 Vhost Config File，中文 Vhost配置文件。中间占满剩余，Monaco 可编辑、wordWrap off、主题与代码字体/字号/行高跟偏好。底部 60 高左右留 20，两枚紧邻分组图标 FolderOpened、save，20 内缩 2，顶端提示延时 600。无模板重置、导出、额外标题、解释段或常驻状态。Cmd+S 和按钮同路，成功仍在当前抽屉，关闭再开重新读。验 800 与常规 1200、中英明暗同数据、长行横滚和末行、焦点、遮罩、快捷键清理。
- V3 文件。Host/Vhost.vue:65–142，Host/index.ts:321–349。读取 BaseDir/vhost/<flag>/<id>.conf 完整文本。仅目标缺失才 initAllConf，按 Nginx、Apache、Caddy、FrankenPHP 依次补不存在的四文件，再读当前文件，不重建已存在同级。Nginx make 也写 ID 重写文件。定位是 Finder 选中正在看的文件。按钮原版无 dirty 门槛，直接写编辑器全文，写成功才 MessageSuccess、reloadWebServer()，没有自动关闭。原版初次异步 read 与 mount 各可初始化一次，迟到覆盖、空内容覆盖、I/O 失败无捕获均属风险，不照搬。
- V4 实际联动。util/Service.ts:4–41 无 hosts 参数，依次请求 Apache、Nginx、Caddy、Tomcat 各自 run 且无人 running 时的 currentVersion.restart，未等待结果。有意区分该调用和普通加站，不启动首站或 PHP。原版这里未列 FrankenPHP，不能把四个都已重启当原版事实。Caddy/index.ts 服务 run --watch，Caddy 与 FrankenPHP/index.ts 启动检查缺件，FrankenPHP/Host.ts fixVHost 跳过已有。运行时是否即时采用改动须单独实测。已存在的受管服务应用链及失败回执应保留，不能为了表面一致停止或重启外部服务。
- V5 生成与更新。fork/module/Host/index.ts:95、239–398。排除 java/node/go/python/tomcat。新站按重写填充和证书、Caddy、FrankenPHP、Nginx、Apache 生成。编辑缺 Nginx、Apache、FrankenPHP 任一文件或 SSL 开关切换走重建，仅缺 Caddy 由更新函数自补。普通编辑先处理根和自动证书，再 Apache、Nginx、Caddy、FrankenPHP 定向更新，目标是保留非关联定制。删除及改名不能影响另一 ID。不得从单站查看触发普通加站改权限、系统 hosts、证书签发或网络激活。
- V6 引擎语义。fork/Fn.ts:233 主名和别名去重排序。四个 fork/module/<engine>/Host.ts 和 static/tmpl/macOS、static/tmpl/FrankenphpVhost{,SSL}。Nginx 整个 server，HTTP 和条件 HTTPS 监听、名称、索引、根、证书、PHP 版本 include 或静态标记、独立重写 include、敏感文件、well-known、静态缓存及 ID 日志。Apache 完整 VirtualHost，SSL 有第二块，真实 ServerName 与别名、ID 日志、Files 防护、FilesMatch 版本 socket 或静态、Directory 索引、证书。Nginx 的 #Server_Name# 是 ID，Apache 域名和 #Server_ID# 分开。Caddy 和 FrankenPHP HTTP 名单省默认 80，SSL 另块默认 443，显式 cert/key 或原版 internal，root、日志、压缩、目录 index.php 的斜线重定向，Caddy zstd/gzip 按 PHP 版本或静态及 file_server，FrankenPHP zstd/br/gzip 和 php_server、轮转，端口优先自己的字段，老数据回退 Caddy。四种均有代理块处理，旧标记和模板误替换不可作为新增任意代理依据。
- V7 直接依赖。Host/Host.ts vhostTmpl 优先读取 VhostTemplate 下八种普通/SSL 文件，含无菜单的 FrankenPHP 配对，进程有 _tmpl 缓存。Host/Index.vue:59 和 VhostTmpl/{index,edit}.vue 仅 Apache、Nginx、Caddy 各两种，另走 Conf/drawer.vue，不把模板工具混入站点。Index.vue:227、295 仅 Nginx/Apache 与 rewrite 三个历史配置旁件，按 ID 找活文件，按名称导出再还原。保持本仓库重名与旧包隔离，不擅自加第七、第八项或新备份类型。
- 历史。git log -S initAllConf 的 4bdeb544 为编辑旧站缺件时先补再读，26f18f30 引入 vhostName 辅助，909a48de 补 Vhost.vue 的 ID 路径、Host/index.ts 及 FrankenPHP 独立端口回退。#700 同名 localhost 异端口原则。fork/module/Host/index.ts:460 起一次性迁移按 ID 生成和清理旧名。原仓 test 对 vhost、initAllConf、makeNginxConf 无直接命中。不能声称已有四引擎 UI 或服务等价自动用例。

## 双方差异及处置

### V1–V2 界面和操作

REUSE 行菜单、SiteEngines.ts 的可见性和安装观察、SiteVhost.tsx 的 Sheet、Editor、DocumentController、配置工具、错误层和快捷键。ADAPT 现有 SiteRows.tsx 附加站名和引擎的可见标题、指令说明、关闭命中区、遮罩行为、底栏图标间距和干净文档禁存。遮罩点击既不关闭也不触发下层操作。显式关闭保留现有未保存修改的放弃确认及忙态保护，不引入额外的每次保存确认。读取中与空文档区分，保存快捷键与按钮对已加载但未修改的文档行为一致，单次触发。关闭、切换与重开后无旧响应覆盖、快捷键叠加或遗留占用。打开未运行的引擎不额外启动它。

同态验收从真实主窗、侧栏站点、工具栏、列表行到更多菜单和抽屉，覆盖冷进入未先访问服务页、安装和显示组合、中文英文、明暗、800 与常规尺寸。对照原版全窗和编辑器有效区域、长行横向滚动与底行、聚焦、按钮悬停提示和成功/失败消息。原生控件替代 Monaco 和 Element Plus，记录可见差异与交互，不能仅验自动化 ID。模板 drawer 的两组工具包括定位、保存、恢复默认、载入与另存，单站不借用模板工具。

### V3 文件身份和旧数据

ADAPT 起点 `crates/modules/hosts/src/store/vhost.rs` 的单站路径 `hosts/vhost/managed/<engine>/<id>.conf` 和 VhostTemplate。起点仅存 index、DirectoryIndex、encode 等小段，运行时在 nginx.rs、apache.rs、caddy.rs 另行拼接，无法等价展示。按主清单让完整单站文本成为编辑、Finder、保存、重新读取及引擎消费的相同来源。保留私有根布局适配和必要的运行时副本，不能仅拼可见示例而丢弃手改。已有完整文件只读打开不改内容和时间，只有缺目标才补同站缺件。原版 Nginx 补件可能连带写重写文件，原有用户重写不得因此丢失。

保留 `readSiteVhost`、`revealSiteVhost`、`saveSiteVhost` 的受信路由和严格参数、登记 ID 与修订、文件修订和归属检查。新目标和被删除的已打开目标区分。核实同名异端口、大小写相撞、外部修改、目录或文件重定向、硬链接、跨引擎误用、删除再建、隔离旧行、错模板标志、登记更改后旧窗提交。完整视图由多个来源生成时，不能仅凭旧片段相同覆盖已变化的配置。定位选中确切原件，按保存后引擎消费结果判断，不靠目录或通知代替。

旧短片段、原生行内 flyenvVhost 快照和 flyenvArchivedVhost 归档分开。旧定制在转换后能看到且实际生效，手工保存的完整文档不能在重开时被误识别成旧片段。保留原始字节与旧包对应关系。检查 store/legacy.rs 的 candidate、store/backup.rs 及 application/src/legacy_site_backup.rs。起点对 flyenvVhost 调 Engine::accepts，若与编辑器共用解析器，解除手工白名单会连带激活未受信输入。此路径必须分开，尤其是伪造新格式、外来配置附件、同名不同 ID、缺附件和老 PHP 身份。不得让预览、导入、监听扫描或普通站点字段直接授予整篇配置执行权。

### V4 保存、重载和终态

REUSE HostModule 的 mutation 串行和原有受管引擎应用。单站先写文件再进入现有应用链，保存模板不立即部署。磁盘失败不触发重载。真实引擎不接受文本时保留可重开修复的文件，显示实际错误、已完成步骤和原有回滚或停止结果，不把配置已写等同于服务已生效。停止状态按起点保留待应用结果，不为保存激活服务或启动 PHP。失败不阻断独立步骤，UI 只清理自身状态，服务控制、回收与真实重载结果由受管实例所有者处理。

原版无参调用未列 FrankenPHP，原有 Rust 四引擎链已覆盖该实例，沿用且验真实效果。原版同时会请求运行中且空闲的 Tomcat，不能据此给单站手工保存新增跨服务控制。记录现有受管应用链的具体覆盖及差异，不能擅自终止、替换外部实例。服务运行且编辑未改变时也要能再次请求保存和应用，不能把无变化直接当作服务已成功。

### V5–V7 默认模板、生成与自由编辑

ADAPT 默认文档按上列原版模板逐引擎核对字段、注释、占位符、HTTP/SSL 多段结构及代理标记。Rust 自带默认值仍按其运行环境处理回环、证书、日志、脚本源码防护、根与实际 PHP 实例。把默认生成适配和用户显式指令区分开。不可借模板替换重新审查或静默删改用户主动保存的监听、路径、证书、脚本、代理及其他原生指令。是否可运行由相应引擎及现有执行账号决定，不给任意指令新增权限。用户手改存在语法错误、暴露端口、读写引擎有权访问的路径、运行脚本或使重载失败的风险，属于此次明确放开内容限制后的实际影响。

核对新建、park、普通编辑、同 ID 改名、别名变化、切换 PHP 和证书、端口变化、缺件、SSL 反复切换、删除及重建。未变化字段和无关定制保留，变化字段按原版更新，分清原版重建条件和数据保护。不可用粗放替换改到注释、另一站、相同数字的端口和路径。四引擎均验自定义内容重开与服务重启，不能只验状态页。六模板用完整文本恢复默认，实际新建与重建要采用对应模板，不得因打开或保存模板而重写既有站点文件。FrankenPHP 有独立默认来源，不增设新菜单，不错误套用 Caddy PHP 版本。原版缓存可导致模板变化延后，验证应用时机并记录差异。

## 后审闭环

- 继承 H01、H02、H04、H05、H08 的直接动作，H03、H06、H07 仅核对登记编辑、证书、映射等直接影响。直接行为为 hosts.nginx-sites、hosts.apache-sites、hosts.caddy-family-http、hosts.caddy-family-https。原九项中另五项不扩展权限或产品范围，按真实变动复查引用与摘要。受影响公共入口另核必要消费者，不以本站点验收替其他目标签结。
- 正向用固定原版真实生成样本与同数据界面对照四个完整配置。反向由 Rust 入口、Finder 所选文件、文件内容、启动和重载后的实际响应及日志回溯依据。覆盖 HTTP/HTTPS、SNI 和别名、静态、PHP、反代、重写、同名邻站、独立端口、跨进程及原自定义指令。使用私有测试根、受管服务及无害配置，至少包含各引擎超出旧白名单且能从真实请求区分的修改、配置语法错误、恢复后复查、相邻文件和外部服务不受影响。不得把自写正则、读回或模板快照视为生效证据。
- 基线用例仅阅读。复用 store/vhost/tests.rs、crates/application/tests/wire/hosts.rs、crates/application/src/legacy_site_backup.rs、tests/ui/verify-site-main.py、verify-host-sites.py、verify-caddy-sites.py、verify-legacy-site-import.py。起点有整篇替换为短指令、精确断言短文本及干净保存禁用的预期。按新语义改为完整文档修改、验证原有效字段及真实服务，保留旧输入兼容和未信任导入反例。单独保留补件、旧定制、外改冲突、Finder、模板恢复、干净保存及抽屉同态图。脚本调整本身不证明通过。
- 按任务书从真实失败输入和现有起点记录差异。后审必须以实际 diff、同状态窗口、回归与系统结果复核，再决定签署。缺失的原版截图、错误分支或未跑引擎应列实情，不降低标准。正式签名发行和其他操作系统不在本次 macOS 实测内。

## V5、V6 增补 · Caddy 与 FrankenPHP 双段反代

用户针对“新建时会在 HTTP、HTTPS 两段都写反代，普通编辑后，原版的替换逻辑可能只在第一段留下反代”明确要求“这个是BUG吧? 直接处理下.”。独立核实为原版缺陷。此次授权修正两引擎在站点增量编辑时的反代更新和缺段恢复，不将原版遗漏冻结为兼容行为。

- 固定原版 `src/fork/module/Caddy/Host.ts` 第 10–31、72、91、198–207 行和 `FrankenPHP/Host.ts` 第 16–37、73、87、164–173 行。新建分别处理 HTTP 与 HTTPS 后拼接。普通编辑进入 hasChanged 分支后改为整篇调用一次。函数只取首个匹配的标记块，连续两次替换可删掉两个相同块，再只在首个 file_server 或 php_server 插入一次。即使代理数组没变，改名、改根或改端口等触发更新也可能丢掉 HTTPS 代理。两块不同时还有残留旧规则的风险。
- 复核 `tests/parity/verify-original-site-vhosts.mjs` 及同目录临时证据 `/tmp/flyenv-vhost.dal5zt9o/reference.json`，SHA-256 为 `0179ba58af931d763609d2bbd83d5cfa41a1367a90da237cf9e1478579182edc`。row82 的 secure 与 changed 均为 `/api` 到 `http://127.0.0.1:18881`。Caddy 在 secure 第 24、59 行各有一条，changed 仅第 24 行。FrankenPHP 从第 27、65 行变为仅第 27 行。两份 changed 仍有 HTTPS 段和手工注释。原脚本仅断言名称、根与注释等，不足以证明双段反代正确。本轮复核样本，未重跑原版。

后审核实以下正反例，按两个引擎、两种协议分别计，不以全文数量代替分段归属。

1. 新建带反代的双段站点，随后只改普通字段，HTTP、HTTPS 各保留一份完整的站点管理块，各规则仅出现一次。无代理到新增、变更路径与上游、多条规则增减、全部删除逐步复核。删除后两段均无残留管理块或旧地址，原有 file_server、php_server 和非代理路径仍有效。单 HTTP 站点不凭空加 HTTPS。
2. 用上述旧版 changed 缺块形态进入普通站点编辑，登记仍有规则时恢复缺失段。补测仅缺 HTTP、两段原内容不同时更新和再次编辑不重复。仅打开文件、手写保存或查看模板不触发修复。不能把任意手写文档当作缺块样本。
3. 保留两段管理标记之外的手写反代、注释、匹配器、嵌套块、证书与静态/PHP 定制，避免把注释或其他站点中的同名词当插入点。手写全文仍按已授权策略保存。已有配置无法可靠辨认站点段时不得以整篇重新生成抹去定制。
4. 真实受管引擎按独立端口和 Host/SNI 验证。两段实际请求应命中当期测试上游，旧目标不再接收请求，移除后回到原非代理行为。重开与服务重载后复查文件和响应，邻站及其他引擎文件不变。
