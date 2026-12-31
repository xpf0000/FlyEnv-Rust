# R-Nacos 独立后审

2026-12-31，governance_post。审查目标为 module.rnacos。独立后审结论为 APPROVED。通过范围仅限本文核实的 macOS 行为及保留差异。Linux 按实际证据列明，Windows 尚待桌面实测。

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f。核对这两个 Git 对象、已跟踪差异与未跟踪文件。依据[前审 G1–G11、R1–R3](governance-pre.md)、[双向计划](governance-plans-pre.md)、[平台 GP01–GP21](governance-platform-pre.md)和[进程补审](governance-exit-pre.md)，从注册、页面操作及 IPC 追到进程、目录、监听与实际使用方，再反查新增步骤。

[验收索引](../acceptance/module.rnacos.json) · [逐项观测](../evidence/macos/service-governance/rnacos/checks.md) · [正反断言](../evidence/macos/service-governance/rnacos/parity.md) · [运行方法与原图](../evidence/macos/service-governance/README.md) · [共享影响](governance-shared-post.md)

### R-Nacos 入口与两种配置来源

- rnacos.navigation、rnacos.discovery、rnacos.sources 与 rnacos.packages 对应 R1。原版 Rnacos 的 Module.ts、aside.vue、Index.vue 和 fork 的版本查询区分 r-nacos 与 rnacos。核对应用 ID、发布名、执行文件及探测命令。侧栏保持长字标，运行时显示回环控制台链接。仅此模块把 r-nacos/r-nacos 作为配方查询的前置 tap。
- rnacos.files 与 rnacos.server-lifecycle 对应 R2。对照 fork、document、settings 与 service。首次直接启动不在用户目录写 rnacos.env，-e 使用私有快照。整行去空格，再按首个等号分割，保留值内等号及重复键的最后值。强制覆盖 RNACOS_DATA_DIR，延续环境变量保护。等待至少 1.5 秒，另验监听与就绪响应。
- rnacos.web 对应 R3。对照 b303f14f、已删除的 service-web-panel-test 与当前 plan.rs。编辑和启动读取 .env，点击另读 rnacos.conf 首个匹配项的值并支持引号，缺省 10848。核对 rnacos-2 的真实进程 65722。先用控制台 56518，再设首项为同一进程的 HTTP 56516，最后设外部占用值时回到 56518。不同安装的请求不能利用当前实例打开页面。
- rnacos.consumers 对照 MCP 的 R-Nacos Env 和 rnacos-*.log 枚举，含额外 rnacos-manual.log。UI 两路日志按当前版本固定。切换时先确认旧实例结束，三端口与数据身份分别核查。
- 0.7.10 测了发现及禁止监听的沙盒。该版本忽略主机变量，不能据此推断它会遵守回环限制。真换版采用 0.8.9 与 0.8.6。

### 复核方法与保留差异

实机操作由实施人执行。我核对测试源、原始日志、截图和系统结果，未重新启动服务或窗口。下文短文件名来自本轮隔离目录 /tmp/fly-gov-5bf84，复现需按运行方法重新建根。复查 accept/rnacos.probes1 的 10 条探针命令、直接输入摘要及退出结果。consumers-3 中 R-Nacos 未完成，采用 consumers-4。

核对 windows.csv 中原版与新版图像摘要，重跑 check-governance-layouts.py。五个目标共 135 对，指定测点最大差 0.5 点，sRGB 单通道最大差 3。原版对照使用 Vue 真组件与受控 IPC。新版运行图使用实际程序。逐项查看空表、服务、菜单、版本、配置和日志，确认分组、工具栏和选择。指标不代表逐像素相同。

另按 live4 的已记录坐标复测运行图，三种宽度均为 32×32 点点击框。用 G−R 大于 24、G−B 大于 12 识别地球，绿色像素在框内两轴均落于 [8,24) 点，居中。图标资源为 20 点，墨迹为 16 点。原版 Aside/Index.vue 按宽度小于 960 折叠，样式的 960 断点另管缩进。沿用[文件工具和面板规范](../evidence/macos/file-tools-and-panels.md)，查找与刷新位置、窗口按钮和宿主浮动入口仍有差异。

