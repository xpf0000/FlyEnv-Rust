# 系统 Hosts 与 FlyEnv DNS 抽屉独立后审

2026-12-28，审查人 `/root/hosts_drawers_post`。依据[抽屉前审](hosts-editor-dns-pre.md)与[本轮行为说明](../modules/hosts-startup-editor-dns.md)，复核 `module.hosts` 的 `hosts.editor-helper` 和 `hosts.resolver-reveal`。启动登记及安装后的托管写入另见[启动后审](hosts-startup-helper-post.md)。

## 取证边界

查过两仓的分支、工作区和提交。原版 `../FlyEnv` 为干净的 master，固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Rust main 起点为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加 1297 项既有改动。下文临时文件均相对 `/private/tmp/flyenv-site-helper.U0CccEMh`。重算 `dirty.json` 的 SHA-256 为 `e641b623e23a56e7d9c8e8e87c02714bc3c5028320985e9fe319508984ce3d1c`。前审两个清单分别列 31 和 25 项，去重后 41 份 `start/` 文件与索引和前审摘要均一致。实际增量按副本或起点提交逐文件比较，另读新增源码和夹具。

直接查阅用户图 2–4、固定原版及历史修复、原生实现、脚本、运行日志与截图。运行结果来自实现方。审查人未启动应用、执行测试或构建、请求系统授权、操作访达或改写系统文件。正式窗口、隔离组件、替身和源码推断分别给出结论。

## hosts.editor-helper

### 来源与最终用户路径

1. 固定原版 `src/render/components/Host/Index.vue` 的 PHP 和 Tomcat 共用工具栏。打开系统 Hosts 与更多菜单里的 `BaseDir/app.hosts.txt` 定位独立。`Hosts.vue` 从右侧打开 75% 宽度的抽屉，关闭销毁。按 `src/render/style/index.scss` 的 `.host-vhost`，导航高 55，标题和关闭共用点击区，编辑器填余高，底栏高 60，先定位后保存。原版没有右上角刷新。起点已有文字刷新、预览标签、写入确认和修复入口，图 3 授权整理布局、替换刷新控件。
2. 原版 `Host/UnixHosts.ts → AppNodeFn.ts::host_readHosts` 返回内容和摘要。`Hosts.vue::getConfig` 在失败时销毁编辑器并发带路径的 `MessageError`。已查 `f84aed13` 的严格读取修复及[原版普通读取失败图](../evidence/macos/helper/manual-hosts/original-manual-hosts-1200-read.png)。`fork/Helper.ts` 可另发安装通知，`render/util/GlobalIPCOn.ts → render/store/helper.ts` 在确认后进入安装。`6fe1e4df` 增加立即可见、可关、在终态撤下的进度消息。用户图 2 指向两条反馈同时出现的情形，普通文件错误仍有明确原版依据。
3. 新版 `Toolbar.tsx → Module.tsx → SystemHosts.tsx` 沿用手工读取参数 `{manual:true}`，同时查写入状态。首次读移到抽屉第一次布局，防止即时失败时上层确认先挂载。状态探测不可写和本次读取失败分开处理。`writer/unix.rs` 通过 `editor_peer` 检查业务健康和目录绑定，签名读取失败直接传播。另一登记根可保留普通只读预览，无法据此写入。`bridge/index.ts → App.tsx → FlyEnvHelper/Controller.ts` 处理结构化 `helperUnavailable`，编辑器对此类 Unix 错误收起重复红条。普通拒绝、策略错误、未确认回执和 Windows 读错误仍走路径提示。显式修复仍由 macOS 的 `SiteNetwork.enableWriter` 复核版本、确认并按当前目录登记。
4. `SiteRefresh` 保留 `hosts-refresh`，按钮为 32 点，图标为 18 点，提示及辅助名称复用刷新词条。只有读取中旋转，减少动态效果时静止。安装期间保留进度，撤下重复入口。仅本抽屉向 `MessageLayer` 传 55 点上边距，其余消费者默认零。路径取已读快照、宿主状态或 Unix 固定值。读失败令快照失效，禁用保存和快捷键。保存完成后回读失败单独处理，在提交期间继续编辑的新草稿只读保留。解除授权等待不会重放全文。

### 证据和反例

