# 配置与模块日志工具条增量后审

独立 reviewer `/root/post`，macOS arm64。核对 Rust 起点 `8d23452e` 至工作区，原版参照 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 Conf、Log 与 Nginx 入口。用户本轮明确要求模块配置与日志的搜索、刷新统一显示为与文件操作同类的图标按钮组。按钮可见性与旧版的差异由此授权。独立应用日志保留现状。

## 实际调用与反例

- `FileSearchRefresh.tsx` 复用 `IconButton` 的文件工具样式与提示，两个 52 pt 控件相邻起点间距 51 pt。配置页从常用设置搜索先切到源码，复用原查找面板。重读走 `DocumentController.load`，保留脏稿确认、读取及保存互斥。文件卡片和紧凑栏现在也显示此组。已有检查按钮仍由调用者决定。底栏可换行，旧画面的绝对坐标不能直接继承。
- 模块日志在右侧打开已有搜索工具，刷新仍调用 `refresh(true)`。文件不存在、读取失败及清空期间按原 `available` 禁用。未改变版本、路径、游标、轮转、确认清空、读取失败处理。独立应用日志的 `presentation="application"` 分支仍无此组，左侧打开与清空保留。
- 查阅主执行者提供的真实运行输出，未重复启动程序。`/tmp/ft-test` 两项通过，覆盖从常用设置搜索、读回磁盘、无日志禁用、追加后搜索与刷新及按钮几何。`/tmp/ft-shared` 的 ConfigActionsReview 一项及 LogReader 五项通过，包含过时选择器回复、空文件、换行与概览。点击日志刷新后的文字断言只证明内容仍可见，重置游标另由代码核对。
- 最终配置文件卡片上下留白 18 pt，紧凑栏 14 pt，检查入口与右侧按钮组使用 `ml-auto` 整组靠右。核对 `/tmp/ft-ui` 的三段实窗操作及 [配置](../evidence/macos/file-tools/config.png)、[800×600 配置](../evidence/macos/file-tools/compact.png)、[日志](../evidence/macos/file-tools/log.png)。左右控件同排，右组搜索在前、刷新在后，无文字搜索框常驻或重复刷新。两处点击均打开对应查找框。日志由脚本在临时目录写入一行测试文本，仅用于核对工具条。

## 回执范围与结论

核对 [七个验收索引](../acceptance/) 的 234 条检查引文及以下行为的双向引文与原证据。按 `scripts/migration_parity.py`，一份回执文件进入该目标每个登记行为的摘要。与起点逐份比较，七份报告所指回执只有 ConfigScrollbar 及 Nginx 单独的 NginxUpgrade 更新，命令、平台、目标和其余运行结果一致。更新前反查直接失效 5 项，替换回执后核对 `/tmp/ft-after` 共 68 项。**同意续签下列 68 项失效摘要**，其中七个索引共 67 项，另有 PostgreSQL 一项。限于本轮 UI 差异和共享回执，保留原平台、原观察修订及原结论范围。

七份旧 ConfigScrollbar 都执行 `python3 -E -B tests/ui/verify-clickhouse-scrollbar.py`，旧摘要前缀为 `58261c17`。脚本固定使用隔离的 ClickHouse 编辑器，无目标参数。`/tmp/ft-franken.json` 对应的一次实窗执行退出 0，1200×950、900×560 滚动、恢复宽窗切页返回的滑块底部均距窗底 100 pt。在此版本复算摘要为 `cb48b9065c71148cfc5f7bd9ba244c47043be987fe7f55a239c9b85af86d4f1f`。同意七个索引共用这一项运行结果，各自保留目标及其他探针。不能据此声称重跑了七个模块的全流程或获得新的七套截图。若探针输入再改，应以匹配最终输入的真实复跑替换。

