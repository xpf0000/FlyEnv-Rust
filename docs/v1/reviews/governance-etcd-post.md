# etcd 独立后审

2026-12-31，governance_post。审查目标为 module.etcd。独立后审结论为 APPROVED。通过范围仅限本文核实的 macOS 行为及保留差异。Linux 按实际证据列明，Windows 尚待桌面实测。

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f。核对这两个 Git 对象、已跟踪差异与未跟踪文件。依据[前审 G1–G11、E1–E2](governance-pre.md)、[双向计划](governance-plans-pre.md)、[平台 GP01–GP21](governance-platform-pre.md)和[进程补审](governance-exit-pre.md)，从注册、页面操作及 IPC 追到进程、目录、监听与实际使用方，再反查新增步骤。

[验收索引](../acceptance/module.etcd.json) · [逐项观测](../evidence/macos/service-governance/etcd/checks.md) · [正反断言](../evidence/macos/service-governance/etcd/parity.md) · [运行方法与原图](../evidence/macos/service-governance/README.md) · [共享影响](governance-shared-post.md)

### etcd 入口与成员数据

严格门禁首次发现六项来源大小写错误。对照原版 Git 树，前端目录为 Etcd，后端为 ETCD。已复核每项来源修正及去重，行为与证据未改。

- etcd.navigation 对照原版 Etcd/Module.ts 与 aside.vue。注册标签 Etcd 仍供统一消费者使用，侧栏与服务卡显示 etcd。公共 Aside 只对提供 asideLabel 的注册采取覆盖，未发现别的入口被统一改名。两个日志各自占一级页。
- etcd.discovery、etcd.sources、etcd.packages 对应 E1。查阅版本探测、静态发布和 Brew。解析 etcd 自己的版本行，拒绝把客户端版本当服务端。平台包层级提升后仍有 etcdctl 和 etcdutl。Windows 额外删除操作有身份边界。原版只有 Homebrew 配方，没有 tap 或 MacPorts 查询。
- etcd.files 与 etcd.server-lifecycle 对应 E2。ETCD/index.ts 以程序目录为工作目录传 --config-file。核对 settings、document、plan、storage 和 service。保留模板的通配原文和 127.0.0.1 通告，受管运行使用回环快照及已有单成员限制。由实际客户端连通、健康响应与同一 PID 的两个端口确认启动。
- Rust 继续按版本绑定成员和 WAL。增补前程序目录中的旧成员不能直接使用。增补后可按下文的原版归属证明原址接续。原程序卸载时不能顺带删除成员库。核对 etcd-test 中替代数据库、只读 WAL、旧成员分离、切换后回滚等反例。保留不可恢复时两个版本都不监听的真实失败。
- etcd.consumers 沿用 G8、G11。MCP 返回共享 etcd.yaml 和默认副本，日志按所选完整版本给出 start-out 与 start-error。页面与外部工具各自校验目标，非法版本未触发重启。

### 复核方法与保留差异

实机操作由实施人执行。我核对测试源、原始日志、截图和系统结果，未重新启动服务或窗口。下文短文件名来自本轮隔离目录 /tmp/fly-gov-5bf84，复现需按运行方法重新建根。复查 accept/etcd.probes1 的 10 条探针命令、直接输入摘要及退出结果。consumers-2 中 etcd 的保存流程没有走完，采用 consumers-3 完整段。

核对 windows.csv 中原版与新版图像摘要，重跑 check-governance-layouts.py。五个目标共 135 对，指定测点最大差 0.5 点，sRGB 单通道最大差 3。原版对照使用 Vue 真组件与受控 IPC。新版运行图使用实际程序。逐项查看空表、服务、菜单、版本、配置和日志，确认分组、工具栏和选择。指标不代表逐像素相同。

运行图中没有地球。启停状态仅改变当前行和侧栏开关。原版 Aside/Index.vue 按宽度小于 960 折叠，样式的 960 断点另管缩进。沿用[文件工具和面板规范](../evidence/macos/file-tools-and-panels.md)，查找与刷新位置、窗口按钮和宿主浮动入口仍有差异。

