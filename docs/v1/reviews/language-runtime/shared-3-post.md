# 语言运行时独立后审 · 偏好、行菜单和旧数据

review_shared 核准下列各项的前审处置并独立核对交付候选。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加同轮 dirty.json 和 base 快照。已核起点摘要和 w13.diff 对应生产代码、用例、运行记录与截图。在冻结副本复算各条指纹。仅覆盖 macOS，本次审查未另启应用或执行套件。涉及受控输入、命令替身、演练路径的具体边界如下。

复核 shared-3-pre.md 和 shared-supplement.md，保留已验证安装与诊断行的权限边界。16 个正式入口的三种窗口运行完成，以 verify-language-runtime.py 的实际操作和逐模块截图为据。跨端口或内部失败由调度器、应用测试和命令环境夹具分开验证，未执行用户配置写入。补核前审核心行为之外的两份起点已有改动。MessageLayer.tsx 的起始 SHA-256 为 cc8ef49535261246f743ab71db40a4295263313f368acb5cb64e382385ad84f6，Notification.ts 为 066f4051afc6c0c73710c5002b21ace344faf85bdecbaf11ae21cb046a3ceed4。现有改动只给活动通知保留可选的 Escape 回调，历史副本没有回调。诊断行不需要该回调。

### language.runtime-directories

Directories.tsx 的变更标记、保存冲突重读、关闭刷新与原版 CustomPath 的约束一致。前审记录的 600 是声明参数，原版样式覆盖后在 1200 窗口居中有效宽 500，核 test9/custom 和 Node、Gradle 实窗。AppKit 两次取消不变，新增、替换、移除分步比对 dirs 与关窗后扫描。失败与重试另由 Node 偏好读失败和原版受控失败覆盖。

PARITY module.node language.runtime-directories review_shared APPROVED c2d603057f6a999e11a0067a1e4839a986edb7d3191a0f53e0d37d4b7a3bdaf2

### language.runtime-notes

Note.tsx 提供铅笔、双击、Enter、失焦和 Esc 分支，VersionPreferencesStore 以模块、版本、二进制、安装根作为身份并截取 200 字。Node 旧路径键改成完整键后重开仍显示。16 路输入后 Esc 未落盘。核准按既有保护保留临时缺失备注的差异，常规扫描没有清除权限。

补核 verify-runtime-bindings.py 与 shared/bindings.md。test14/recheck 的 16 个语言入口和 Java 下 Maven 按 --module 逐项运行，各有两个独立的 App.tsx 会话和八次交互步骤通过记录。无参命令用于整组复现。每项的两次启动共用同一临时 HOME，选择受控的 2.10.0 可执行文件。Enter 保存时核去除两端空白后的文本及四项键，重开同时核界面和整份偏好。明确清空后只有 notes 变成空对象。该组不承担真实发行版本验证。

PARITY module.node language.runtime-notes review_shared APPROVED 802394e189d477f8d4f63c5bdb6de7f662a5b6b3a357120aefec7a54a5bcf42d

### language.runtime-menu

CommandMenu 的悬停与点击分支读取已有命令环境并显示左侧 PATH、别名两项。核 Ruby service-menu、Node 窄窗及三组入口的 command-open 缺席断言。test13/js-command-environment 的受控时钟覆盖并发共享、成功后 60 秒、失败及 20 秒超时释放和旧值不得覆盖写入。

PARITY module.node language.runtime-menu review_shared APPROVED 7dfffe56fa7cfcff458325a6b5b03f52cd46ef9f01c1e584a7919b0ad785c977

### language.runtime-path

对照 Ruby 隔离实窗的继承、部分失败、受管路径和移除，保留原 profile 内容并检查链接身份。test13/api.log 的默认根同意、失效程序和共享目录保护，libs.log 的 tool_homes_and_path_order 核其他消费者。Python 独立 venv 用例补充启动器回收。没有把 Windows 或第三方安装操作当作 macOS 授权。

重读 17 份逐模块成功日志及命令断言。普通槽位核解析后的安装根，Python 初轮错误要求根链接，不计通过。依据 slots.rs 的 Shims 分支，复测核 python 和 python3 均指向同一受控解释器。重开后在隔离 Bash、Zsh 中分别加载对应配置，先核 command -v 命中该槽位再执行 --version。移除后槽位不存在且无悬空链接，两份配置均无该路径。