| 目标及可续签 ID | 本轮核实的影响 |
| --- | --- |
| module.caddy · `caddy.foreground-service`、`caddy.static`、`caddy.consumers` | 配置双文件、恢复草稿、显式保存、日志搜索与轮转清空的处理不变。后两项仅受整份回执影响。 |
| module.clickhouse · `CH1`、`CH2`、`CH3`、`CH4`、`CH5`、`CH6` | CH3 的 XML 导入、默认副本、旧修订保护与日志轮转沿用原路径。公共实窗直接覆盖配置滚动条。服务表、版本与其他操作保留旧证据。 |
| module.mailpit · `mailpit.entry-rows`、`mailpit.config-log`、`mailpit.dual-listener-inbox`、`mailpit.releases`、`mailpit.brew` | 配置草稿、额外字段、端口及日志身份校验未改。其余行操作、双监听、发布与包管理只继承原范围。 |
| module.minio · `minio.common`、`minio.installed-object-store`、`minio.version-and-package-library` | 常用设置、无默认模板、冲突拒写与当前版本 stderr 清空仍走原处理。未更改安装与包目录。 |
| module.neo4j · `NEO1`、`NEO2`、`NEO3`、`NEO4`、`NEO5`、`NEO6` | NEO4 保留缺副本禁用恢复、旧修订拒写、HTTP 与 Bolt 及日志轮转确认。未改 Java 选择、安装、服务入口。 |
| module.rustfs · `RFS1`、`RFS2`、`RFS3`、`RFS4`、`RFS5`、`RFS6` | RFS1 仍无恢复默认入口。RFS3 的 CRLF 与外改保护、RFS5 的版本日志刷新与取消清空不变。其余行为保留旧证据。 |
| module.postgresql · `postgresql.service-profiles` | 此项直接引用 Log/index.tsx。[原日志实测](../evidence/macos/postgresql-goal/README.md)的缺文件禁用、按版本读取 pg.log、取消保留与确认清空、提示文案仍成立。未改变配置目录、PID、SQL 或版本绑定。无须续签 pgAdmin。 |

### module.nginx

[旧工具栏证据](../evidence/macos/module.nginx/config-toolbar.md)的右侧三个入口均不存在只适用于旧修订。本轮保留无检查按钮、无文字 Search 的断言，新增搜索与重载图标可用。单独核对 `/tmp/ft-ng` 与 `/tmp/ft-ng.json`，`python3 -E -B tests/ui/verify-nginx-legacy.py --upgrade` 退出 0，摘要 `3e7e8f81341ccb91eb33789e582c6e25796ad75b7cfa582eecbe98af2b04a8a1`。主文件 143，副本 147，跨页草稿仍为 147，保存后磁盘与副本一致。离页后外改为 151，返回直接读到 151。故 `nginx.goal.restore.reverse` 的“未使用重载按钮”仍为真，不可解释成入口不存在。访问及错误日志分离与保存、清空提示仍通过。打包脚本只核对了断言差异，未计为打包实跑。

同意续签直接引用共享组件的 `nginx.goal.custom`、`nginx.goal.restore`、`nginx.goal.read-log`、`nginx.goal.clear-log`。配置导入及另存仍只操作草稿，保存及日志清空保留原确认与失败传播。另查 `/tmp/ft-default`，首轮未响应丢弃确认，仍显示 173，超时未计。最终实窗七段通过，恢复 173 后重载取消保留草稿，确认回到 120，再次恢复并明确保存才改变磁盘。删除默认副本后重开禁用恢复，⌘F 仍可查找。这条主动重载路径与上段自动重读分别核验。

另同意以下仅受整份回执变动影响的 ID 继承原观察。除 `version.static-table` 外，每项统一加前缀 `nginx.goal.`。

- `alias`、`aside`、`assets`、`brew`、`cache-hit`、`cache-retain`、`cache-retry`、`catalog`、`common`、`default-file`、`flight`、`group`、`group-selection`、`install`、`log-prepare`、`mcp`、`mime`。
- `notes`、`path`、`php`、`port`、`save`、`scan`、`selection`、`sites`、`spawn`、`static-ui`、`switch`、`tabs`、`temp`、`template`、`uninstall`、`verify`、`version.static-table`。

### 其他定向回归

`/tmp/ft-node` 英文缺文件常用设置处保存按钮 y=719，未满足旧断言 y>725，首轮失败。保留 y>725 断言，修正留白后英文复跑通过，包括外改冲突、重读取消及确认、缺文件与空文件。此项只计英文。另查 `/tmp/ft-apache`，Timeout 120 改为 137、重复保存及恢复草稿通过。两项均不扩展上述续签范围。

## 配置查找浮层增量后审 · d0655d2c

独立 reviewer `/root/post`，macOS arm64。比较 `26d0367f..d0655d2c`，复核[实际入口与截图](../evidence/macos/file-tools.md)和主执行者提供的运行回执。固定原版 Conf/index.vue 与 setup.ts 在源码区创建 Monaco。按用户要求修复查找时行号偏移和正文不可见。旧实现把查找栏和编辑器作为同级布局项。此次把查找、替换放在编辑器与概览所在区域右上方，绝对定位，宽度不超过 420 pt 和容器宽度。查找框仍自动聚焦，上下查找、替换、全部替换、关闭和匹配数沿用原回调。未改快捷键、配置文件读写、默认草稿、日志页或独立应用日志。