保留受管文件、程序身份、启动时的监听归属和删除保护。未授权目录不能按偏好直接接管。校验持续到实际执行，停止只面向监管对象，桌面 PID 文件不授权发信号。后审对照 ServiceStart.ts 和 Temporal/index.ts 发现原有空白登记会被误判，pid-red 已复现。修正后仅受检桌面空白标记按未登记处理，私有空白、异常文本、活进程、替换与链接保护仍在。pid-green 两例通过。原版隐藏已安装项时尝试停止。按照[现有显隐规则](../modules/module-visibility.md)，本次在隐藏模块、恢复、再隐藏分类期间仍为 PID 27705，真正退出才回收。

原版 macOS 的 binXattrFix 由新建文件、按条目写入数据和设置可执行位替代。xattr-2 中测试属性保留在缓存包，程序为 0755 且不含此标记。没有递归处理外部程序或改动系统隔离标记。

### 逐场景复核

core.entry rnacos.core-entry 核对 release-1 与 release-direct-1 的首个业务断言。起始无安装、配置、预选。安装 0.8.10 后进入服务和配置，未靠点行或测试写入来设置当前版本。

EFFECT init rnacos.core-entry 新安装后在配置页与磁盘上的 rnacos.env 读到 RNACOS_DATA_DIR，没有首屏初始化错误。程序与文档均在独立桌面根中产生。

core.failure rnacos.core-failure 先占用 51266，两次启动均未误报成功。回连证实占位者仍在。释放后原行可启动，首次恢复 PID 为 86302。

core.scope rnacos.core-scope 核对原版 Rnacos/Module.ts、Index.vue、aside.vue 与 Rust 注册、专属 provider、公共面板、下载及控制链。来源为 Static 和 Homebrew。隔离根上的模拟和实际运行范围分列于下。

ui.frame rnacos.ui-frame 核对 27 对完整窗口。800 点折叠、1200 和 1480 点展开。959 点侧栏 45，960 点恢复 280 并保留组内缩进，961 点取消额外缩进，手动折叠可返回。

EFFECT icon rnacos.ui-frame 复核原始两个不同窗口及各自 SHA，按 2 倍图上的同一 68 像素选中行图标框重算可见范围，28×5 → 28×5 点。横向字标两端都可见，没有裁成方形。

ui.controls rnacos.ui-controls 空表仍有表头和目录、刷新。异常行的播放图形置灰，启动与环境操作不可用，路径控件带有对应错误提示。页内运行行显示控制台。日志页内部有 Log、Error Log 两项，错误日志没有挤入一级导航。

ui.extras rnacos.ui-extras 按原版页签、展开菜单和实际渲染核查。四个一级页，服务行无额外打开或卸载项，退出后无新增状态页脚。Windows 条件分支另列。

EFFECT menu rnacos.ui-extras 核对 1200 点英文菜单原图、空表和菜单坐标。空表无入口，已装行从上至下 Add To PATH、Set Alias。点击进入对应操作，未出现 Open。

interaction.nested rnacos.interaction-nested 从更多打开别名编辑并取消，另建 localrnacos，重开再删除。备注提交会去首尾空白，Esc 放弃第二次修改，刷新仍见旧备注。版本身份改变后不沿用旧备注。

files.write rnacos.files-write 在 panels-3 对照导入文本与 edited=中文=2 的两份导出内容。分别打开同目录、另一目录的目标读回。原件与导入源保持原字节，另点保存才更新受管文件。

files.collision rnacos.files-collision 同名目标原有 existing=old，取消覆盖后仍在，第二次确认 Replace 才替换。修订过期不得覆盖另一份编辑。没有批量备份或转码选择。

