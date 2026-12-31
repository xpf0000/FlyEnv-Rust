# 语言运行时独立后审 · 项目执行、文档和服务表

review_shared 核准下列各项的前审处置并独立核对交付候选。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加同轮 dirty.json 和 base 快照。已核起点摘要和 w13.diff 对应生产代码、用例、运行记录与截图。在冻结副本复算各条指纹。仅覆盖 macOS，本次审查未另启应用或执行套件。涉及受控输入、命令替身、演练路径的具体边界如下。

依据 shared-2-pre.md 与补审，沿原版行、侧栏、启动组、项目文件逐项反查。核看实际应用的 focused、test10、test11、test13 与服务表配对截图。组和托盘在私有目录用同一受控监听器回读实际进程身份、工作目录和环境，运行时版本另由各语言专门用例证实。TerminalProviders 共用同一探针和 pty.rs 的四个真 PTY 测试，不据此认定每个语言包都在独立实机装卸过。交互提权不输入密码。

核过 PHP 的两个 projectWorkspace 调用未开启 runtimeProjects，Rust 的交互编辑和完整编辑重启默认关闭。PHP 已有显式交互及 PID 扩展照旧。PHP-FPM 不新增入口。对照 api 中 PHP CLI 身份失效和 libs 中 PHP 实例隔离测试，未做 PHP 或 PHP-FPM 的整窗回归。

实测 test13/panel-src2 原版 Vue 夹具与 doc-height2 的 Node 实窗。按 2 倍图在窗宽 70% 位置取编辑器上下缘。1200×800 的 Second / active=1 和 860×640 的 Audit / project 0 audit.log 均从 y=62 开始，分别到 740 和 576。首轮 doc-height 未通过，不计为验收。抽屉外的原版夹具未复现完整侧栏，比较限于已核同宽和同态的抽屉。 追溯 lang-projects-adapters 的直接 Vue 组件入口、受控内容与替身 FileWatcher。轮转、确认和磁盘操作以新端实测及 Rust 测试为据。ProjectFiles 只给 macOS 语言项目设置联排和 28pt 选项，连边框 30pt，按宽度的 75% 开抽屉。

### language.project-shell

对照 project_shell.rs 及 test13/api.log，在隔离 macOS HOME 中复装只留一条 .zshrc 接入，zsh 进入获准目录、子目录、同级再返回只留下两次精确命中。核过 Bun 和 Deno 共享路径的独立撤销、迁移失败、损坏列表及硬链接保护，未写真实用户的 shell 配置。

PARITY module.node language.project-shell review_shared APPROVED f7eb968b703f49841eb4785229282e3ef6233294810f55179589f9a3816e6a92

### node.project-registration

ProjectStore 合并初读并在失败后释放请求。旧登记恢复时补身份，不以旧运行标记断言进程存在。核 focused/node-projects 和 language-editor 的真实插首行操作，api.log 中两实例修订竞争与删除保留项目文件及未知字段通过。运行中先经停止回执，停失败不删除登记。

PARITY module.node node.project-registration review_shared APPROVED 0ccdcc210ef72dedaf8784fde256191f7fd2a59bd2a6260f9f2c43aa8575641b

### node.project-foreground

核 Node 的正式项目入口到运行控制、命令环境和底层服务。focused/node-running 的 HTTP 在 64258、64259 返回 24.14.0、22.14.0，66034 与 66045 重启后成为 66183 与 66186，最终无残留。 主开关重启覆盖被过滤的项目，改成缺失启动文件时两个原 PID 均保留。 迟到结果、重复请求和停失败由共用控制器受控复现。

service.direct node.mac.service.direct Node 运行图与专项脚本对应。focused/node-running 的 HTTP 在 64258、64259 返回 24.14.0、22.14.0，66034 与 66045 重启后成为 66183 与 66186，最终无残留。
service.transition node.mac.service.transition js-node-project-runs 的同项目请求合并，重启等停服成功、停失败不再启动。不同项目没有共用进行中标志。
service.consumers node.mac.service.consumers test13/tray.log 隐窗选择 Node 后有监听。groups.log 首批五个同名项目用不同目录，失效成员跳过后仍可停剩余成员。
project.runtime node.mac.project.runtime verify-node-running 以独立响应核版本和目录，错误编辑界面及运行图与日志一致。
tasks.owner node.mac.tasks.owner 主开关重启覆盖被过滤的项目，改成缺失启动文件时两个原 PID 均保留。 挂载与销毁复核共用控制器，已销毁实例不再提交迟到结果。
terminal.session node.mac.terminal.session Node 探针日志有独立提供者同号与隐藏退出通过记录。pty.log 的同键异主真会话隔离、控制字符与退出场景通过。