- `/tmp/find-before` 中打开查找后编辑器布局返回 null，旧断言无法读取 x，未测得可报告的位移数值。`/tmp/find-test` 初步通过，最终 `/tmp/ft-test` 两例通过。800×600 探针从常用设置切回源码，查找期间编辑器 x、y、宽、高不变，概览 x 不变，面板上边与编辑器对齐、右边与概览对齐。关闭后输入框消失，编辑器 x 与宽度不变。
- `/tmp/find-ui` 三段正式入口通过。[Nginx](../evidence/macos/find-overlay/nginx.png) 按按钮查 worker，正文两处高亮，行号可见。[缩至 800×600](../evidence/macos/find-overlay/compact.png) 后仍显示两处匹配，关闭后切换到 [FrankenPHP](../evidence/macos/find-overlay/frankenphp.png)，⌘F 出现空查找框，替换按钮禁用。浮层可覆盖右上方少量正文及概览，未挤占编辑器宽度。`/tmp/find-commands` 的 Nginx 实窗经 ⌘⌥F 查到一处，全部替换后文本改变、匹配数归零。未计为保存到磁盘或其他平台实测。
- 复核 `/tmp/ft-shared` 的 ConfigActionsReview、ConfigScrollbar，三次滑块底部距窗底均为 100 pt。复核 `/tmp/ft-ng` 的 NginxUpgrade，主副本、跨页草稿、明确保存、日志分离与成功提示通过。ApacheDefaults 另跑通过，不属于七份索引。逐份比较起点与最新回执，并从当前源文件复算命令及摘要。七份只更新 ConfigScrollbar（`08e713c753eddbfe19dd7a12aa9b203ddf51b23f10467a766adc7a8eefe372aa`），Nginx 另更新 NginxUpgrade（`0175a0099b5a2294029a89aac1b6db28e07ccb417bf8227f686788444e8c8d5b`），均退出 0。沿用上文一次公共实窗观测的适用范围。

**同意本轮仅续签上述七个目标的 67 个 ID。** 将 `/tmp/find-after` 与上轮 68 项按 ID 求差，唯一剔除项为 `postgresql.service-profiles`，无新增。Caddy 3、ClickHouse 6、Mailpit 5、MinIO 3、Neo4j 6、RustFS 6、Nginx 38。仅 `nginx.goal.custom`、`nginx.goal.restore` 直接绑定 Conf/index.tsx，两项原观察中的导入、另存、取消、跨页草稿和显式保存未受布局影响。其余 65 项仅受回执文件摘要影响，含上轮直接引用日志文件的 `nginx.goal.read-log` 与 `nginx.goal.clear-log`。逐条复核七份索引和 67 项双向引文，未将旧图作为当前浮层的实测依据。

## 日志与配置共用查找浮层 · f7a9f7e3

独立 reviewer `/root/post`，macOS arm64。对照 `cebf57e2..f7a9f7e3` 和本轮用户要求，核实查找浮层、读写边界与影响范围。以下结果来自代码、主执行者给出的运行记录和实窗截图。

