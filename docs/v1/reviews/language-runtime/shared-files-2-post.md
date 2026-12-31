# 语言运行时独立后审 · 项目文件和系统面板（二）

review_shared 核准下列各项的前审处置并独立核对交付候选。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加同轮 dirty.json 和 base 快照。已核起点摘要和 w13.diff 对应生产代码、用例、运行记录与截图。在冻结副本复算各条指纹。仅覆盖 macOS，本次审查未另启应用或执行套件。涉及受控输入、命令替身、演练路径的具体边界如下。

依 shared-files-original.md 与 shared-files-scope.md，逐个检查正式模块。核对 test10 内按模块保存的 AppKit 日志、抽屉截图、实际磁盘断言和代码。两份非服务项目由 verify-node-project-files.py 重放，verify-runtime-file-panels.py 使用私有路径。Finder 选中 project.ini 及关闭私有窗口只在 Node 实测。环境生效按 test13/groups 和 tray 的独立受控进程回报判定，不能从抽屉导出推断服务自动重启或重读任意配置。

另复核 test13 中 Perl、Python、Ruby、Rust、Zig 和 RoadRunner 的 height 重跑。配置 1200×800 宽 900，日志 860×640 宽 645，标签从第 16 点起，高 30 点。对照固定 Vue 抽屉，两者编辑区均从第 62 点开始，底边分别为第 740、576 点。RoadRunner 有额外配置项，未遮住 Second。全部重跑都核双项目、外改冲突及轮转。原生面板取消、覆盖和重开取对应的 test10 独立记录。原版使用抽屉夹具，侧栏背景不在此处比较。

### perl.project-file-bindings

Perl 的配置和日志能力由本模块项目路由提供，包管理器会话不参与文件授权。 核 docs-perl 与 files-perl 的成功记录。保留当前登记、目标文件及修订的验证，外部项未授权时没有可写控件。

files.write perl.mac.files.write Perl 另存 apache-custom.ini 与 apache-custom.ps1，原目录及 Runtime-Export 分别回读 updated=1 和 updated=2，导入源保持不变。
files.collision perl.mac.files.collision 覆盖提示先取消保留旧值，再确认替换。项目外改后保存冲突，保留未提交文本，确认切换后读回 external update。
panels.native perl.mac.panels.native files-perl 有四次取消打开、六次取消保存（含覆盖回退），两次导入后复核初始目录，两个目标目录各重开两次。
drawer.overlay perl.mac.drawer.overlay docs-perl 从第一登记切到第二登记，关闭再开环境及日志。配置与日志无标题工具栏，环境保留路径导航，未见误改另一登记。
config.persist perl.mac.config.persist 导入即保存未改原件，编辑后显式保存落当前文件。项目 0 仅 second.ini 写入 active=1，项目 1 的同名文件和登记清单不变。
config.effective perl.mac.config.effective 环境抽屉读到 project 0 .flyenv。另核 perl 的隐窗托盘调用及启动组监听，工作目录和显式环境标记均归本项目。
logs.rotate perl.mac.logs.rotate 缺少输出禁清空，标准错误和 Audit 分开。取消清空保持原值，确认后为零字节。追加、重命名和多字节新文件刷新后只见新尾行，另一登记及旧代文件保留。

PARITY module.perl perl.project-file-bindings review_shared APPROVED 58676ae143c8256a1b75fc3eb6d84b51238edd2795d78312564610835a8dc96f

### python.project-file-bindings

Python 的 PyCharm 菜单与解释器目录均不改变 .flyenv 的项目相对位置。 核 docs-python 与 files-python 的成功记录。保留当前登记、目标文件及修订的验证，外部项未授权时没有可写控件。