PARITY module.node language.runtime-path review_shared APPROVED 3f42a3a9839fb0b4cab59878b114e250bf76402e26cee41e965e6a6f9c29d57d

### language.runtime-alias

test11/alias-new 的 Ruby 新增、非法名称、列表、编辑和删除图与 verify-command-env.py 的两种 shell、空参数、空格与星号结果一致。test13/libs.log 核全局冲突、失效身份、替代文件和账本失败恢复。该专项在隔离目录中使用真实 shell。

补核 17 个入口点击新增并核账本绑定的二进制，重开后读回别名和启动器。两种 shell 均先检查命令解析命中本模块别名启动器，再核执行结果与直接调用受控文件相同。确认删除后账本为空且启动器不存在。逐项补测覆盖新增、重开、调用和删除，非法输入及改名等反例仍取 Ruby 专项。

无参整组复测另核 test15/all-bindings.log 与 all-bindings-pinned.log。首轮 Deno 重开后执行打开菜单和删除别名的组合步骤时超时，屏幕仍有备注和别名，未显示菜单。首轮退出码 1，不计通过。测试改用 CommandMenu 已有的点击固定菜单，等别名列表出现后再单独新增或删除。悬停显示仍由 verify-language-runtime.py 的实窗检查覆盖。最终按库存顺序和 Maven 核完 17 个入口，每项两次启动，每次五组步骤，34 个会话、170 组步骤均通过，test15/status 记录 bindings-pinned=0。保留了重开后的四项备注键、Bash 和 Zsh 的路径及版本、移除后的账本、启动器、槽位和偏好检查。

PARITY module.node language.runtime-alias review_shared APPROVED fee68b2130e36a6ab4908b0cd8c5460d03b1cd3c55a83d31a37484acf28dc4c1

### language.runtime-note-refresh

对照原版 Module.ts 的 pruneNotes、Homebrew 保护参数与 Native 的 VersionPreferencesStore、ModuleInstalledItem。test13/js-scheduling 中跟随的保护请求合并且未推进选中或备注写入。普通刷新仅切换视图候选，未证实删除的旧身份保留。该处按数据保护处置，不沿用原版缺行即删。

PARITY module.node language.runtime-note-refresh review_shared APPROVED 8d3f241d8f10f802e9d541c34716e8a813017ae372e29649f2eb671761570a88

### language.runtime-note-removal

ManagedArchiveSource.confirmUninstall 保存确认看到的身份，卸载前复核回执、版本、bin 和目录，成功后按该快照清理。test13/js-runtime-archive 独立覆盖正常与坏行、确认时目录替换和提交后目录离线。本项以控制器和共享受管树核验为主，实际 .NET 窗口另验取消与确认。未将有原版目录回执但未验程序的项提升为有效安装。

PARITY module.bun language.runtime-note-removal review_shared APPROVED d78e1c9a40ddcc3e50476e3a64168e542a0a09d58ca3d89d4e85cf261247dc3d

### node.runtime-note-removal

Nodejs/Versions/State.ts 在明确确认并取得删除结果后从受管 /bin/node 还原安装根。test10/versions-note.log 配合 verify-node-versions.py，取消时四个身份仍在，删除 22.14.0 后及再次打开只丢失对应键。24.14.0、同路径旧版本和同版本另一根均保留，不用语言通用删除回执代替此专用入口。

PARITY module.node node.runtime-note-removal review_shared APPROVED a131d6c855015bcfef206c07d10906d6258105434c4ef12430076a6050661a3e

### language.runtime-issue-rows

Issue 的 display 标 unverified，允许本次诊断备注，禁 PATH 和别名，过期列表另有只读展示。核 Node、Maven 全失效和 .NET 回退，原先失败时隐藏当次备注的问题已修复。消息边界以真实窗口失效候选复测，非命令授权。

core.failure node.mac.core.failure verify-language-runtime.py 先移动私有程序再点环境入口。失败时未创建受管槽位，恢复并刷新后同一项能生效。
messages.error node.mac.messages.error Node 1200 英文、1480 中文实际失败图及布局断言均仅有一条 notice-error，无旧 message-error，顶部 16pt 并居中。
messages.lifetime node.mac.messages.lifetime 对照实际步骤，英文手动关闭、中文等待定时清除，再等 450ms 为零，恢复后没有重复失败。

