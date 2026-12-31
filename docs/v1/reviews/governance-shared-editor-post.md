# 共享配置底栏、日志缩略图与服务入口增量后审

2026-12-31，`governance_platform_pre` 独立后审，macOS arm64。原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 加[增补前审](governance-existing-pre.md)冻结的 317 个文件。实现者在隔离环境执行实窗和组件测试，后审据原始图、运行记录、实际差异及独立门禁复核。服务治理五个目标仅作为共享组件的消费者观察，本页不签其业务行为。

## 范围和起点

起点由 Git 树叠加 `start/` 文件恢复，逐个比对 `dirty.json` 的 SHA-256，`dirty.json` 原始字节的 SHA-256 为 `aea52adbdff28c39dae5c8e04448983a5bcba4bea6147c656622283c48c94411`。按前审约定以路径排序并变换为双空格分隔行，再算得 `d9b5f55baaea1fd5364e607ecf73587ea6c143788b7b82949700f3988784bc8f`，与前审一致。六个界面文件在增补前均与 Rust 起点提交相同。按正式前审计划的 target 关联行为、库存入口、验收索引、观察及公共探针，独立调用 `migration_parity.verify`。410 项起点结果与 `pre-compare.json` 逐项一致，280 项有效，已有 129 项摘要失效，另有 1 项 EXISTING_RUST 冲突。

- 六个文件直接命中 24 个目标的 44 项。保留原失败的 Hosts 4 项、Nginx 4 项、Tomcat 1 项及 PostgreSQL 1 项。剩余 20 个目标的 34 项均引用 [Conf/index.tsx](../../../src/components/Conf/index.tsx)，其中 30 项也引用 [Log/index.tsx](../../../src/components/Log/index.tsx)。
- [门禁的探针输入](../../../scripts/migration_acceptance.py)还包含共享组件、配置缩略图和 LogReader 测试。每份验收索引引用对应目标的完整回执。编辑器改动使三个探针的输入变化，上述 20 个目标另有 199 项纳入回执核对。同页未受影响的 Gradle 登记不变。修订后的 FrankenPHP、设置预览用例和新增布局夹具没有命中额外有效摘要。
- 对照起点与复验后的 406 个引用文件。计入后续追加的服务入口改动后，34 项直接涉及编辑器，6 项直接涉及服务，交集 1 项，合计 39 项直接涉及产品文件，194 项只涉及各自的回执。核实原计划、行为、授权、入口、场景、排除依据与证据仍适用。保留 141 项原版、88 项项目约束和 4 项等价登记。既有数据保护、CodePlay 范围、进度测量和原生选择器的限制仍适用，不以旧证据证明本轮几何尺寸。

## 原版与实际入口

- 原版 `src/render/style/index.scss` 的 `.module-config` 从外层到卡片均占满高度，正文 flex 为 1，底栏不收缩。`Consul/Config.vue` 复用 `Conf/index.vue`。新版原来只给加载和不可用正文一个最小高度。现在仅为这两种正文补上占满剩余空间的容器。重试仍走原 `loadFile`，新增标识只供定位。缺版本或文档声明缺失时，仍显示只读编辑器。没有绕过读取校验、改变自动加载、覆盖草稿或追加写入。
- 原版 `Conf/setup.ts`、`Log/setup.ts`、`AppLog/log.vue` 和设置预览沿用 `util/Editor.ts`。Monaco 0.55.1 按可用宽度及字宽计算右侧缩略图。最大列数 120 不固定控件宽度。配置按状态只读且不软折行，日志只读且软折行。复核 Rust 历史 `d593155f` 的配置宽度和 `e97a192c` 引入的日志分支。按用户明确要求，全局日志宽度采用现有配置算法。
- [公共宽度](../../../src/components/UI/OverviewCanvas.ts)以 `floor(max(0, 整行宽度 - 96) / (字号 × 0.56 + 1))` 计算列数，限制在 40 至 120 列，再加 8 点留白。取值来源是分配缩略图前的整行布局。配置绘制、折叠、键盘操作和横向滚动保持原逻辑。[日志缩略图](../../../src/components/Log/Overview.tsx)用去除留白后的宽度按每列 1.25 点取整，偏移表、采样绘制和点击跳转用同一列数，点击仍避开 UTF-16 低代理项。拖动按实际软折行总高度换算。保留配色用的 `monacoLayout`。[设置预览](../../../src/modules/Setup/EditorSettings.tsx)独立测量容器并响应字号变化，跳转仍到目标行首。
- 在 `src/` 全量核对 34 个 TSX 文件中的 36 处 `<LogView>`，均从共用组件引入。直接挂载 `<LogOverview>` 的只有共用日志和设置预览。两处都传入整行宽度及编辑器字号，原有 120 点、80 点两档分支已移除。
- 原版应用日志首开定位底部，监视滚动位置，处在末尾时跟随追加。普通日志由文件监听更新模型。Rust `30699dee` 已在共用日志上实现默认跟随。修复宽度变化引起的同偏移重复布局事件后，只有在总高度和视口高度稳定且偏移实际变化时，离开底部才暂停跟随。回到底部立即恢复。原有追加调度仍二次核对存活和跟随状态。轮询、光标、页面离开清理、只读、搜索和确认清空的处理不变。