保留受管文件、程序身份、启动时的监听归属和删除保护。未授权目录不能按偏好直接接管。校验持续到实际执行，停止只面向监管对象，桌面 PID 文件不授权发信号。后审对照 ServiceStart.ts 和 Temporal/index.ts 发现原有空白登记会被误判，pid-red 已复现。修正后仅受检桌面空白标记按未登记处理，私有空白、异常文本、活进程、替换与链接保护仍在。pid-green 两例通过。原版隐藏已安装项时尝试停止。按照[现有显隐规则](../modules/module-visibility.md)，本次在隐藏模块、恢复、再隐藏分类期间仍为 PID 27168，真正退出才回收。

### 逐场景复核

core.entry etcd.core-entry 核对 release-1 与 release-direct-1 的首个业务断言。起始无安装、配置、预选。安装 3.7.5 后进入服务和配置，未靠点行或测试写入来设置当前版本。

EFFECT init etcd.core-entry 新安装后在配置页与磁盘上的 etcd.yaml 读到 etcd-flyenv-test，没有首屏初始化错误。程序与文档均在独立桌面根中产生。

core.failure etcd.core-failure 先占用 51175，两次启动均未误报成功。回连证实占位者仍在。释放后原行可启动，首次恢复 PID 为 85927。

core.scope etcd.core-scope 核对原版 Etcd/Module.ts、Index.vue、aside.vue 与 Rust 注册、专属 provider、公共面板、下载及控制链。来源为 Static 和 Homebrew。隔离根上的模拟和实际运行范围分列于下。

ui.frame etcd.ui-frame 核对 27 对完整窗口。800 点折叠、1200 和 1480 点展开。959 点侧栏 45，960 点恢复 280 并保留组内缩进，961 点取消额外缩进，手动折叠可返回。

EFFECT icon etcd.ui-frame 复核原始两个不同窗口及各自 SHA，按 2 倍图上的同一 68 像素选中行图标框重算可见范围，16×15 → 16×15.5 点。两侧图形完整，框内没有文字。

ui.controls etcd.ui-controls 空表仍有表头和目录、刷新。异常行的播放图形置灰，启动与环境操作不可用，路径控件带有对应错误提示。运行只增加对应行的停止和重启。顶部仍为自定义目录、刷新，未发现网页、数据目录编辑与 MacPorts。

ui.extras etcd.ui-extras 按原版页签、展开菜单和实际渲染核查。五个一级页，服务行无额外打开或卸载项，退出后无新增状态页脚。Windows 条件分支另列。

EFFECT menu etcd.ui-extras 核对 1200 点英文菜单原图、空表和菜单坐标。空表无入口，已装行从上至下 Add To PATH、Set Alias。点击进入对应操作，未出现 Open。

interaction.nested etcd.interaction-nested 从更多打开别名编辑并取消，另建 localetcd，重开再删除。备注提交会去首尾空白，Esc 放弃第二次修改，刷新仍见旧备注。版本身份改变后不沿用旧备注。

files.write etcd.files-write 在 panels-3 对照导入文本与 edited=中文=2 的两份导出内容。分别打开同目录、另一目录的目标读回。原件与导入源保持原字节，另点保存才更新受管文件。

files.collision etcd.files-collision 同名目标原有 existing=old，取消覆盖后仍在，第二次确认 Replace 才替换。修订过期不得覆盖另一份编辑。没有批量备份或转码选择。

panels.native etcd.panels-native 核查 AppKit 连续两次取消、显示隐藏文件、重新打开目录与另存到不同目录。finder-1 验证 Finder 选中了实际配置与日志。增删扫描目录未移除目录内容。

service.direct etcd.service-direct 3.7.1 先后使用 PID 85211 和 85384，健康响应及客户端 50990、成员 50991 均核对。两次之间用独立进程和 etcdctl 写入原库。两次应用内启动均通过正式服务行，确认双登记、退出与端口回收。

