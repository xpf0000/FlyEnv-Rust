# 语言运行时独立后审 · 项目文件、选择路径和目录偏好

review_shared 核准下列各项的前审处置并独立核对交付候选。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加同轮 dirty.json 和 base 快照。已核起点摘要和 w13.diff 对应生产代码、用例、运行记录与截图。在冻结副本复算各条指纹。仅覆盖 macOS，本次审查未另启应用或执行套件。涉及受控输入、命令替身、演练路径的具体边界如下。

依 shared-files-original.md 和 shared-files-scope.md 逐个检查正式入口。原生面板以 verify-runtime-file-panels.py、verify-runtime-pickers.py 和通用 Swift 驱动记录的 AppKit 返回及磁盘回读为依据。目录发现的 7.10.1 与 7.9.2 是私有测试目录里的可执行夹具，只核路径更新。模块真实发行资源另由各自发行行为验证。 文件两项另核 test10 私有路径和 test13 受控监听器。Finder 实际选中只由 Node 共用入口验证，不将服务进程的环境标记视为自动重读编辑器输出。

另复核 test13 中 Swoole CLI 和 Flutter 的 height 重跑。配置 1200×800 宽 900，日志 860×640 宽 645，标签从第 16 点起，高 30 点。对照固定 Vue 抽屉，两者编辑区均从第 62 点开始，底边分别为第 740、576 点。全部重跑都核双项目、外改冲突及轮转，原生面板取消、覆盖和重开取对应的 test10 独立记录。原版使用抽屉夹具，侧栏背景不在此处比较。

### swoole-cli.project-file-bindings

专用启动表单的 inspectProject 未替代 Swoole CLI 的普通文件选择和项目环境抽屉。 核 docs-swoole-cli 与 files-swoole-cli 的成功记录。保留当前登记、目标文件及修订的验证，外部项未授权时没有可写控件。

files.write swoole-cli.mac.files.write Swoole CLI 另存 apache-custom.ini 与 apache-custom.ps1，原目录及 Runtime-Export 分别回读 updated=1 和 updated=2，导入源保持不变。
files.collision swoole-cli.mac.files.collision 覆盖提示先取消保留旧值，再确认替换。项目外改后保存冲突，保留未提交文本，确认切换后读回 external update。
panels.native swoole-cli.mac.panels.native files-swoole-cli 有四次取消打开、六次取消保存（含覆盖回退），两次导入后复核初始目录，两个目标目录各重开两次。
drawer.overlay swoole-cli.mac.drawer.overlay docs-swoole-cli 从第一登记切到第二登记，关闭再开环境及日志。配置与日志无标题工具栏，环境保留路径导航，未见误改另一登记。
config.persist swoole-cli.mac.config.persist 导入即保存未改原件，编辑后显式保存落当前文件。项目 0 仅 second.ini 写入 active=1，项目 1 的同名文件和登记清单不变。
config.effective swoole-cli.mac.config.effective 环境抽屉读到 project 0 .flyenv。另核 swoole-cli 的隐窗托盘调用及启动组监听，工作目录和显式环境标记均归本项目。
logs.rotate swoole-cli.mac.logs.rotate 缺少输出禁清空，标准错误和 Audit 分开。取消清空保持原值，确认后为零字节。追加、重命名和多字节新文件刷新后只见新尾行，另一登记及旧代文件保留。

PARITY module.swoole-cli swoole-cli.project-file-bindings review_shared APPROVED 414405ecec6a68e9cbd07949ea1e163ef45145d52905299ec1776eb8b1cd3996

### flutter.project-file-bindings

Flutter 直接调用 projectWorkspace，runtimeProjects 打开。专用新增和编辑替换表单，配置、环境及日志仍走共用抽屉。 核 docs-flutter 与 files-flutter 的成功记录。保留当前登记、目标文件及修订的验证，外部项未授权时没有可写控件。