## 配置和日志的实窗反例

原始隔离目录为 `/tmp/fly-gov-existing-Co2n0Zma`。对照 `/tmp/fly-gov-5bf84/original-2/` 的 1200×800 英文浅色与 800×600 中文深色 Vue 图，以及 `before/`、`after/` 和布局日志。新旧内容长度、主题及既有工具栏按钮不同，截图用于核对卡片、底栏和文件区布局。宽度和滚动另取同窗口的实际几何与可见文本。没有把中文长日志图与英文短样例作逐像素等同判断。

- `red--failures.log` 预先证明拒绝读取时保存按钮 y 为 194，未达 680。`red-gov.log` 显示 etcd 同窗配置 85 点、日志 120 点。早先的宽度测试通过后，应用日志首开跟随仍失败，保留 `follow.log` 反例。另一次 `green-all.log` 误把 R-Nacos 的子日志当作顶层页签，按实际入口先进入日志，再选通道后整组重跑。
- [布局用例](../../../tests/ui/verify-governance-overview.py)的 `--failures` 在 `overview-error.log` 记录两档窗口各四组结果。单独将隔离 Consul 配置设为 0666，读取拒绝时，正文居中提示不可用及重试，保存、搜索禁用，刷新可用。读取未改内容、权限或写入来源记录。恢复到 0644 并点重试后编辑器和搜索恢复，源内容仍不变。无版本时原缺失提示、四项禁用和底栏保留。拒绝、恢复与无版本三态保存按钮 y 各为 729 和 529。另以[延迟读夹具](../../../tests/ui/ConfigLoadingProbe.tsx)挂起和释放读取，两档 y 各保持 749 和 549，未将夹具当作 Consul 正式窗口。
- `--sizes` 的 `overview-full.log` 和 54 张截图覆盖五个治理入口、十条日志通道。实窗逐对断言缩略图等宽、左沿一致、紧邻编辑器，清空与保存按钮同高。另从截图侧栏、卡片边界和字号复算宽度。在 2 倍图距顶 174 至 394 点的带内，逐对核对分隔线及字形，27 组配置分隔线均落在实测左沿，日志缩略文字均由此右移 8 点开始。

| 窗口及状态 | 字号 | 配置与日志宽度 | 左沿 x | 操作 y | 配对数 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1200×800，侧栏展开 | 16 | 85 | 1084 | 729 | 10 |
| 800×600，折叠 | 16 | 68 | 701 | 529 | 5 |
| 1480×800，折叠 | 16 | 128 | 1321 | 729 | 5 |
| 返回 1200×800，保持折叠 | 16 | 108 | 1061 | 729 | 5 |
| 980×740，展开 | 24 | 48 | 901 | 669 | 1 |
| 1480×800，展开 | 12 | 128 | 1321 | 729 | 1 |