service.transition etcd.service-transition stop-1 对进程 89024 发送暂停。TERM 停止等待 10 秒后保留选择、开关、原 PID 及监听，返回服务页仍可重试。没有把暂停当成结束。

EFFECT lifecycle etcd.service-transition PID 89024 的启动时间与 TCP 56741–56742 在超时前后相同，仍显示原主控实例。恢复并重新停止后，已无进程、开关选中态、PID 登记和占用。

service.consumers etcd.service-consumers 核对侧栏与组控交接，consumers-3 中按目标切换 3442→3555，托盘终止 3698。mcp-2 由请求版本单独控制 3.6.14 的 9823→9981，错误目标不得停止当前版本，也未覆盖另一项的页面偏好。

messages.error etcd.messages-error 双语各两次真实占用错误。顶部只见一条对应语言的失败通知，关闭后仍在原页。错误未重复出现在服务行下方。

messages.lifetime etcd.messages-lifetime 悬停 3.3 秒后仍可手动关，第二次移出自动收起。就绪后外部终止不反复显示上次启动错误，英中分别恢复 85927→86052、89453→93093。

database.empty etcd.database-empty 由服务首次写出 profiles/3.7.1 下的 data/member/snap/db 和 WAL，测试预先没有放置成员库。

database.existing etcd.database-existing 应用退出后独立进程 85279 以同一成员启动。etcdctl 写入 /governance/reopen，停止后重开 85384 读回 retained。保留原成员与 WAL。

database.guard etcd.database-guard 检查重复端口、只读与被替换的 DB/WAL，失败没有将原成员当作空库。旧安装内含 default.etcd 时，移除不得连带删库。

installations.first etcd.installations-first 新装后独立读回当前程序 app/etcd/3.7.5/etcd。另用双版本验证失效偏好回落到 3.7.1，重开保留可用选择。无有效项时不伪造服务。

EFFECT install etcd.installations-first 核对 etcd-3.7.5.zip 的实际发布成员 etcd、etcdctl、etcdutl。安装前没有该目录，回执与磁盘选择均对应 app/etcd/3.7.5/etcd，未预置当前程序。

installations.coexist etcd.installations-coexist 对应 etcd --version 的 etcd Version 的服务端数字。3.7.1 排在 3.6.14 前，同一实体的符号链接未增加探测。损坏项仍可诊断，修好后再扫出现正常行。

installations.path etcd.installations-path Bash 和 Zsh 实际加载测试 HOME 下的配置，先 command -v 精确匹配 etcd 与 localetcd，再执行版本检查。解除绑定后原程序和用户配置前缀仍在。

installations.rows etcd.installations-rows 版本、路径、备注、环境、别名、服务、操作七列。常宽约 53 点行距，窄窗仍可达操作列。第一行的选中标记禁点，失效程序不能启动或加入环境。

versions.catalog etcd.versions-catalog 对照 feeds 和真实行的复制地址。etcd 本轮返回 3 行，首项 3.7.5，重复读取未改缓存时间。核对 etcd-io 的平台包与内层目录提升。Linux 真实内容为 tar.gz，桌面缓存名沿用 .zip。

versions.change etcd.versions-change 缓存与直接下载均由版本页发布 etcd-3.7.5.zip。对照 URL、回执、文件和刷新。两层取消及大小写错误不删除，精确输入 Force Delete 后只移除已核实目录，保留归档与 keep.txt。

static.initial etcd.static-initial 实窗进度夹具使用同一行渲染器。281 点轨道在首帧及已有字节但未知总量时均无填充。未将大小未知显示为完成。

static.partial etcd.static-partial progress-native 受控 25% 时可见填充 70.5 点，仍占原操作位置，另核完成态。真实传输用文件与发布回执复核，未假定公网进度恰停在 25%。

static.cancel etcd.static-cancel mac-cancel-1 的 etcd-3.7.5.zip 经按版本取消接口中止，旧查询也返回 cancelled。无发布目录或残留暂存，缓存完整。另用损坏缓存取回新包并实际安装。原版行未提供独立取消按钮。