PARITY module.node language.runtime-issue-rows review_shared APPROVED e8229992220f09c57b03c6c4f9cd90237de861330cbf3ff956ece639f2b804aa

### java.maven-note-identity

Java 下 Maven 使用本地专用空态与中性问题路径。maven-local-empty、maven-all-invalid 与已装图可辨识，后者检查 3.9.13 和 4.0.0-rc-5。坏行的操作受限且备注以 maven 空版本键保存，切换来源和变更目录仍保留 Java 的独立偏好。没有把问题行当成允许切换版本的按钮。

PARITY module.java java.maven-note-identity review_shared APPROVED b53bfc3b3398c8e7d97ec87578e723718f9a94bf5cfe0457258828c4b87b2a97

### node.project-legacy-defaults

stored_runtime 对 typeFlag 匹配的旧记录按索引和内容摘要补身份，读取投影与严格保存分开。partial_runtime_records 和 stored_ports_tests 逐项核同目录两条、重读、重排、无副作用、未知字段、缺项默认与显式损坏值。没有提供来源的损坏口或重复身份不能由默认值取得启动权。

PARITY module.node node.project-legacy-defaults review_shared APPROVED ec3e0e3ee2e3f275e75a34f36b9f306856f070c949215cb1e01a2b5726f87282

### language.runtime-note-compatibility

runtime-preferences.mjs 验完整键优先、明确编辑才消费已验证 bin 兜底、诊断行不消费旧键、同路径升级互不覆盖和未启用消费者行为不变。version_migration 的 runtime_notes_import_uses_verified_release 用已核身份重复导入，保留精确与旧备注。归一化依赖扫描返回的已解析绝对路径，未对任意字符串路径放宽权限。

PARITY module.node language.runtime-note-compatibility review_shared APPROVED 52b60478787cc568437b2305678b5c79f0de66736c0b3d2f1f331a7aa21bacc6

## 2026-12-30 增量后审

独立 reviewer `review_shared`，本页 12 项 APPROVED。已对照[增量前审](app-dir-pre.md)、固定 FlyEnv c39c72df、Rust a8715b64 加接手工作树和本轮标记阶段差异。核对每项的正反观察，另核两项新增来源、实现与证据。前次结论保留，以下说明新增覆盖。

- `language.runtime-path`、菜单及别名。对照 `Tool/path.ts`、`ServiceManager/EXT`、`base.vue` 和 Maven 本地页。环境目录及 Python 两个命令的真实路径只供语言表显示。版本与路径在基础表按 FlyEnv 标记高亮，Maven 的文字仍取 PATH。对照[三张 Bun 图与窗口断言](../../evidence/macos/language-runtime/app-dir/checks.md)，同时命中旧链接和 PATH 的 1.3.14 从橙色恢复蓝色，仅在 PATH 的 1.1.45 为橙色，选中的 1.2.23 不获蓝勾。
- 逐个核了[17 个入口](../../evidence/macos/language-runtime/app-dir/bindings.tsv)按模块分组的 34 个会话、170 批操作。点选原生绑定前旧标记已可见，私有槽未创建，两个 shell 的文件仍是测试原文。改绑后旧标记让位，重开验证原生槽、备注、别名，并在 Bash 和 Zsh 中先核解析路径再执行。移除后查旧标记、原链接文件号与目标、别名账本和备注。Python 旧链接仅有 python3，原生绑定另查 python 与 python3。单纯识别旧链接不授予写入、修复或卸载权，旧版的移除实现没有用于未确认的对象。
- `language.runtime-issue-rows`。对照 `Node/index.ts` 和 `Version.ts`，旧缓存规则已隔离。非零退出即使打印合法版本也没有成功凭据。失败行显示命令、缺库信息和 134，环境与别名操作受限。修复的是临时测试程序，刷新后看到 22.23.3，图中另一条 Homebrew 安装仍报错。受控测试拒绝将坏行保存为项目绑定，独立启动校验也能拒绝仅在探测目录成功的包装程序。
- 备注、兼容、刷新和移除。按原版四项身份核对，保留未使用的旧备注和失联项。旧式路径键仍可回读，新导入且已存在的完整键优先。Java 8 旧短号只在同位置的已核验行回读，编辑后按完整号区分。核了 `DesktopNotes`、已装行、菜单和别名用例，复核真实 Node 与 Maven 的失效行及目录切换。旧项目缺 ID 和端口的补值、显式无效值及导入期间的空文件保护分别验证。卸载回执和用户取消仍依原专项，未把解除 PATH 计作卸载。

