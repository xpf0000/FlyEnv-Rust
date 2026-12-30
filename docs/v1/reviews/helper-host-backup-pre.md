# Windows 站点 JSON 导入导出与帮助程序独立补充前审

2026-12-28，审查人 `/root/pre`。关联 [帮助程序前审](helper-pre.md) 中 `surface.helper` 的 HLP06.forward 和 HLP06.reverse。仅审查 Windows 站点工具栏的 JSON 文件、同目录配置、站点登记及其直接触发的 Hosts 同步。其他平台和已有模块只用于识别适用边界。未签结。

## 起点与独立性

- 在 `../FlyEnv` master 无修改状态下，先只读 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。从正式侧栏及菜单追至文件和权限所有者，核对该版本和已删除的历史断言，单独发送 B1 至 B6 清单后才比较 Rust。使用两个仓库的 `git status --short --branch`、`git rev-parse HEAD`、`git show`、`git grep`、`git log -- <path>`、`git log --all -S <symbol> -- <path>` 及只读 Git 对象比对。
- Rust 起点为 main 上的 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。`/tmp/flyhelper.start` 有 111 行，`src/modules/Hosts/Module.tsx`、`src/modules/Hosts/Page.tsx`、`src/modules/Tomcat/Sites.tsx` 起点已脏。前两者沿用原前审存档的 SHA-256 `9c00af5128fb69c86653964b494e62edc585e7124ed611386b7bfba1020cc272` 和 `0da22617c241510f44ba91356a8777e1e170fc9036b8b5fdd9414bd17b5b461f`。状态表不能还原全部字节，不把此后工作区变化当作起点或已经独立验收的行为。

## 固定原版清单

### B1 入口与画面

`src/render/components/Host/Module.ts` 注册站点，`aside.vue` 的 `AsideSetup('hosts')` 进入 `/hosts`。`Index.vue` 第 1 至 107、128 至 176 和 361 至 365 行为主画面。右栏 `soft-index-panel main-right-panel` 下，`ul.top-tab mt-3 flex items-center gap-2.5` 依次放项目下拉、添加与 More 按钮组、打开系统 Hosts、写入开关及条件 IPv6 开关。两张列表用 v-show 切换。`src/render/style/index.scss` 第 226、244 行提供主区内边距 8、14、0 和纵向可滚动容器，`light.scss` 第 188 行、`dark.scss` 第 390 行均消除组内前一个按钮右外边距。

添加按钮左右内边距 30 px，More 左右 8 px 且左边框透明，点击展开。首项 `base.export` 导出，次项 `base.import` 导入。其后依次为带分隔的复制映射、显示自定义映射文件、带分隔的模板、带分隔的新项目。中英文见 `src/lang/zh/base.json` 和 `src/lang/en/base.json` 第 42、53 至 54、69、71 至 72 行。授权状态及超过两个站点时的锁只影响添加。`canExport` 检查全局 `appStore.hosts.length > 0`，空列表仅禁用导出，切到 Tomcat 不过滤备份。复制映射只写剪贴板，显示映射通过 shell 定位 `BaseDir/app.hosts.txt`，两者均不通过这条文件授权路径。

`src/render/store/app.ts` 第 232 至 266 行的初始加载在列表为空时由页面触发。`src/render/components/Host/store.ts` 第 41 至 76 行记忆当前项目并缓存按类型过滤后的列表。导入直接改全局数组，没有调用 `HostStore.updateCurrentList()`。固定版 `ListTable.vue` 第 301 至 304 行和 `Tomcat/ListTable.vue` 第 157 至 160 行可能继续读取旧缓存。此处记录原版风险，不能由全局数组已换推定两张表已刷新。

### B2 导出主文件

`src/render/components/Host/Index.vue` 第 177 至 251 行和 `src/main/core/AppNodeFn.ts` 第 441 至 452 行。当前主窗打开系统保存面板，建议名 `hosts-custom.json`，过滤器 `JSON File` 和 `json`，允许显示隐藏项、创建目录和覆盖确认。取消或没有路径时停止，不写文件，不请求权限，不报成功。

面板返回后才对全部站点做一次 `JSON.stringify(hosts.value)`，保留原数组顺序和额外字段，以文本写用户选定目标。只有写入 Promise 成功才遍历当时的列表安排 B4，并立即显示 `base.success`。原版没有主 JSON 导出 5 MiB 限制、额外确认页或自动打开目录。数据变动跨过异步写入时，原版两次读取列表可能不同。写入拒绝不会进成功回调，页面没有单独 catch 或重试分支。