### 代表性既有消费者

- [应用日志](../../../tests/ui/verify-app-log-follow.py)在 `follow2.log` 的截图文字识别得到首行依次为 142、4、4、182、222。首开显示末段，手动上滚后再追加 40 行仍留在第 4 行，回到底部后再追加 40 行继续跟随。
- [FrankenPHP 日志](../../../tests/ui/verify-franken-native.py)在 `franken2.log` 使用 `--mode logs`。取消写死的 120 点期望，独立计算宽度，1440 缩至 1100 再恢复。验证空文件、不同通道、查找命中 240 增至 280、手动上移后总行数 561 且仍在首行、回底后可见 tail-360。轮转、取消、确认清空及保留原文件和错误流通过。
- [设置预览](../../../tests/ui/verify-editor-settings.py)在 `settings.log` 用字号 18、行高 1.5 验证宽度与贴边，复核文字预览隔离、重开、写入失败及重试。另检查 Nginx 配置和日志，尝试粘贴没有改写日志。
- `ConfigurationOverview-final.log`、`ConfigActionsReview-final.log`、`LogReader-final.log`、`FileSearchRefresh-final.log` 的独立组件运行分别通过 1、2、6、2 例。配置实际拖动首行从 71 到 141，End 到 701，折叠后仍保持横向偏移 144。覆盖失效选择器回执、按当前文档重载、浮动查找不挤压正文、普通日志贴边和只读、空文件跟踪、软折行与单条超长行拖动、UTF-16 高亮及文件缺失禁用。组件实测与逐目标原生探针分开记录。

## 34 项直接引用编辑器的核对

按原版脚本、正式调用者与双向观察检查。直接引用组有 68 条方向观察、176 项验收场景，含 28 项项目要求、5 项原版行为、1 项内部等价。下表中的范围均指原登记行为。

| 范围 | 项数 | 复核依据与结果 |
| --- | ---: | --- |
| [项目文件一](language-runtime/shared-files-1-post.md)、[二](language-runtime/shared-files-2-post.md)、[三](language-runtime/shared-files-3-post.md) | 14 | Bun、Deno、.NET、Erlang、Go、Java、Perl、Python、RoadRunner、Ruby、Rust、Zig、Flutter、Swoole CLI 的 project-file-bindings。逐项查阅原项目入口和两个项目的回读、取消、轮转、外部替换反例。[ProjectFiles](../../../src/components/LanguageProjects/ProjectFiles.tsx) 按文件键挂载，配置、.flyenv、标准输出、错误和自定义日志的授权及切换不变。保留 RoadRunner 的 .rr.yaml 首项。 |
| [Node 用户配置](language-runtime/node-post.md) | 4 | NCM1 至 NCM4。缺失或拒绝读取 .npmrc 仍由文档提供提示，原文与常用字段的切换、500 ms 合并、镜像联动和显式保存保持原样，无默认恢复。 |
| [Node 项目](language-runtime/shared-2-post.md) | 3 | node.project-config-files、node.project-documents、node.project-environment-drawer。原版 LanguageProjects 的 ConfigViewer、LogViewer 与环境入口对应独立目标。75% 抽屉的文件选择、Cmd+S、草稿冲突、轮转清空和关闭后回收仍由原所有者处理。 |
| [另存](language-runtime/shared-files-3-post.md)和[导入](language-runtime/shared-files-4-post.md) | 3 | language.project-save-panel、language.config-import-baseline、language.open-panel-visibility。配置和环境另存的文件名、扩展、单选与隐藏项不受正文布局影响。导入严格超过 5 MiB 才拒绝，比较基准、取消与拒绝替换后的原文件不变。 |
| [Elasticsearch](search-elasticsearch-post.md) | 2 | installed-development-node、protected-local-profile。三份配置和单日志仍按安装身份定位，保留私有目录、JVM 归属和 TLS 保护。 |
| [Meilisearch](search-meilisearch-post.md)、[Typesense](search-typesense-post.md) | 2 | ME-UI 与 TS-UI。TOML 和六组常用设置仍配所选版本 stderr。共享 INI 及 typesense.log 不新增日志通道。 |
| [ZincSearch](search-zincsearch-post.md) | 3 | ZNS1、ZNS3、ZNS5。五个页签、共享环境文件、启动输出和错误两路、地球入口的可见条件及地址读取保持不变。 |
| [OpenSearch](search-opensearch-post.md) | 3 | OSP12、OSP13、OSP15。单页切换 YML、JVM 和 Log4j，只有 YML 有常用项。保存与签发保留修订保护，path.logs、cluster.name 和缺失日志的判断未改。 |

