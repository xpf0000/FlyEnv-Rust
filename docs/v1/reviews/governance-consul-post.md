# Consul 独立后审

2026-12-31，governance_post。审查目标为 module.consul。独立后审结论为 APPROVED。通过范围仅限本文核实的 macOS 行为及保留差异。Linux 按实际证据列明，Windows 尚待桌面实测。

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f。核对这两个 Git 对象、已跟踪差异与未跟踪文件。依据[前审 G1–G11、C1–C4](governance-pre.md)、[双向计划](governance-plans-pre.md)、[平台 GP01–GP21](governance-platform-pre.md)和[进程补审](governance-exit-pre.md)，从注册、页面操作及 IPC 追到进程、目录、监听与实际使用方，再反查新增步骤。

[验收索引](../acceptance/module.consul.json) · [逐项观测](../evidence/macos/service-governance/consul/checks.md) · [正反断言](../evidence/macos/service-governance/consul/parity.md) · [运行方法与原图](../evidence/macos/service-governance/README.md) · [共享影响](governance-shared-post.md)

### Consul 入口与数据

从原版 Consul 的 Module.ts、Index.vue、setup.ts 到 fork 的 Consul、ServiceStart，再反向核对 Rust 的 Module.tsx、catalog、document、plan、service、storage 和 MCP 适配器。

- consul.navigation 与 consul.discovery 对应 C1。服务工具仅在有运行版本时出现。版本按钮只显示当前项，启动另一行来换版。按实际程序定位版本，沿用 817241a3 的成功探测缓存。
- consul.files 与 consul.web 对应 C3、C4。按主版本取 JSON 和默认副本，日志独立共用。对照 34b874db 和旧 service-web-panel-test，点击重读 ports.http 并打开回环 /ui/，无有效值退至 8500。Rust 起点也直接读此值，用户手改配置尚未重启时，页面端口可能与当前监听不同。确认没有给点击添加启动依赖。
- 292a6cb0 及旧 postgresql-pgadmin4-test 中的目录回归均指向请求项。桌面按 bin 记录目录，正在运行时的选择只影响下次启动。取消保留 PID 与路径，另一个版本启动时由其自身的选择决定目录。导入目录缺原有授权时保留单独的选择入口。原版 MCP 按默认目录启动，测试核对 node-id 只落默认目录且原桌面目录保持空白。
- consul.server-lifecycle 与 consul.consumers 对应 C3、C4、G8、G11。保留单机、回环及数据目录检查，原版首选本机 IP 的网络可达性不在这里恢复。先检查绑定和日志，再启 agent，确认监听和 leader。核对 1e1782a4、consul-stop-test.ts 以及 consul-test 中 16 秒延迟、替换程序、损坏 Raft、恢复失败和重开结果。
- consul.sources 与 consul.packages 对应 C1、C2 的三种来源。原版按行 URL 下载，原有受信来源、权限、路径归属和移除凭证仍生效。MacPorts 版本判断按描述和真实程序，不靠安装命令返回码。

### 复核方法与保留差异

实机操作由实施人执行。我核对测试源、原始日志、截图和系统结果，未重新启动服务或窗口。下文短文件名来自本轮隔离目录 /tmp/fly-gov-5bf84，复现需按运行方法重新建根。复查 accept/consul.probes1 的 10 条探针命令、直接输入摘要及退出结果。consumers-2 只采信已完成的 Consul 段，后续 etcd 另跑。

核对 windows.csv 中原版与新版图像摘要，重跑 check-governance-layouts.py。五个目标共 135 对，指定测点最大差 0.5 点，sRGB 单通道最大差 3。原版对照使用 Vue 真组件与受控 IPC。新版运行图使用实际程序。逐项查看空表、服务、菜单、版本、配置和日志，确认分组、工具栏和选择。指标不代表逐像素相同。