- `EditorFindPanel` 共用右上定位、420 pt 宽度上限、查找框、方向按钮、计数和关闭。对照 [配置](../evidence/macos/log-find/config.png) 与 [日志](../evidence/macos/log-find/log.png)，配置下行保留替换，日志下行显示路径、复制和跟随。长路径单行截断，有完整路径提示。日志编辑器仍为只读，未传入替换操作。复制仍取当前日志文本，清空另走原有身份校验与确认路径。独立应用日志的 ⌘F 也使用浮层，底栏仍无模块按钮组，不显示手动跟随框。此分支做了代码核对，未计独立应用日志实窗。
- `/tmp/log-before` 中旧日志搜索栏使编辑器高度由 481 降至 432 pt。`/tmp/log-test` 初步通过。首轮实窗 `/tmp/log-first` 已能看到新追加的 session，计数仍停在 20，未通过。最终 `setContent` 仅在查找开启、查询非空且文本改变时暂时撤下查询，下一轮在组件仍存活时恢复，以原生编辑器计算匹配及导航。未更换读日志策略或另写日志。最终 `/tmp/ft-test` 两项通过，打开时编辑器位置和宽高不变，浮层右边缘与概览对齐，刷新为空后计数由 1 到 0，追加后回到 1，关闭后面板消失。
- `/tmp/log-ui` 的三段 App.tsx 实窗通过。隔离 FrankenPHP 版本日志由测试脚本写入，查询 session 命中 20 次，外部追加后[800×600 窗口](../evidence/macos/log-find/compact.png)显示 21。上下查找、关闭和 ⌘F 重开均已操作，未单独断言每次选区位置。这组样本用于测试动态查找，不证明 PHP 实际启动输出。`/tmp/log-commands` 的 Nginx 配置缩进、撤销、重做、查找与全部替换通过。Elasticsearch、Meilisearch、Memcached 和 MySQL 家族驱动已改用现有控件 ID，本次未据此声称各模块业务重跑。
- `/tmp/ft-shared` 通过 ConfigActionsReview、ConfigScrollbar 和 LogReader 五项日志及编辑器测试，滑块三次距窗底均为 100 pt。`/tmp/ft-ng` 的 NginxUpgrade 验证草稿与保存、分离日志及成功提示，`/tmp/ft-apache` 的 ApacheDefaults 单独通过。逐份对照起点，七份验收索引所指回执仅更换 ConfigScrollbar（`426158bb301c9992c98cb64fc6e54dd252b6fae42b17a88c067ecb768aedc92b`）和 Nginx 专有 NginxUpgrade（`18afa0d805cc50d36ca92349c3e2f3527cc65ba173e0b0b21dae53a1a58fc359`）。复算命令及摘要与实际退出 0 的回执相符，公共滚动条仍按一次运行计。

**同意本轮续签开头列明的全部 68 项。** `/tmp/log-after` 的 ID 集合与首轮 `/tmp/ft-after` 完全相同。重新核对七个索引 234 条引文及 68 项双向观察。直接引用配置组件的 `nginx.goal.custom`、`nginx.goal.restore` 仍保留导入、另存、草稿和显式保存行为。直接引用日志组件的 `nginx.goal.read-log`、`nginx.goal.clear-log`、`postgresql.service-profiles` 保留分流、按版本读取、取消、清空与失败提示语义，故 PostgreSQL 本轮重新纳入。其余 63 项仅受共享回执文件摘要影响，不扩展旧验收的平台或业务范围。

## 单行日志查找与默认跟随 · 30699dee

独立 reviewer `/root/post`，macOS arm64。核对 `23656c8c..30699dee`、运行记录、截图与共享回执。本节取代上节关于日志查找第二行和手动跟随开关的观察。固定原版 `c39c72df` 的 Log/setup.ts 以只读、自动换行模式创建编辑器，更新使用 setValue，未见模块日志显式追尾。AppLog/log.vue 则首次置底并在用户停留底部时跟随。把默认跟随扩至模块日志的依据是本轮用户要求。

- 日志浮层移除路径文本、全篇复制操作和自动滚动开关，仅配置分支保留替换行。旧复制按钮写入当前日志正文，并非复制文件路径。文件路径仍用于确认清空，底栏定位文件、刷新及清空入口的原有分支未改。日志仍只读。初始跟随开启，滚动离底后暂停，回到底部恢复。内容增长本身不视为用户上滚，延迟定位前再次检查组件和跟随状态。
- `/tmp/follow-before` 的旧面板高 86 pt，能读到路径、Copy 和 Auto-scroll。`/tmp/fl-test` 两项通过，800×600 探针中日志浮层高 50 pt，三项均消失，匹配计数与查找可用。[配置截图](../evidence/macos/log-follow/config.png)仍有替换行，`/tmp/fl-editor` 的 Nginx 查找及全部替换通过。LogReader 首轮单长行用绝对坐标判定顶部失败。按轨道起点计算相对位置后，`/tmp/fl-reader` 五项通过，包含 340 行和单行软换行的初始末尾、回顶与拖动。
- `/tmp/fl-ui` 的 FrankenPHP 隔离实窗使用脚本写入的版本日志。[打开时](../evidence/macos/log-follow/log.png)可见第 160 条，搜索期间追加到 200，末行和匹配数同步。点击概览回顶，再追加至 240，等待 2.1 秒仍见第 1 条且看不到第 240 条。回底后可见 240，继续追加至 280，[⌘F 重开](../evidence/macos/log-follow/resumed.png)显示第 280 条和 280 个匹配。独立应用日志 `/tmp/fl-app` 通过，截图文字识别得到打开、上滚、追加、回底、再追加后的首条可见记录依次为 142、4、4、182、222。
- 与起点逐份比对，七个索引以及 Apache 和 FrankenPHP 的九份回执共用同一次 LogReader 结果，摘要 `4fb0e8d07732635dae065eb5b7d4bec430af724ce1fcc075af662ccbc3bc0ead`。仅 Nginx 另更新 NginxUpgrade，摘要 `dc9d7f5b665f88ad25722d8561a53aa818f22c11c36da4e963d2468f35ff322e`。复算命令与摘要相符，均退出 0。`nginx.goal.read-log` 旧引文中的首行可见对应单行 legacy-error-visible 样本，本次实窗仍通过。该观察不表示长日志首次定位首行。

