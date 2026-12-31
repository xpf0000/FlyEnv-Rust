# Temporal CLI 独立后审

2026-12-31，governance_post。审查目标为 module.temporal-cli。独立后审结论为 APPROVED。通过范围仅限本文核实的 macOS 行为及保留差异。Linux 按实际证据列明，Windows 尚待桌面实测。

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f。核对这两个 Git 对象、已跟踪差异与未跟踪文件。依据[前审 G1–G11、L1–L3](governance-pre.md)、[双向计划](governance-plans-pre.md)、[平台 GP01–GP21](governance-platform-pre.md)和[进程补审](governance-exit-pre.md)，从注册、页面操作及 IPC 追到进程、目录、监听与实际使用方，再反查新增步骤。

[验收索引](../acceptance/module.temporal-cli.json) · [逐项观测](../evidence/macos/service-governance/temporal-cli/checks.md) · [正反断言](../evidence/macos/service-governance/temporal-cli/parity.md) · [运行方法与原图](../evidence/macos/service-governance/README.md) · [共享影响](governance-shared-post.md)

### Temporal CLI 独立开发服务

- temporal-cli.navigation、temporal-cli.discovery 与 temporal-cli.sources 对照 TemporalCli/Module.ts、Index.vue 和 fork/TemporalCli/index.ts。复用 temporal.svg，服务名、可执行文件、桌面版本目录和缓存名分别核对。仅有 Static 页签，不借用主服务的发布源、面板安装或 PID。
- temporal-cli.files 对照 util.ts 和旧 temporal-cli-module-test。按完整版本读写 conf 及默认副本。开发服务器数据为 data/dev.db。配置文档指向 CLI，日志页只读 start-out。未选版本不初始化空路径。
- TM4 依次传 server、start-dev，再传原文中的非空参数。核对首等号切分、跳过注释、值内等号、重复键顺序及 --headless=false。网页使用首个 ui-port 行，默认 8233，保留已验证的进程监听及 headless 限制。开发服务自己提供 UI，无伴随 ui-server。
- 后审发现相对 db-filename 会按程序目录写库。relative-cli-red 先记录错误工作目录，修复后绝对配置保持原版工作目录，相对路径用校验根。relative-green 中 62755→62927 读到同一首事件，程序目录没有新增数据库。卸载后原 dev.db 的 inode、大小和修改时间不变。
- temporal-cli.consumers 联核按完整版本枚举的两份配置和两个日志。作为 Server 引导工具时执行 operator 命令，不设置 CLI 页面选择或启动开发服务。temporal-2 中开发服务 66163 与 Server 66192 并行，两份工作流历史均可重开。

### 复核方法与保留差异

实机操作由实施人执行。我核对测试源、原始日志、截图和系统结果，未重新启动服务或窗口。下文短文件名来自本轮隔离目录 /tmp/fly-gov-5bf84，复现需按运行方法重新建根。复查 accept/temporal-cli.probes1 的 8 条探针命令、直接输入摘要及退出结果。finder-1 未完成 CLI 项，另查 finder-3。宽窗采用 ui-5，停止超时复查 stop-3。

核对 windows.csv 中原版与新版图像摘要，重跑 check-governance-layouts.py。五个目标共 135 对，指定测点最大差 0.5 点，sRGB 单通道最大差 3。原版对照使用 Vue 真组件与受控 IPC。新版运行图使用实际程序。逐项查看空表、服务、菜单、版本、配置和日志，确认分组、工具栏和选择。指标不代表逐像素相同。

另按 live4 的已记录坐标复测运行图，三种宽度均为 32×32 点点击框。用 G−R 大于 24、G−B 大于 12 识别地球，绿色像素在框内两轴均落于 [8,24) 点，居中。图标资源为 20 点，墨迹为 16 点。原版 Aside/Index.vue 按宽度小于 960 折叠，样式的 960 断点另管缩进。沿用[文件工具和面板规范](../evidence/macos/file-tools-and-panels.md)，查找与刷新位置、窗口按钮和宿主浮动入口仍有差异。

保留受管文件、程序身份、启动时的监听归属和删除保护。未授权目录不能按偏好直接接管。校验持续到实际执行，停止只面向监管对象，桌面 PID 文件不授权发信号。后审对照 ServiceStart.ts 和 Temporal/index.ts 发现原有空白登记会被误判，pid-red 已复现。修正后仅受检桌面空白标记按未登记处理，私有空白、异常文本、活进程、替换与链接保护仍在。pid-green 两例通过。原版隐藏已安装项时尝试停止。按照[现有显隐规则](../modules/module-visibility.md)，本次在隐藏模块、恢复、再隐藏分类期间仍为 PID 28438，真正退出才回收。

