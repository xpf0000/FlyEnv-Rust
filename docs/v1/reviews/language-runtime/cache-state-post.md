# 语言运行时独立后审 · Static 归档进度和终态

review_shared 核准下列各项的前审处置并独立核对交付候选。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加同轮 dirty.json 和 base 快照。已核起点摘要和 w13.diff 对应生产代码、用例、运行记录与截图。在冻结副本复算各条指纹。仅覆盖 macOS，本次审查未另启应用或执行套件。涉及受控输入、命令替身、演练路径的具体边界如下。

对照 cache-state-pre.md 与原版 Base/index.ts:765–859、ModuleStaticItem.ts 和 VersionManager/static/setup.ts。核实 12 个 macOS 消费者选择同一缓存解包阶段，Bun 与 Deno 共用泛型，Java 内的 Maven 独立注册。Rust 默认 Publisher 关闭该语义，Node 默认来源及其他分类保持原路径。未把版本目录命中、初始化资源或额外包管理器请求计作本体缓存。本体请求次数由受控流和直接代码证实，未对全部源逐一抓包。

### language.static-cached-archive-progress

managed_zip.rs:626–646 仅在成功取得受管缓存副本后调用 extract_cached。核 task.rs 和 managed_zip/tests.rs 的初始零字节、无总量、解包前 100% 与默认关闭分支，test13/libs.log 对应三例通过。对照 .NET 10.0.405 的 cached、reattached、installed 实窗，前两帧同一行显示 Installing 100% 和取消，最后才有安装标记。test12/modules-js-2、modules-gradle-2、modules-real-2 复核 Bun、Deno、Gradle、.NET 以及两种 Zig 再装零网络字节。未把 250ms 轮询当作每个瞬时事件必然绘制的保证。

PARITY module.dotnet language.static-cached-archive-progress review_shared APPROVED 2700d31c6bacbb9876eca708bc175cef9bd5317c14dd77c4f36a477c807fd37f

### language.static-invalid-archive-retry

受控 TCP 在 GET /archive 抵达时核旧包已移除、目标尚未创建、Downloading 尚无总量，再核 1/4 与 4/4。新包仍坏时观察 Error、无第二次连接、无遗留发布和临时树。对照 test12/modules-cache-stream2.log、test13/libs.log、progress.log 及依次为 0、0、44.5、179 pt 的四帧，后者是共享进度控件探针。现行门禁要求未知总量首帧不能满条，故原版下一次有总量回调前残留的 100% 不沿用。另见 Zig 真包取消及开发版回用。私有根、文件替换与取消仍由 validate 和身份复核约束。

PARITY module.zig language.static-invalid-archive-retry review_shared APPROVED 527065e24704d89d42afc5119a1724b3c31cc5a0aa817e0a4b9b8d82660be7e3

### language.static-archive-terminal-reentry

StaticController.update、refreshAfterChange 与四处正式注册处对照 runtime-archive.mjs。清空旧订阅后，当前任务成功和失败在普通场景先发目录读取再发已装扫描，已有在途目录读会等待再刷新。旧回调、初始历史错误和取消没有启动额外刷新。test13/js-runtime-archive 与 cache-window2 的 failure、retry、cancel 图核离页重返、失败后显式重试与保留本地包，画面上的旧失败提示不算取消产生新错误。保留 Native 发布锁、收据及取消能力，终态以提交为准。原版没有此取消按钮，不把该差异推广到其他来源。

PARITY module.dotnet language.static-archive-terminal-reentry review_shared APPROVED cccfed8977939155b9fb158c99ce4320341d58944828d57fa75e1e2452e46a04

## 2026-12-30 增量后审

独立 reviewer `review_shared`，本页 3 项 APPROVED。逐条对照原版缓存及终态处理、已审反例和接手快照。三项清单中有变化的入口为 `LanguageProjects/Module.tsx`、`VersionManager/Combined.tsx` 和 Gradle 注册，涉及备注兼容和版本偏好读取。未更换缓存归属、下载来源、解包、重试、取消或终态任务的实现。Maven 的偏好重读位于安装扫描阶段，未把安装列表读失败变成重新下载。

复核 `cached_archives_report_completion_and_return_to_download_only_on_failure`、`failed_cache_retries_one_stream_and_publishes_only_a_verified_tree` 及 `cached_install_counts_fetches_and_clears_progress_before_retry` 的通过记录。另核[首轮普通来源页](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)。.NET 缓存进度及重入、Zig 真包取消、分段 TCP 与坏包终态的逐帧或连接数断言仍以上次专项为据。本轮没有向各远程源重新下载或重放每个进度帧。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `review_shared`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`language.static-cached-archive-progress`、`language.static-invalid-archive-retry`、`language.static-archive-terminal-reentry` 的登记实现涉及共享改动。核对原版 Base.installSoft、managed_zip 的三项缓存回归和 .NET 切页、失败及重返截图。语言模块继续按 BIN、版本和后缀定位私有归档，解包进度到 100% 仍需等待发布，坏包验证失败只重取一次。未启用逐版本任务或行内进度，Node 保留自己的来源。核过慢源、无效元数据及并发补查反例，原发布者仍在 catalog 锁内读取和提交，未新增语言扫描请求。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。保留原审查登记键和历史结论。

核对 .NET 和 Zig 对缓存归档的读取、进度、终态重入及无效归档重试。重读配置或日志不经过下载任务，不改变缓存可用性或重试判断。

仅因共享文件探针回执变化而复核的记录为 `language.static-archive-terminal-reentry`、`language.static-cached-archive-progress`、`language.static-invalid-archive-retry`。原实现和双向观察均未变。

已对照本页涉及的 2 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `review_shared`。适用项为`language.static-archive-terminal-reentry`、`language.static-cached-archive-progress`、`language.static-invalid-archive-retry`。核对缓存解包前的 100%、坏缓存仅一次本体重取、终态刷新以及切页重新挂接。保留非参与发布器的默认值和已验证后才发布的限制。详见[公共改动增量后审](../governance-shared-post.md)。