**同意续签首节列明的 68 个 ID。** `/tmp/fl-after` 与 `/tmp/log-after` 按 ID 比较完全一致。核实 234 条验收引文及本轮 68 项双向观察。直接引用日志组件的 `nginx.goal.read-log`、`nginx.goal.clear-log` 和 `postgresql.service-profiles` 保留日志来源、版本选择、读写隔离、清空确认与失败处理。其余 65 项仅受回执文件摘要牵连。九份回执不代表九次模块业务实跑，未扩大其他平台的验收范围。

## 2026-12-31 文件工具与面板按钮

本轮由 `shared_post` 独立复核，**F1–F3 通过，限 macOS arm64 开发宿主和以下已核范围**。对照原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、Rust 起点 `5ec12a2dc5c313ba37e784bd0a81e39db5c18389` 加既有桌面兼容改动、[独立前审](file-tools-pre.md)、正式调用、实际差异和[当前实测与复现命令](../evidence/macos/file-tools-and-panels.md)。本次证据正文 SHA-256 为 `dbdc1d1c94c30ec52901a91f0bb03dcd97fce5a69605084909558e2f91bd8c01`。我核对主执行者的原始测试日志、回执、截图和磁盘断言，独立复算来源及像素，未另行启动应用。

### F1 配置与 F2 日志

- 图 1–4 要求所有文件入口统一。旧批次中的应用日志例外、本轮前 Node 与 RoadRunner 配置查找和重载各 0 个、日志缺少查找且刷新在左侧，均只描述当时界面。本轮主文件页及上层抽屉改为右侧查找、刷新各 1 个。历史 `node.project-config-files` 引文仅沿用项目选择、保存和保护的观察，旧可见性条件已被本轮明确要求和新实窗取代。
- 核实 `conf.file-actions`、`log.file-actions`、`surface.app-log`。按导入及本地别名复核 34 个配置调用点，包括 Nginx 的 ConfigEditor，及 36 个日志调用点。系统 Hosts 独立接入同一工具组。有数据时只保留一个 hosts-refresh，未取得快照时原重试仍在。查找只读，不提供替换。站点自有左组及保存仍独立。配置查找先切源码，重读沿用草稿确认和修订检查，只有 Meilisearch 注入表单刷新回调。没有附加保存、重启、请求或默认文件写入。日志保留左侧定位与清空、游标、轮转、跟随及确认，查找不开放替换。
- 初测 Elasticsearch 配置缺按钮。另复现配置查询在外部重读后残留 1 次命中。最新原生用例验证从常用设置进入查找，编辑区位置与大小不变，同一查询在两次外改后为 1→0→1。读到变更并且查找仍打开才重新提交查询。SystemHosts 八例覆盖无 Helper 重试、写入确认、失败留稿与迟到回复。Nginx、Caddy、Apache、FrankenPHP 的站点配置各在 1200 英文、800 中文窗口通过保存、重开和关闭检查。
- Node 和 RoadRunner 两套项目实窗均检查配置、环境文件右距 20 点，项目日志在 1200 和 860 窗口均留 12 点。取消重读不丢草稿，保存仅改绑定的第二份配置，外改冲突不覆盖，未授权外部项无编辑器。RoadRunner 的 .rr.yaml 原件不变。早期关闭超时后分开等待通知消失与关闭抽屉，复核重开第二项目。日志清空取消保留原文，确认后为零，再追加并换成多字节新文件后匹配从 1 降到 0，保留旧代与其他文件。另核英文私有 .npmrc 联动与立即保存。应用日志用真实 Redis 启停，860 窗口右距 21 点，重读后仅清替换文件，跟随测试首行序列为 142、4、4、182、222。
- 四个内置引擎按三个窗口各测已安装与空目录。两键各 52×32，左缘相差 51 点。浮钮同层可见时右距从 43 改为 63 点，避免原约 17 点遮挡。验证双开、各自单开、全关与编辑器挂载前后的 20 点位移，抽屉不额外移位。点击刷新键内 (49, 26) 能重读外部配置或轮转日志，未误开悬浮工具。局部图逐像素匹配隔离原窗，中文浅色配置、中文深色窄窗日志及英文浅色日志的原图起点分别为 (2610, 1385)、(1225, 950)、(2025, 1350)。