原版 macOS 的 binXattrFix 由新建文件、按条目写入数据和设置可执行位替代。xattr-2 中测试属性保留在缓存包，程序为 0755 且不含此标记。没有递归处理外部程序或改动系统隔离标记。

### 逐场景复核

core.entry temporal-cli.core-entry 核对 release-1 与 release-direct-1 的首个业务断言。起始无安装、配置、预选。安装 1.11.0 后进入服务和配置，未靠点行或测试写入来设置当前版本。

EFFECT init temporal-cli.core-entry 新安装后在配置页与磁盘上的 temporal-cli-v1.11.0.conf 读到 headless=false，没有首屏初始化错误。程序与文档均在独立桌面根中产生。

core.failure temporal-cli.core-failure 先占用 51535，两次启动均未误报成功。回连证实占位者仍在。释放后原行可启动，首次恢复 PID 为 88379。

core.scope temporal-cli.core-scope 核对原版 TemporalCli/Module.ts、Index.vue、aside.vue 与 Rust 注册、专属 provider、公共面板、下载及控制链。来源为 单项 Static。隔离根上的模拟和实际运行范围分列于下。

ui.frame temporal-cli.ui-frame 核对 21 对完整窗口。800 点折叠、1200 和 1480 点展开。959 点侧栏 45，960 点恢复 280 并保留组内缩进，961 点取消额外缩进，手动折叠可返回。

EFFECT icon temporal-cli.ui-frame 复核原始两个不同窗口及各自 SHA，按 2 倍图上的同一 68 像素选中行图标框重算可见范围，18×18 → 18×18 点。两侧图形完整，框内没有文字。

ui.controls temporal-cli.ui-controls 空表仍有表头和目录、刷新。异常行的播放图形置灰，启动与环境操作不可用，路径控件带有对应错误提示。运行中显示开发服务自带的地球。配置只选完整版本 conf，日志页不显示 Server 的四项分组。

ui.extras temporal-cli.ui-extras 按原版页签、展开菜单和实际渲染核查。四个一级页，服务行无额外打开或卸载项，退出后无新增状态页脚。Windows 条件分支另列。

EFFECT menu temporal-cli.ui-extras 核对 1200 点英文菜单原图、空表和菜单坐标。空表无入口，已装行从上至下 Add To PATH、Set Alias。点击进入对应操作，未出现 Open。

interaction.nested temporal-cli.interaction-nested 从更多打开别名编辑并取消，另建 localtemporalcli，重开再删除。备注提交会去首尾空白，Esc 放弃第二次修改，刷新仍见旧备注。版本身份改变后不沿用旧备注。

files.write temporal-cli.files-write 在 panels-3 对照导入文本与 edited=中文=2 的两份导出内容。分别打开同目录、另一目录的目标读回。原件与导入源保持原字节，另点保存才更新受管文件。

files.collision temporal-cli.files-collision 同名目标原有 existing=old，取消覆盖后仍在，第二次确认 Replace 才替换。修订过期不得覆盖另一份编辑。没有批量备份或转码选择。

panels.native temporal-cli.panels-native 核查 AppKit 连续两次取消、显示隐藏文件、重新打开目录与另存到不同目录。finder-3 验证 Finder 选中了实际配置与日志。增删扫描目录未移除目录内容。

service.direct temporal-cli.service-direct 1.8.1 的 PID 79199→79465，端口 50405–50407。重开后首个工作流事件与旧实例一致，UI 端口也返回页面。两次应用内启动均通过正式服务行，确认双登记、退出与端口回收。

service.transition temporal-cli.service-transition stop-3 对进程 94268 发送暂停。INT 停止等待 10 秒后保留选择、开关、原 PID 及监听，返回服务页仍可重试。没有把暂停当成结束。

EFFECT lifecycle temporal-cli.service-transition PID 94268 的启动时间与 TCP 57436–57438 在超时前后相同，仍显示原主控实例。恢复并重新停止后，已无进程、开关选中态、PID 登记和占用。

service.consumers temporal-cli.service-consumers 核对侧栏与组控交接，consumers-4 中按目标切换 16670→16776，托盘终止 16926。mcp-2 由请求版本单独控制 1.7.3 的 10551→10581，错误目标不得停止当前版本，也未覆盖另一项的页面偏好。

messages.error temporal-cli.messages-error 双语各两次真实占用错误。顶部只见一条对应语言的失败通知，关闭后仍在原页。错误未重复出现在服务行下方。