files.write flutter.mac.files.write Flutter 另存 apache-custom.ini 与 apache-custom.ps1，原目录及 Runtime-Export 分别回读 updated=1 和 updated=2，导入源保持不变。
files.collision flutter.mac.files.collision 覆盖提示先取消保留旧值，再确认替换。项目外改后保存冲突，保留未提交文本，确认切换后读回 external update。
panels.native flutter.mac.panels.native files-flutter 有四次取消打开、六次取消保存（含覆盖回退），两次导入后复核初始目录，两个目标目录各重开两次。
drawer.overlay flutter.mac.drawer.overlay docs-flutter 从第一登记切到第二登记，关闭再开环境及日志。配置与日志无标题工具栏，环境保留路径导航，未见误改另一登记。
config.persist flutter.mac.config.persist 导入即保存未改原件，编辑后显式保存落当前文件。项目 0 仅 second.ini 写入 active=1，项目 1 的同名文件和登记清单不变。
config.effective flutter.mac.config.effective 环境抽屉读到 project 0 .flyenv。另核 flutter 的隐窗托盘调用及启动组监听，工作目录和显式环境标记均归本项目。
logs.rotate flutter.mac.logs.rotate 缺少输出禁清空，标准错误和 Audit 分开。取消清空保持原值，确认后为零字节。追加、重命名和多字节新文件刷新后只见新尾行，另一登记及旧代文件保留。

PARITY module.flutter flutter.project-file-bindings review_shared APPROVED b24c1beda2bf2ba9e23a5ef5c26da7db4613fe924ac85c074f1c6bcb8f5ac6b1

### gradle.scan-directory-preferences

Directories 的选择、即时保存和关闭清理经 Gradle 注册回到本模块。test10/pick-gradle.log 和两帧对照确认空列表出发、关窗前 dirs 写入、关窗后候选更新，删末行后重扫移除。并发保护由共享版本偏好路径核验，未声称为 Gradle 单独构造了每种冲突。

panels.native gradle.mac.panels.native 核 AppKit 两次取消后完整偏好字节不变。添加、替换的路径各自回读，关闭后旧行不再可见。

PARITY module.gradle gradle.scan-directory-preferences review_shared APPROVED fb45e4a0d9f7b071bad7fcdad84724a93f1bcf25872d5c02b3aa28f81c4b2301

### java.maven-scan-directory-preferences

核 Java 内部 Maven 的 Combined 标题目录入口、Maven 独立身份及可见源。test10/pick-java-2.log 和 maven-static-retained 图对应 Local 新增、Static 改目录及回 Local 的新行。校验 Maven 增改删和 Java 偏好前后字节。首轮 pick-java 失败只作失败记录，未拿来支持通过。

PARITY module.java java.maven-scan-directory-preferences review_shared APPROVED 86311f5998e6d9aa29a87345f1506230173fa905669148bf893c4c45ccaac51d

### language.project-env-picker

ProjectEditor.choose 的 envFile 目录判定限 macOS 普通表单。test10/pick-node、pick-java-2 读到目录，pick-roadrunner、pick-swoole-cli 读到 Runtime-Input.ini，两次取消不改变已有值及项目目录。对照文件输入与 variables.rs，不能读取的可选项按空环境，选择不触发启动或项目授权。未外推给 SDK 专用表单和 Gradle。

PARITY module.node language.project-env-picker review_shared APPROVED 948c50b45e0a27746dffb38bf57a4af5c303b3beb42e1a471d1d9f0219e151b7

### language.project-save-panel

ProjectFiles 和 panels.rs 保留建议名与后缀过滤的分离，实测后缀由 AppKit 追加。test10/filesfinal 的私有项目目录和另一目录均写出 apache-custom.ini、apache-custom.ps1，拒绝替换后旧字节仍在，确认后才写草稿。再次打开核上次目录，原件及导入源另读。项目路径、修订及既有写入保护继续适用，实测后缀限以上两种。

PARITY module.node language.project-save-panel review_shared APPROVED 4d6bc0f014d70f5a0dba235c117801574e9fe90bc1fe69e88842d20323238376

