# 语言运行时独立后审 · 项目文件和系统面板（一）

review_shared 核准下列各项的前审处置并独立核对交付候选。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加同轮 dirty.json 和 base 快照。已核起点摘要和 w13.diff 对应生产代码、用例、运行记录与截图。在冻结副本复算各条指纹。仅覆盖 macOS，本次审查未另启应用或执行套件。涉及受控输入、命令替身、演练路径的具体边界如下。

依 shared-files-original.md 与 shared-files-scope.md，逐个检查正式模块。核对 test10 内按模块保存的 AppKit 日志、抽屉截图、实际磁盘断言和代码。两份非服务项目由 verify-node-project-files.py 重放，verify-runtime-file-panels.py 使用私有路径。Finder 选中 project.ini 及关闭私有窗口只在 Node 实测。环境生效按 test13/groups 和 tray 的独立受控进程回报判定，不能从抽屉导出推断服务自动重启或重读任意配置。

另复核 test13 中 Bun、Deno、.NET、Erlang、Go、Java 的 height 重跑。配置 1200×800 宽 900，日志 860×640 宽 645，标签从第 16 点起，高 30 点。对照固定 Vue 抽屉，两者编辑区均从第 62 点开始，底边分别为第 740、576 点。全部重跑都核双项目、外改冲突及轮转，原生面板取消、覆盖和重开取对应的 test10 独立记录。原版使用抽屉夹具，侧栏背景不在此处比较。

### bun.project-file-bindings

Bun 的服务和版本页未取代项目文件入口。初次面板记录不作为通过，取 again-bun。 核 docs-bun 与 again-bun 的成功记录。保留当前登记、目标文件及修订的验证，外部项未授权时没有可写控件。

files.write bun.mac.files.write Bun 另存 apache-custom.ini 与 apache-custom.ps1，原目录及 Runtime-Export 分别回读 updated=1 和 updated=2，导入源保持不变。
files.collision bun.mac.files.collision 覆盖提示先取消保留旧值，再确认替换。项目外改后保存冲突，保留未提交文本，确认切换后读回 external update。
panels.native bun.mac.panels.native again-bun 有四次取消打开、六次取消保存（含覆盖回退），两次导入后复核初始目录，两个目标目录各重开两次。
drawer.overlay bun.mac.drawer.overlay docs-bun 从第一登记切到第二登记，关闭再开环境及日志。配置与日志无标题工具栏，环境保留路径导航，未见误改另一登记。
config.persist bun.mac.config.persist 导入即保存未改原件，编辑后显式保存落当前文件。项目 0 仅 second.ini 写入 active=1，项目 1 的同名文件和登记清单不变。
config.effective bun.mac.config.effective 环境抽屉读到 project 0 .flyenv。另核 bun 的隐窗托盘调用及启动组监听，工作目录和显式环境标记均归本项目。
logs.rotate bun.mac.logs.rotate 缺少输出禁清空，标准错误和 Audit 分开。取消清空保持原值，确认后为零字节。追加、重命名和多字节新文件刷新后只见新尾行，另一登记及旧代文件保留。

PARITY module.bun bun.project-file-bindings review_shared APPROVED 2c55968e00d354d7bbf00716c25f35d93e061450d827d24a83f9bac1dade6aae

### deno.project-file-bindings

Deno 的注册把项目类型带入共用工作区，与相同目录结构下的 Bun 客户端分开。 核 docs-deno 与 files-deno 的成功记录。保留当前登记、目标文件及修订的验证，外部项未授权时没有可写控件。