### B3 导入主文件与内部登记

`Index.vue` 第 252 至 317 行。单选文件，仅显示隐藏项和 `JSON File` 的 json 筛选。取消或无文件即返回。取第一项，普通权限 stat，字节数严格大于 `5 * 1024 * 1024` 才显示 `base.fileBigErr` 并停止。恰好 5 MiB 继续。`AppNodeFn.ts` 第 610 至 618 行 stat 没有提权通道，错误分支在检查 err 前访问 stats，有无法正常回执的风险。

读取调用 `fs.readFile` 的非严格模式。普通 UTF-8 读取失败或授权失败最后得到空串，解析失败显示 `base.fail`。对每个条目仅检查有 `id`、`name`、`alias`、`useSSL`、`ssl`、`port`、`nginx`、`root` 八个键，缺一显示同一失败信息。空数组通过。该处没有增加 type 或类型校验。原版对非数组或 null 行的操作可能抛出，不能把未捕获异常写成有正常错误弹窗的已验行为。

通过后将条目 reactive，先清空并重新填充全局列表，随后把读取到的原文写入 `BaseDir/host.json`。写入失败时已修改内存，页面没有显式回滚、成功提示、旁件复制或后续同步。写入成功才安排 B4，然后等待 B6。原版没有合并确认、重启服务或主动申请证书信任。内部文件是受管数据，不能从选中 JSON 取得应用数据目录或授权根。

### B4 配置旁件

只处理 apache、nginx、rewrite，按此顺序为每个条目构造映射。导出由 `BaseDir/vhost/{kind}/{id}.conf` 复制到主 JSON 同目录的 `{name}.{kind}.conf`，导入反向复制。没有 Caddy、FrankenPHP、Tomcat、证书、日志或其他同名文件的通配复制。目录来自选定的 JSON 文件，不随其基名改变。

`src/render/util/NodeFn.ts` 第 287 至 292 行与 `AppNodeFn.ts` 第 631 至 652 行走普通 existsSync、copyFile。未传 atomic，复制返回布尔值，调用方不等待也不判断该值。缺失跳过，复制拒绝不会授权，不能让旁件失败重写主 JSON。原版可能覆盖同名文件，多个同名站点还可能互相覆盖。B6 的历史 ID 迁移另有自己的文件处理，不能据此对旁件扩大权限。

### B5 普通文件和受保护请求的实际分流

- `src/shared/fs-extra.ts` 直接导出 Node 读、写和 copyFile。`AppNodeFn.ts` 第 700 至 762 行先用普通账户读或写。这里只在 Windows 的 EACCES、EPERM 才调用 `Helper.send('tools', 'readFileByRoot', path)` 或 `writeFileByRoot(path, data)`。未受保护的选中路径不需要属于授权根。不存在、卷满、忙、I/O 和格式错误都不能成为提权原因。主 JSON 和内部登记均用文本分支，图片下载与二进制通道无关。
- `src/fork/Helper.ts` 第 298 至 301、327 至 354 行，生产有 Windows 权限 provider。`src/main/Application.ts` 第 131 至 145 行安装 provider，由同一主进程协调选择、Helper 就绪与租约。`src/shared/WindowsPrivilegeOperation.ts` 第 39 至 68、164 至 220、240 至 269 行先构造受限动作和展示原因。根只由 main 提供的 BaseDir 和 AppDir 父目录去重得到。`src/shared/WindowsHelperFallback.ts` 第 424 至 445、535 至 588 行拒绝越界、敏感系统目录和链接组件。显式系统文件例外为系统 hosts，不可扩展成 JSON 备份权限。正式传入空根列表也不能回退到按目录名猜测。选择文件本身不扩充这些根。
- 进入已验证动作后再次尝试普通 Node 调用。读按 UTF-8 并去开头 BOM，写时先确保父目录存在并复核路径。这和最外层原生 Node 直接读取保留 BOM 的行为不同。普通成功不探令牌。仍是访问拒绝且尚未提升的进程才选已保存方式或首次请求选择。管理员进程不再 RunAs。UAC 走固定动作和执行前路径核对，Helper 走就绪检查、串行租约、签名 RPC。`src/helper-go/module/tool.go` 第 168 至 193、542 至 566 行还会调用 `src/helper-go/utils/whitelist.go` 的读写校验，并清理自身临时文件。不能将老兼容分支的自动切换误接入正式请求。只读分类由固定动作决定，写入未知、取消和失败不得自动换方式重放。
- `src/render/util/NodeFn.ts` 第 239 至 255、292 至 305 行的写只接受 true。失败桥为 `{code:1,msg,errorCode}`，恢复权限错误类型或普通错误，旧 false 也 reject。严格读会抛出结构化失败，本入口的导入读取使用普通读，最后是空串和解析失败。保留桥的错误信息与视图的实际提示差异，不能把拒绝当作空列表提交，不能在写入未获确认时继续。

