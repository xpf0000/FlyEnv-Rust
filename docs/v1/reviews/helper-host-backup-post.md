# HLP06 Windows 站点 JSON 备份与 Hosts 同步独立后审

2026-12-28，审查人 `/root/privilege_post`。依 [独立前审 B1–B6](helper-host-backup-pre.md) 复查 `surface.helper` 的 HLP06.forward 和 HLP06.reverse 中与 Windows 站点工具栏、文件权限及登记后同步有关的部分。另核受改动影响的 macOS 路径。审查范围不含接管其他项目类型、改造旧版数据迁移或给任意文件增加管理员写入接口。

**结论为 OPEN。** 正式入口已接通普通外部备份、受管登记和独立系统 Hosts 同步。保留原生版数据保护导致的操作、权限及结果差异，未达到原版全部行为和视觉一比一的签结条件。Windows 原生选择、NTFS 与 ACL、真实 UAC / Helper、实际系统文件和界面尚须专机验证。本文对已修订、尚待验证和原版固有问题分别记录。

## 起点与方法

- 实查两个仓库 HEAD 和状态。原版 `../FlyEnv` master 干净，固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Rust main 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，本次为未提交工作区。原始 `/tmp/flyhelper.start` 共 111 行，已列 `src/modules/Hosts/{Module,Page}.tsx`、`src/modules/Tomcat/Sites.tsx`。沿用前审起点摘要。状态表不能还原原有脏文件全部内容，未把它们的所有差异归因于本次。
- 直接阅读原版固定源码与 Git 历史，核 Rust 相对起点的 diff，并单独阅读新增文件。新入口跨 `ext/flyenv-native`、AppContext 和 Hosts 提供方，UI 跨工具栏、页面、预览和应用级权限协调器。包括 `src/modules/Hosts/SiteBackup.ts`、`crates/application/src/legacy_site_backup/windows.rs`、`crates/modules/hosts/src/store/legacy/selection.rs` 这些未跟踪代码。核对 [实现说明](../modules/helper-host-backup.md)、[验证记录](../evidence/windows/helper.md#站点备份与系统写入) 和 `/tmp/flyhelper-*.log` 当前结果。
- 下述测试均核主线日志与实际断言。本审没有启动构建、运行 GUI、申请权限、访问用户备份、改系统或业务文件。已有历史对照图只用于检查共用控件，Windows 平台参数只说明走到哪条分支。[HLP06 台账](../migration/helper/consumers.json) 的双向摘录另涉及其他消费者，不能替代本包 Windows 实测。B1、B6 复用原生工具栏和系统写入（REUSE），B2–B5 适配平台选择、既有安全合并与权限隔离（ADAPT），没有改动原版产品规则的单独授权。

## B1 入口、项目、许可和界面

**从原版核去向。** `src/render/components/Host/Module.ts` 注册站点，侧栏进 `Host/Index.vue:1–107,128–207`。项目、添加和 More、打开 Hosts、写入及条件 IPv6 开关共用工具栏。导出、导入位于 More 前两项，后面是复制映射、显示文件、模板、新项目。添加许可锁与菜单分离。导出仅在全局数组非空时可用，切项目不筛选备份。

- 新版 `src/app/Composition.ts` → `createHostsModule` → `Module.tsx` 共用 selector → `Toolbar.tsx`。项目切换不更换备份提供方。410 时点导出按 `!snapshot()?.total` 禁用，非当前类型的登记也在总数中。导入不依赖已有站点。许可状态查验在 AddSite，未变成导入条件。工具栏已有编辑、忙碌和资料保护仍可能暂时禁用控件。复制和显示映射分别调用剪贴板和 `revealSiteMappings`，未借用备份凭据。
- Vue 工具栏纵向间距、添加组、点击下拉、条目分隔和条件开关对应 Toolbar 的 `mt-[10px]`、普通 `gap-2.5`、添加左右 30、More 宽 32、点击收菜单再触发命令和 `writeHosts` 条件，紧凑态另改间距和添加宽度。`lang` 中 Export / Import 对应导出和导入，过大与失败走两种词条，部分成功和变更冲突另有双语提示。尾项“新项目”取决于 `picker`，当前 `Composition.ts` 只在 macOS 传入，故 Windows 共用菜单缺该项。它在本包之前就有条件，属于相邻项目创建范围，不能据此称整份 More 相同。
- `LegacySiteImport.tsx` 的额外预览和确认来自 Rust 起点。Windows 一次选择后直接显示预览，`initial` 保留首次计划，已有或不支持条目能列出原因，零条可添加时不出现确认。Windows 不暴露旧的自由路径输入或二次选择步骤。macOS 仍有选择和准备预览两个入口，Linux 不挂此导入。NSH 类型文件确有 `TomcatPanel.exportWebSites(): Promise<number | null>` 及 `previewWebSites(): Promise<string | null>`。
- 读取 [原版深色 More](../evidence/macos/hosts-main/original-zh-more.png) 与 [历史原生深色 More](../evidence/macos/hosts-main/native-zh-more.png)。两张均为 1200×800 逻辑窗口、两条 PHP 站点、关闭写入，导出在导入之前，分组位置一致。原生弹层颜色偏蓝灰、字重和触发器背景有别，旧截图另有侧栏和 macOS DNS 控件。该组是 [早先 macOS 基线](../evidence/macos/hosts-main/README.md)，不能代替本轮 Windows 两项目、空列表、许可锁及系统选择框同状态截图。

### B1 切换项目后的全量可用性

原版 `Tomcat/TomcatSiteController.ts:25–28` 在保存后更新全局 AppStore 与当前表，`Index.vue:164–168` 检查全量是否为空。Rust 起点与本轮 410 时点 `Module.tsx` 都以 Web 的 snapshot.total 决定导出。Tomcat 保存或删除仅更新 `Sites.tsx` 本地 catalog，传入的 reportDns 不读 Web 快照。手动刷新也只读当前 Tomcat。Hosts 未提供 monitor，不能依赖 Bootstrap 周期刷新。

**静态反例。** 空列表切到有可用版本的 Tomcat 页新增首项，或现有仅一条 Tomcat 再删除，停留在本页打开 More，导出可用性有沿用旧 Web 数量的风险。真正执行的导出仍是全量快照。Tomcat 的 otherNames 排除待审核项，也不能直接等同于全量。已告知主线，未将此起点问题归为本次新增。406 是从 Tomcat 项目导入两条 Web 后新增第三条，未覆盖空和非空互换。

**B1 补审，413–423。** 复读固定版的 UPDATE_HOSTS 和 canExport。上述反例在共用实现已修复。新 `store/tomcat.rs::listing` 从同次读取或增删改后的 Document 计算 `!doc.rows.is_empty()`，不另取快照。`composition/tomcat.rs` 在缺登记时返回 false，读或保存成功随修订带回 TomcatListing.has_sites。Catalog、Wire.ts 与 contract.json 对应 hasSites。Tomcat/Sites.tsx 经 SiteToolbarSlot 传当前值，Hosts/Module.tsx 用空值合并取值，明确的 false 优先，未提供时才用 Web 快照。只控制导出，原过滤、编辑名称、许可计数和备份正文未变，没增加文件权限。

- `site413red` 第 356 行旧禁用值 true 与期望 false 相反。`site414` 用 Windows 参数交叉检查 Web 总数 0、1 与两种新值，只有初始化读取。协议 `wire415` 匹配 84/650。`hosts416` 的 Hosts 118 过、3 忽略，Tomcat 22 过。`site-418` 真实提供方 4/4，单独待审核 PHP 或 Tomcat 都返回 true，items 和 otherNames 仍空。
- `mac-import423` 运行 `verify-legacy-site-import.py`，核磁盘登记与按钮 enabled 并用 Escape 收菜单。逐张查看[实窗目录](../evidence/macos/helper/site-backup/)下 `tomcat-export-*.png`，与该轮原图逐字节一致。1200×800 英文浅色同一项目，empty 和 removed 显示空表、灰色 Export，first 有一行、可用，imported 仅登记两条 Web，Tomcat 表仍空、可用。Import 始终可见，随后可新增第三条。此组核菜单，未从四个状态各自实际保存文件。410 跨目标检查早于新字段，Windows 重编与实机仍待核，HLP06 保持 OPEN。

## B2 导出主文件

**旧路径。** 固定 `Host/Index.vue:208–251` 用当前窗保存框，`hosts-custom.json`、`JSON File`、json，要求显示隐藏文件、创建目录和覆盖确认。取消无任何文件动作。确认后才序列化全局数组，文本写成功后再遍历当时的数组安排旁件并立即报成功。拒绝不会进入成功回调。

**Rust 去向及反查。**

1. 起点 Windows 是先取快照再用通用 `configTools.exportFile`。本次与 macOS 共用 `ext/flyenv-native/src/tomcat.rs::export_web_sites`，Windows 给全名，Mac 传不带扩展名的建议名。选择完成后才调用 `AppContext::export_site_backup`。取消为 null，返回零表示主文件落盘且无跳过项，正数专门报告旁件未写入。未新增自动打开目录、请求证书、持久化开关或安装服务。
2. 复核本地锁定的 NSH 0.8.1 `nsh-core/src/file_dialog.rs` 与 `nsh-platform-windows/src/file_requests.rs`。打开框默认单选已有文件，保存框取原生默认选项并加文件系统限制。过滤器设置文件类型和默认扩展。取消回空选择。没有在调用侧强制显示隐藏文件，创建目录和覆盖提醒依赖系统面板。后缀、隐藏项和覆盖提醒未在 Windows 观察。
3. `hosts.ext.exportSites` 由 `store/catalog.rs::export_sites` 持站点编辑锁读全量登记、快照受管覆盖、处理重复 ID 及便携 PHP 版本。写入经应用准入和 `store/backup.rs::export_site_backup`。后者起点与现工作区 Git 对象前缀同为 `68d5e676e089`，继续限制主 JSON 加标记前后都不超过 5 MiB。先用 `core::files::export_config / export_bytes` 临时提交主文件，旧目标须可写常规文件，新建不覆盖。失败不继续旁件。输入快照没有由脚本传入任意正文的参数。
4. 原版直接 stringify，导出无这个大小上限，主文件与异步旁件可能来自不同时间的列表。新版保留一次快照、`flyenvBackupVersion`、受管配置及明确部分成功信息。以上都是已有保护或既有 Mac 备份逻辑首次覆盖 Windows，外部结果不同。菜单导出没有额外的跨调用合并，不能把导入的双击保护归给导出。连续确认同一主文件是否出现两次覆盖提示需实测。

## B3 主文件、候选与一次确认

- 原版 `Host/Index.vue:252–317` 取第一文件，先普通 stat，严格大于 5 MiB 才触发 `base.fileBigErr`。非严格读取被拒最终可得空串，JSON 解析失败或缺键显示 `base.fail`。仅验每项包含 id、name、alias、useSSL、ssl、port、nginx、root。空数组通过，非数组和 null 可能抛异常。先替换内存再把原文写 `BaseDir/host.json`，写失败不会还原内存。成功才安排旁件和同步。原版全局数组直接更换不保证 `Host/store.ts` 两项目的缓存刷新。
- Windows 由 `TomcatPanel.previewWebSites` 单选，Rust 直接将结果交 `AppContext::preview_site_backup`。取消不创建凭据。非 Windows 的同名桥直接返回空。Windows 只接受 JSON 数组，不开放 Mac 旧内部登记副本解码。整份八键检查在读取旁件前完成，缺键不能只跳一行。无效 JSON、缺键和超限走 `SiteBackup.open` 的对应翻译。非数组和 null 明确拒绝。普通文件错误可保留其实际原因，不会当成空数组保存。
- `store/legacy.rs::Import` 持有一个预览计划，含独立随机令牌、来源路径与摘要、目标修订和可合并行。预览不创建缺失的登记。新预览覆盖旧计划，按 token 取消不能撤回别人新计划。apply 在检查后先消费，随后重读源、核摘要，非空新增集合进入 `Sites::update` 重核修订与候选集合。来源、旁件、策略条件或目标修订改变导致失败也不恢复旧 token。空候选的后端路径只读当前列表，UI 不给确认。
- 受管登记固定为 `hosts/host.json`。已有文件按所有者约束、修订和可写性提交，缺失文件以不覆盖模式创建。合并保留已有站点，不接受备份指定的应用根。只承接缺省、空字符串或 php 类型。原有 ID、端口冲突、孤立目标文件、未知运行时、缺失证书和复杂重写按现有规则隔离或等待复核。空数组不清库。原版允许整份覆盖，本项目按已有保护保留明确差异。
- **混合数据历史反例。** 两端新建 Tomcat 都可能没有 alias、nginx。`Host/Tomcat/site.ts:38–57` 的 cloneTomcatSiteHost 没有这两键，TomcatSiteController 原样传递，`Host/index.ts:229–251` 插入，HostFile 保存和 AppStore 更新只补类型。Rust `tomcat/src/site/mod.rs::Site` 经 `composition/tomcat.rs:96` 序列化、`store/tomcat.rs` 插入也没有这两键。故含这种新建 Tomcat 的导出再选入会整份失败，连其他有效 PHP 行都到不了预览。仅有八键齐全的 Tomcat 才能在候选阶段列为 unsupported。此为固定原版也存在的产品问题，不能擅自补造字段或放宽整份验证。未实测 Windows 混合往返。主线 404 用固定旧版建站函数和组件校验复现混合缺键。


### B3 本轮反例与改后行为

1. **路由退出不等于模块已销毁。** App 路由换页时，延迟模块仍可能报告 current。首次补丁把 Windows 预览保存在模块，故打开后切页或面板迟到，都能在下次返回时留下旧预览或露出自由选择按钮。现有 `SiteBackup.ts` 分开记录一次页面访问、原生面板在途和可见预览。打开中或已显示时重复命令被忽略。页面 cleanup 与模块 dispose 调 leave，迟到计划直接取消，已展示计划就地撤销。组件销毁也取消，先取 token 的一方负责发送，另一方不会重复。已确认的登记由模块继续，迟到结果不会关闭新开的预览。主线 `siteState395red` 覆盖已挂载和迟到两条回归，396 暴露 Linux 对空 backup 的提前取值，最终 `Module.tsx` 外层三元判断后才构造 If 和子组件，397、402 已过。
2. **取消无回执不可再提交。** 曾出现先删除父计划、等待取消失败后子层仍有确认按钮，再点确认因 `take` 失败正常返回、子层显示已导入。现 `LegacySiteImport` 将 Windows 首次输入固定为 initial，取消发出前清本地 plan，未知结果只保留错误和关闭。再次取消关闭不重发。apply 也先清计划，令牌不匹配明确抛 staleImport，错误提示不能落入成功。组件 busy 拒绝并发，禁止忙时 Escape 和按钮，关闭背景一直禁用。`bui401red`、`siteState401red` 各一次失败，`bui402`、`siteState402` 通过。未模拟进程崩溃后能否收到后台取消回执，UI 已丢弃计划不代表后台一定收到取消。
3. **文件上限和元数据顺序。** 首次实现打开正文后查大小，且给旁件附加主 JSON 的 5 MiB 限制。若可读属性但数据不可读，超限会误报为打开错误，一个 5 MiB 加一字节的旁件也被挡在现行合计 8 MiB 以内。现 `windows.rs::read_selected` 先查 selected_stamp，再按限额读，主件严格大于 5 MiB 即 legacySitesLimit，旁件用 MAX_CONFIG，合计再查。Windows 专测用禁止共享数据的超大文件，当前仅有代码和下述跨目标检查，仍待 Windows 执行。

## B4 三种同目录旁件

- `Host/Index.vue:220–249,292–316` 的顺序为 apache、nginx、rewrite，将 `BaseDir/vhost/{kind}/{id}.conf` 与同目录 `{name}.{kind}.conf` 双向复制。用于拼接的外部基准目录取自选择结果，旧代码直接拼入站点名和 ID，没有新版的路径片段检查。原版 `NodeFn.ts:287–292` 和 `AppNodeFn.ts:631–652` 普通 existsSync / copyFile，未传 atomic、不等待布尔值，缺失和失败不拦主文件成功。同名和重复名可能覆盖。没有通配其他服务器、日志、证书、图片。
- Rust `store/backup.rs` KINDS 同序。受管 Web 行按 ID 选保存快照、归档值或有效覆盖，rewrite 有独立来源。旁件限合法域名、非通配、合法 ID、派生名不超 255 字节。ASCII 大小写折叠判重，临时文件同目录且 persist_noclobber。已有文件、歧义、写失败等计入跳过，后续项继续。该计数只针对实际有可导出内容的 Web 旁件。目录取选择结果的规范父目录，未使用外部输入拼应用根。
- 普通旧版副本先给主文件做摘要，再纳入各受支持名称、缺失、重名或已读内容摘要。缺失忽略，歧义不绑定，能够采用的旁件受 8 MiB 合计保护。已内嵌字段优先，冲突标注。对新版完整版本标记，完全忽略未声明的残留旁件，对已声明旁件仅比较是否不一致，摘要记录该布尔状态。故不影响解释的同一冲突状态变更不一定使令牌失效。没有承诺目录内每个字节变化都会阻断。
- `Engine::accepts`、候选审核和归档保留，不把任意外部指令当可信运行配置，不直接写入旧安装的 vhost。原版普通复制失败仍可继续，同目录普通旧版旁件读取失败在新版可能阻断整个预览。完整快照下无法读取同名文件可标歧义。以上为保护差异，没有追加授权或静默覆盖。

## B5 授权能力逐项反查

**原版权限源。** `src/main/core/AppNodeFn.ts:610–618,700–762` 先用普通账户 stat、读、写，Windows 仅文本读写 EACCES、EPERM 进入 `tools.readFileByRoot/writeFileByRoot`。stat 错误分支还可能先使用 stats，不能推定正常回执。`src/render/util/NodeFn.ts:239–255,292–305` 写仅 true 成功，结构化失败或旧 false 均拒绝。普通读非严格，异常可降为空串。本入口未走图片、下载、严格读或旁件授权。

`src/fork/Helper.ts:298–354` 经 `src/main/Application.ts:131–145` 的生产 Windows provider，`src/shared/WindowsPrivilegeOperation.ts` 和 `WindowsHelperFallback.ts` 约束动作、来源根及普通复试。根由 BaseDir 与 AppDir 分别取父目录并去重，选中文件不扩权，空根不能靠目录名猜。敏感系统目录、链接和越界不放行，系统 hosts 有专门例外。二次普通读可去 BOM，写会准备父目录并重核。普通成功不探令牌，仍拒绝且未提升才进入已选方式或首次选择。固定 UAC 动作或就绪 Helper 租约、签名请求再经 Go `module/tool.go`、`utils/whitelist.go` 限制。未知写入、取消或执行失败不能自动改用另一通道重放。原版有权限分流不代表每个任意备份都允许提权。

| 新版入口和所有者 | 可观察能力及边界 |
| --- | --- |
| 原生 Windows Open → `preview_site_backup` | 无 JS 路径参数。AppContext 与 Hosts 共用 `SiteBackupSelection`。每次原生选择插入 16 字节随机票，释放表锁才进入正式请求。旧线协议仍叫 path，Windows 操作在读取前 take，真实路径和选择票不发给 JS。未准入等提前失败返回后清理。直传路径、重用或不存在的票均 staleImport。预览另发单次确认 token，二者不可交换。Mac 仍可提供显式旧副本路径。 |
| 原生 Save → `export_site_backup` | 无 JS 路径和正文参数。普通保存仅可导出模块提供的登记。没有通过通用受控选择器或 go 写入绕过选取。现有 `hosts.ext.exportSites` 是生成内容的读取操作，单独调用它不会写入用户选择位置。 |
| `legacy_site_backup/windows.rs` 及 `platform/src/windows_private.rs` | 要求绝对父目录，规范化后按小写和路径组件排除应用数据根及其下级。检查叶文件不为目录或重解析点、单链接。读前只取属性，读句柄限定共享读，核卷号、文件索引、最后写入和大小，读后复核长度、同名对象、父目录路径与目录索引。主文件与实际读取的旁件同走普通 API。打开失败不启动管理员、安装、网络或代选其他文件。 |
| `Sites::update_documents` 的内部登记 | 由 Sites 合并并提交，外部输入不能直接指定目标或提交正文。没有因导入而新建 Go 动作、扩大授权根、绕过文件修订或绕开默认资料限制。主登记提交失败不进入本次同步。 |
| 系统同步 | 仅 B6 可能进入现有系统 Hosts 受控动作。登记、外部 JSON、邻文件、`app.hosts.txt` 与系统 hosts 五类目标彼此分开。 |

**仍有差异。** 原版根内特定 JSON 或内部登记普通写拒绝后可能授权。新版既有外部副本保护要求位于应用数据根外，受控选择写的根与角色不覆盖这条外部备份路径，固定站点登记也无对应写授权。拒绝时返回失败。没有模拟旧版第二次普通访问、去 BOM、以空串替代读取错误或自动创建父目录来放行。这是能力差异，保持 OPEN。临时票是来源准入，不是系统权限。

**身份核验边界。** 规范化父目录允许解析已有上级别名，不能从叶文件检查推出每个原始祖先均无重解析点。读句柄比对限单次读取，确认阶段重读摘要和候选，不能据此宣称同字节换文件也会拒绝。写入的 `check_destination` 在取登记快照前检查现存目标，`export_bytes` 提交时另查规范父、目标类型和可写性。面板回执到覆盖提交之间没有同一目标 ID 的持续比对，也不能把新建的无覆盖提交当作已有文件的替换保护。实际 Windows 仍需核验父目录改名、不同大小写、连接点、共享冲突及旧目标被外部更换。

## B6 登记后的系统 Hosts 和失败结果

**旧链路与历史。** `Host/HostsSettingsController.ts:20–75` 的 sync 冻结当前 write 与 ipv6 非 false，saving 占用时直接返回 false。仅 code 0 且 data true 才报成功，200 是过程消息，失败采用原消息或 hostsSaveFailed。finally 解锁，导入不保存偏好。`Host/index.ts:395–457,466–606` 重读登记，按名及别名去重、跳过回环名和地址，生成 IPv4 与可选 IPv6。启用时先尽力保存预览，停用时先清旧托管块再存预览。系统文件经 `src/fork/Fn.ts:290–320`，最外层捕获范围比 JSON 宽，进入受限 provider 后仍会普通复试。仅改动才写和调度刷新，刷新失败不推翻已写结果。

`HostFile.ts` 的历史编码转换、坏内容备份及 `vhost/.id-migrated` 的一次性旧目录处理有自己的文件归属。本入口没有执行旧安装清理、接管旧目录、迁移整个偏好或强制服务重启。原版 `f1b87081` 大小、`909a48de` ID 与域名映射、`6fe1e4df` 等待同步、`f84aed13` 读写失败、`19ce1056` 幂等写入均有对应检查。固定版还有 `scripts/windows-helper-path-args-test.ts`。已移除的路径、选择、权限优化及 Hosts 幂等脚本按 `043533fa41973ca81e9bb3863a99314fb637bbe3` 与后续删除历史核源，不能当作当前 Windows 运行凭据。

**现行正式调用。**

1. `module.rs::applyLegacySites` 仅 macOS 调登记内 dns.refresh。Windows 释放登记锁，返回成功列表。TSX 同一访问先关闭预览，避免挡住首次权限选择，更新快照再等待 `dns.syncAfterImport(() => writeMappings(true))`。首次实现因独立同步没有锁住开关。现按同步终态通知，在 Tomcat 页另刷新其列表，和在途读取相遇时要求刷新。无证书信任、重启服务、持久化开关或重做登记。切页不应取消已经提交的登记。
2. `SiteNetwork.ts` 用 changing 与 importing 共同判断忙碌。导入同步的 finally 释放状态，已有操作忙时不再启动另一轮同步。`Toolbar.tsx` 两开关加载、禁用共享此状态，其余命令不因本次同步额外上锁。`siteState391red` 揭出同步期间开关仍可操作，393 起改后通过。导入期间其他写入遇忙仍可能跳过同步，没有引入排队或自动重试。导入失败不会更新登记快照。
3. `src/app/Composition.ts` 接 windowsHosts，`syncSiteHosts` 走已有应用权限协调器和 Hosts mutation 锁。`split_dns/hosts.rs` 取未保存但已应用的选项或磁盘偏好，未走 configure_hosts。`writer/windows.rs::sync_with` 读当前登记，`system_hosts.rs::entries_for_families` 跳过 legacyReview，同行按 UTF-16 排序，跨行去重，挡住含空白、控制字符或 # 的主机名，排除 localhost、.localhost、127.0.0.1、::1。保留启用预览在先、关闭清理在先，预览失败只记错误码。启用写入前第一次选权限可能重新生成预览，不能把业务一次同步推断成所有底层读或预览均只一次。
4. 系统目标由平台提供。普通访问 `platform/src/windows_helper.rs::open_hosts` 限定文件、路径和句柄，`writer/windows/file.rs` 复核身份与正文。仅普通打开 PermissionDenied 可转 `hosts_access`，默认根、已提升状态、许可方式和租约沿用已有约束。固定动作经 UAC 或已核 Helper，正文是模块生成结果，不接收备份自选目标。`WindowsController.hosts` 只在 windowsHostsChoice 和允许的读写动作上显示预派发选择，再调原操作。选择被取消、派发异常或不明写入结果不会重新执行登记或盲目换通道。已有选择时不保证原版那次独立的第二次普通重试。
5. `publish` 保留本项目所有权规则，匹配已认领回执或当前目标块才允许协调旧块，无回执且目标为空时直接不写。它不会因为一份外部 JSON 自动清理其他安装的所有块。内容相同不写，发生修改才刷新 DNS，刷新进程启动失败不推翻已完成的写入。不可用或独立数据根还可能返回 Ok(false)。这里的布尔是 changed，和原版回执的 data 不同，操作未抛错才判业务成功。成功通知不能作“系统文件确实改变”的证据。
6. 同步拒绝时 `writeMappings(true)` 取错误消息或本地化兜底，finally 另读状态。登记保留，Windows 没有额外的已导入条数成功弹窗。状态读取若另失败有独立报错，不改第一次写入结论。主线控制器测试把网络权限和后端替换为可控返回，已确认同步完成前没有成功提示，拒绝只显示原错误，返回 false 时成功，等待期间不二次提交。真实 Windows 注册后选择取消、程序关闭和写入状态未知仍未联测。

## 已核执行证据

以下简名均指 `/tmp/flyhelper-<简名>.log`。同批早期失败与修订后结果分列，避免把不同代码版本混为一轮实测。

| 证据 | 实际覆盖与边界 |
| --- | --- |
| originalbackup378，check-originalmix404 | `tests/parity/legacy-sites` 运行固定版 HostFile 读写和从正式组件抽出的 doImport，覆盖取消、5 MiB、缺键、异常形状、空数组、替换、域名旁件和同步，另跑原版副本解码 1/1。404 用 esbuild 执行原版 cloneTomcatSiteHost 和 Index.vue 的 keys / check，记录 PHP 可过、混入缺 alias 和 nginx 的 Tomcat 失败。选择和权限为替身，没有原版 Windows 桌面实测。 |
| bakreg369 → bakreg403 | `crates/application/tests/helper_site_backup.rs` 在 macOS 临时目录用真实提供方 2/2 → 3/3。核取消和重复、内容变化、三种旁件添加、真实落盘、过期、既有文件不覆盖、硬链接与内部路径、主文件 5 MiB 边界、单旁件超过 5 MiB 但合计未超 8 MiB 可预览、再超合计上限失败。未执行 cfg(windows) 的路径注入、Windows 共享模式、缺键专测。 |
| baklib369，baklib403 | 复核后者 7 过，1 个依赖旧副本的用例在常规过滤下忽略，该类用例在 378 单跑。含八键、归档和在用文件隔离、ID 往返、重名和完整快照防误绑、变更及链接、最终 JSON 超限。 |
| siteState373、386、391red、393、395red、396、397、401red、402 | `tests/architecture/site-state.mjs` 转译真实 Module 和控制器。覆盖菜单顺序、空列表、取消及迟到、超限和解析失败、成功与冲突、切页及模块释放、busy、错误、成功返回和导出取消。402 最终两组通过。替代了 signal 运行环境、组件、面板和系统请求，不能单独证明真实 NSH 卸载时序。 |
| bui376、388，ui-WindowsSiteBackup400，bui401red → bui402 | 真实 `WindowsSiteBackup.test.tsx` 探针旧两例通过，401 新例恢复原缺陷，402 三例通过，含已有记录、切断取消后确认、变更后不能再提交。组件测试覆盖显示和回调，选择器及登记动作是替身。 |
| ui-SiteToolbar400、ui-SiteNetwork400 | 3/3 和 5/5。单测包含 Windows 同步共用开关等待图标但不锁其他命令、拒绝和保存失败、网络选择和迟到读取。没有执行 Windows 系统写入。 |
| nshtype374、398、412，wire389，windows375、win-backup370、405 | 类型检查通过。协议 84 个 DTO 或枚举、650 个方法匹配并有漂移负例。Windows GNU 目标早期覆盖桌面和测试，405 的修订后备份测试检查及 410 的桌面、原生桥、相关模块与应用检查均结束为 Finished dev，存在编译警告。仅证实相应时点可检查，不能推定全工作区最终产物已实机运行。 |
| hostpreview314 → hosts411 | 本包之前 117 过、3 忽略。411 全量 Hosts lib 为 118 过、3 忽略。新增 `only_the_issued_selection_can_be_read_once` 确认任意原路径、上跳片段、二次调用和准入失败遗留票均被拒绝。另含旧登记保护及 Windows Writer 替身。在 macOS 环境跑通凭据对象不能代替 Windows 全链。 |

**实窗增量。** `mac-import399` 有步骤成功记录，退出时因 rebuilt App.tsx 断言失败，整轮不计通过。`mac-import406` 重新跑 `tests/ui/verify-legacy-site-import.py` 到最终重开确认。真实 AppKit Open、Save 各取消两次，保留目录，选旧副本后撤销不建 host.json，再确认登记，保存得到指定 JSON 和一个 nginx 旁件。Tomcat 选项卡下导入两条 Web 登记后可直接保存第三条，保留原始副本。该结论不表示导入了 Tomcat 自身配置。

检查 `/tmp/flyhelper-mac-import406/legacy-site-import-{preview,confirmed,reopened-800}.png`。英语浅色预览空列表上有两条待审核项和底部取消、导入。确认后表格两项，弹窗显示新增数量及关闭，顶部另报帮助程序登记到其他资料目录的 Split DNS 错误。800×640 重开仍可见两项、项目切换和工具栏。Mac 继续显示登记结果，Windows 专门在等待系统权限前关预览。三张图不用于证明 Windows 样式等价、UAC 可见性或实际系统同步。

## 余项与下一次核验

- 在独立 Windows 安装与临时账户从 PHP、Tomcat 两个项目的正式 More 复测。固定语言、主题、尺寸和列表状态，补空列表、许可锁、菜单、原生打开与保存、已有覆盖、取消和首次选择同状态截图。含确认前切页、挂起面板离开、切回、重复点击、取消回执丢失和关闭应用。
- 在 NTFS 分别验证外部普通可读写、只读、拒绝、仅能查属性、共享冲突、大小边界、大小写重名、链接与目标更换。比较主件和旁件写入前后摘要，核无额外特权请求、无越界文件动作、部分成功计数和登记已提交结果。另验证旧副本混入真实 Tomcat、含八键 Tomcat 以及新增候选与已有登记冲突。
- 有效默认根实测普通成功、拒绝、已提升、首次取消、已选 UAC、已选 Helper、未知写入、关闭和迟到。交叉启停开关、IPv6、仅回环、无变化、其他安装管理块及刷新失败，记录权限和写入次数、错误码、非托管区摘要和偏好未改。确认同步拒绝仍保留登记且不补写。独立根 Ok(false) 不能替代这些结果。
- 外部或内部文件受保护、整份覆盖与安全合并、应用管理块所有权等差异均未获改变既有保护的授权。后续验收按这些明确差异和平台结果处理，本文不代签 HLP06 或整个帮助程序。