- `hosts.editor-helper.forward`。起点 `repro.log` 记录 `manual prompt 1 duplicate error true`。`before.png` 与图 2 均有同一条红字压住抽屉顶部。`startup-3.log` 对应的 `tests/ui/verify-site-startup-helper.py` 从正式 `App.tsx` 启动，先取消启动确认，再点站点入口。核过 `window/enabled-read.png` 与 `window/enabled-hosts.png`。在 1200 × 800 英文浅色、2× 下，确认前景只有一个 Warning，取消后居中显示锁、说明和一个安装动作，底栏保留真实路径与禁用保存。右上角是刷新图标。Cmd+S 没有引发安装，再点刷新才有新确认。站点名、数量及侧栏可见项在起点复现、用户图和改后样本之间不同，未作逐像素等同判断。
- `hosts.editor-helper.reverse`。`hosts-headless-2.log` 的前六例覆盖普通读失败重试、关后旧结果、确认取消、写拒绝保稿、已写后读失败、并发输入和撤销。第七例及 `probe-one.log` 均失败。`window/probe-question.png` 显示已生成的确认实际被抽屉覆盖，单查消息数不足以验证。首次布局启动读取后，`probe-two.log` 暴露夹具选择器误把斜线开头文本当正则，修正后 `probe-three.log` 该例通过。真实控制器和抽屉配合替身安装、补写和读写，核对一次安装、一次补写、手工刷新才载入及保存成功后回读不可用不重放。
- 已读原版 `043533fa:scripts/unix-hosts-dns-test.ts` 和 `scripts/helper-install-hosts-retry-test.ts` 的历史断言，涉及缺摘要不补读、拒绝外部修改、刷新失败不重写、成功后才补写。新版 `hosts-unit.log` 里 `after_install_publishes_only_owned_hosts_without_consuming_an_editor_or_resolver_action` 通过，限隔离端点。真实机器上的确认均为取消。

## hosts.resolver-reveal

### 来源与最终用户路径

1. 原版 `Hosts.vue::openConfig → AppNodeFn.ts::shell_showItemInFolder` 让文件管理器选中固定目标。原版站点无此 DNS 抽屉。`DNS/Config.vue` 的 `dns/dns.json` 会单独初始化，属于另一个服务。起点站点面板来自 `0f5c09f9`、`e30b4e2f`、`c3ed971c`。图 4 授权改名和逐条定位，保留工具栏缩略 DNS、监听状态、组别、开关和旧协议。站点中英文名称、开关、工具栏辅助名与提示、确认标题、待同步文案共用更新后的词典。
2. `SiteDns.tsx::Rules` 依次按冲突、已托管、所需但未托管、过期托管去重，每项仍可选中文本。点击仅提交域名和当时修订。错误显示在对应规则下方，其他 DNS 诊断单独保留。定位期间禁用并发定位，关闭卸载或修订改变时不回显迟到的错误。
3. `Wire.ts`、`contract.json` 与 `split_dns/resolver.rs::Resolver` 对应。只有 macOS 的 `hosts.ext.revealSiteResolver` 注册该操作。Rust 拒绝附带路径，持站点修改锁复核当前修订、域名格式和当前三组集合的成员资格。`status_locked` 离线仍从登记计算所需规则。在线时 `darwin_sites.go` 和 `darwin_site_dns.go` 的检查分支先于写入、监听变更及刷新返回。固定目录为 `/private/etc/resolver`，复核规范路径和末端普通文件，精确名优先，无精确名时只接受唯一大小写匹配。释放锁后 `links.rs::show_in_finder` 调 `/usr/bin/open -R`，等待退出并设 10 秒上限。该动作不接管任何根，不定位备份，不启动独立 DNS 服务。

### 证据和反例

- `hosts.resolver-reveal.forward`。核过 `window/enabled-dns.png` 与用户图 4。英文浅色 1200 × 800 的 480 点抽屉保留暂停、帮助程序不可用、独立红色诊断及三项开关。三站共用一条 `test`，另一个别名单列，右侧各有文件夹按钮。`startup-3.log` 明确记录 `PASS Finder selected /private/etc/resolver/test`。脚本先排除访达原已选中该文件的干扰，再点击并轮询唯一选择。该检查只涉及既有的 `test` 文件。
- `hosts.resolver-reveal.reverse`。在 `window/enabled-missing.png` 中，缺失别名下方单列路径，独立帮助程序诊断、另一条规则与开关仍在。刷新清除定位错误，无安装询问。脚本核对退出后的系统 hosts 和 `test` 的 inode、mtime、模式、摘要，另核登记正文、偏好文件身份。`dns.log` 覆盖正式入口空表、增加、编辑、删除、多个后缀与排除 localhost。`dns-headless.log` 的三例覆盖开关、失败恢复、分组、长名、过期规则及空态，定位调用由替身接收。
- `hosts-unit.log` 中本模块 120 项通过、3 项忽略。新增 `reveal_only_current_rules_without_creating_or_following_files` 通过，覆盖缺目录、缺文件、无关规则、旧修订、混合大小写、目标和目录链接。该例手工填充状态集合。`wire-retest.log` 匹配 84 个 DTO 或枚举及 651 个方法。真实桥负例包含额外路径、越界、无关规则和过期修订。成功型布尔样本为常量，访达动作另由正式入口验证。