panels.native rnacos.panels-native 核查 AppKit 连续两次取消、显示隐藏文件、重新打开目录与另存到不同目录。finder-1 验证 Finder 选中了实际配置与日志。增删扫描目录未移除目录内容。

service.direct rnacos.service-direct 0.8.6 的 PID 84883→85029，HTTP、gRPC、控制台分别为 50938、50939、50940。DEFAULT_GROUP 的记录在应用重开后仍能读回。两次应用内启动均通过正式服务行，确认双登记、退出与端口回收。

service.transition rnacos.service-transition stop-1 对进程 89420 发送暂停。INT 停止等待 10 秒后保留选择、开关、原 PID 及监听，返回服务页仍可重试。没有把暂停当成结束。

EFFECT lifecycle rnacos.service-transition PID 89420 的启动时间与 TCP 56777–56779 在超时前后相同，仍显示原主控实例。恢复并重新停止后，已无进程、开关选中态、PID 登记和占用。

service.consumers rnacos.service-consumers 核对侧栏与组控交接，consumers-4 中按目标切换 10748→10831，托盘终止 10976。mcp-2 由请求版本单独控制 0.8.6 的 10081→10111，错误目标不得停止当前版本，也未覆盖另一项的页面偏好。

messages.error rnacos.messages-error 双语各两次真实占用错误。顶部只见一条对应语言的失败通知，关闭后仍在原页。错误未重复出现在服务行下方。

messages.lifetime rnacos.messages-lifetime 悬停 3.3 秒后仍可手动关，第二次移出自动收起。就绪后外部终止不反复显示上次启动错误，英中分别恢复 86302→86388、93310→93380。

installations.first rnacos.installations-first 新装后独立读回当前程序 app/rnacos/0.8.10/rnacos。另用双版本验证失效偏好回落到 0.8.6，重开保留可用选择。无有效项时不伪造服务。

EFFECT install rnacos.installations-first 核对 rnacos-0.8.10.tgz 的实际发布成员 rnacos。安装前没有该目录，回执与磁盘选择均对应 app/rnacos/0.8.10/rnacos，未预置当前程序。

installations.coexist rnacos.installations-coexist 对应 rnacos --version 的 大小写与可选 v，Cellar 关键字为 r-nacos。0.8.6 排在 0.7.10 前，同一实体的符号链接未增加探测。损坏项仍可诊断，修好后再扫出现正常行。

installations.path rnacos.installations-path Bash 和 Zsh 实际加载测试 HOME 下的配置，先 command -v 精确匹配 rnacos 与 localrnacos，再执行版本检查。解除绑定后原程序和用户配置前缀仍在。

installations.rows rnacos.installations-rows 版本、路径、备注、环境、别名、服务、操作七列。常宽约 53 点行距，窄窗仍可达操作列。第一行的选中标记禁点，失效程序不能启动或加入环境。

versions.catalog rnacos.versions-catalog 对照 feeds 和真实行的复制地址。r-nacos 本轮返回 4 行，首项 0.8.10，重复读取未改缓存时间。核对 R-Nacos-V 行名与 nacos-group/r-nacos 的平台归档，缓存扩展名为 tgz。

versions.change rnacos.versions-change 缓存与直接下载均由版本页发布 rnacos-0.8.10.tgz。对照 URL、回执、文件和刷新。两层取消及大小写错误不删除，精确输入 Force Delete 后只移除已核实目录，保留归档与 keep.txt。

static.initial rnacos.static-initial 实窗进度夹具使用同一行渲染器。281 点轨道在首帧及已有字节但未知总量时均无填充。未将大小未知显示为完成。

static.partial rnacos.static-partial progress-native 受控 25% 时可见填充 70.5 点，仍占原操作位置，另核完成态。真实传输用文件与发布回执复核，未假定公网进度恰停在 25%。

static.cancel rnacos.static-cancel mac-cancel-1 的 rnacos-0.8.10.tgz 经按版本取消接口中止，旧查询也返回 cancelled。无发布目录或残留暂存，缓存完整。另用损坏缓存取回新包并实际安装。原版行未提供独立取消按钮。