files.write deno.mac.files.write Deno 另存 apache-custom.ini 与 apache-custom.ps1，原目录及 Runtime-Export 分别回读 updated=1 和 updated=2，导入源保持不变。
files.collision deno.mac.files.collision 覆盖提示先取消保留旧值，再确认替换。项目外改后保存冲突，保留未提交文本，确认切换后读回 external update。
panels.native deno.mac.panels.native files-deno 有四次取消打开、六次取消保存（含覆盖回退），两次导入后复核初始目录，两个目标目录各重开两次。
drawer.overlay deno.mac.drawer.overlay docs-deno 从第一登记切到第二登记，关闭再开环境及日志。配置与日志无标题工具栏，环境保留路径导航，未见误改另一登记。
config.persist deno.mac.config.persist 导入即保存未改原件，编辑后显式保存落当前文件。项目 0 仅 second.ini 写入 active=1，项目 1 的同名文件和登记清单不变。
config.effective deno.mac.config.effective 环境抽屉读到 project 0 .flyenv。另核 deno 的隐窗托盘调用及启动组监听，工作目录和显式环境标记均归本项目。
logs.rotate deno.mac.logs.rotate 缺少输出禁清空，标准错误和 Audit 分开。取消清空保持原值，确认后为零字节。追加、重命名和多字节新文件刷新后只见新尾行，另一登记及旧代文件保留。

PARITY module.deno deno.project-file-bindings review_shared APPROVED acfd94826eafe1a384ab7e6b7f73b21c460ef244013d9c3d590fccaeff272bbe

### dotnet.project-file-bindings

.NET 的 VSCode 操作和版本来源与本抽屉分开，配置由 dotnet 的登记键读取。 核 docs-dotnet 与 files-dotnet 的成功记录。保留当前登记、目标文件及修订的验证，外部项未授权时没有可写控件。

files.write dotnet.mac.files.write .NET 另存 apache-custom.ini 与 apache-custom.ps1，原目录及 Runtime-Export 分别回读 updated=1 和 updated=2，导入源保持不变。
files.collision dotnet.mac.files.collision 覆盖提示先取消保留旧值，再确认替换。项目外改后保存冲突，保留未提交文本，确认切换后读回 external update。
panels.native dotnet.mac.panels.native files-dotnet 有四次取消打开、六次取消保存（含覆盖回退），两次导入后复核初始目录，两个目标目录各重开两次。
drawer.overlay dotnet.mac.drawer.overlay docs-dotnet 从第一登记切到第二登记，关闭再开环境及日志。配置与日志无标题工具栏，环境保留路径导航，未见误改另一登记。
config.persist dotnet.mac.config.persist 导入即保存未改原件，编辑后显式保存落当前文件。项目 0 仅 second.ini 写入 active=1，项目 1 的同名文件和登记清单不变。
config.effective dotnet.mac.config.effective 环境抽屉读到 project 0 .flyenv。另核 dotnet 的隐窗托盘调用及启动组监听，工作目录和显式环境标记均归本项目。
logs.rotate dotnet.mac.logs.rotate 缺少输出禁清空，标准错误和 Audit 分开。取消清空保持原值，确认后为零字节。追加、重命名和多字节新文件刷新后只见新尾行，另一登记及旧代文件保留。

PARITY module.dotnet dotnet.project-file-bindings review_shared APPROVED 0d7f01bca6b096a7380016b064190e57cc7c463a21065a004a91ea884a522b33

### erlang.project-file-bindings

Erlang 由 metadata 提供项目能力。先从项目行取得配置，不从软件包操作取文件名。 核 docs-erlang 与 files-erlang 的成功记录。保留当前登记、目标文件及修订的验证，外部项未授权时没有可写控件。

files.write erlang.mac.files.write Erlang 另存 apache-custom.ini 与 apache-custom.ps1，原目录及 Runtime-Export 分别回读 updated=1 和 updated=2，导入源保持不变。
files.collision erlang.mac.files.collision 覆盖提示先取消保留旧值，再确认替换。项目外改后保存冲突，保留未提交文本，确认切换后读回 external update。
panels.native erlang.mac.panels.native files-erlang 有四次取消打开、六次取消保存（含覆盖回退），两次导入后复核初始目录，两个目标目录各重开两次。
drawer.overlay erlang.mac.drawer.overlay docs-erlang 从第一登记切到第二登记，关闭再开环境及日志。配置与日志无标题工具栏，环境保留路径导航，未见误改另一登记。
config.persist erlang.mac.config.persist 导入即保存未改原件，编辑后显式保存落当前文件。项目 0 仅 second.ini 写入 active=1，项目 1 的同名文件和登记清单不变。
config.effective erlang.mac.config.effective 环境抽屉读到 project 0 .flyenv。另核 erlang 的隐窗托盘调用及启动组监听，工作目录和显式环境标记均归本项目。
logs.rotate erlang.mac.logs.rotate 缺少输出禁清空，标准错误和 Audit 分开。取消清空保持原值，确认后为零字节。追加、重命名和多字节新文件刷新后只见新尾行，另一登记及旧代文件保留。