另按 live4 的已记录坐标复测运行图，三种宽度均为 32×32 点点击框。用 G−R 大于 24、G−B 大于 12 识别地球，绿色像素在框内两轴均落于 [8,24) 点，居中。图标资源为 20 点，墨迹为 16 点。原版 Aside/Index.vue 按宽度小于 960 折叠，样式的 960 断点另管缩进。沿用[文件工具和面板规范](../evidence/macos/file-tools-and-panels.md)，查找与刷新位置、窗口按钮和宿主浮动入口仍有差异。

保留受管文件、程序身份、启动时的监听归属和删除保护。未授权目录不能按偏好直接接管。校验持续到实际执行，停止只面向监管对象，桌面 PID 文件不授权发信号。后审对照 ServiceStart.ts 和 Temporal/index.ts 发现原有空白登记会被误判，pid-red 已复现。修正后仅受检桌面空白标记按未登记处理，私有空白、异常文本、活进程、替换与链接保护仍在。pid-green 两例通过。原版隐藏已安装项时尝试停止。按照[现有显隐规则](../modules/module-visibility.md)，本次在隐藏模块、恢复、再隐藏分类期间仍为 PID 26548，真正退出才回收。

### 逐场景复核

core.entry consul.core-entry 核对 release-1 与 release-direct-1 的首个业务断言。起始无安装、配置、预选。安装 2.1.1 后进入服务和配置，未靠点行或测试写入来设置当前版本。

EFFECT init consul.core-entry 新安装后在配置页与磁盘上的 consul-2.json 读到 bootstrap_expect，没有首屏初始化错误。程序与文档均在独立桌面根中产生。

core.failure consul.core-failure 先占用 51305，两次启动均未误报成功。回连证实占位者仍在。释放后原行可启动，首次恢复 PID 为 86654。

core.scope consul.core-scope 核对原版 Consul/Module.ts、Index.vue、aside.vue 与 Rust 注册、专属 provider、公共面板、下载及控制链。来源为 Static、Homebrew 和 MacPorts。隔离根上的模拟和实际运行范围分列于下。

ui.frame consul.ui-frame 核对 27 对完整窗口。800 点折叠、1200 和 1480 点展开。959 点侧栏 45，960 点恢复 280 并保留组内缩进，961 点取消额外缩进，手动折叠可返回。

EFFECT icon consul.ui-frame 复核原始两个不同窗口及各自 SHA，按 2 倍图上的同一 68 像素选中行图标框重算可见范围，16×16 → 16×16 点。两侧图形完整，框内没有文字。

ui.controls consul.ui-controls 空表仍有表头和目录、刷新。异常行的播放图形置灰，启动与环境操作不可用，路径控件带有对应错误提示。未运行时常规目录和网页工具消失，已启动后同一工具栏有地球、目录与编辑。导入目录缺少授权时另见上文。

ui.extras consul.ui-extras 按原版页签、展开菜单和实际渲染核查。四个一级页，服务行无额外打开或卸载项，退出后无新增状态页脚。Windows 条件分支另列。

EFFECT menu consul.ui-extras 核对 1200 点英文菜单原图、空表和菜单坐标。空表无入口，已装行从上至下 Add To PATH、Set Alias。点击进入对应操作，未出现 Open。

interaction.nested consul.interaction-nested 从更多打开别名编辑并取消，另建 localconsul，重开再删除。备注提交会去首尾空白，Esc 放弃第二次修改，刷新仍见旧备注。版本身份改变后不沿用旧备注。

files.write consul.files-write 在 panels-5 对照导入文本与 edited=中文=2 的两份导出内容。分别打开同目录、另一目录的目标读回。原件与导入源保持原字节，另点保存才更新受管文件。

files.collision consul.files-collision 同名目标原有 existing=old，取消覆盖后仍在，第二次确认 Replace 才替换。修订过期不得覆盖另一份编辑。没有批量备份或转码选择。

panels.native consul.panels-native 核查 AppKit 连续两次取消、显示隐藏文件、重新打开目录与另存到不同目录。finder-1 验证 Finder 选中了实际配置与日志。增删扫描目录未移除目录内容。