## 初审发现与后续核对

1. 首版把 `helperRevision` 递增放在托管补写返回 true 之后。全局安装结束便回到空闲，若补写很慢或失败，编辑器可能重新显示要求安装的说明。原探针在同步调用中立即递增，无法排除此情形。反馈后已核 `SiteNetwork.ts::createHelperSync`，现在由安装完成回调先推进代次再发补写。它只提示刷新，写权仍由重新读取和宿主检查决定。新增测试与正式入口共用该方法，延迟补写后拒绝，要求显示独立错误且不再要求安装。
2. 首版让部分权限错误、链接和非普通文件与缺失共用文件不存在提示。修订后查明缺失才返回 `siteResolverMissing`，重定向和非普通文件返回 `siteResolverUnavailable`，其他错误也走定位失败文案。Rust 增补目录反例。首批定位替身全部即时返回，修订后增加慢请求、重复操作禁用、关后迟到失败和访达返回 false。正式脚本现检查缺失别名起初不存在且不是链接，退出后重做检查。
3. 尚待复核修订、最新测试、其他尺寸和主题、行为记录。中文深色、侧栏折叠、键盘焦点与辅助名称、实际系统批准、不同根、Linux 与 Windows 真机等未经本批证据确认。继续使用隔离根和受控授权夹具，保留实际系统不可写、无安装批准的验证边界。

首轮两项结论均为 OPEN。以下第二轮复核给出这两项增量的最终结论。

## 第二轮复核

2026-12-29，审查人 `/root/hosts_drawers_post`。两库 HEAD 和起点索引不变。再次核对 41 份起点文件、`current.txt` 中相关增量、[工作包记录](../migration/hosts-startup-editor-dns.json)及[编辑器](../approvals/module.hosts.editor-helper.json)和[规则定位](../approvals/module.hosts.resolver-reveal.json)的用户原话。逐项重算[实际源码清单](../evidence/macos/hosts-startup-editor-dns/sources.sha256)的 34 个摘要，均一致。[实测记录](../evidence/macos/hosts-startup-editor-dns/README.md)目录内的 17 幅归档图与运行目录同名图片的字节均相同，已分别查看。

### 编辑器与安装终态

- `hosts.editor-helper.forward` 通过。与首轮单站复现分开，`prior-ui.log` 和 `previous-*.png` 有相同三站与同一别名的旧发行包对照。旧包手动打开即同时有红条和一个询问，取消后红条仍挡住标题。新版 `startup-latest.log` 七种状态通过，其中显式开启的三站在正式 `App.tsx` 走完取消启动询问、打开系统 Hosts、取消、Cmd+S、刷新和关闭。对照 `enabled-read.png`、`enabled-hosts.png`，仅一次询问，标题完整，取消后恢复一个居中操作，刷新热区为 32 × 32 点。脚本核对禁存和手动刷新再询问。
- `hosts.editor-helper.reverse` 通过。`SystemHosts-final.log` 的 8 项均通过，含首轮失败的即时答复场景。新例用同一个 `createHelperSync`，确认安装后挂起补写，期间已显示等待刷新。让补写失败后，出现独立写入错误，安装按钮与询问计数仍为零。显式刷新才能读到正文，调用记录止于 `steps/read/install/sync/failed/read`。另测提交后回读不可用，确认取消后未重放提交。普通读取失败仍显示路径，不能提交旧数据。未观察到丢稿、重复安装或把补写失败归为安装失败。
- `states-recheck.log` 及 `editor-*.png` 覆盖英文浅色 1200 和中文深色 800、1519。居中操作、固定路径和导航图标均可见。宽窗的安装进度位于标题下，安装时看不到重复按钮，终态提示刷新后才载入。载入图右上角可见“刷新”提示。夹具替换了提权和文件 I/O，未挂载完整站点页。
- 根据 `original-next.log`、`manual-recheck.log` 独立重算[框位数据](../evidence/macos/hosts-startup-editor-dns/frames.json)。三种宽度各有就绪、读失败、写失败、成功后回读失败四态，导航、主体、底栏、定位、保存共 60 个框，240 个分量最大偏差 0.25 点。抽查 1200 读失败、800 中文写失败及 1519 回读失败的成对图片。普通错误仍保留，TSX 消息下移让开标题，回读失败仍有先成功后读取错误两条独立反馈。该度量未包含新空态、提示位置与预览标签。

### DNS 名称、规则及访达

