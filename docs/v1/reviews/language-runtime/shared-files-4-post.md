# 语言运行时独立后审 · 文件导入与隐藏项

review_shared 核准下列各项的前审处置并独立核对交付候选。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加同轮 dirty.json 和 base 快照。已核起点摘要和 w13.diff 对应生产代码、用例、运行记录与截图。在冻结副本复算各条指纹。仅覆盖 macOS，本次审查未另启应用或执行套件。涉及受控输入、命令替身、演练路径的具体边界如下。

依据 shared-files-original.md 及 shared-files-scope.md，经配置、环境和原生选择器反查扩展路由。核读 test10 逐模块 AppKit 日志及导入截图。Bun 和 RoadRunner 取 again 的成功复测。授权、链接、数据修订检查沿用既有保护，导入与写出不转移项目登记。

### language.config-import-baseline

Conf/index.tsx 调 replaceBaseline，仅更新用于比较的文本，DocumentController.save 仍带原始磁盘 revision。verify-runtime-file-panels.py 对配置和 .flyenv 均先导入后原样保存，逐字节核目标未变，继续编辑后原目标改变，输入文件保持不变。verify-node-project-files.py 外改冲突保留草稿。test13/api.log 的 project_import_checks_the_byte_limit_without_touching_the_selected_file 用多字节内容验正好 5 MiB 与多一字节的拒绝，尺寸边界由应用层覆盖。

PARITY module.node language.config-import-baseline review_shared APPROVED cac215d8f9c2babaf1a84677614518077cab373ff913f1e2efedadfa74b17b03

### language.open-panel-visibility

ext/flyenv-native/src/panels.rs 仅 macOS 显式 show_hidden 才进入 AppKit，文件与目录选择拆开，禁多选，仅目录类允许建目录，取消返回空。packaged-application.swift 以另一个 .runtime-visible.ini 的无障碍标签核隐藏项，且需目标文件、私有文件夹同时匹配。test10/filesfinal 的连续取消和两个输入、pick-node 与 pick-java-2 的目录模式相符。选择模板等共用调用核对传参，未主张每个面板均有独立的隐藏文件截图。

PARITY module.node language.open-panel-visibility review_shared APPROVED 26856b0b98775c0a4c32bac2b8ea1958dd302c46dd9853833def8c19505797e6

## 2026-12-30 增量后审

独立 reviewer `review_shared`，本页 2 项 APPROVED。复核旧版 `Conf/setup.ts`、`LanguageProjects/ProjectEdit.vue` 与本轮起点。两项登记的实现均未变化。项目文件仍要求当前身份和选择凭据，导入文本只成为编辑基线，保存仍受原目标磁盘修订约束。原生面板是否显示隐藏文件仍由原调用参数控制。

本轮项目操作回归覆盖导入大小边界、输入文件未变和外部选择凭据。Java 的目录面板另核两次取消及回填，未将这个目录选择当作隐藏文件测试。文件导入后立即保存、继续编辑和 AppKit 隐藏项逐项沿用上列独立观察。本次未另启窗口或接触用户配置。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `review_shared`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`language.config-import-baseline`、`language.open-panel-visibility` 的登记实现涉及共享改动。对照 Conf/setup.ts、ProjectFileDrawer 和 Configuration，导入只替换比较基线，磁盘修订及写入目标不变。ConfigActionsReview 验证选择器过期回复被拒。未设置新增的对话框起始目录，显示隐藏项、隐藏文件名和 5 MiB 限制仍由原 AppKit 可见性及多字节边界回读支持。

调用方未提供 DocumentColors。对照旧版 360 组配置和 300 组日志的初始化结果，保留原语言选择、行号和可见区着色。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。保留原审查登记键和历史结论。

只改变配置查看器的查找和重读。导入后比较文本与原磁盘修订仍独立，未改 5 MiB 界限、隐藏文件开关或取消处理。复核共享导入过期回复反例和 Node、RoadRunner 的冲突与留稿。系统文件面板沿用本页原实测。

直接引用文件组件的记录为 `language.config-import-baseline`、`language.open-panel-visibility`。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `review_shared`。适用项为`language.config-import-baseline`、`language.open-panel-visibility`。别名定位的编译条件未影响导入基线与打开面板，取消、同内容及外部变更时的写入边界仍有效。详见[公共改动增量后审](../governance-shared-post.md)。

## 2026-12-31 共享编辑器增量后审

本轮由 `governance_platform_pre` 独立复核 macOS arm64，沿用原登记键 `review_shared`。直接引用编辑器的记录为 `language.config-import-baseline`、`language.open-panel-visibility`。配置导入的 5 MiB 界限、比较基准、面板隐藏项及取消语义无变化。详见[共享编辑器增量后审](../governance-shared-editor-post.md)。