service.direct consul.service-direct 2.1.1 在 PID 76744 和 77726 先后选主，五个监听为 50057–50061。两次启动间由第三个进程写入 KV。两次应用内启动均通过正式服务行，确认双登记、退出与端口回收。

service.transition consul.service-transition stop-1 对进程 88194 发送暂停。INT 停止等待 60 秒后保留选择、开关、原 PID 及监听，返回服务页仍可重试。没有把暂停当成结束。

EFFECT lifecycle consul.service-transition PID 88194 的启动时间与 TCP 56502–56506 在超时前后相同，仍显示原主控实例。恢复并重新停止后，已无进程、开关选中态、PID 登记和占用。

service.consumers consul.service-consumers 核对侧栏与组控交接，consumers-2 中按目标切换 99214→99851，托盘终止 811。mcp-2 由请求版本单独控制 2.0.3 的 8845→9432，错误目标不得停止当前版本，也未覆盖另一项的页面偏好。

messages.error consul.messages-error 双语各两次真实占用错误。顶部只见一条对应语言的失败通知，关闭后仍在原页。错误未重复出现在服务行下方。

messages.lifetime consul.messages-lifetime 悬停 3.3 秒后仍可手动关，第二次移出自动收起。就绪后外部终止不反复显示上次启动错误，英中分别恢复 86654→87110、93749→94292。

database.empty consul.database-empty 空根只放监听配置，先启动后读到 node-id 和 Raft，测试没有预先写入成员库。

database.existing consul.database-existing 应用退出后 PID 77375 对同一受管数据目录写入 governance/reopen。关闭它后由 77726 读回 retained。该场景没有接管未授权的外部数据。

database.guard consul.database-guard 已有存储缺少 Raft 时拒绝启动空库。切换候选被替换时回到可验证的原计划。选择器取消不改目录或 PID，默认与自选目录分别观察。

installations.first consul.installations-first 新装后独立读回当前程序 app/consul/2.1.1/consul。另用双版本验证失效偏好回落到 2.1.1，重开保留可用选择。无有效项时不伪造服务。

EFFECT install consul.installations-first 核对 consul-2.1.1.zip 的实际发布成员 consul。安装前没有该目录，回执与磁盘选择均对应 app/consul/2.1.1/consul，未预置当前程序。

installations.coexist consul.installations-coexist 对应 consul version 的 v 后数字。2.1.1 排在 2.0.3 前，同一实体的符号链接未增加探测。损坏项仍可诊断，修好后再扫出现正常行。

installations.path consul.installations-path Bash 和 Zsh 实际加载测试 HOME 下的配置，先 command -v 精确匹配 consul 与 localconsul，再执行版本检查。解除绑定后原程序和用户配置前缀仍在。

installations.rows consul.installations-rows 版本、路径、备注、环境、别名、服务、操作七列。常宽约 53 点行距，窄窗仍可达操作列。第一行的选中标记禁点，失效程序不能启动或加入环境。

versions.catalog consul.versions-catalog 对照 feeds 和真实行的复制地址。consul 本轮返回 7 行，首项 2.1.1，重复读取未改缓存时间。核对 HashiCorp 社区包及架构，没有恢复起点中与原版不符的额外远端摘要查询。

versions.change consul.versions-change 缓存与直接下载均由版本页发布 consul-2.1.1.zip。对照 URL、回执、文件和刷新。两层取消及大小写错误不删除，精确输入 Force Delete 后只移除已核实目录，保留归档与 keep.txt。

static.initial consul.static-initial 实窗进度夹具使用同一行渲染器。281 点轨道在首帧及已有字节但未知总量时均无填充。未将大小未知显示为完成。

static.partial consul.static-partial progress-native 受控 25% 时可见填充 70.5 点，仍占原操作位置，另核完成态。真实传输用文件与发布回执复核，未假定公网进度恰停在 25%。