files.write python.mac.files.write Python 另存 apache-custom.ini 与 apache-custom.ps1，原目录及 Runtime-Export 分别回读 updated=1 和 updated=2，导入源保持不变。
files.collision python.mac.files.collision 覆盖提示先取消保留旧值，再确认替换。项目外改后保存冲突，保留未提交文本，确认切换后读回 external update。
panels.native python.mac.panels.native files-python 有四次取消打开、六次取消保存（含覆盖回退），两次导入后复核初始目录，两个目标目录各重开两次。
drawer.overlay python.mac.drawer.overlay docs-python 从第一登记切到第二登记，关闭再开环境及日志。配置与日志无标题工具栏，环境保留路径导航，未见误改另一登记。
config.persist python.mac.config.persist 导入即保存未改原件，编辑后显式保存落当前文件。项目 0 仅 second.ini 写入 active=1，项目 1 的同名文件和登记清单不变。
config.effective python.mac.config.effective 环境抽屉读到 project 0 .flyenv。另核 python 的隐窗托盘调用及启动组监听，工作目录和显式环境标记均归本项目。
logs.rotate python.mac.logs.rotate 缺少输出禁清空，标准错误和 Audit 分开。取消清空保持原值，确认后为零字节。追加、重命名和多字节新文件刷新后只见新尾行，另一登记及旧代文件保留。

PARITY module.python python.project-file-bindings review_shared APPROVED 2fe66d668c5032ca8002d23d06ffe7da4cf314600a12db7cedd879512da53536

### ruby.project-file-bindings

RubyMine 和运行时绑定不会替代 Ruby 项目配置，入口由 Ruby 工作区提供。 核 docs-ruby 与 files-ruby 的成功记录。保留当前登记、目标文件及修订的验证，外部项未授权时没有可写控件。

files.write ruby.mac.files.write Ruby 另存 apache-custom.ini 与 apache-custom.ps1，原目录及 Runtime-Export 分别回读 updated=1 和 updated=2，导入源保持不变。
files.collision ruby.mac.files.collision 覆盖提示先取消保留旧值，再确认替换。项目外改后保存冲突，保留未提交文本，确认切换后读回 external update。
panels.native ruby.mac.panels.native files-ruby 有四次取消打开、六次取消保存（含覆盖回退），两次导入后复核初始目录，两个目标目录各重开两次。
drawer.overlay ruby.mac.drawer.overlay docs-ruby 从第一登记切到第二登记，关闭再开环境及日志。配置与日志无标题工具栏，环境保留路径导航，未见误改另一登记。
config.persist ruby.mac.config.persist 导入即保存未改原件，编辑后显式保存落当前文件。项目 0 仅 second.ini 写入 active=1，项目 1 的同名文件和登记清单不变。
config.effective ruby.mac.config.effective 环境抽屉读到 project 0 .flyenv。另核 ruby 的隐窗托盘调用及启动组监听，工作目录和显式环境标记均归本项目。
logs.rotate ruby.mac.logs.rotate 缺少输出禁清空，标准错误和 Audit 分开。取消清空保持原值，确认后为零字节。追加、重命名和多字节新文件刷新后只见新尾行，另一登记及旧代文件保留。

PARITY module.ruby ruby.project-file-bindings review_shared APPROVED 662b564946b20d54d63c6baaa805dca2e1c404f2b3a1f175c93a69e0f4e70026

### rust.project-file-bindings

RustRover 及工具链页与项目文件分开。Rust 项目页将当前登记交给通用抽屉。 核 docs-rust 与 files-rust 的成功记录。保留当前登记、目标文件及修订的验证，外部项未授权时没有可写控件。

files.write rust.mac.files.write Rust 另存 apache-custom.ini 与 apache-custom.ps1，原目录及 Runtime-Export 分别回读 updated=1 和 updated=2，导入源保持不变。
files.collision rust.mac.files.collision 覆盖提示先取消保留旧值，再确认替换。项目外改后保存冲突，保留未提交文本，确认切换后读回 external update。
panels.native rust.mac.panels.native files-rust 有四次取消打开、六次取消保存（含覆盖回退），两次导入后复核初始目录，两个目标目录各重开两次。
drawer.overlay rust.mac.drawer.overlay docs-rust 从第一登记切到第二登记，关闭再开环境及日志。配置与日志无标题工具栏，环境保留路径导航，未见误改另一登记。
config.persist rust.mac.config.persist 导入即保存未改原件，编辑后显式保存落当前文件。项目 0 仅 second.ini 写入 active=1，项目 1 的同名文件和登记清单不变。
config.effective rust.mac.config.effective 环境抽屉读到 project 0 .flyenv。另核 rust 的隐窗托盘调用及启动组监听，工作目录和显式环境标记均归本项目。
logs.rotate rust.mac.logs.rotate 缺少输出禁清空，标准错误和 Audit 分开。取消清空保持原值，确认后为零字节。追加、重命名和多字节新文件刷新后只见新尾行，另一登记及旧代文件保留。