packages.partial etcd.packages-partial 本模块查询单配方 etcd。共享 catalog 反例验证部分结果、普通失败及待信任项分开处理，未知状态不能执行安装，未把夹具的多行混合说成本模块现场返回。

packages.trust etcd.packages-trust 查阅 原版 fork/ETCD/index.ts 的 brewinfo 及包管理夹具，直接请求 etcd，没有 tap 写入、MacPorts 或额外搜索。复制的是短命令。取消卸载保留已装标记，确认后仅卸载目标公式。

upgrade.preview etcd.upgrade-preview 对照 core-final 的 upgrade 与共享 UI 用例。稳定版相同仍需判 revision，检查未链接、链接冲突、身份不明及操作后重读。没有对用户的 etcd 执行升级或清理。

config.persist etcd.config-persist 无选择时仍可打开共享 etcd.yaml。默认副本为 etcd.yaml.default。通配监听保留在模板，受管启动在单独快照限制回环。核对默认与导入只改变编辑内容，修订及文件身份在保存时复核。

config.effective etcd.config-effective 保存相同文本后 PID 仍为 3555。修改 listen-client-urls 后变为 3698，监听 58862→58945，peer 保留 58863。托盘停止后释放新旧地址。

logs.rotate etcd.logs-rotate 3.7.1 的 out 与 error 分别在两个一级页。实窗写入 new-line-追加，再轮转并替换。刷新后只看到 log-rotated。取消保留新内容，确认清空不影响旧文件和相邻日志。缺失与长行另查 LogReader。

tasks.owner etcd.tasks-owner 核对离开并返回 3.7.5 行时观察同一安装。按版本保留传输，取消与状态均限定原目标。共享任务反例覆盖并发两行、重复提交和旧请求。

tasks.partial etcd.tasks-partial 将已装程序移出再放回，按钮先回 Install 再回 Uninstall。缓存目录列表已被换成 0.0.1，页面仍按本地文件刷新当前版本，不另装一次。

terminal.session etcd.terminal-session pkg1 中使用真实 PTY 运行隔离管理器，隐藏后切页再回到任务，退出后重查 etcd。TerminalProviders 的同号句柄分别退出 17 与 0，结果未相互覆盖。

cache.restart etcd.cache-restart discovery-1 中主、次、异常三项调用数依次为 1/1/1、0/0/1、0/1/1、0/0/1、0/0/0。失败不跨进程缓存，替换仅使对应项失效。结果覆盖调用数，未推算整窗延迟。

wire.contract etcd.wire-contract 交叉核对 etcd 标准服务、配置与日志、ext.localReleases、指定版本取消及旧 downloadStatus。MCP 适配器拒绝非法版本与目录，旧代请求与注册隔离另查共享测试。

### 不适用范围

逐组核对正式入口、原版组件和可触发的命令。下列排除不覆盖另行列出的未验平台。

tool N/A 正式入口在服务治理侧栏。没有工具箱卡片或收藏。

dynamic N/A 页面为固定高度页签、表格及独立滚动编辑器。无按业务字段增减的嵌套表单。窗口断点和长内容另测。

batch N/A 每条版本任务有独立安装目标，文件工具一次只编辑一个文档。没有多输入合并导出。

sql N/A 没有 SQL 服务器配置节、维护连接或逻辑备份流程。

project N/A 不创建、运行或选择项目解释器。

dependency N/A 该服务可独立启动，不从另一服务的已装列表选取启动依赖。

drawer N/A etcd 不提供内置或外部网页入口。

### 平台与复验边界

macOS arm64 以独立 HOME 和桌面数据根实测，含 AppKit 托盘停止。MCP 验到正常适配器与实际服务结果，未验证远程客户端传输。包管理器用隔离命令夹具与真实 PTY，没有向本机写入系统软件包。未覆盖 Intel Mac 及全部历史数据变体。

[Linux](../evidence/linux/service-governance.md) 复查 arm64 来宾的离线程序集成与 GTK/X11 窗口。guest-final 离线进程 663。GTK 英中启动分别为 398、395，均监听 2379 并停止，运行图不含网页工具。guest-pid 再测 550，两份登记和停止均通过。来宾没有安装系统帮助程序，启动时的 hosts 同步报错单列。未验在线安装、Wayland、系统托盘或真实用户 PATH。