PARITY module.erlang erlang.project-file-bindings review_shared APPROVED 389803bad7195d7de82e376ccaedc743344d8c08c9d1fd039cb2f018932d9ad1

### golang.project-file-bindings

Go 模板、GVM 和 GoLand 均未接管共用文件抽屉。golang 的登记直接传入工作区。 核 docs-golang 与 files-golang 的成功记录。保留当前登记、目标文件及修订的验证，外部项未授权时没有可写控件。

files.write golang.mac.files.write Go 另存 apache-custom.ini 与 apache-custom.ps1，原目录及 Runtime-Export 分别回读 updated=1 和 updated=2，导入源保持不变。
files.collision golang.mac.files.collision 覆盖提示先取消保留旧值，再确认替换。项目外改后保存冲突，保留未提交文本，确认切换后读回 external update。
panels.native golang.mac.panels.native files-golang 有四次取消打开、六次取消保存（含覆盖回退），两次导入后复核初始目录，两个目标目录各重开两次。
drawer.overlay golang.mac.drawer.overlay docs-golang 从第一登记切到第二登记，关闭再开环境及日志。配置与日志无标题工具栏，环境保留路径导航，未见误改另一登记。
config.persist golang.mac.config.persist 导入即保存未改原件，编辑后显式保存落当前文件。项目 0 仅 second.ini 写入 active=1，项目 1 的同名文件和登记清单不变。
config.effective golang.mac.config.effective 环境抽屉读到 project 0 .flyenv。另核 golang 的隐窗托盘调用及启动组监听，工作目录和显式环境标记均归本项目。
logs.rotate golang.mac.logs.rotate 缺少输出禁清空，标准错误和 Audit 分开。取消清空保持原值，确认后为零字节。追加、重命名和多字节新文件刷新后只见新尾行，另一登记及旧代文件保留。

PARITY module.golang golang.project-file-bindings review_shared APPROVED af91188df922e40fa3f14faeabaa4e3498cd1cb61b5304db90b8955e73adc3a9

### java.project-file-bindings

Java 的项目行与额外 Maven 页分开。首轮抽屉失败不计，取 docs-java-2 的重测。 核 docs-java-2 与 files-java 的成功记录。保留当前登记、目标文件及修订的验证，外部项未授权时没有可写控件。

files.write java.mac.files.write Java 另存 apache-custom.ini 与 apache-custom.ps1，原目录及 Runtime-Export 分别回读 updated=1 和 updated=2，导入源保持不变。
files.collision java.mac.files.collision 覆盖提示先取消保留旧值，再确认替换。项目外改后保存冲突，保留未提交文本，确认切换后读回 external update。
panels.native java.mac.panels.native files-java 有四次取消打开、六次取消保存（含覆盖回退），两次导入后复核初始目录，两个目标目录各重开两次。
drawer.overlay java.mac.drawer.overlay docs-java-2 从第一登记切到第二登记，关闭再开环境及日志。配置与日志无标题工具栏，环境保留路径导航，未见误改另一登记。
config.persist java.mac.config.persist 导入即保存未改原件，编辑后显式保存落当前文件。项目 0 仅 second.ini 写入 active=1，项目 1 的同名文件和登记清单不变。
config.effective java.mac.config.effective 环境抽屉读到 project 0 .flyenv。另核 java 的隐窗托盘调用及启动组监听，工作目录和显式环境标记均归本项目。
logs.rotate java.mac.logs.rotate 缺少输出禁清空，标准错误和 Audit 分开。取消清空保持原值，确认后为零字节。追加、重命名和多字节新文件刷新后只见新尾行，另一登记及旧代文件保留。