PARITY module.node node.project-foreground review_shared APPROVED dc792df6ebc3e5e6701b4f357cc181e169867f0495069b44b7c4564d3fc66f75

### node.project-documents

从原版 LogViewer 对到 ProjectFiles 的 project 模式。切换和关闭由卸载清理 850ms 间隔读取，generation 与 alive 拒绝迟到结果。实测选择、刷新、清空、切走。保留授权检查及清空确认。ProjectFiles:111 在仍是同一文件时才挂成功通知，closeCurrentFile 还核抽屉与选中项引用。node_projects.rs:320–334 验替换为外部符号链接不能清空。正常轮转的同路径普通文件仍可按登记路径清空，未按显示时的旧文件标识锁定该动作。

logs.rotate node.mac.logs.rotate docs-node 的空输出不能清空，stderr 可读。Audit 取消后原字节在，确认后为零。追加再换成超过 100 KiB 的多字节新文件，只显示新尾行，另一项目、旧文件与 stderr 无变化。

PARITY module.node node.project-documents review_shared APPROVED 4e7d8a14cae3d5b6eb0d94422857e2daf8661df3bd07056529a0a29c7cad499f

### golang.bound-foreground-projects

核 Go 的正式项目入口到运行控制、命令环境和底层服务。focused/go-projects 记录 go1.26.2 和 go1.26.5 的 66904、67268 分别占用 64308 和 64309，停止后端口均释放。 两条并行服务分用私有工作目录和日志。命令启动的后代也按实际进程和端口回收。 迟到结果、重复请求和停失败由共用控制器受控复现。

service.direct golang.mac.service.direct Go 运行图与专项脚本对应。focused/go-projects 记录 go1.26.2 和 go1.26.5 的 66904、67268 分别占用 64308 和 64309，停止后端口均释放。
service.transition golang.mac.service.transition js-node-project-runs 的同项目请求合并，重启等停服成功、停失败不再启动。不同项目没有共用进行中标志。
service.consumers golang.mac.service.consumers test13/tray.log 隐窗选择 Go 后有监听。groups.log 首批五个同名项目用不同目录，失效成员跳过后仍可停剩余成员。
project.runtime golang.mac.project.runtime 按工具链选择及环境文件标记读取运行响应，分别核 GVM 安装与绑定行。
tasks.owner golang.mac.tasks.owner 两条并行服务分用私有工作目录和日志。命令启动的后代也按实际进程和端口回收。 挂载与销毁复核共用控制器，已销毁实例不再提交迟到结果。
terminal.session golang.mac.terminal.session Go 探针日志有独立提供者同号与隐藏退出通过记录。pty.log 的同键异主真会话隔离、控制字符与退出场景通过。

PARITY module.golang golang.bound-foreground-projects review_shared APPROVED 92e61b4dc3b26285c3d1583af5d6424bef78e7c6c0400be2f95e8ee49ad7ac64

### java.bound-foreground-projects

核 Java 的正式项目入口到运行控制、命令环境和底层服务。focused/java-projects 中 25.0.4.1 和 21.0.2 的 54805、54852 分开监听 63092、63093，停止后两端口均归还。 两个命令或文件启动的进程在各自项目落日志，未见一行替代另一行。 迟到结果、重复请求和停失败由共用控制器受控复现。