PARITY module.rust rust.project-file-bindings review_shared APPROVED 49b94e29fd37fbda8604ebcf0fa798ba73d9dc4492f4c0de01866196d2bdcaa7

### zig.project-file-bindings

Zig 的 SDK 归档选择和项目文件选择分开。项目注册走 zig 工作区。 核 docs-zig 与 files-zig 的成功记录。保留当前登记、目标文件及修订的验证，外部项未授权时没有可写控件。

files.write zig.mac.files.write Zig 另存 apache-custom.ini 与 apache-custom.ps1，原目录及 Runtime-Export 分别回读 updated=1 和 updated=2，导入源保持不变。
files.collision zig.mac.files.collision 覆盖提示先取消保留旧值，再确认替换。项目外改后保存冲突，保留未提交文本，确认切换后读回 external update。
panels.native zig.mac.panels.native files-zig 有四次取消打开、六次取消保存（含覆盖回退），两次导入后复核初始目录，两个目标目录各重开两次。
drawer.overlay zig.mac.drawer.overlay docs-zig 从第一登记切到第二登记，关闭再开环境及日志。配置与日志无标题工具栏，环境保留路径导航，未见误改另一登记。
config.persist zig.mac.config.persist 导入即保存未改原件，编辑后显式保存落当前文件。项目 0 仅 second.ini 写入 active=1，项目 1 的同名文件和登记清单不变。
config.effective zig.mac.config.effective 环境抽屉读到 project 0 .flyenv。另核 zig 的隐窗托盘调用及启动组监听，工作目录和显式环境标记均归本项目。
logs.rotate zig.mac.logs.rotate 缺少输出禁清空，标准错误和 Audit 分开。取消清空保持原值，确认后为零字节。追加、重命名和多字节新文件刷新后只见新尾行，另一登记及旧代文件保留。

PARITY module.zig zig.project-file-bindings review_shared APPROVED 1779027e57d2573147d8d30ba345d581c96044bba03121c10253c63bd44cddaf

### roadrunner.project-file-bindings

先读项目 .rr.yaml 的 RR primary，再看 First 和 Second。首轮面板失败不计，取 again-roadrunner。 核 docs-roadrunner 与 again-roadrunner 的成功记录。保留当前登记、目标文件及修订的验证，外部项未授权时没有可写控件。

files.write roadrunner.mac.files.write RoadRunner 另存 apache-custom.ini 与 apache-custom.ps1，原目录及 Runtime-Export 分别回读 updated=1 和 updated=2，导入源保持不变。
files.collision roadrunner.mac.files.collision 覆盖提示先取消保留旧值，再确认替换。项目外改后保存冲突，保留未提交文本，确认切换后读回 external update。
panels.native roadrunner.mac.panels.native again-roadrunner 有四次取消打开、六次取消保存（含覆盖回退），两次导入后复核初始目录，两个目标目录各重开两次。
drawer.overlay roadrunner.mac.drawer.overlay docs-roadrunner 从第一登记切到第二登记，关闭再开环境及日志。配置与日志无标题工具栏，环境保留路径导航，未见误改另一登记。
config.persist roadrunner.mac.config.persist 导入即保存未改原件，编辑后显式保存落当前文件。项目 0 仅 second.ini 写入 active=1，项目 1 的同名文件和登记清单不变。项目 .rr.yaml 保留初值。
config.effective roadrunner.mac.config.effective 环境抽屉读到 project 0 .flyenv。另核 roadrunner 的隐窗托盘调用及启动组监听，工作目录和显式环境标记均归本项目。
logs.rotate roadrunner.mac.logs.rotate 缺少输出禁清空，标准错误和 Audit 分开。取消清空保持原值，确认后为零字节。追加、重命名和多字节新文件刷新后只见新尾行，另一登记及旧代文件保留。