- `hosts.resolver-reveal.forward` 通过。`previous-dns.png` 与 `enabled-dns.png` 的三站、别名、监听、授权、开关状态与排序相同。新版标题与开关统一为 FlyEnv DNS，只有一个共享的 `test`，两个不同后缀各有文件夹按钮。`finder-stale.log` 留下原先删除的选中项转换失败 `-2763`。复核修订后的 `finder_selection`，失效选择仅能被视为未选中，不会计作成功。若开始已选中目标，先移到临时标记并确认离开。随后正式窗口点 `test`，`startup-latest.log` 明确记录访达唯一选中 `/private/etc/resolver/test`。
- `hosts.resolver-reveal.reverse` 通过。脚本现确认别名文件及链接初始均不存在。点击后 `enabled-missing.png` 在该行下显示完整路径，独立连接错误、另一条规则和三个开关仍可见。刷新清掉行错误，没有安装询问。七组退出时均与起点比较，别名文件与链接未产生，系统 hosts 和 `test` 的 inode、修改时间、模式与内容摘要不变。`dns-recheck.log` 在正式站点窗口复验增删改与别名去重通过。
- `SiteDns-recheck.log` 的 4 项均通过。新增慢请求例确认两个定位按钮同时禁用，关闭重开再释放旧失败时无行错误，新请求返回 false 才显示一条定位失败，设置写入计数保持零。`hosts-core.log` 120 项通过，3 项忽略，覆盖修订、当前规则、非普通目标、混合大小写与链接拒绝。`preview-core.log` 三项通过。`wire-gate.log` 首次因离线补写错误失败，后续夹具明确断言该独立 `siteNetwork` 错误。`wire-core.log` 匹配 84 个类型及 651 个方法。

### 结论及适用范围

`Helper-final.log` 16 项通过。Windows 模拟首次编译未找到 `startup_receipt`，`WindowsSystemHosts-recheck.log` 重建后 1 项通过。Linux 模拟 2 项、SiteNetwork 5 项、SiteToolbar 3 项通过。Linux 与 Windows 真机未验。正式 DNS 中英文词条和辅助名称按源码核对，实窗仅覆盖英文 DNS。未将侧栏折叠、完整键盘焦点、屏幕阅读器或其他登记根实际安装计作本次实测。

对照 `window/signed-entry.png`、`delivered-startup.png`、`tar-startup.png` 与 `launch-delivered-ui.log`、`launch-tar-ui.log`，解包后的应用均出现一个启动确认且无重复红条。锁屏期间未取得发行包的按钮节点，抽屉操作与访达实选仅来自同源码的正式 `App.tsx` 窗口。实际系统未批准安装、替换服务或写入系统 Hosts。安装成功、补写延迟和失败由受控夹具覆盖。真实授权及补写应在可恢复的同根环境另验。

已核对 `scope-check.py candidate all` 仅在内存切换本工作包的状态和后审结论，按现有门禁计算下列摘要。两项用户指定的 macOS 增量均为 APPROVED。结论仅限本篇两项，不改变历史项或整个站点模块的验收状态。

PARITY module.hosts hosts.editor-helper /root/hosts_drawers_post APPROVED 91b70274f484988cfb40d89b4c20fd9a87bf3a72fc12c847afa44b788e2dc38c

PARITY module.hosts hosts.resolver-reveal node_review APPROVED f912bcdbb19f125370159ec8c45de175c3493e8ff04b2b29225cf11bac47f775

## 2026-12-30 解析文件定位增量后审

node_review 独立复核 `hosts.resolver-reveal`，macOS arm64 结论 APPROVED。对照原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 Host/Index.vue、Hosts.vue 及[用户授权](../approvals/module.hosts.resolver-reveal.json)。FlyEnv DNS 的名称及逐规则定位来自用户要求。以 Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加接手工作树为起点，核对[站点登记变更](desktop-storage-pre.md)、开关读取、SiteDns.tsx 和 resolver.rs。定位只接收当前域名和修订，重新检查规则归属及普通文件，拒绝陈旧修订、任意路径、链接和歧义匹配。

对照[原验收](../evidence/macos/hosts-startup-editor-dns/README.md)与此次 1200 英文浅色窗口。两个站点共享一条 test 规则，缺失别名单列并显示具体路径。复核 verify-site-startup-helper.py 的 Finder 非目标起点、沙盒和 site-refresh.log，实际选中 `/private/etc/resolver/test`。缺失项未创建，已有 resolver 与系统 Hosts 文件身份和内容、站点数据及网络偏好未变化。显式关闭和未初始化场景均有反例。本次只审定位，不包含实际授权、安装 Helper、系统 DNS 写入及其他平台。