service.direct java.mac.service.direct Java 运行图与专项脚本对应。focused/java-projects 中 25.0.4.1 和 21.0.2 的 54805、54852 分开监听 63092、63093，停止后两端口均归还。
service.transition java.mac.service.transition js-node-project-runs 的同项目请求合并，重启等停服成功、停失败不再启动。不同项目没有共用进行中标志。
service.consumers java.mac.service.consumers test13/tray.log 隐窗选择 Java 后有监听。groups.log 首批五个同名项目用不同目录，失效成员跳过后仍可停剩余成员。
project.runtime java.mac.project.runtime 独立回读两个 JAVA_HOME、目录和环境标记，运行行与绑定安装对应。
tasks.owner java.mac.tasks.owner 两个命令或文件启动的进程在各自项目落日志，未见一行替代另一行。 挂载与销毁复核共用控制器，已销毁实例不再提交迟到结果。
terminal.session java.mac.terminal.session Java 探针日志有独立提供者同号与隐藏退出通过记录。pty.log 的同键异主真会话隔离、控制字符与退出场景通过。

PARITY module.java java.bound-foreground-projects review_shared APPROVED 620e0690782bd3c9e0c422a15fbe1ff03553e107600ddadfab43a01eb46bb112

### python.foreground-projects

核 Python 的正式项目入口到运行控制、命令环境和底层服务。test10/service-py4 和 test11/py-command 的 3.12.12、3.14.6 两次实窗运行均核进程回报、复开及停止。 test13/real-venv.log 另证两个绑定的虚拟环境可并行并释放私有启动器。 迟到结果、重复请求和停失败由共用控制器受控复现。

service.direct python.mac.service.direct Python 运行图与专项脚本对应。test10/service-py4 和 test11/py-command 的 3.12.12、3.14.6 两次实窗运行均核进程回报、复开及停止。
service.transition python.mac.service.transition js-node-project-runs 的同项目请求合并，重启等停服成功、停失败不再启动。不同项目没有共用进行中标志。
service.consumers python.mac.service.consumers test13/tray.log 隐窗选择 Python 后有监听。groups.log 首批五个同名项目用不同目录，失效成员跳过后仍可停剩余成员。
project.runtime python.mac.project.runtime 命令 exec python3 service.py 以私有 venv、当前目录、专属依赖和环境标记回报核选择结果。
tasks.owner python.mac.tasks.owner test13/real-venv.log 另证两个绑定的虚拟环境可并行并释放私有启动器。 挂载与销毁复核共用控制器，已销毁实例不再提交迟到结果。
terminal.session python.mac.terminal.session Python 探针日志有独立提供者同号与隐藏退出通过记录。pty.log 的同键异主真会话隔离、控制字符与退出场景通过。

PARITY module.python python.foreground-projects review_shared APPROVED b6846298bb7ee3b221c173483cd560b0103eb8eaa9053be4b2d0c7ec0351d8bc

### node.project-config-files

项目配置由 ProjectDocuments 按登记读取并选中首项。ConfigViewer 的名称顺序、配置原文、禁用默认恢复及工具顺序已核。取消切换保留编辑，磁盘外改拒绝旧修订，跳转未授权路径不产生可写编辑器。保留既有授权与防覆盖差异。快捷键按绑定检查，实窗保存以按钮为据。

files.write node.mac.files.write filesfinal 下配置与环境按两个目录分别读回 apache-custom.ini、apache-custom.ps1，明确保存前原目标及导入源不动。
files.collision node.mac.files.collision 先在覆盖提示选取消保留旧字节，再确认替换。外部改动后原草稿仍在，确认丢弃后读回 external update。
panels.native node.mac.panels.native 真 AppKit 的四次取消打开、六次取消保存、隐藏输入项和后续面板目录均复核，finder2 另核选中 project.ini 后关闭私有 Finder 窗口。
drawer.overlay node.mac.drawer.overlay docs-node 从第一次配置关到第二项目后再进环境与日志。保存通知使用当前目标的关闭回调，历史通知不保留编辑器对象。
config.persist node.mac.config.persist 未改导入文本即保存不覆盖，编辑保存后项目 0 只在 second.ini 读到 active=1，First 与项目 1 均保持原文。
config.effective node.mac.config.effective 环境读写确实命中所选项目 .flyenv。另由启动探针回读工作目录和显式环境标记。配置文件是否被消费取决于项目命令，未添加强制重启。

PARITY module.node node.project-config-files review_shared APPROVED 579da6bed25b26bfabe5e1140cf7be2a2a01753e80a596de01c745d9f3afef18

### node.project-environment-drawer

环境模式保留 .flyenv 路径和关闭导航，fileOnly 不展示默认恢复。核原版环境图、Node loaded 图及 filesfinal 中导入、取消、另存和明确保存。js-node-project-documents 分离环境文档草稿与修订，api 的跨语言环境文件和伪路径、链接、过期修订反例通过。