static.cancel consul.static-cancel mac-cancel-1 的 consul-2.1.1.zip 经按版本取消接口中止，旧查询也返回 cancelled。无发布目录或残留暂存，缓存完整。另用损坏缓存取回新包并实际安装。原版行未提供独立取消按钮。

packages.partial consul.packages-partial 本模块查询单配方 Consul。共享 catalog 反例验证部分结果、普通失败及待信任项分开处理，未知状态不能执行安装，未把夹具的多行混合说成本模块现场返回。

packages.trust consul.packages-trust 仅授权后写入 hashicorp/tap。拒绝时已有的查询仍能返回 consul，记录第一次尝试，重入不循环弹窗。人工重试只发一次添加。MacPorts 依照描述及 /opt/local/bin 下实际 version 判断，私有管理器的 clean 在 install 前。最后显示 Install 与没有真实系统程序相符。

upgrade.preview consul.upgrade-preview 对照 core-final 的 upgrade 与共享 UI 用例。稳定版相同仍需判 revision，检查未链接、链接冲突、身份不明及操作后重读。没有对用户的 Consul 执行升级或清理。

config.persist consul.config-persist 同主版本用同一份 JSON 与 consul-2.default，换选后拒绝旧修订。用户删掉的默认副本不被强行重建。核对默认与导入只改变编辑内容，修订及文件身份在保存时复核。

config.effective consul.config-effective 保存相同文本后 PID 仍为 99851。修改 ports.http 后变为 811，监听 58004→58529，其余四端口不变。托盘停止后释放新旧地址。

logs.rotate consul.logs-rotate 共享 consul.log。实窗写入 new-line-追加，再轮转并替换。刷新后只看到 log-rotated。取消保留新内容，确认清空不影响旧文件和相邻日志。缺失与长行另查 LogReader。

tasks.owner consul.tasks-owner 核对离开并返回 2.1.1 行时观察同一安装。按版本保留传输，取消与状态均限定原目标。共享任务反例覆盖并发两行、重复提交和旧请求。

tasks.partial consul.tasks-partial 将已装程序移出再放回，按钮先回 Install 再回 Uninstall。缓存目录列表已被换成 0.0.1，页面仍按本地文件刷新当前版本，不另装一次。

terminal.session consul.terminal-session pkg4 中使用真实 PTY 运行隔离管理器，隐藏后切页再回到任务，退出后重查 Consul。TerminalProviders 的同号句柄分别退出 17 与 0，结果未相互覆盖。

cache.restart consul.cache-restart discovery-1 中主、次、异常三项调用数依次为 1/1/1、0/0/1、0/1/1、0/0/1、0/0/0。失败不跨进程缓存，替换仅使对应项失效。结果覆盖调用数，未推算整窗延迟。

wire.contract consul.wire-contract 交叉核对 consul 标准服务、配置与日志、ext.localReleases、指定版本取消及旧 downloadStatus。MCP 适配器拒绝非法版本与目录，旧代请求与注册隔离另查共享测试。

### 不适用范围

逐组核对正式入口、原版组件和可触发的命令。下列排除不覆盖另行列出的未验平台。

tool N/A 正式入口在服务治理侧栏。没有工具箱卡片或收藏。

dynamic N/A 页面为固定高度页签、表格及独立滚动编辑器。无按业务字段增减的嵌套表单。窗口断点和长内容另测。

batch N/A 每条版本任务有独立安装目标，文件工具一次只编辑一个文档。没有多输入合并导出。

sql N/A 没有 SQL 服务器配置节、维护连接或逻辑备份流程。

project N/A 不创建、运行或选择项目解释器。

dependency N/A 该服务可独立启动，不从另一服务的已装列表选取启动依赖。

drawer N/A Consul 使用系统浏览器打开本地控制台，没有内嵌抽屉。

### 平台与复验边界