messages.lifetime temporal-cli.messages-lifetime 悬停 3.3 秒后仍可手动关，第二次移出自动收起。就绪后外部终止不反复显示上次启动错误，英中分别恢复 88379→88466、95575→95655。

installations.first temporal-cli.installations-first 新装后独立读回当前程序 app/temporal-cli/1.11.0/temporal。另用双版本验证失效偏好回落到 1.8.1，重开保留可用选择。无有效项时不伪造服务。

EFFECT install temporal-cli.installations-first 核对 temporal-cli-1.11.0.tar.gz 的实际发布成员 temporal。安装前没有该目录，回执与磁盘选择均对应 app/temporal-cli/1.11.0/temporal，未预置当前程序。

installations.coexist temporal-cli.installations-coexist 对应 temporal --version 的 version 后数字，仅识别独立 CLI。1.8.1 排在 1.7.3 前，同一实体的符号链接未增加探测。损坏项仍可诊断，修好后再扫出现正常行。

installations.path temporal-cli.installations-path Bash 和 Zsh 实际加载测试 HOME 下的配置，先 command -v 精确匹配 temporal 与 localtemporalcli，再执行版本检查。解除绑定后原程序和用户配置前缀仍在。

installations.rows temporal-cli.installations-rows 版本、路径、备注、环境、别名、服务、操作七列。常宽约 53 点行距，窄窗仍可达操作列。第一行的选中标记禁点，失效程序不能启动或加入环境。

versions.catalog temporal-cli.versions-catalog 对照 feeds 和真实行的复制地址。temporal-cli 本轮返回 12 行，首项 1.11.0，重复读取未改缓存时间。核对 temporalio/cli 的平台包、Temporal-CLI-V 行名和可执行路径，程序与主服务分开管理。

versions.change temporal-cli.versions-change 缓存与直接下载均由版本页发布 temporal-cli-1.11.0.tar.gz。对照 URL、回执、文件和刷新。两层取消及大小写错误不删除，精确输入 Force Delete 后只移除已核实目录，保留归档与 keep.txt。

static.initial temporal-cli.static-initial 实窗进度夹具使用同一行渲染器。281 点轨道在首帧及已有字节但未知总量时均无填充。未将大小未知显示为完成。

static.partial temporal-cli.static-partial progress-native 受控 25% 时可见填充 70.5 点，仍占原操作位置，另核完成态。真实传输用文件与发布回执复核，未假定公网进度恰停在 25%。

static.cancel temporal-cli.static-cancel mac-cancel-1 的 temporal-cli-1.11.0.tar.gz 经按版本取消接口中止，旧查询也返回 cancelled。无发布目录或残留暂存，缓存完整。另用损坏缓存取回新包并实际安装。原版行未提供独立取消按钮。

config.persist temporal-cli.config-persist 从完整版本创建 conf 与 .default，未选程序不请求空路径。原始 db-filename、headless=false 和注释经编辑器读回。核对默认与导入只改变编辑内容，修订及文件身份在保存时复核。

config.effective temporal-cli.config-effective 保存相同文本后 PID 仍为 16776。修改 http-port 后变为 16926，监听 60319→60436，另外两端口仍为 60318、60320。托盘停止后释放新旧地址。

logs.rotate temporal-cli.logs-rotate 页面只有 CLI 的 start-out，MCP 仍可枚举 start-error。实窗写入 new-line-追加，再轮转并替换。刷新后只看到 log-rotated。取消保留新内容，确认清空不影响旧文件和相邻日志。缺失与长行另查 LogReader。

tasks.owner temporal-cli.tasks-owner 核对离开并返回 1.11.0 行时观察同一安装。按版本保留传输，取消与状态均限定原目标。共享任务反例覆盖并发两行、重复提交和旧请求。

tasks.partial temporal-cli.tasks-partial 将已装程序移出再放回，按钮先回 Install 再回 Uninstall。缓存目录列表已被换成 0.0.1，页面仍按本地文件刷新当前版本，不另装一次。

cache.restart temporal-cli.cache-restart discovery-1 中主、次、异常三项调用数依次为 1/1/1、0/0/1、0/1/1、0/0/1、0/0/0。失败不跨进程缓存，替换仅使对应项失效。结果覆盖调用数，未推算整窗延迟。

wire.contract temporal-cli.wire-contract 交叉核对 temporal-cli 标准服务、配置与日志、ext.localReleases、指定版本取消及旧 downloadStatus。MCP 适配器拒绝非法版本与目录，旧代请求与注册隔离另查共享测试。

### 不适用范围

逐组核对正式入口、原版组件和可触发的命令。下列排除不覆盖另行列出的未验平台。

