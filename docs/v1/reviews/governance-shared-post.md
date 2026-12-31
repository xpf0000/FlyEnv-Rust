# 服务治理改动对既有语言与搜索模块的增量后审

2026-12-31，`governance_platform_pre` 独立复核 macOS arm64，限定于原有消费者。参照 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 和干净的 Rust 任务起点 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f`。五个服务治理目标由各自后审覆盖。实现者运行隔离测试，后审核对提交、工作区差异、测试源、命令、原始输出和已有实机证据。

## 范围与依据

从起点 Git 树取库存、行为、计划和验收索引，按实现、登记入口、平台记录、双向证据、场景文件及共享探针与实际变化求交集。针对起点内容调用 `migration_parity.verify`，185 项交集中已有 54 项摘要失效，`postgresql.service-profiles` 另有 EXISTING_RUST 入口冲突，均不动。余下 21 目标的 130 项和交集路径与候选逐项相符。涉及 33 个直接引用的公共文件和 29 份原后审。本轮独立复核只在原后审更新相应摘要并追加说明，保留登记 reviewer、授权、行为 JSON、验收索引和探针回执。

逐项核对 260 条正反观察。95 项另有 567 个场景键，35 项仅有行为级双向记录。核对内容包括断言、revision、原始摘录、后审行和输入。场景数表示沿用的索引，实际执行见下文。21 个索引均通过 `migration_acceptance.check_target(..., fresh=True)`。按适用组重算 193 份探针记录的命令、输入与结果，含 21 份 SegmentCorners 和 20 份 ConfigScrollbar。分段控件、编辑器滚动条及对应实窗夹具未改，沿用原测量。保留 57 项原版相同、3 项内部等价与 70 项既有项目约束。后者含 [V1 范围](../GOAL.md)移除 CodePlay 后的 5 项、原安全和数据保护、静态安装状态及进度测量边界。

| 目标 | 复核行为数 | 关联场景数 | 本次核对重点 |
| --- | ---: | ---: | --- |
| Bun | 6 | 28 | 首开项目、独立 ZIP、bunx、删除后备注 |
| Deno | 5 | 31 | 版本首行、独立 Static 和精确 Brew |
| .NET | 7 | 31 | SDK 回退、多频道同包、缓存和重入 |
| Erlang | 6 | 34 | ERTS、六列安装表、包名和项目权限 |
| Flutter | 4 | 22 | SDK 探测、频道、归档、项目文件 |
| Go | 5 | 26 | GVM 范围、gofmt、包源 |
| Gradle | 8 | 27 | 默认服务、扫描目录、四来源、SDKMAN |
| Java | 9 | 26 | JDK 厂商和 Maven 分开确认 |
| Node.js | 28 | 22 | 普通安装表、.npmrc、命令、别名、项目文件 |
| Perl | 4 | 23 | perl5、精确包查询、项目权限 |
| Python | 4 | 23 | 同根探测、专用 shim 和默认来源 |
| RoadRunner | 4 | 23 | 版本回退、归档、独立服务与项目 |
| Ruby | 4 | 23 | 版本、Port 独立身份、项目权限 |
| Rust | 5 | 26 | 工具链根、原发行地址、直接 Brew 查询 |
| Swoole CLI | 3 | 23 | php.ini、候选顺序、私有补文件 |
| Zig | 7 | 31 | 开发版完整标识、坏包重试 |
| Elasticsearch | 3 | 31 | 六页、三配置、私有开发环境 |
| Meilisearch | 3 | 35 | 按 bin 取目录、共享 TOML、stderr |
| Typesense | 3 | 35 | 首次 tap、双监听和共享日志 |
| ZincSearch | 6 | 31 | 五页、环境、双日志、面板、MCP |
| OpenSearch 插件 | 6 | 16 | 仅 Brew、主进程与 Dashboards 分别回收 |

## 原版入口与反向核对

### 注册、安装表与命令

- 对照原版 16 个语言模块的 Index.vue、`ServiceManager/base.vue`、`EXT/index.vue`、`customPath.vue`、`InstalledVersionNote.ts` 与 Tool/path.ts。既有入口都没有传 `asideLabel`、`issueActions` 或启用 `rawError`。普通运行时表仍无按版本启停，诊断行保留既有翻译和只读命令，未获得删除文件或写环境的权限。Maven 使用自己的备注身份。旧备注迁移、保护刷新、明确删除后只清目标键各自按原条件执行。
- `composition.rs` 扩展四个治理 crate 的编译范围，macOS 原有注册顺序不变。MCP 的 services.rs 仅加测试模块。注册表、应用命令路由、安装快照、版本缓存和扩展 reveal_alias 对 macOS 仍启用同一实现。别名脚本仍以 zsh 传递原参数，绑定记录仍在原链接上，未引入 Linux 的 installation 子链接。核对同一次扫描的文件身份、替换后拒绝绑定、Python 同解释器 shim、JAVA_HOME 和 GRADLE_HOME。
- 对照原版 LanguageProjects 的 ConfigViewer、LogViewer、ProjectEdit，Nodejs 的 Config.vue 和 default/setup.ts。项目文件选择、.flyenv、另存、日志清空、授权、.npmrc 和新建终端只因引用同一桥或组合文件而重审。仓内扩展差异不触及文件面板、改写检查、会话或许可判断。另对照历史[语言实测](../evidence/macos/language-runtime/README.md)中的两项目隔离、取消与外部改写反例。[Node 原版](../evidence/macos/language-runtime/node/original-node-1200-en-light-service.png)与[原生](../evidence/macos/language-runtime/node/native-node-1200-en-light-service.png)的服务表保留六列和命令入口，原生图另含本机安装与诊断行，比较仅限共同控件与行状态。

### 发行源、安装及删除

- 原版 Base/index.ts 的缓存处理在解包前报告 100%，失败后再取当前行 URL。对照 `managed_zip` 的 Publisher、catalog、flyenv 和 `ModuleStaticItem`。本轮新增的 `INSTALLED_ROW_REMOVAL`、`NATIVE_DESKTOP_LAYOUT` 在既有发布器中均为 false。macOS 的缓存名和 POST 参数不变。安装与删除仍须目录、来源、程序、资源和回执相符。普通删除成功前已有锁内选中行，成功时仅清空该行状态，与原 record_state 结果一致。目录回执不准新增下载来源，Node 默认来源未启用预报 100%。
- 普通 ZIP 仍传入空别名规则，所有链接均拒绝。带许可文件的工具链解包继续走独立验证。受管目录的可执行权限仍用 Unix 位，保留 gofmt、JDK 厂商、Maven 与开发版后缀差别。普通本地凭据是摘要，原桌面目录是摘要加绝对路径的二元组。核对 `RemovalIdentity` 和 `ManagedArchiveSource`，原有 macOS 合法凭据解析及确认复验不变。语言入口中仅 Java 传自定义 matches，Jdk 未提供 desktop_layout 或 flyenv_dirs，不会为目录二元组触发新增的无效行匹配。搜索入口不传该匹配器。
- 对照原版 VersionManager 的 index、brew/setup、static/setup 和各模块页面声明，复核原版 `cbdebb26`、`a9c8714d`、`325e4fbf` 及 Homebrew 升级的 admission、query-failure、refresh、transport 断言。原有语言页均未选用 insetPortLibrary，Brew 仍独立于 Static 的内距，Port 仍使用原紧凑布局，SDKMAN 和 Node 工具没有被替换。macOS 的 OpenSearch 仍仅提供 Homebrew，Elasticsearch 和 ZincSearch 仍仅提供 Static。Meilisearch 与 Typesense 仍为 Static 和 Homebrew。
- Typesense 的 `TappedVersions` 与治理新增的 `DirectWithTap` 分开。前者并行发出 tap 与 formulae，缺 tap 以 missingTap 反馈，命令失败走既有独立错误处理。不会命中必选 tap 的错误弹窗，也未改变首次尝试的记录时机。已核对[原版](../evidence/macos/search-engines/typesense/original-brew.png)与[原生](../evidence/macos/search-engines/typesense/native-brew.png)的中文深色 800 × 600 版本页，两来源、主页与刷新、30.2 行和安装入口仍在对应位置。沿用原生字重、外框和常驻工具的既有差异。

### 服务与文件

- 对照原版 Elasticsearch、MeiliSearch、Typesense、ZincSearch 的 Index.vue 和各自 fork 模块、OpenSearch 插件的 aside、Index 和 startup。旧模块未传 silentExitName 或 windowsExecutable。Elasticsearch 的三个 sourceOnly 配置都未开 showLoadDefault，版本日志没有传 sharedLog。其余三个搜索模块和插件的日志仍从自己的绑定读取。核对[搜索引擎实测](../evidence/macos/search-engines/README.md)和[搜索模块增量后审](search-compat-post.md)中的外部目录、错误密钥、旧版本数据、保存重启与停止反例。
- Unix 的 service_files 指向原 files。server_file_root 仍优先私有主文件，原桌面配置仍只在桌面根取得，逐级所有者、权限、目录身份与修订复验保留。原版路径的读取没有新增创建动作。release_claim 的 Unix 实现移入子文件，仍只撤回本次未改动标记。旧服务没有接入 attach_with_pid_files，DesktopPidFiles 默认两组记录均空，ready 与回收不额外写删 PID 文件。Mac 的 HTTP 连接与监听仍通过同一 lsof 端点与 PID 确认，OpenSearch 的主服务与面板继续独立回收。

### RoadRunner 与退出判定

原版 RoadRunner/index.ts 81–112 经 ServiceStart.ts 530–577 启动 `serve -c … -w …`。后者监听启动错误和真实 exit，`shared/child-process.ts` 对命令也由 exit 或 close 结束。原版修复 `86ff55af` 与 `c1e56ebc` 要求保留本次退出信息。参见[退出判定补前审](governance-exit-pre.md)。

- macOS 继续由 zsh 前台执行，监听管道关闭时向私有组发 TERM 再 KILL。验证宿主死亡时忽略 TERM 的成员也能回收。RoadRunner 用户停止仍走已验证 PID 的 INT，等 10 秒后未退出保留原归属，另一显式停止才重发。项目和独立服务没有交换停止策略。
- **起点缺陷与修复。** `waitid` 可能回报暂停。起点只查非零 PID，先在私有前台组重现原进程暂停后失去组归属。当前仅 macOS 要求 PID 匹配且事件为 CLD_EXITED、CLD_KILLED 或 CLD_DUMPED，保留 WNOWAIT 和原超时。与原版的真实退出条件相符。暂停期间三次轮询均保留归属，恢复后读到退出码 23，另核 TERM 原信号、探测超时及取消后进程消失。未把暂停误报成停止成功。

## 命令和观察

后审时查看的原始日志位于实现者的临时目录 `/tmp/fly-gov-5bf84`，下列命令可独立复跑，历史场景见前述仓内链接。未将新任务的窗口或进程当成旧模块的真实运行。

- `nsh test tests/ui/<名称>.test.tsx --target macos` 对照 `shared-native-*.log`。ServiceTable 3、InstalledRows 3、InstalledAlias 8、SearchPaths 2、SearchStatic 2、SearchBrew 1、PackageCatalog 5、StaticVersions 2、ConfigActionsReview 2、LogReader 6、FileSearchRefresh 2、TerminalProviders 1、BrewUpgradeDialog 6、PackageCatalogUpgrade 11，共 14 套 54 项通过。旧四行搜索进度仍检查未知总量、25%、失败重试和已安装按钮。搜索页 Brew 行距大于等于 49 点且小于 50 点，Gradle 样本为 55 点。确认悬停、长按清空、Esc 取消、失焦保存以及同版不同路径。
- 首次无头运行 ServiceTable 编译时空间不足，InstalledRows 长按、SearchPaths 悬停、SearchBrew 半点偏移和两套升级弹窗几何断言失败。以上均按旧回执的 macOS 原生命令复跑通过。保留无头差异，未放宽预期值。
- `node tests/architecture/search-controls.cjs` 20 项通过。核对选择、停止期间的所有权、独立本地查询、保存重启和迟到状态。对 `tests/architecture/{runtime-archive,command-environment,scheduling}.mjs` 分别使用 `node --experimental-transform-types`。首次仅剥离类型无法解析参数属性，启用转换后归档夹具暴露新增 RemovalIdentity 导入缺失扩展名。仅补该导入的解析，未删断言。复跑分别输出 2、3、12 组通过，核正常与异常行按原备注删除、替换拒绝、离线重读、合并刷新和丢弃过期事件。
- `cargo test --offline --locked -p flyenv-application --test <名称> -- --test-threads=2` 首轮 search_engines 12、flyenv_versions 1、runtime_port_sources 1、command_env 3、command_identity 2、node_versions 1、runtime_cache 3、roadrunner_mcp 1，共 24 项通过。逐项检查旧目录、选中回执、独立下载、主文件初始化、配置失败不创建工作目录、命令切换、重开与跨进程缓存。统计顶层测试，子进程未重复计数。首轮忽略联网搜索、官方搜索归档、官方 Node 归档与真实 RoadRunner 程序四项。退出修复后再跑 roadrunner_mcp、runtime_cache 与 search_engines，分别通过 1、3、12 项，未累计为新场景。
- `cargo test --offline --locked -p flyenv-platform --test foreground_exit` 修复前的首例在组归属断言处失败，修复后三例通过。另独立复跑 `--lib foreground_group_retires_on_host_death_even_if_term_is_ignored` 通过。
- 退出修复后用 `cargo test --offline --locked -p flyenv-core -p flyenv-platform -p flyenv-shared --lib -- --test-threads=3` 重跑。分别通过 142、74、13 项，另有真实提权提示和外部 Go 归档两项忽略。核对私有链接替换、安装标记、普通 ZIP 拒绝链接、坏缓存重取、非参与发布器、精确 Port 和 tap 查询独立性、停止超时与迟到退出。未以 PID 兼容文件授权操作。
- `rr-live.log` 补跑 `FLYENV_RR_BIN=<已校验的 rr> cargo test --locked --offline -p flyenv-application --test roadrunner_mcp -- --include-ignored --test-threads=1 --nocapture`，两项均通过。官方 2025.1.15 darwin-arm64 包 SHA-256 与[历史清单](../evidence/macos/language-runtime/archives.sha256)一致，归档内唯一 rr 和测试输入的 60,087,698 字节内容相同。隔离 HOME 下拒绝启动不建 .rr.yaml 或 PID，批准后本地 8080 回读默认页和两个 PID，拒绝停止保留原实例，重启 PID 变化，最终停止后两处 PID 消失且端口不可连接。

### ZIP 拆分后的增量复核

`governance_platform_pre` 将 [ZIP 函数和反例](../../../crates/shared/src/archive/zip_entries.rs)在内存中还原至 [archive.rs](../../../crates/shared/src/archive.rs) 的原位置，去掉子模块声明、导入和新增可见性后，文件 SHA-256 与首次后审保存的 `3ee5930a14fba3be85523d15e1030cc170e0267488acfb89df6146e49d65614a` 相同。仅代回该摘要即可重现三项上次签章。Go 的 gofmt、JDK 厂商及许可文件、Maven 的重复目录头仍按各自 tar.gz 规则核验。本次仅重签 `golang.official-static-archives`、`java.vendor-static-archives` 和 `maven.static-release-archives`，另 238 项签章未变。

旧服务沿用 `attach`，不会登记桌面 PID 文件。仅主动登记的服务处理经核验的空白桌面标记，空白私有文件、硬链接、活进程和替换文件仍受保护。Windows 的 PE 类型、TCP 归属和目录写权限检查以及 macOS 仅测试用途的 MCP 文件均未接入这 21 个目标的 macOS 正式路径。`shared-prod.log` 中 core、platform、shared 分别通过 143、74、13 项，仍忽略提权和外部 Go 两项。普通 ZIP 拒绝链接，指定别名另计副本预算，错名、越界目标和超额均失败。`win-zips-prod.log` 两项通过，覆盖架构及 DLL 反例和五份官方 Windows 包。Temporal 的 development.yaml 是内容等同 development-sqlite.yaml 的普通文件。此次只检查发行文件，未执行 Windows 程序。

## 结论与复验边界

本轮 130 项允许更新摘要。21 个目标分别按 `--target` 使用的 `migration_acceptance.audit` 与 `migration_parity.evaluate` 检查，RoadRunner 另直接运行 `python3 -B scripts/check-migration.py --target module.roadrunner`。复核原登记的 111 个无关行为项保持有效，未扩充审批范围。原桌面服务暂停误判已按真实退出语义修复。现有注册与默认值没有引入治理专用的网络、安装、命令、权限、文件、弹窗和失败条件。

未据此重验 Linux、Windows、Intel 或签名发行版。旧模块的所有实窗、联网来源及全部真实包没有逐个重跑。外部发行、提权提示、系统路径和实际数据的结论仍限原证据，未操作用户已有服务或配置。全库原有失效记录须另行处理。