### F3 面板入口

- 图 5 对应 `service.installed-table` 的标题动作。原地球所在框约 36×26，图标偏右约 5 点。现 11 个直接调用共用 32×32 居中槽和 20×20 内图。核对各自的运行条件、地址来源、提示、打开处理器、忙态、失败色和减少动画。ClickHouse 保留专用刷新图，Temporal 保留错误色，frps 等待时改为同槽加载图。RabbitMQ 和 OpenClaw 仍用自己的按钮或链接，未调整通用图标默认值。无面板的服务不添加入口。
- Meilisearch 与 ZincSearch 各在三种宽度启停并释放隔离实例。两种语言的四张浅色 2× 原图中，悬停底色范围均为 64×64 像素，前景横纵均为 17–46，四面各留 17 像素。Meilisearch 局部图与 1200 原窗 (598, 158) 起的区域逐像素相同。OpenSearch 英文与中文各 16 个状态，标题区仅运行时检出绿色地球。独立生产组件夹具通过打开中、失败重试及禁用，邻项位置不动。夹具不代替真实外部浏览器或第三方服务联调。

### 共享影响与保留范围

核实 20 个目标分别运行 ConfigActionsReview、ConfigScrollbar、LogReader，逐一复核实际命令、源码摘要、零退出、原始日志和仅三条更新的回执。每目标 2、1、6 例，共 60 组 180 例，滚动条三次测量均距底 100 点。另核文件工具、系统 Hosts、Meili 常用设置、面板按钮、普通安装表及 PHP 服务表六套 21 例。项目静态架构与协议检查通过。ohmyrust 全局审计仍报告起点已有的 87 个错误，新增 42 个警告来自 .nsh 生成目录，未作为本轮通过的检查。

直接或回执关联的搜索 42 条由我复核文件工具，`source_review` 另审启动并合入五页。语言 193 条中 26 条直接引用文件组件，138 条仅换回执，27 条同时涉及普通安装表与文件回执，另 2 条 Gradle 仅涉及普通表。普通表与服务报告错误的分支由 `source_review` 独立核对。语言各页保留原登记键与旧意见。本轮未变更起点失效的 130 条。未外推到其他操作系统、签名发行版或所有第三方程序实机运行。

### Nginx 正式入口补测

2026-12-31，`shared_post` 独立复核通过。对照起点的 `verify-nginx-common.py`、`verify-nginx-default.py`、`verify-nginx-log-errors.py`，扣除新导入、两处显式视口设置和四次工具组检查后，三份测试与起点逐字节相同。首次常用配置和默认配置测试已出现 Success，但保存提示的坐标断言失败。原断言按 1200 点窗口检查水平中心 600 和顶距 16。两处在操作前明确设为 1200×800，保留原容差。另一次测量得到提示左缘 529.5、宽 141、顶距 16，刷新键左缘 1085、宽 52、右距 63。首轮日志没有记录失败时的实际坐标。

在隔离的 `App.tsx` 窗口分别用 `python3 -B` 运行上述三项，最终 4、7、6 段操作均通过。常用配置保留九项初值、gzip 切换、无效输入禁存、草稿和保存文件全文比较。默认配置保留动态模板、取消重读留稿、确认重读、保存前后字节对照及缺模板重开。访问日志缺失时右组两键都禁用，切入独立错误日志仍只有一组。只读清空失败保留内容、权限和 inode，恢复权限后重试只清访问日志，切页后不再读旧目标。四处新增检查均核对两键各 52×32、左缘相差 51 和右距 63 点。

另核 Meilisearch 和 ZincSearch 各三次面板实窗复跑，六个隔离进程均释放，四张浅色悬停图的居中测量与前节一致。三份 Nginx 脚本未进入新的摘要输入。`nginx.goal.common` 与 `nginx.goal.clear-log` 仍保留起点失效状态，本次仅补充文件工具的实测。