### B6 导入后的独立系统同步

`src/render/components/Host/HostsSettingsController.ts` 第 20 至 75 行 `sync()` 固定当前 write 与 `ipv6 !== false`，使用已有 saving 互斥。正在保存时返回 false。调用 `app-fork:host / writeHosts`，忽略 code 200，只有 code 0 且 data 为 true 才显示 `base.success`。失败展示原消息或 `base.hostsSaveFailed`，finally 恢复开关。导入用 persist=false，不保存偏好。失败不撤销已提交的主文件，也不自动重做导入。

`src/fork/module/Host/index.ts` 第 395 至 457、466 至 550、552 至 606 行重新从登记文件取数据。`HostFile.ts` 第 34 至 65 行读取明文数组时可转回原存储编码，解析失败会保留 `host.back.json`。这里使用 `src/fork/Fn.ts` 导出的普通 readFile 和 writeFile。`vhost/.id-migrated` 缺失时另有一次老目录迁移，会重新生成适用站点配置并尝试清理旧文件，不属于导入时复制同目录文件的授权。不要在新版目录直接执行旧版清理。

开启写入时按站点名和别名去重，跳过 localhost、.localhost、127.0.0.1 和 ::1，生成 IPv4 及可选 IPv6，先尽力写 `app.hosts.txt`，然后协调系统文件的 `#X-HOSTS-BEGIN#` 和 `#X-HOSTS-END#` 托管块。关闭写入仍走移除托管块，再生成预览。系统文件的 `src/fork/Fn.ts` 第 290 至 320 行先直接读写，最外层异常都转给统一权限路由，再由后者尝试普通访问并区分权限错误。仅内容变化才写系统文件和调度 DNS 刷新，刷新失败只记录，不推翻已完成的写入。写入路径成功无变化也返回 true。

## 历史与回归依据

- `f1b87081` 引入站点 JSON 和大小限制，`909a48de` 将运行配置切为 ID 并保留便携文件域名映射，修复 #700。`6fe1e4df` 把导入末尾切到等待 `hostsSettings.sync()`，不能延用旧版一收到 IPC 就提示成功的逻辑。`f84aed13` 区分文件严格读、普通读和写入失败，保留权限错误码。`19ce1056` 加强系统 Hosts 幂等写入断言。固定提交的 `scripts/windows-helper-path-args-test.ts` 覆盖写路径含上跳片段被拒绝。
- `885e2c2b` 删除的相关测试最后见 `043533fa41973ca81e9bb3863a99314fb637bbe3`。`scripts/windows-privilege-routing-test.ts` 第 93 至 169 行覆盖普通成功、两种拒绝、非法动作零 I/O、非权限失败不探令牌、管理员不重新提升、授权取消或超时不重放。`scripts/windows-privilege-choice-test.ts` 第 172 至 190、203 至 212、279、379 至 395 行覆盖请求归属、根外拒绝及大文本往返。`scripts/windows-privilege-optimization-test.ts` 有未知写入与迟到回执保护，`scripts/hosts-idempotent-write-test.ts` 有相同、缺失、新增、旧块及删除。按 `hosts-custom.json`、`hostsSettings.sync()`、`HostsSettingsController` 检索历史 scripts 测试，未见覆盖完整工具栏流程的专用用例。以上均为阅读结果。

## Rust 反查与建议处置

对照时段约 07:27 至 07:31 UTC。下表为 Git blob 前 12 位，使用 `git rev-parse --verify` 与 `git hash-object` 只读采集。工作区已有其他帮助程序修改，后续实施需以独立后审的实际 diff 重新核实。