packages.partial rnacos.packages-partial 本模块查询单配方 r-nacos。共享 catalog 反例验证部分结果、普通失败及待信任项分开处理，未知状态不能执行安装，未把夹具的多行混合说成本模块现场返回。

packages.trust rnacos.packages-trust 原版 fork/Rnacos/index.ts 要先检查 r-nacos/r-nacos 再查 r-nacos。缺失且拒绝时没有 tap 写入或后续配方查询，确认后只写一次，随即载入行。取消卸载仍可见安装，确认只处理该配方。

upgrade.preview rnacos.upgrade-preview 对照 core-final 的 upgrade 与共享 UI 用例。稳定版相同仍需判 revision，检查未链接、链接冲突、身份不明及操作后重读。没有对用户的 r-nacos 执行升级或清理。

config.persist rnacos.config-persist 未安装也可打开 rnacos.env。首次生成按语言写实际数据目录，恢复默认读取独立模板。启动入口本身不提前创建该文档。核对默认与导入只改变编辑内容，修订及文件身份在保存时复核。

config.effective rnacos.config-effective 保存相同文本后 PID 仍为 10831。修改 RNACOS_HTTP_PORT 后变为 10976，监听 59640→59930，另外两端口仍为 59641、59642。托盘停止后释放新旧地址。

logs.rotate rnacos.logs-rotate 0.8.6 的 out 和 error 在同一日志页切换。实窗写入 new-line-追加，再轮转并替换。刷新后只看到 log-rotated。取消保留新内容，确认清空不影响旧文件和相邻日志。缺失与长行另查 LogReader。

tasks.owner rnacos.tasks-owner 核对离开并返回 0.8.10 行时观察同一安装。按版本保留传输，取消与状态均限定原目标。共享任务反例覆盖并发两行、重复提交和旧请求。

tasks.partial rnacos.tasks-partial 将已装程序移出再放回，按钮先回 Install 再回 Uninstall。缓存目录列表已被换成 0.0.1，页面仍按本地文件刷新当前版本，不另装一次。

terminal.session rnacos.terminal-session pkg3 中使用真实 PTY 运行隔离管理器，隐藏后切页再回到任务，退出后重查 r-nacos。TerminalProviders 的同号句柄分别退出 17 与 0，结果未相互覆盖。

cache.restart rnacos.cache-restart discovery-1 中主、次、异常三项调用数依次为 1/1/1、0/0/1、0/1/1、0/0/1、0/0/0。失败不跨进程缓存，替换仅使对应项失效。结果覆盖调用数，未推算整窗延迟。

wire.contract rnacos.wire-contract 交叉核对 rnacos 标准服务、配置与日志、ext.localReleases、指定版本取消及旧 downloadStatus。MCP 适配器拒绝非法版本与目录，旧代请求与注册隔离另查共享测试。

### 不适用范围

逐组核对正式入口、原版组件和可触发的命令。下列排除不覆盖另行列出的未验平台。

tool N/A 正式入口在服务治理侧栏。没有工具箱卡片或收藏。

dynamic N/A 页面为固定高度页签、表格及独立滚动编辑器。无按业务字段增减的嵌套表单。窗口断点和长内容另测。

batch N/A 每条版本任务有独立安装目标，文件工具一次只编辑一个文档。没有多输入合并导出。

database N/A R-Nacos 固定使用服务数据目录。无数据库注册或接管界面，配置跨进程保存单独实测。

sql N/A 没有 SQL 服务器配置节、维护连接或逻辑备份流程。

project N/A 不创建、运行或选择项目解释器。

dependency N/A 该服务可独立启动，不从另一服务的已装列表选取启动依赖。

drawer N/A R-Nacos 使用系统浏览器打开本地控制台，没有内嵌抽屉。

### 平台与复验边界