## 公共服务入口的追加核对

复核 [OwnedService](../../../crates/core/src/service.rs) 的 Unix 启动清理与 [core 导出](../../../crates/core/src/lib.rs)。[desktop_store](../../../crates/core/src/desktop_store.rs) 只向主动选择它的模块提供文件和启动记录检查，实际调用限 Consul 和 R-Nacos。对既有消费者没有新增目录写入、扫描、进程、权限请求或失败条件。既有非治理目标中有六条有效记录直接引用 service.rs，其中 Elasticsearch 一项也在前述 34 项中。原有失败 `tomcat.installed-foreground-jvm` 保留。

- 比较增补起点内容，service.rs 只增加 `begin_startup_interrupt` 和测试。调用仅来自 Consul。只有启动或停止中的未就绪服务，持有子进程且未发布 PID，才能核实组成员身份后请求中断。0、1、组长、外组及已就绪进程均被拒绝，重复轮询不重发。旧 `begin_signal_stop`、超时、重试、附着和退出回收路径保持原样。
- 逐项对照原版 `src/fork/module/Base/index.ts`、四个搜索引擎的前台启动入口和 `plugins/opensearch/fork/OpenSearch/{startup,index}.ts`。原版 OpenSearch 验证启动树，主服务和 Dashboards 分别停止并合并结果。核历史修复 `d6feaa21` 与 Rust 的 `fde56470`。Elasticsearch 的 `elasticsearch.installed-development-node` 仍对已确认的 JVM 使用常规终止。Meilisearch 的 `meilisearch.installed-service`、Typesense 的 `typesense.installed-service`、ZincSearch 的 `ZNS4` 保持原中断入口和各自的所有权校验。OpenSearch 的 `OSP09`、`OSP11` 仍分别检查 JVM 和面板，保留明确重试与部分失败处理。
- 独立逐字节比对 `stage/` 和主工作区本次 14 个 Rust 文件。核对 `stage-core-real.log` 及 `main-core-real.log` 两次运行相同的 5 例，均通过。真实组内成员未就绪时接受中断但不发布 PID，轮询保持 Stopping，晚退出或超时后重试均能回收。既有超时显示、显式重发、空白桌面标记、活进程及替换文件保护通过。隔离 Consul 的 `age-fixed.log` 保留真实 `server_rejoin_age_max` 拒绝原因，未将失败当作就绪。复核 `trydata.py` 中拒绝后未生成存储身份、原元数据内容不变的断言。夹具随后单独移出隔离元数据，再次启动及清空历史输出后重启都验证了原始节点与业务数据。本项只核对共用入口，不将该组运行外推到所有搜索引擎。
- 核对 `stage-consul-real.log` 的 9 项单元测试和 7 项服务测试，`stage-rnacos-real.log` 的 8 项单元测试和 6 项服务测试均通过。覆盖启动记录归属、缺失存储拒绝重建、失败后重试、切换后重开及轮转。按最终代码复核 `desktop_store::trusted`，除拒绝重定向外，现还排除非目录且非普通文件的路径。该检查只在上述两类调用者生效。

## 194 项仅回执变化与交叉场景核对