| 入口 | 起点 HEAD | 抽查工作区 |
| --- | --- | --- |
| `src/modules/Hosts/Module.tsx` | 7a7113ce1ab2 | b83f53030e4c |
| `src/modules/Hosts/Toolbar.tsx` | 744a96c3e466 | f93fc9ee4597 |
| `src/modules/Hosts/LegacySiteImport.tsx` | a7fc51987d54 | a7fc51987d54 |
| `ext/flyenv-native/src/tomcat.rs` | f959c8e0baaa | fdc7a05e2d77 |
| `crates/application/src/legacy_site_backup.rs` | b72a7332f4d9 | b72a7332f4d9 |
| `crates/modules/hosts/src/store/backup.rs` | 68d5e676e089 | 68d5e676e089 |
| `crates/modules/hosts/src/store/legacy.rs` | 2470efec38fb | 2470efec38fb |
| `crates/modules/hosts/src/module.rs` | a0782b5b54ff | 436c38974a3e |
| `crates/modules/hosts/src/writer/windows.rs` | 未有 | 811975e358f5 |
| `crates/application/src/windows_privilege/coordinator/picked/native.rs` | 未有 | a1754188cf28 |

### 可复用的正式行为

1. **REUSE 工具栏与导出快照**。起点和抽查时的 `src/modules/Hosts/Module.tsx` 用同一命令列表提供站点菜单，导出按总数禁用。Windows 现有 `exportSites` 经 `crates/modules/hosts/src/store/catalog.rs` 的 export_sites 在站点锁下读取全部行、处理 ID 歧义、快照受管覆盖及便携 PHP 版本。随后 `src/bridge/ModuleClient.ts` 的 configTools.exportFile 调用 `ext/flyenv-native/src/lib.rs` 的 export_config。传入 `hosts.json` 会自动得到 `hosts-custom.json`，但筛选名是 Config File，且先取快照再选路径，只写主文件。不要把建议名再加一次后缀。
2. **ADAPT 原生选择与配置文件**。`ext/flyenv-native/src/tomcat.rs` 中已有 macOS 专用 export_web_sites，先选 JSON，再交 `crates/application/src/legacy_site_backup.rs` 的应用准入和站点快照处理。Windows 可按同一所有者接入系统面板，保留取消和本平台完整扩展名。`crates/modules/hosts/src/store/backup.rs` 的版本标记、完整受管覆盖的归档、5 MiB 主文件上限、旁件合计 8 MiB、合法名称、重复名隔离、ID 绑定和不覆盖已存旁件是现有数据保护。导出时先提交主文件，旁件可单独统计跳过。它与原版异步覆盖、无主文件导出上限、成功提示不区分旁件失败有差异，不能为复刻而削弱保护。仅保留三种派生旁件的普通权限，导入不能把整段备份指令直接变成受信任的运行配置。
3. **ADAPT 导入与冲突保护**。原版 Windows 可从同一菜单直接导入，当前 `legacyImport` 限 macOS。`src/modules/Hosts/LegacySiteImport.tsx` 先选择、预览和确认，取消及组件销毁处理未完成的计划。`crates/modules/hosts/src/store/legacy.rs` 的预览只读源和目标，持有单次令牌。应用时消费令牌，重新检查主文件、旁件摘要、登记修订和候选行，使用 `Sites::update` 添加可承接条目。现有登记、运行端口、同名 ID、孤立配置与未就绪条目不能被原始 JSON 覆盖或激活。空数组不清库。`candidate` 仅接收缺省、空字符串或 php 类型，其他类型含 Tomcat 标为 unsupported。跨页共享全量导出并不能证明 Tomcat 已可安全导入。未知运行时、缺失证书和自定义 rewrite 的审核隔离仍适用。应明确这些行为和直接覆盖原版的差异，不能按完全等价签结。
4. **REUSE 系统同步**。`Module.tsx` 的 reportDns 在 Windows 经 windowsHosts 包裹 `syncSiteHosts`。`crates/modules/hosts/src/module.rs` 用 mutation 锁调 `split_dns/hosts.rs` 的 sync_hosts，读取生效选项，不走写偏好的 configure_hosts。`writer/windows.rs` 的 sync_with 返回 changed，Ok(false) 可能表示无内容变化或独立根未启用系统写入。后者不能作为已更新系统的证据。关闭写入时仍保留本仓库只清理已认领块的保护。推荐在登记提交后更新站点快照及当前项目，再独立完成一次受控同步。同步失败必须保留登记并单独显示，不应因已有导入计数再发整体成功提示。不得同时调用 macOS 的 dns.refresh、重复补写或套用常规站点保存中重启服务及信任证书的步骤。

### 无法直接套用的条件