PARITY module.node node.project-environment-drawer review_shared APPROVED 64eb7cbca30bb9b50271276b56f5f4507653e57d646d0b58f15e8f81f8c18fde

### node.project-interactive-sudo

核 run.rs:340–407 和 Module.tsx:214–231。交互编辑先检查原来在运行、服务标记、权限意图及脚本，再停、保存并按新修订发一次终端请求。libs 的 sudo_edit、api 的交互组限定和 js-node-project-runs 的回执反例相符。无受管 PID 只认已派发，后台启动不能继承许可。未实测系统密码交互。

PARITY module.node node.project-interactive-sudo review_shared APPROVED 1092de8f435dcb43bbc142fc3776a3319cb6a3f8fb39c4f88c8eef0d1a5845c5

### node.project-pid-file

核 run/pid_file.rs 与 terminal.rs。临时真实 shell 将自身 PID 写入受控路径，终端测试再把文件改成测试进程 PID，停止仍针对原受管对象。api 的快编和完整编辑对比、过期或不支持的登记反例通过。保护限定为本次创建或验证的进程。等待周期与复用防护核自代码，未强造内核 PID 复用。

PARITY module.node node.project-pid-file review_shared APPROVED 42a45a827fe0228a5458bd8c81fb09184eff5ebf9a8e877365ed43e4132aec1d

### node.project-startup-identity

启动组按模块、ID、路径及服务资格重取，跳过过期登记。test13/groups.log 和 startup-0-active、stale 两图对照真实同名五项，替换 ID、移动和改非服务后只保留有效成员。js-startup-groups 对晚到、部分失败和重试未完成项另有断言。交互许可由用户动作提供，托盘重放单独核验。

PARITY module.node node.project-startup-identity review_shared APPROVED f106bbdebaf67836c76d1d8f5bb4b55dab00eb3e4581d3d96a399415c2093a2f

### node.project-cold-runtime

检查 scan.rs 的模块内锁及绑定首次探测后复查缓存，等待者不提前占全局探测槽。interpreter_projects.rs 冷启屏障和刷新竞争在 api.log 通过。libs.log 的失效请求及探测缓存失败重试通过。版本夹具是受控可执行文件，不能据此推定十二种真实发行包均已下载。

PARITY module.node node.project-cold-runtime review_shared APPROVED 53ec159300aa1375f77bdb1bff0349b2493472d5f22ecae5c352da6b6f8945f1

### language.runtime-table

对照 16 个模块三档窗口，分别核未设置与已纳管 PATH 的配对图。版本 140 为纯文本，路径伸展，备注 140、环境 100、别名 120、操作 100，路径按可用性打开。核首扫、无记录、移动二进制后的诊断、重试和悬停菜单，不引入服务开关或版本选择。Maven 另表。少数主机额外候选与 Native 窗口外壳已区分。

PARITY module.node language.runtime-table review_shared APPROVED dfadb5486d9f91dca135add98ce21863ed0ee5a64f066b064f136d4d3cc9b748

## 2026-12-30 增量后审

独立 reviewer `review_shared`，本页 14 项 APPROVED。按[本轮前审](app-dir-pre.md)复核固定原版与接手工作树增量。核对了预案、正反例和正式调用链。以下补充注明本轮实际覆盖，历史版本号和上次验收记录保留。