[Windows](../evidence/windows/service-governance.md) 限 GNU x86_64 交叉检查、真实压缩包的宿主检验和模拟平台控制器。服务菜单对自定义目录只解除扫描绑定和备注。普通程序可定位，受管程序要求匹配确切目录与删除凭证。核对 GP05 时在固定原版检索 isLocal7Z，只有声明与读取，五个模块均不产出此类行。未将它作为实际可触发的随包删除。没有 Windows 实机、Job 回收、系统 PATH、原生菜单、安装器或桌面操作结论。

复核拆分后的 ZIP 读取与单个已知别名的边界、PID 登记身份、Windows PE 类型及平台条件。shared-prod 中核心、平台、共享库分别通过 143、74、13 项，另有核心和共享库各 1 项忽略。Windows 另查 pid-check 的 4 次交叉检查，win-zips-prod 在宿主通过两项。

### 增补后审 · 原版默认成员

2026-12-31，governance_post。对照[前审](governance-legacy-pre.md)与[实测记录](../evidence/macos/service-governance/legacy.md)核实通过。复算增补前 294 个改动文件的清单 SHA-256 为 `42a381fa1453fda12263925d00b14c1b5fe7c823af89731964c26436e51ef272`。其他路径按上述 Rust 起点比较。增补日志以 `/tmp/fly-gov-legacy-VUngzB9B` 为根。实机操作由实施人完成，我复查代码、自动化断言、原图和原始记录。

- **etcd.server-lifecycle、etcd.files**。复读原版 ETCD/index.ts、Etcd/Config.vue 和 ServiceStart.ts。原版默认工作目录为程序目录，YAML 没有指定数据和 WAL 路径。此前只要存在同名成员就提示显式导入。现在仅在同一正式桌面运行根、程序已核验且配置和版本对应时，才允许接续 `app/etcd/<版本>/<名称>.etcd`。临时运行配置仍限回环，继续使用原 member/wal。首次要求最近一个完整进程的参数、版本、路径、监听、就绪与正常退出可连成同一次启动。拒绝拼接旧日志和新片段。显式外部路径、已有私有成员及无法确认的来源仍受保护。
- **首次登记**。核对 plan、service、legacy、history、store、storage。预检检查目录和单链接文件，停机时另试 DB、WAL 锁。两份 bbolt 元页均校验根页、空闲页和已分配页上界。WAL 检查段名、前三帧的类型、长度与填充，区分建段快照和轮换状态。读取范围有限，未重放 WAL、校验全部内容或修复损坏。现有成员的身份记录在宿主私有 profiles 下，旧库内部不放标记。两路归属与健康通过后，原子发布守卫再次核对计划，已登记后允许清空日志。
- **后审发现及回归**。早期代码在启动后换入同版程序仍可登记，预检也会放过只剩元页和仅余开头两帧的文件。核实最终 require_current 紧邻 start_group，发布前再次检查。swap-final 捕获真正换包，确认两处 PID、端口和回执均未保留。未刷新重试提示程序变化，刷新后因最后启动不再是完整的原版记录而拒绝。未沿用 race-green 未完成的重试结论。若首启追加日志而未登记，仍需可核验的完整原版启停记录或恢复有效归属证明。
- **database.existing 与 database.guard**。latest3-7 先由原版启动方式写入 retained，再由应用 PID 567、1058 在 51877 和 51878 读取。latest3-6 对应 3005、4279 和 51960、51961。清输出、关窗再开后，文件身份、原键及 YAML 与模板均按断言保留。两张整窗原图与归档字节相同，运行行分别为 3.7.1 和 3.6.14。拒绝错误版本、后续残缺记录、外部占位、单独锁库或锁 WAL、头部清零、换库、链接、同一 inode 截断、移走成员和篡改或丢失回执。恢复样本后可重开。
- **etcd.sources、etcd.packages、etcd.discovery、etcd.consumers**。核对注册新增私有模块引用、服务控制与移除路径。安装来源、扫描和包管理调用没有新增步骤。运行中确认 Force Delete 仍先受成员保护，未停原服务或删除数据。首次隔离夹具还出现资料目录冲突，采用 isolated2 的独立私有根复测。能扫描到原程序仍不能取得其成员。etcd-service-prod 另验私有成员切换、换库与恢复。六项签章重新核实，导航签章未变。