- `crates/application/src/lib.rs` 的 legacy_site_backup、`composition.rs` 的 with_legacy_backup、`crates/modules/hosts/src/lib.rs`、`store.rs` 的 backup/legacy、`module.rs` 的 previewLegacySites、cancelLegacySites、applyLegacySites，以及 `store/vhost.rs` 的 Engine::accepts 和 Sites::vhost_id_occupied 均有 macOS 条件。`crates/application/src/settings/legacy.rs` 的 read_copy 还依赖 `settings/legacy/transaction.rs` 的 Unix 文件接口。Windows 需要保留等效的普通备份读取和身份核对，不能只开前端按钮或把整套偏好读取移植进来。起点 [LHOST01 至 LHOST03](../migration/legacy-data/site-registry.json) 只记录 macOS 夹具结果。
- **外部主文件**。`crates/core/src/files.rs` 的 export_bytes 拒绝写入应用数据根，既有目标须为可写常规文件，临时文件提交时保护新建和覆盖。Mac 备份读取的 read_copy 拒绝应用数据根内来源。当前 Windows `windows_privilege/coordinator/picked.rs` 与其 `picked/native.rs` 的受控文件选择仅允许默认数据根内的目标，并核菜单选择时身份。导入普通文本与预览图片的现有动作都不等于站点 JSON 写授权。在保留备份外部副本和现有授权根两条约束时，外部副本与授权范围没有交集。普通权限可用的外部备份照常处理，访问被拒则如实失败。禁止把选择目录、相邻文件或公开的 previewLegacySites(path) 当成授权，禁止通过普通导出、图片或通用 Helper 通道绕过限制。此项与原版根内特定路径能升权的差异保持开放。
- **内部登记**。`crates/modules/hosts/src/store.rs` 的 read_for_preview、update_documents 由 Sites 所有，固定 `hosts/host.json`，读取校验文件归属与 ID，已有文件检查修订、可写性及提交前内容，缺失文件用不覆盖式新建。当前 `helper-go/contract/helper-contract.json` 的受控文本写只有固定系统 Hosts、私有 Tomcat、受管 PHP 等角色。站点登记与系统 hosts 是不同文件。若支持登记首次普通写失败后的授权，只能由原所有者在默认根生成固定目标和已验证合并结果。普通重试、身份、修订、摘要、隔离根、关闭及原子提交保护须保留，选择期间释放跨层锁，继续前重核计划且只执行一次。缺数据根、文件消失、身份变化、共享冲突、磁盘满和未知写入都不构成任意重试理由。不能在未核实这些条件时声称已具备原版内部登记升权。
- **保护差异与验证范围**。遵守 AGENTS 的既有安全和数据保护边界。保留预览、单次票、合并、内容审核和无覆盖保护，同时记录原版的拒绝后已换内存、非严格读吞错、旧项目列表缓存和同名配置碰撞风险。不要故意复现数据损坏或把故障当新增需求。此审查没有批准通用文件授权动作、新的授权根或新的自动安装条件。

## 复验证据要求

- **B1 至 B3**　从正式站点窗口进入，用同一语言、主题、尺寸和列表复拍 More、空数据、许可锁、两个项目、选择取消、覆盖确认及失败提示。验证空列表导入可达，跨项目导出仍为全量，面板取消零写入、零授权。覆盖恰好 5 MiB 与超一字节、非法 JSON、缺项、额外字段、重复 ID、空数组、已有 Tomcat 和预览后源或目标替换。确认实际导入行及已有行的磁盘结果。
- **B4**　分别验证三个旁件、同名大小写碰撞、目录越界、被替换链接、已有不同内容、缺失及普通访问拒绝。核无额外管理员调用、无相邻任意文件读取或覆盖，主文件的已成功结果保持。复用 `crates/application/src/legacy_site_backup.rs` 中关于完整往返、摘要失效、缺失旧文件和主文件输出上限的测试思路。
- **B5**　普通成功不查令牌，根外普通拒绝不弹授权，受控动作第一次拒绝后普通重试成功不走授权。核验管理员、首次选择、已选 UAC 或 Helper、取消、未知回执、关闭和迟到结果。监测每次请求、写入、授权及回收次数，核错误码和实际磁盘内容，不采集文件正文、私钥或用户路径。
- **B6**　提交后单独验证同步开关两值、IPv6、仅 localhost、内容不变、他方托管块、拒绝和 DNS 启动失败。确认偏好未改、原有文件得到保护、无重复登记、无服务重启。区分登记成功、系统同步成功、没有写入以及同步失败。复用 `store/legacy.rs` 中令牌不可重用、目标删除、取消不建档和网络失败独立的断言，并另测 Windows 正式入口。

本次仅查看仓库源码、历史、状态清单和已有测试，未构建、执行测试、启动应用、读写业务数据、调用系统授权或实测 Windows。用户可见的授权框、系统文件和截图仍待独立实机核验。