- `language.runtime-table` 的首次扫描先读目录，再按有效目录和版本向已核验清单解析旧选择。新增的偏好重读不把未证实的程序变成可选项。项目选项和环境勾独立。对照 16 个模块的首轮普通窗口与[标记专项](../../evidence/macos/language-runtime/app-dir/checks.md)。原版工装只提供固定样本，Native 仍会发现本机附加安装。版本文本、行操作和菜单没有新增启停入口。
- 对照 Go 的 gofmt 来源、Java 8 旧短号和 Python 版本命令。启动仍复核绑定，Java 的短号只兼容同目录的数字更新号，运行前还要重读完整版本。本轮实窗 Go 1.24.5 与 1.26.5、Java 21.0.12.1 与 25.0.4 各以两个独立项目核了环境、目录、日志和端口回收。另核 Python 双虚拟环境和 Node 双前台项目实测，未将不同批次的工具版本混写。
- Node 注册、交互 sudo、PID、启动身份、冷启动和前台服务按原有边界复核。并发刷新、同修订冲突、后台终端意图拒绝及停止时不重读被改写的 PID 文件均有通过记录。仍未执行真实提权。旧档转换清除外部文件选择凭据，配置、项目环境与日志沿用各自的登记文件及修订检查。普通文件和链接替换的失败隔离另核了 `project_actions`。
- `language.project-shell` 的 macOS 分支未新增目录或 shell 授权。另核 Windows 便携目录的旧清单不会被当作同意，只有受控路径测试，未作目标机验收。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `review_shared`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`language.runtime-table`、`node.project-config-files`、`node.project-documents`、`node.project-environment-drawer` 的登记实现涉及共享改动。核对 runtimeServiceTable、Maven combinedVersions、Bun 表格和 InstalledRows，服务行保留原身份。ProjectFileDrawer 按当前项目和文件键进入配置、环境与 project 日志。保留原冲突保护、Second 与 Audit 配对图。对照两种旧模式的 6 项反例和 4,608 组时序，修正保存期间多发重试后，调用、报错和代次一致。

15 个项目模块仍按项目 ID 与目录组控。新旧 GroupModel 对比 1,320 组语言项目及 600 组混合情形，候选、授权、启停顺序和失败策略一致。另核 1,728 组 AppModules 与 Aside，模块顺序、选中、切页与开关回调未变。侧栏单独使用 32 pt 的开关外框，未修改项目启停。

调用方未提供 DocumentColors。对照旧版 360 组配置和 300 组日志的初始化结果，保留原语言选择、行号和可见区着色。

`golang.bound-foreground-projects`、`java.bound-foreground-projects`、`python.foreground-projects`、`language.project-shell`、`node.project-registration`、`node.project-foreground`、`node.project-interactive-sudo`、`node.project-pid-file`、`node.project-startup-identity`、`node.project-cold-runtime` 仅因公共探针回执变化而重算摘要。核对 Go、Java、Python 及 Node 的绑定、冷启动、终端意图、项目 Shell 和 PID。原运行身份与授权仍归项目，MCP 的服务启动扩展不参与这条链。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

node.project-config-files 的历史引文记录旧窗口没有搜索或重载。按用户图 1–4，本轮以右侧各一个查找、刷新取代旧计数 0，不再将缺少按钮作为当前依据。Node 实窗从 First 到 Second，取消重读仍保留 active=1，保存只改第一项目的 second.ini。外改冲突留稿，未授权文件无编辑区。环境文件保留路径和原件，配置与环境的右距均为 20 点。日志 1200 和 860 宽均留 12 点，查找只读，轮换后计数从 1 归 0。进程、项目注册与终端权限均未通过这组按钮改变。

直接引用文件组件的记录为 `node.project-config-files`、`node.project-documents`、`node.project-environment-drawer`。

仅因共享文件探针回执变化而复核的记录为 `golang.bound-foreground-projects`、`java.bound-foreground-projects`、`language.project-shell`、`node.project-cold-runtime`、`node.project-foreground`、`node.project-interactive-sudo`、`node.project-pid-file`、`node.project-registration`、`node.project-startup-identity`、`python.foreground-projects`。原实现和双向观察均未变。

`language.runtime-table` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 4 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `review_shared`。适用项为`language.runtime-table`、`node.project-config-files`、`node.project-documents`、`node.project-environment-drawer`。六列运行时表仍不提供独立启停。Node 按登记身份打开配置、日志和 .flyenv，扩展中的别名显示条件不参与文件选择。详见[公共改动增量后审](../governance-shared-post.md)。

## 2026-12-31 共享编辑器增量后审

本轮由 `governance_platform_pre` 独立复核 macOS arm64，沿用原登记键 `review_shared`。直接引用编辑器的记录为 `node.project-config-files`、`node.project-documents`、`node.project-environment-drawer`。核对 Node 项目按选择项绑定配置、环境和日志的入口。抽屉内搜索、轮转及清空仍以发起文件为准。本次其余更新只涉及共享测试回执。详见[共享编辑器增量后审](../governance-shared-editor-post.md)。