macOS arm64 以独立 HOME 和桌面数据根实测，含 AppKit 托盘停止。MCP 验到正常适配器与实际服务结果，未验证远程客户端传输。包管理器用隔离命令夹具与真实 PTY，没有向本机写入系统软件包。macOS 核了端口、响应与按钮，未用个人浏览器验收外开页面。未覆盖 Intel Mac 及全部历史数据变体。

[Linux](../evidence/linux/service-governance.md) 复查 arm64 来宾的离线程序集成与 GTK/X11 窗口。guest-final 离线进程 686。GTK 英中启动分别为 404、394，服务端口 8848。GIO 重复打开 10848/rnacos/，响应 302。没有把重定向记作已登录。guest-pid 再测 572，两份登记和停止均通过。来宾没有安装系统帮助程序，启动时的 hosts 同步报错单列。未验在线安装、Wayland、系统托盘或真实用户 PATH。

[Windows](../evidence/windows/service-governance.md) 限 GNU x86_64 交叉检查、真实压缩包的宿主检验和模拟平台控制器。服务菜单对自定义目录只解除扫描绑定和备注。普通程序可定位，受管程序要求匹配确切目录与删除凭证。核对 GP05 时在固定原版检索 isLocal7Z，只有声明与读取，五个模块均不产出此类行。未将它作为实际可触发的随包删除。没有 Windows 实机、Job 回收、系统 PATH、原生菜单、安装器或桌面操作结论。

复核拆分后的 ZIP 读取与单个已知别名的边界、PID 登记身份、Windows PE 类型及平台条件。shared-prod 中核心、平台、共享库分别通过 143、74、13 项，另有核心和共享库各 1 项忽略。Windows 另查 pid-check 的 4 次交叉检查，win-zips-prod 在宿主通过两项。

### 原版数据与共享编辑器增补后审

2026-12-31，governance_edge_post。参见[独立增补后审](governance-existing-post.md)及[本轮实测](../evidence/macos/service-governance/existing.md)。复核 `rnacos.server-lifecycle`、`rnacos.files`、`rnacos.web` 与 `rnacos.consumers`。首次接续在核对同一目录和索引、分段、锁、启动记录、监听与健康响应后，先创建本次 PID 文件，后登记旧库。反测同号外来文件、截断、换文件及清历史后重开。macOS 实窗跨版为 0.8.6 与 0.8.9。0.7.10 的单次健康探测及 0.8.6 接续在仅回环的 Linux 来宾验证。普通日志与错误日志共用配置页宽度算法。导航、扫描、来源及包管理器无新增业务动作。本目标 8 项增补后审通过，保留原登记键。

### 双向审查摘要

PARITY module.rnacos rnacos.server-lifecycle governance_post APPROVED 6918541db4e7d259d16234ffb6763ba21eb1583e381c3ce8732949d1e179a5f6

PARITY module.rnacos rnacos.web governance_post APPROVED b5ed95a6b9fb307237533fe8c47a856538c6eb6398cde9f8c69cceee01e904d6

PARITY module.rnacos rnacos.consumers governance_post APPROVED c28d32d93c0374e986adf129f0f732f34fad198601a937638bec2906b9607d61

PARITY module.rnacos rnacos.navigation governance_post APPROVED 8263c35fd0d0c53cb343b414eaca915548c53b30380103180c620dbadbfd62c0

PARITY module.rnacos rnacos.discovery governance_post APPROVED 6e3b1938852f47e63f4510659440e892d11ac90693f5fd1cde5605b5827bb93a

PARITY module.rnacos rnacos.files governance_post APPROVED 1b5749ab29fb22c388d0db8a09c0327d37a37a4615bb0025ebdc5bf928d116d9

PARITY module.rnacos rnacos.sources governance_post APPROVED b465d166024c72b6daed7496f45c1880b9802aba01baec24e6d0de7dcc123007

PARITY module.rnacos rnacos.packages governance_post APPROVED 6895150771a0778da3a7b636fa5ea4285b76ebea5cf91dda7d12dfaa029a28a6