首轮增补实测限 macOS arm64。两份真实停机样本仅只读预检，写库和损坏反例使用独立临时样本。unit-prod 中 17 个库测试、1 个普通安装测试和另行指定的停机预检通过。首轮交叉检查覆盖 Linux arm64 与 Windows x64，后续 Linux 运行见下文。Windows 普通盘符或 UNC 表示只由已验证路径转换，未从日志解析并执行路径，未获该平台实机旧库结论。

### Linux 旧成员补验

2026-12-31，governance_post。补审通过 etcd.server-lifecycle。核对[Linux 记录](../evidence/linux/service-governance-legacy.md)、开发手册、两个模块的台账、来宾脚本、legacy_linux.rs 和 probe-linux4.log。复算五个测试归档的 SHA-256，与脚本和记录一致。三份来宾可执行文件均为 AArch64 ELF。vfkit 来宾运行 Debian arm64，仅启用回环，以 UID 1000 使用默认桌面根，未挂载宿主目录。

两版均在程序目录启动原服务，用 etcdctl 写入 /governance/reopen 后正常退出。五项单测通过，另行执行了两个版本的只读预检。通过 flock --fcntl 独占 WAL 时，两版各自从 StartVersion 收到 inUse，确认未创建归属回执。释放后分别读回 retained，正常停止并清空输出日志。重新构建模块后再读一次，3.7.1 进程为 214、238，3.6.14 为 269、293。四次读取均核对成员目录、DB 及 WAL 目录的 inode，停止后保留回执。

首轮缺 libzstd，后一次未确认就绪。前两份失败记录未用作通过依据。采用完整依赖后的第四次来宾记录以 rc=0 结束。新增验证覆盖 Linux 模块控制和实际存储，未重测桌面点击、卸载或 Windows。

### 原版数据与共享编辑器增补后审

2026-12-31，governance_edge_post。参见[独立增补后审](governance-existing-post.md)及[本轮实测](../evidence/macos/service-governance/existing.md)。复核 `etcd.files` 的配置、普通日志和错误日志。1200 点初始窗口、16 号字时三者右侧均为 85 点。字号与尺寸反例覆盖 48、128 点。复核其余六项，原版成员识别、服务、扫描、版本来源、终端和入口仍走本目标原路径。新增中断方法无 etcd 调用点。本目标 7 项增补后审通过，保留原登记键。

### 双向审查摘要

PARITY module.etcd etcd.server-lifecycle governance_post APPROVED 464a024631b2d30b78c8bb2dff91be26acd5084c6e6888195b78cdd8df9dcbf0

PARITY module.etcd etcd.consumers governance_post APPROVED e157d5a36cdf63554d812b0958fdcbf3f26d1c970b0c435a0c4f09c675ba6441

PARITY module.etcd etcd.navigation governance_post APPROVED 8002d9d1a37f4ed13ba92691a964f987fd69664ae3e869967535281bdc7fffd9

PARITY module.etcd etcd.discovery governance_post APPROVED 57ff6e284477559ce45bb56fd37de4961ad3a9b584ffeb2bfbd17dccad815baa

PARITY module.etcd etcd.files governance_post APPROVED d2bb83cd75ad47f757e6119a816281ecec84d76a652134fb217aaa8a2f67f3be

PARITY module.etcd etcd.sources governance_post APPROVED d7fe371272f4933879b399f1768e64b1a6eabcdd49d016663ca74b45e515329a

PARITY module.etcd etcd.packages governance_post APPROVED 19ba97e89066eb4dde975163837e60ca52165bf2ebc667f8a86dee0a9a0b1a29