macOS arm64 以独立 HOME 和桌面数据根实测，含 AppKit 托盘停止。MCP 验到正常适配器与实际服务结果，未验证远程客户端传输。包管理器用隔离命令夹具与真实 PTY，没有向本机写入系统软件包。macOS 核了端口、响应与按钮，未用个人浏览器验收外开页面。未覆盖 Intel Mac 及全部历史数据变体。

[Linux](../evidence/linux/service-governance.md) 复查 arm64 来宾的离线程序集成与 GTK/X11 窗口。guest-final 离线进程 300，GTK 英中两次主进程分别为 400 和 402。GIO 两次记录 /ui/，回环 HTTP 返回 200。英文采用 retest-consul-en，首次来宾运行未完成。guest-pid 再测 303，两份登记和停止均通过。来宾没有安装系统帮助程序，启动时的 hosts 同步报错单列。未验在线安装、Wayland、系统托盘或真实用户 PATH。

[Windows](../evidence/windows/service-governance.md) 限 GNU x86_64 交叉检查、真实压缩包的宿主检验和模拟平台控制器。服务菜单对自定义目录只解除扫描绑定和备注。普通程序可定位，受管程序要求匹配确切目录与删除凭证。核对 GP05 时在固定原版检索 isLocal7Z，只有声明与读取，五个模块均不产出此类行。未将它作为实际可触发的随包删除。没有 Windows 实机、Job 回收、系统 PATH、原生菜单、安装器或桌面操作结论。

复核拆分后的 ZIP 读取与单个已知别名的边界、PID 登记身份、Windows PE 类型及平台条件。shared-prod 中核心、平台、共享库分别通过 143、74、13 项，另有核心和共享库各 1 项忽略。Windows 另查 pid-check 的 4 次交叉检查，win-zips-prod 在宿主通过两项。

### 原版数据与共享编辑器增补后审

2026-12-31，governance_edge_post。参见[独立增补后审](governance-existing-post.md)及[本轮实测](../evidence/macos/service-governance/existing.md)。复核 `consul.files`、`consul.server-lifecycle`、`consul.web` 与 `consul.consumers`。原版主版本配置恢复读取，按授权仅收紧原目录，未递归改权。旧库重开须匹配同一默认目录、完整启动记录、节点、Raft 和本次监听。配置页和检查动作不登记旧库。超龄拒绝不能自动触发元数据移出。回收失败同时保留启动和清理诊断。已核对两轮实窗、业务值、节点、超时重试和替换反例。另查导航、扫描、安装及包管理器，无新增命令或依赖。本目标 8 项增补后审通过，保留原登记键。

### 双向审查摘要

PARITY module.consul consul.server-lifecycle governance_post APPROVED 20148df6bd01b8e2d2fec8dfa5a23fcac304eb919163ffabe26424681d92840b

PARITY module.consul consul.web governance_post APPROVED 4ec1022b3950b4a5cedb48e726aef3550cdd3e4e32fb376ab224497ffbfaf7d9

PARITY module.consul consul.consumers governance_post APPROVED d01c0f09ddc4d371b2e621cf45d0d48fab80d4011b4316b03febf8f7f4ce378e

PARITY module.consul consul.navigation governance_post APPROVED 2133ef87a2f573e7dc8215d923951a560e2c8dbb90de7c442420398ae659d599

PARITY module.consul consul.discovery governance_post APPROVED 83260c4784d021cd544506a8dcd87b0c7b70b7d5d71f6779307131bd3e3dd02f

PARITY module.consul consul.files governance_post APPROVED 59cc3a645eb0400c54b046f759832d251220161967d03cf196f26b52f418692c

PARITY module.consul consul.sources governance_post APPROVED 9bd4529fc6503191eccc97bfe19cbf45ac578b0a5acde81122b81b808cb23167

PARITY module.consul consul.packages governance_post APPROVED 759bf90b42a94e80ef653b56fc8934dab10cd7c9c84f9e65b8f45fbbcc83e2b4