tool N/A 正式入口在服务治理侧栏。没有工具箱卡片或收藏。

dynamic N/A 页面为固定高度页签、表格及独立滚动编辑器。无按业务字段增减的嵌套表单。窗口断点和长内容另测。

batch N/A 每条版本任务有独立安装目标，文件工具一次只编辑一个文档。没有多输入合并导出。

database N/A start-dev 使用 dev.db，无数据库接管界面，重开实测同一工作流。

packages N/A 原版仅发布 Static，不查询 Homebrew 或 MacPorts。

upgrade N/A 没有包管理器升级预览，版本变更走独立的 Static 行。

sql N/A 没有 SQL 服务器配置节、维护连接或逻辑备份流程。

project N/A 不创建、运行或选择项目解释器。

dependency N/A CLI 直接运行 server start-dev。Server 的命名空间引导在 module.temporal 验收。

drawer N/A Temporal CLI 使用系统浏览器打开本地控制台，没有内嵌抽屉。

terminal N/A 没有包管理器 PTY，受监管的前台程序通过日志查看。

### 平台与复验边界

macOS arm64 以独立 HOME 和桌面数据根实测，含 AppKit 托盘停止。MCP 验到正常适配器与实际服务结果，未验证远程客户端传输。macOS 核了端口、响应与按钮，未用个人浏览器验收外开页面。未覆盖 Intel Mac 及全部历史数据变体。

[Linux](../evidence/linux/service-governance.md) 复查 arm64 来宾的离线程序集成与 GTK/X11 窗口。guest-final 离线进程 770。GTK 英中启动分别为 404、403，7233 运行，GIO 重复打开 8233 返回 HTTP 200，服务与网页归同一个进程。guest-pid 再测 675，两份登记和停止均通过。697 按相对路径复开原库。guest-sqlite 另验 716 使用相对路径打开原 dev.db，inode 不变。来宾没有安装系统帮助程序，启动时的 hosts 同步报错单列。未验在线安装、Wayland、系统托盘或真实用户 PATH。

[Windows](../evidence/windows/service-governance.md) 限 GNU x86_64 交叉检查、真实压缩包的宿主检验和模拟平台控制器。服务菜单对自定义目录只解除扫描绑定和备注。普通程序可定位，受管程序要求匹配确切目录与删除凭证。核对 GP05 时在固定原版检索 isLocal7Z，只有声明与读取，五个模块均不产出此类行。未将它作为实际可触发的随包删除。没有 Windows 实机、Job 回收、系统 PATH、原生菜单、安装器或桌面操作结论。

复核拆分后的 ZIP 读取与单个已知别名的边界、PID 登记身份、Windows PE 类型及平台条件。shared-prod 中核心、平台、共享库分别通过 143、74、13 项，另有核心和共享库各 1 项忽略。Windows 另查 pid-check 的 4 次交叉检查，win-zips-prod 在宿主通过两项。

### 原版数据与共享编辑器增补后审

2026-12-31，governance_edge_post。参见[独立增补后审](governance-existing-post.md)及[本轮实测](../evidence/macos/service-governance/existing.md)。复核 `temporal-cli.files` 的配置与开发服务输出。800 点窗口、16 号字时两者右侧均为 68 点。复查 TM4 及其余入口，公共服务新增方法无 CLI 调用点。扫描、独立安装、启动参数、日志通道和消费方保持原行为。本目标 6 项增补后审通过，保留原登记键。

### 双向审查摘要

PARITY module.temporal-cli temporal-cli.navigation governance_post APPROVED 599f320739f26e3a5009afdc105ff7a33a2b830cc8c5882cff81dc608dc76013

PARITY module.temporal-cli temporal-cli.discovery governance_post APPROVED 84f211b8ec02a340d22a528b81be3acb5b978535e5b021ca043bd4e5ccc28c0c

PARITY module.temporal-cli temporal-cli.files governance_post APPROVED f12fccca474ac023fffff0acf775a9fe9ae2b71bb5dc9143fa5bad488e5128d8

PARITY module.temporal-cli temporal-cli.sources governance_post APPROVED be874660628af60289cd53d6947e9d17ac14c36de113c904717f5a3643c8189b

PARITY module.temporal-cli TM4 governance_post APPROVED c1450ddbfdc9a40bf4e0e9a34d0424f6da8d4cacb17582289082442c24c1bf93

PARITY module.temporal-cli temporal-cli.consumers governance_post APPROVED f499829b461f64a0a82d0a5a5291b90d3b195edf97ce3e168df57834ddc9cb0d