实窗均按已有测试日志核对。本次未另启应用、改动用户目录或修复 Homebrew，未做全平台验证。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `review_shared`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`java.maven-note-identity`、`language.runtime-alias`、`language.runtime-directories`、`language.runtime-issue-rows`、`language.runtime-menu`、`language.runtime-note-compatibility`、`language.runtime-note-refresh`、`language.runtime-note-removal`、`language.runtime-notes`、`language.runtime-path` 的登记实现涉及共享改动。按原版 9f8dd196 的备注身份和当前 RuntimeService、Maven Local 核对目录、别名、旧备注读取、保护刷新及确认删除。InstalledRows、InstalledAlias 与旧版本备注导入回归通过。语言模块仍用原根目录排序、可信路径和可执行位校验。核过动态 Homebrew 别名增删，修正后的三次查找数量为 2、0、2。

路径抽取时曾遗漏唯一 PoC 的原控件标识。修正后用实际 TSX 和替身控件对照 1,308 组，标识、操作、600 ms 错误提示、样式与窗口宽度读取一致。另验 1,296 组显式卡片样式，普通入口保留 text-destructive，有诊断版本或中性路径要求时仍用正文色。语言表没有新增路径测量。Finder 临时夹具仍只允许见证目录，PHP 反例拒绝失效路径。

`node.project-legacy-defaults`、`node.runtime-note-removal` 仅因公共探针回执变化而重算摘要。Node 旧登记缺项仍按原规则回填。版本移除仍在确认提交后才清理对应身份的备注，失联或同路径异版本的记录不被连带清空。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

普通运行时与 Maven 表的路径、备注、别名、警示、菜单和目录操作仍经各自提供者。文件工具不参与旧项目默认值或备注删除。服务表报告错误的分支不用于这里的普通安装表。

仅因共享文件探针回执变化而复核的记录为 `node.project-legacy-defaults`、`node.runtime-note-removal`。原实现和双向观察均未变。

`java.maven-note-identity`、`language.runtime-alias`、`language.runtime-directories`、`language.runtime-issue-rows`、`language.runtime-menu`、`language.runtime-note-compatibility`、`language.runtime-note-refresh`、`language.runtime-note-removal`、`language.runtime-notes`、`language.runtime-path` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 3 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 命令环境测试构建补审

本轮由 `shared_post` 独立复核 `language.runtime-path` 通过，保留历史登记键 `review_shared`。对照原版 `c39c72df` 的 ServiceManager/EXT/store.ts 和 Rust 起点 `f5d163d0`，Windows 上次选择的离线目录仍只用于显示。原 Linux 单元测试调用 desktop_directory 时找不到模块。补丁允许测试编译同一校验器，Empty、checked_command 及专用导入仍限 macOS 或 Windows。Linux 正式构建不增加 PATH、别名或配置写入路由。

Linux arm64 全工作区所有目标编译通过。来宾补齐动态库后，命令环境和离线路径的 8 项定向测试通过。同轮桥接样本在 Hosts 的 ext.siteQr 请求处失败，未计入本项通过范围。macOS 应用测试覆盖 Windows 离线路径、UNC、相对路径拒绝、已有记录不覆盖、别名替换和顺序保护。原命令路径、归属、确认与修订逻辑未变。沿用 Ruby 菜单、Java 和 Gradle 环境及 Python 启动器的原正反向观察，保留同目录不同工具不得互相撤销的限制。未将跨平台单元测试计作 Windows 或 Linux 桌面实测。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `review_shared`。适用项为`java.maven-note-identity`、`language.runtime-alias`、`language.runtime-directories`、`language.runtime-issue-rows`、`language.runtime-menu`、`language.runtime-note-compatibility`、`language.runtime-note-refresh`、`language.runtime-note-removal`、`language.runtime-notes`、`language.runtime-path`、`node.runtime-note-removal`。核对 Maven 独立备注、错误行只读、PATH 和别名菜单，以及备注提交、取消、保护刷新和确认删除。目录身份、删除成功与清除精确键的先后顺序未变。详见[公共改动增量后审](../governance-shared-post.md)。