PARITY module.roadrunner roadrunner.project-file-bindings review_shared APPROVED b94e95f14b3ba75e6e0825be1f273e215550de3f668b021ab7ce7394b6b2a33e

## 2026-12-30 增量后审

独立 reviewer `review_shared`，本页 6 项 APPROVED。Perl、Python、RoadRunner、Ruby、Rust、Zig 的原版项目入口与前审逐一对应，六组共 42 条验收检查和每项正反观察可追溯。对比接手快照，清单所列文件组件、登记与选择实现未改。另核了首次导入、运行时目录来源和扫描变化对正式入口的影响。

项目按模块和项目身份取目标，原版数据中伪造的外部文件选择标志不会保留。RoadRunner 的专属配置和普通项目的配置列表仍分开。复核了普通项目页的[首轮图](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)、项目文件的登记与选择凭据、过期修订拒绝、Python 两套虚拟环境和 Rust 项目的独立运行回归。配置轮转、另存、取消、覆盖及各模块的 AppKit 样例沿用上述实测，本轮没有为六项重新提交全部面板。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `review_shared`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`perl.project-file-bindings`、`python.project-file-bindings`、`roadrunner.project-file-bindings`、`ruby.project-file-bindings`、`rust.project-file-bindings`、`zig.project-file-bindings` 的登记实现涉及共享改动。核对六个项目的配置、日志和文件选择入口。仍按当前文件键刷新、清空和报告错误，RoadRunner 保留 .rr.yaml 首项。ConfigActionsReview 与 LogReader 覆盖公共控件。两项目的 Second、.flyenv、Audit 清空和取消仍各由原模块的实际文件回读支持。

调用方未提供 DocumentColors。对照旧版 360 组配置和 300 组日志的初始化结果，保留原语言选择、行号和可见区着色。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。保留原审查登记键和历史结论。

本页六个绑定使用同一文件抽屉。原项目配置断言搜索、重载各 0 个，日志左侧刷新且无查找。用户图 1–4 已明确统一右侧各一个查找和刷新，本轮按新计数核。RoadRunner 实窗先见 .rr.yaml 再选 First，取消重读保留草稿，原 .rr.yaml、第二项目和外部文件不变。日志清空取消、确认、追加、轮换和查找 1→0 均通过。另以 Node 同路径复验。其余语言保留各自的项目和磁盘证据，不沿用旧按钮布局。

直接引用文件组件的记录为 `perl.project-file-bindings`、`python.project-file-bindings`、`roadrunner.project-file-bindings`、`ruby.project-file-bindings`、`rust.project-file-bindings`、`zig.project-file-bindings`。

已对照本页涉及的 6 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `review_shared`。适用项为`perl.project-file-bindings`、`python.project-file-bindings`、`roadrunner.project-file-bindings`、`ruby.project-file-bindings`、`rust.project-file-bindings`、`zig.project-file-bindings`。六项仅共用原生扩展文件。项目及日志身份校验保留，RoadRunner 的 .rr.yaml 首项没有被独立服务配置取代。详见[公共改动增量后审](../governance-shared-post.md)。

## 2026-12-31 共享编辑器增量后审

本轮由 `governance_platform_pre` 独立复核 macOS arm64，沿用原登记键 `review_shared`。直接引用编辑器的记录为 `perl.project-file-bindings`、`python.project-file-bindings`、`roadrunner.project-file-bindings`、`ruby.project-file-bindings`、`rust.project-file-bindings`、`zig.project-file-bindings`。抽屉日志仍按项目与文件键消费。RoadRunner 的 .rr.yaml 首项、轮转后回读及取消清空均沿用原路径。详见[共享编辑器增量后审](../governance-shared-editor-post.md)。