PARITY module.java java.project-file-bindings review_shared APPROVED 054a823ec9648b25547ae5efb71fe97daa09af49cba9ff48070f6e053a14b427

## 2026-12-30 增量后审

独立 reviewer `review_shared`，本页 6 项 APPROVED。按原版六个 `Index.vue` 和既有文件前审逐项追踪 Bun、Deno、.NET、Erlang、Go 和 Java 的项目入口。对照本轮接手快照，Java 的入口新增旧版本备注写法转换，未改变项目文件目标。其他五项所列实现文件与起点一致。逐项核过双向观察和六组共 42 条验收检查。

复核导入副本的 `configPath` 和 `logPath`。旧记录中自带的选择标志不能获得文件访问权。项目操作测试确认外部路径须对应有效登记和选择凭据，环境路径替换与过期修订会失败。另核 Bun 受控占锁、恢复和重开后保留项目编辑，以及 Go、Java 双项目的独立环境和日志。六组普通项目页按[首轮对照](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)回看。实窗选择、覆盖、取消和抽屉尺寸仍分别以本页原验收为据，未把六组普通页面当作再次操作 AppKit。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `review_shared`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`bun.project-file-bindings`、`deno.project-file-bindings`、`dotnet.project-file-bindings`、`erlang.project-file-bindings`、`golang.project-file-bindings`、`java.project-file-bindings` 的登记实现涉及共享改动。逐一核对六个模块的项目文件登记、当前项目键和两个方向的保护对象。配置未传入搜索页的写入前回调，日志仍按 project 模式执行原清空回调。结合 ConfigActionsReview、LogReader 和公共抽屉截图，保留各自两项目的 Second 写入、.flyenv 绑定、Audit 清空及取消、其他项目和外部文件未动的回读。

调用方未提供 DocumentColors。对照旧版 360 组配置和 300 组日志的初始化结果，保留原语言选择、行号和可见区着色。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。保留原审查登记键和历史结论。

本页六个绑定经同一 ProjectFileDrawer。保留按项目与文件键选择、草稿确认、磁盘修订冲突和原生文件面板。按用户图 1–4 替换旧的隐藏条件，右侧各一个查找和刷新。复核 Node、RoadRunner 两套代表实窗的切换、外改、第二项目不变及日志换代。此处逐语言磁盘、导入与导出证据沿用原记录，未将旧截图当作新按钮位置的依据。

直接引用文件组件的记录为 `bun.project-file-bindings`、`deno.project-file-bindings`、`dotnet.project-file-bindings`、`erlang.project-file-bindings`、`golang.project-file-bindings`、`java.project-file-bindings`。

已对照本页涉及的 6 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `review_shared`。适用项为`bun.project-file-bindings`、`deno.project-file-bindings`、`dotnet.project-file-bindings`、`erlang.project-file-bindings`、`golang.project-file-bindings`、`java.project-file-bindings`。六项仅共用原生扩展文件。变化在别名定位的平台条件，工程配置切换、环境导入和日志清空仍绑定发起项目。详见[公共改动增量后审](../governance-shared-post.md)。

## 2026-12-31 共享编辑器增量后审

本轮由 `governance_platform_pre` 独立复核 macOS arm64，沿用原登记键 `review_shared`。直接引用编辑器的记录为 `bun.project-file-bindings`、`deno.project-file-bindings`、`dotnet.project-file-bindings`、`erlang.project-file-bindings`、`golang.project-file-bindings`、`java.project-file-bindings`。六类项目按文件键挂载同一编辑器。首项、环境文件、当前日志及外部变更检查未改。详见[共享编辑器增量后审](../governance-shared-editor-post.md)。