对照每个目标实际引用的回执和代码，保留原先双向观察及其边界。在未直接引用界面文件的 199 项中，另有五个行为的验收场景实际使用文件入口。ZNS4、meilisearch.installed-service、typesense.installed-service 的 logs.rotate 仍绑定双流、所选 stderr、共享文件。OSP14 仍验证写入后生效的 JVM 和 TLS 配置，OSP19 仍区分另存取消、替换与显式写回。配置读写、文件目标和确认逻辑未变，结合上面的共享回归复用这些原始观察。其余记录的版本、扫描、安装、项目、菜单、服务、证书、权限或面板专属逻辑不依赖本轮几何调整。

下表每行都只覆盖该目标在起点已经有效的记录。服务列单列引用，包含 Elasticsearch 的 1 项重叠。关联场景为验收索引计数，独立于实际复跑的组件例数。

| 库存目标 | 编辑器 | 服务 | 仅回执 | 关联场景 |
| --- | ---: | ---: | ---: | ---: |
| module.bun | 1 | 0 | 6 | 34 |
| module.deno | 1 | 0 | 5 | 37 |
| module.dotnet | 1 | 0 | 7 | 37 |
| module.elasticsearch | 2 | 1 | 1 | 31 |
| module.erlang | 1 | 0 | 5 | 34 |
| module.flutter | 1 | 0 | 16 | 34 |
| module.golang | 1 | 0 | 14 | 37 |
| module.java | 1 | 0 | 15 | 37 |
| module.meilisearch | 1 | 1 | 1 | 35 |
| module.node | 10 | 0 | 57 | 34 |
| module.perl | 1 | 0 | 4 | 34 |
| module.python | 1 | 0 | 7 | 34 |
| module.roadrunner | 1 | 0 | 6 | 34 |
| module.ruby | 1 | 0 | 4 | 34 |
| module.rust | 1 | 0 | 9 | 37 |
| module.swoole-cli | 1 | 0 | 5 | 34 |
| module.typesense | 1 | 1 | 1 | 35 |
| module.zig | 1 | 0 | 7 | 37 |
| module.zincsearch | 3 | 1 | 2 | 31 |
| plugin.opensearch | 3 | 2 | 22 | 32 |
| **合计** | **34** | **6** | **194** | **692** |

## 回执与结论

逐目标核对 `scripts/check-migration.py --probe <库存目标>`，补跑项为 ConfigActionsReview、ConfigScrollbar、LogReader。原生命令分别为 `nsh test tests/ui/ConfigActionsReview.test.tsx --target macos`、`python3 -E -B tests/ui/verify-clickhouse-scrollbar.py`、`nsh test tests/ui/LogReader.test.tsx --target macos`。每个目标的 `accept/<库存目标>.probe-reuse` 依次报告 2、1、6 例通过。配置横向滚动条在短文件、滚动后、切文件返回三态距底均为 100 点。逐份比对备份、命令、退出码和实际输入摘要，20 份共 186 条回执记录仅上述 60 条的输入摘要改变，其余 126 条保持不变。原生运行输出仍有字体及 Tokens 提示。隔离的 Rust 构建还报告开发 Helper 不可用。本次不据此验证系统提权流程。

后审逐目标独立执行 `python3 -B scripts/check-migration.py --target <库存目标> --self-test`。`review-shared-gates.log` 按上表目标保存每次命令、结果及退出码。20 个目标逐一通过，每次均包含同一组 57 个门禁回归用例。

**结论为 APPROVED，限以上 233 项。** 对 29 份原后审按登记键更新摘要，保留 `runtime_scan_review`、`review_shared`、`node_review`、`search_post` 的原始审查来源，增量 reviewer 为 `governance_platform_pre`。逐项核验 466 条双向观察、692 条关联场景及作用范围，按 `--target` 调用的 `migration_acceptance.audit`、`migration_parity.evaluate` 对 20 个目标逐一复查。起点已失败的 130 项不改签，其他既有 11 项原有效摘要不动。五个治理目标由各自后审覆盖。

本轮没有重跑所有既有目标的完整业务、网络、提权或系统写入流程。共享编辑器实测限 macOS arm64。未据此推断 Windows、Linux、Intel、签名发行版或所有主题字体组合的实机效果。