## 2026-12-30 增量后审

独立 reviewer `review_shared`，本页 6 项 APPROVED。与固定原版、各项前审和接手快照对照，逐项核项目面板、目录偏好及反例。Flutter 和 Swoole CLI 的文件入口、普通环境目录选择和项目另存的清单实现未改。旧版记录不能自行带入外部文件许可。按项目分离的环境文件和受控外部选择检查通过，原生另存的冲突及覆盖仍以上述实测为据。

`Installations.ts` 扫描后重读目录和已核验选择，目录变化时不会按过时清单写入默认选择。Maven 单独持有目录偏好，Local 与 Static 切换不改 Java 项目的目标。核了[本轮记录](../../evidence/macos/language-runtime/app-dir/checks.md)中 Java 与 Maven 的 AppKit 两次取消、增加、更换、删除和重扫，Java 的环境面板返回目录。Gradle 复核了 9.4.1 和 8.12 的命令与重启，其逐次目录选择仍取本页原专项。普通与专属环境选择模式、关窗后丢弃草稿及另存后原件不变的断言保留。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `review_shared`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`flutter.project-file-bindings`、`swoole-cli.project-file-bindings`、`gradle.scan-directory-preferences`、`language.project-save-panel`、`language.project-env-picker` 的登记实现涉及共享改动。Flutter 与 Swoole CLI 仍按项目文件键进入配置及日志。另存继续传原配置后缀或环境 ps1。Gradle 的版本键与目录设置未变。chooseProjectDirectory 和 chooseProjectLaunchFile 继续分开处理。核对 Node、Java 选目录，RoadRunner、Swoole CLI 选文件及连续取消。AppKit 助手只增加搜索夹具和取消前聚焦，保留原拒绝覆盖、关窗后刷新及文件回读断言。

调用方未提供 DocumentColors。对照旧版 360 组配置和 300 组日志的初始化结果，保留原语言选择、行号和可见区着色。

`java.maven-scan-directory-preferences` 仅因公共探针回执变化而重算摘要。Maven 目录仍与 Java 分开，两者没有共享扫描偏好。

补跑 各目标的 SegmentCorners，以及有项目抽屉目标的 ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

Flutter 和 Swoole CLI 仍由当前登记选取配置、环境和日志。新工具组在抽屉中不为底层浮钮增加右距。核对 Node 和 RoadRunner 重读取消与日志轮转的代表实窗。另存继续区分 ini 与 ps1、源与目标、取消与覆盖。目录和环境选择器的原保护没有变化。Gradle 目录偏好只涉及普通安装表。

直接引用文件组件的记录为 `flutter.project-file-bindings`、`language.project-save-panel`、`swoole-cli.project-file-bindings`。

仅因共享文件探针回执变化而复核的记录为 `java.maven-scan-directory-preferences`、`language.project-env-picker`。原实现和双向观察均未变。

`gradle.scan-directory-preferences` 仅涉及普通安装表。该项未更新文件探针。

已对照本页涉及的 4 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `review_shared`。适用项为`flutter.project-file-bindings`、`gradle.scan-directory-preferences`、`language.project-env-picker`、`language.project-save-panel`、`swoole-cli.project-file-bindings`。原生扩展中仅别名定位的编译条件扩大。环境、另存与项目文件仍按发起者授权，Gradle 选择器仍逐次保存并在关闭后按变化重扫。详见[公共改动增量后审](../governance-shared-post.md)。

## 2026-12-31 共享编辑器增量后审

本轮由 `governance_platform_pre` 独立复核 macOS arm64，沿用原登记键 `review_shared`。直接引用编辑器的记录为 `flutter.project-file-bindings`、`language.project-save-panel`、`swoole-cli.project-file-bindings`。Flutter、Swoole CLI 的项目文档和另存面板仍区分原文件与环境扩展名，日志按选项切换。Gradle 原记录未变。本次其余更新只涉及共享测试回执。详见[共享编辑器增量后审](../governance-shared-editor-post.md)。
