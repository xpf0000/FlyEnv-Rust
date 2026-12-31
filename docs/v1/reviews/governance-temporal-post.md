# Temporal 独立后审

2026-12-31，governance_post。审查目标为 module.temporal。独立后审结论为 APPROVED。通过范围仅限本文核实的 macOS 行为及保留差异。Linux 按实际证据列明，Windows 尚待桌面实测。

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f。核对这两个 Git 对象、已跟踪差异与未跟踪文件。依据[前审 G1–G11、T1–T5](governance-pre.md)、[双向计划](governance-plans-pre.md)、[平台 GP01–GP21](governance-platform-pre.md)和[进程补审](governance-exit-pre.md)，从注册、页面操作及 IPC 追到进程、目录、监听与实际使用方，再反查新增步骤。

[验收索引](../acceptance/module.temporal.json) · [逐项观测](../evidence/macos/service-governance/temporal/checks.md) · [正反断言](../evidence/macos/service-governance/temporal/parity.md) · [运行方法与原图](../evidence/macos/service-governance/README.md) · [共享影响](governance-shared-post.md)

### Temporal 主服务与面板

- TM1、temporal.discovery 及 TM2 对照 Temporal/Index.vue、Module.ts、fork/Temporal/index.ts 与原版历史 temporal-module-test。服务为 temporal-server，CLI 独立。Homebrew 的 Cellar 目录探测不提供安装来源。主包仅 Static，优先检查已有文件，按平台提取、必要时提升子目录并用绝对路径验证。面板不是主包的必装项。
- TM3 对照 Server 与 UI 的配置和默认副本及日志。未选择版本时仍有共享 UI 配置及两路 UI 日志，服务端配置和管道按完整版本绑定。没有占位的服务端文件请求。
- TM5 对照 b33b8c59，绝对路径 --config-file 后跟 start。后审发现相对 databaseName 的校验根与执行目录不一致。relative-red 先复现程序目录作为工作目录的问题。修复后任一相对 SQLite 文件均在校验根解析，绝对配置仍用程序目录。relative-green 先用绝对路径写工作流，再按相对路径从 62346 重开为 62531。首事件保持一致，卸载前后 default.db、visibility.db 的 inode、字节数和修改时间不变，程序目录没有数据库。
- 命名空间引导按逆字典序找已验证的 CLI，1.9 在 1.10 前。三次尝试每次先等三秒，校验 PID、代次、程序和本实例 gRPC 监听。避免按原版固定 7233 写到别的进程。缺少 CLI 不阻断服务。保留现有并发保护，引导子命令执行时相撞的控制请求可能返回忙。
- TM6 对照点击链与 UI 发布源。已有可信程序时直接使用，缺失才查 temporalio/ui-server 的 latest 和匹配资产。面板一直读取 tar.gz，拆出的 zip_entries 仅与主程序安装源有关。403 只算失败，独立重试才装入 2.61.0。两次打开均为父 37139、面板 37262。按页面激活条件、服务代次和归属监听确定是否外开。macOS 占用 56388 后连续点击两次报错，父 63747 和外部监听均保留，未新建 UI 登记。独立复量 panel-idle、panel-error-1、panel-error-2 的 64 像素框，红色计数为 0、279、279。成功外开另查 GTK 的 GIO 记录。
- TM7 对照 f84aed13、1a276797 与进程补充前审。原版 uiOnly 属于内部回收，Rust 使用 retire 与 stop_panel，没有另加按钮。暂停面板 47869 后超时，保留父 47834 和三份登记。同一父进程可复开为 49105。停父先停 UI，面板失败不丢父登记，不把它的 PID 误作主服务。
- 复查 panel-prod 中伪造的活 PID 不被替换，改为空白旧登记后才启动。父服务 90577 先复用 UI 90608，暂停超时仍保留父服务，再次打开时 UI 为 90751。

### 复核方法与保留差异

实机操作由实施人执行。我核对测试源、原始日志、截图和系统结果，未重新启动服务或窗口。下文短文件名来自本轮隔离目录 /tmp/fly-gov-5bf84，复现需按运行方法重新建根。复查 accept/temporal.probes1 的 8 条探针命令、直接输入摘要及退出结果。ui-4、ui-8 的宽窗等待失败均未当作成功。宽窗重看 ui-5、ui-9。stop-1 的第一次重试失败，另查 stop-3 的恢复与再次停止。

核对 windows.csv 中原版与新版图像摘要，重跑 check-governance-layouts.py。五个目标共 135 对，指定测点最大差 0.5 点，sRGB 单通道最大差 3。原版对照使用 Vue 真组件与受控 IPC。新版运行图使用实际程序。逐项查看空表、服务、菜单、版本、配置和日志，确认分组、工具栏和选择。指标不代表逐像素相同。

另按 live4 的已记录坐标复测运行图，三种宽度均为 32×32 点点击框。用 G−R 大于 24、G−B 大于 12 识别地球，绿色像素在框内两轴均落于 [8,24) 点，居中。图标资源为 20 点，墨迹为 16 点。原版 Aside/Index.vue 按宽度小于 960 折叠，样式的 960 断点另管缩进。沿用[文件工具和面板规范](../evidence/macos/file-tools-and-panels.md)，查找与刷新位置、窗口按钮和宿主浮动入口仍有差异。

保留受管文件、程序身份、启动时的监听归属和删除保护。未授权目录不能按偏好直接接管。校验持续到实际执行，停止只面向监管对象，桌面 PID 文件不授权发信号。后审对照 ServiceStart.ts 和 Temporal/index.ts 发现原有空白登记会被误判，pid-red 已复现。修正后仅受检桌面空白标记按未登记处理，私有空白、异常文本、活进程、替换与链接保护仍在。pid-green 两例通过。原版隐藏已安装项时尝试停止。按照[现有显隐规则](../modules/module-visibility.md)，本次在隐藏模块、恢复、再隐藏分类期间仍为 PID 28077，真正退出才回收。

原版 macOS 的 binXattrFix 由新建文件、按条目写入数据和设置可执行位替代。xattr-2 中测试属性保留在缓存包，程序为 0755 且不含此标记。没有递归处理外部程序或改动系统隔离标记。

### 逐场景复核

core.entry temporal.core-entry 核对 release-1 与 release-direct-1 的首个业务断言。起始无安装、配置、预选。安装 1.33.0 后进入服务和配置，未靠点行或测试写入来设置当前版本。

EFFECT init temporal.core-entry 新安装后在配置页与磁盘上的 config/temporal-v1.33.0.yaml 读到 visibility.db，没有首屏初始化错误。程序与文档均在独立桌面根中产生。

core.failure temporal.core-failure 先占用 51620，两次启动均未误报成功。回连证实占位者仍在。释放后原行可启动，首次恢复 PID 为 88721。

core.scope temporal.core-scope 核对原版 Temporal/Module.ts、Index.vue、aside.vue 与 Rust 注册、专属 provider、公共面板、下载及控制链。来源为 单项 Static。隔离根上的模拟和实际运行范围分列于下。

ui.frame temporal.ui-frame 核对 33 对完整窗口。800 点折叠、1200 和 1480 点展开。959 点侧栏 45，960 点恢复 280 并保留组内缩进，961 点取消额外缩进，手动折叠可返回。

EFFECT icon temporal.ui-frame 复核原始两个不同窗口及各自 SHA，按 2 倍图上的同一 68 像素选中行图标框重算可见范围，18×18 → 18×18 点。两侧图形完整，框内没有文字。

ui.controls temporal.ui-controls 空表仍有表头和目录、刷新。异常行的播放图形置灰，启动与环境操作不可用，路径控件带有对应错误提示。主服务运行后显示地球，加载禁点并占原位。配置二级为 Server、UI，日志二级四项依次分主服务、面板的标准输出和错误。

ui.extras temporal.ui-extras 按原版页签、展开菜单和实际渲染核查。四个一级页，服务行无额外打开或卸载项，退出后无新增状态页脚。Windows 条件分支另列。

EFFECT menu temporal.ui-extras 核对 1200 点英文菜单原图、空表和菜单坐标。空表无入口，已装行从上至下 Add To PATH、Set Alias。点击进入对应操作，未出现 Open。

interaction.nested temporal.interaction-nested 从更多打开别名编辑并取消，另建 localtemporal，重开再删除。备注提交会去首尾空白，Esc 放弃第二次修改，刷新仍见旧备注。版本身份改变后不沿用旧备注。

files.write temporal.files-write 在 panels-3 对照导入文本与 edited=中文=2 的两份导出内容。分别打开同目录、另一目录的目标读回。原件与导入源保持原字节，另点保存才更新受管文件。

files.collision temporal.files-collision 同名目标原有 existing=old，取消覆盖后仍在，第二次确认 Replace 才替换。修订过期不得覆盖另一份编辑。没有批量备份或转码选择。

panels.native temporal.panels-native 核查 AppKit 连续两次取消、显示隐藏文件、重新打开目录与另存到不同目录。finder-1 验证 Finder 选中了实际配置与日志。增删扫描目录未移除目录内容。

service.direct temporal.service-direct 1.31.2 的 PID 79945→80665，端口 50488、50489。用 CLI 获取两次工作流历史，首事件一致。另查相对 SQLite 的关闭与重开。两次应用内启动均通过正式服务行，确认双登记、退出与端口回收。

service.transition temporal.service-transition stop-3 对进程 94756 发送暂停。INT 停止等待 10 秒后保留选择、开关、原 PID 及监听，返回服务页仍可重试。没有把暂停当成结束。

EFFECT lifecycle temporal.service-transition PID 94756 的启动时间与 TCP 57544–57545 在超时前后相同，仍显示原主控实例。恢复并重新停止后，已无进程、开关选中态、PID 登记和占用。

service.consumers temporal.service-consumers 核对侧栏与组控交接，consumers-4 中按目标切换 14559→15191，托盘终止 16073。mcp-2 由请求版本单独控制 1.30.6 的 10316→10419，错误目标不得停止当前版本，也未覆盖另一项的页面偏好。

messages.error temporal.messages-error 双语各两次真实占用错误。顶部只见一条对应语言的失败通知，关闭后仍在原页。错误未重复出现在服务行下方。

messages.lifetime temporal.messages-lifetime 悬停 3.3 秒后仍可手动关，第二次移出自动收起。就绪后外部终止不反复显示上次启动错误，英中分别恢复 88721→88792、95942→96023。

installations.first temporal.installations-first 新装后独立读回当前程序 app/temporal/1.33.0/temporal-server。另用双版本验证失效偏好回落到 1.31.2，重开保留可用选择。无有效项时不伪造服务。

EFFECT install temporal.installations-first 核对 temporal-1.33.0.tar.gz 的实际发布成员 temporal-server。安装前没有该目录，回执与磁盘选择均对应 app/temporal/1.33.0/temporal-server，未预置当前程序。

installations.coexist temporal.installations-coexist 对应 temporal-server --version 的 version 后数字，Cellar 匹配 temporal。1.31.2 排在 1.30.6 前，同一实体的符号链接未增加探测。损坏项仍可诊断，修好后再扫出现正常行。

installations.path temporal.installations-path Bash 和 Zsh 实际加载测试 HOME 下的配置，先 command -v 精确匹配 temporal-server 与 localtemporal，再执行版本检查。解除绑定后原程序和用户配置前缀仍在。

installations.rows temporal.installations-rows 版本、路径、备注、环境、别名、服务、操作七列。常宽约 53 点行距，窄窗仍可达操作列。第一行的选中标记禁点，失效程序不能启动或加入环境。

versions.catalog temporal.versions-catalog 对照 feeds 和真实行的复制地址。temporal 本轮返回 20 行，首项 1.33.0，重复读取未改缓存时间。核对 temporalio/temporal 的主服务包，提取前后核名称及程序版本。面板另走 UI 发布源。

versions.change temporal.versions-change 缓存与直接下载均由版本页发布 temporal-1.33.0.tar.gz。对照 URL、回执、文件和刷新。两层取消及大小写错误不删除，精确输入 Force Delete 后只移除已核实目录，保留归档与 keep.txt。

static.initial temporal.static-initial 实窗进度夹具使用同一行渲染器。281 点轨道在首帧及已有字节但未知总量时均无填充。未将大小未知显示为完成。

static.partial temporal.static-partial progress-native 受控 25% 时可见填充 70.5 点，仍占原操作位置，另核完成态。真实传输用文件与发布回执复核，未假定公网进度恰停在 25%。

static.cancel temporal.static-cancel mac-cancel-1 的 temporal-1.33.0.tar.gz 经按版本取消接口中止，旧查询也返回 cancelled。无发布目录或残留暂存，缓存完整。另用损坏缓存取回新包并实际安装。原版行未提供独立取消按钮。

dependency.cold temporal.dependency-cold CLI 入口未访问且隐藏，旧 app/temporal-cli 中有可用程序。引导后用真实命令验证 default 与工作流，CLI 没有 current 或开发服务 PID。缺 CLI 的独立启动也未等待安装或要求先选一行。

config.persist temporal.config-persist 主服务按完整版本初始化 YAML 和默认副本，UI 的配置独立共享。另存、恢复与导入均按当时选中文档操作，Server 与 UI 都过系统面板。核对默认与导入只改变编辑内容，修订及文件身份在保存时复核。

config.effective temporal.config-effective 保存相同文本后 PID 仍为 15191。修改 HTTP 监听端口 后变为 16073，监听 59985→60171，gRPC 保留 59984。托盘停止后释放新旧地址。

logs.rotate temporal.logs-rotate server-out、server-error、ui-out、ui-error 四路逐项核对。实窗写入 new-line-追加，再轮转并替换。刷新后只看到 log-rotated。取消保留新内容，确认清空不影响旧文件和相邻日志。缺失与长行另查 LogReader。

tasks.owner temporal.tasks-owner 核对离开并返回 1.33.0 行时观察同一安装。按版本保留传输，取消与状态均限定原目标。共享任务反例覆盖并发两行、重复提交和旧请求。

tasks.partial temporal.tasks-partial 将已装程序移出再放回，按钮先回 Install 再回 Uninstall。缓存目录列表已被换成 0.0.1，页面仍按本地文件刷新当前版本，不另装一次。

cache.restart temporal.cache-restart discovery-1 中主、次、异常三项调用数依次为 1/1/1、0/0/1、0/1/1、0/0/1、0/0/0。失败不跨进程缓存，替换仅使对应项失效。结果覆盖调用数，未推算整窗延迟。

wire.contract temporal.wire-contract 交叉核对 temporal 标准服务、配置与日志、ext.localReleases、指定版本取消及旧 downloadStatus。MCP 适配器拒绝非法版本与目录，旧代请求与注册隔离另查共享测试。

### 不适用范围

逐组核对正式入口、原版组件和可触发的命令。下列排除不覆盖另行列出的未验平台。

tool N/A 正式入口在服务治理侧栏。没有工具箱卡片或收藏。

dynamic N/A 页面为固定高度页签、表格及独立滚动编辑器。无按业务字段增减的嵌套表单。窗口断点和长内容另测。

batch N/A 每条版本任务有独立安装目标，文件工具一次只编辑一个文档。没有多输入合并导出。

database N/A 服务端自动建立 SQLite 双库，无数据库接管入口，已有工作流通过重开复验。

packages N/A 原版仅发布 Static，不查询 Homebrew 或 MacPorts。

upgrade N/A 没有包管理器升级预览，版本变更走独立的 Static 行。

sql N/A 没有 SQL 服务器配置节、维护连接或逻辑备份流程。

project N/A 不创建、运行或选择项目解释器。

drawer N/A Temporal 使用系统浏览器打开本地控制台，没有内嵌抽屉。

terminal N/A 没有包管理器 PTY，受监管的前台程序通过日志查看。

### 平台与复验边界

macOS arm64 以独立 HOME 和桌面数据根实测，含 AppKit 托盘停止。MCP 验到正常适配器与实际服务结果，未验证远程客户端传输。首轮 macOS 验收到端口、响应与按钮。增补浏览器观察另列于下。未覆盖 Intel Mac 及全部历史数据变体。

[Linux](../evidence/linux/service-governance.md) 复查 arm64 来宾的离线程序集成与 GTK/X11 窗口。guest-final 离线进程 730，另测父进程 806、UI 826 超时后复开为 873。GTK 英中主进程 406、399，GIO 两次记录 8233，面板 PID 分别 447、439，HTTP 均为 200。guest-pid 再测 614，两份登记和停止均通过。633 按相对路径复开两库，另验 732 和 UI 753 超时、复开面板 799。guest-sqlite 另验 654 使用相对路径打开原两库，inode 均不变。来宾没有安装系统帮助程序，启动时的 hosts 同步报错单列。未验在线安装、Wayland、系统托盘或真实用户 PATH。

[Windows](../evidence/windows/service-governance.md) 限 GNU x86_64 交叉检查、真实压缩包的宿主检验和模拟平台控制器。服务菜单对自定义目录只解除扫描绑定和备注。普通程序可定位，受管程序要求匹配确切目录与删除凭证。核对 GP05 时在固定原版检索 isLocal7Z，只有声明与读取，五个模块均不产出此类行。未将它作为实际可触发的随包删除。没有 Windows 实机、Job 回收、系统 PATH、原生菜单、安装器或桌面操作结论。

复核拆分后的 ZIP 读取与单个已知别名的边界、PID 登记身份、Windows PE 类型及平台条件。shared-prod 中核心、平台、共享库分别通过 143、74、13 项，另有核心和共享库各 1 项忽略。Windows 另查 pid-check 的 4 次交叉检查，win-zips-prod 在宿主通过两项。

### 增补后审 · 原版 Web UI 与 latest 请求失败

2026-12-31，governance_post。核对[增补前审](governance-legacy-pre.md)、[原始对照与运行结果](../evidence/macos/service-governance/legacy.md)和增补前 294 个改动文件的只读副本。清单摘要与前审一致。增补原始记录位于 `/tmp/fly-gov-legacy-VUngzB9B`。我独立核对正式入口、失败路径、日志与图像，未操作用户桌面或浏览器。

- **TM6 的处理范围**。复读原版 Temporal/Index.vue 及 fork/module/Temporal/index.ts。先查已安装 UI。缺失时才查 latest，查询失败返回空结果，前端按语言给出原文。生产改动仅在 Temporal 的 openPanel 尚未返回 URL 且错误是桥接 network 时改变通知。核实 panel_release 的查询错误走 network，归档传输失败由 panel 包为 download。未按 403 字符串全局替换。保留本地归属、架构、元数据、来源、安装、端口、取消及打开网址时的原错误。没有备用请求、认证步骤或自动重试。
- **请求与反例**。前轮 govtemporal、govtemporal2 两次真实上游 HTTP 403 均保留 network 和原 URL。tmred 复现旧通知暴露 URL。tmgreen 和 interactive2 是本地代理拒绝 CONNECT，每次点击只观察到一次 api.github.com:443，两种语言各点击两次，父服务 70737、88537 保留。probe-tm 从真实模块按钮经过桥接解码，验证只有 latest 的 network 使用回退提示。归档 download 403、来源、归属由注入错误验证。实机错误架构和损坏回执未回退到下载，tmports 中端口 50446 被占用时两次均见红态，父 92627 保留。
- **同状态图像**。复查 orig 的固定 Vue 截图脚本，替身只给未安装与空结果，点击后顺序为 uiServerInfo、fetchUiLatest，各一次。原版和新版中英文失败图及新版两张成功图均与运行原图逐字节一致。1200 × 800 点浅色窗口中，1.31.2 行和开关仍为运行态，顶部各只有一条“文件下载失败”或“Download file failed!”。在 2 倍图的 (826,184) 起取 64 × 64 像素并转 sRGB。红通道比绿、蓝都大 24 以上的地球墨迹在四张失败图的两轴均落于 [16,48)，对应居中 16 点。按 (245,108,108) 各通道容差 5 统计，原版各 433 像素，新版各 279 像素，新版成功态均为 0。图标像素覆盖、路径示例、悬停底色及宿主控件仍有差别。
- **本地优先和隔离**。中文复点共用面板 70845 和端口 64397，英文复点共用 88693 和 49543。HTML 与 default 接口可读，代理无新增连接。isolated2 证明另一个宿主资料根可扫描主服务却不能借用桌面 UI。Safari 会话另有服务 97298 与 2.52.1 面板 97331，端口 50851 的 HTML 与命名空间响应为 200。在 49543 的测试记录中另核到 Safari 两次 GET `/api/v1/namespaces/default/workflows` 均为 200。页面渲染依据实施人的现场观察，未把 HTTP 状态独立当作页面渲染证明。
- **浏览器与其他入口**。保留用户所选 2.52.1，记录其在 Chrome 159 的页面兼容性限制。interactive3 的 2.60.1 是独立测试样本，端口 50126，未改变产品浏览器调用或下载策略。复核共享同一入口的 TM1、temporal.discovery、TM2、TM3、TM5、TM7 和本次 TM6。导航、扫描、主程序来源、配置、日志、启动、退出和面板回收没有额外业务步骤，七项分别更新签章。CLI 保持独立。

首轮增补实测限 macOS arm64，temporal-prod 的 9 个库测试通过。首轮交叉检查覆盖 Linux arm64 与 Windows x64，后续 Linux 运行见下文。使用 Linux 参数的消息反例为受控测试，不代表桌面点击实测。

### Linux 本地面板补验

2026-12-31，governance_post。补审通过 TM6。核对[Linux 记录](../evidence/linux/service-governance-legacy.md)、开发手册、来宾脚本、legacy_panel_linux.rs 及 probe-linux4.log。复核测试归档、只启用回环的 Debian arm64 来宾和普通用户默认桌面根。测试使用实际 Server 1.31.2、CLI 1.8.1 和已安装的 UI 2.52.1。

主服务 PID 329，等待日志确认 default 命名空间就绪后，连续调用两次模块注册的 openPanel。两次都返回 http://127.0.0.1:8233/，PID 登记均为 371，/proc/371/exe 直接指向本根的 ui-server。父进程未变。两轮均以 TCP 分别读取首页和 /api/v1/namespaces/default/workflows 的 HTTP 状态行，四次均为 200。停服返回 Stopped，面板登记已清除，原程序 inode 和版本文本未变。来宾以 rc=0 结束。

本次核实 Linux 的本地复用、响应与回收。脚本没有渲染网页、读取完整工作流正文或验证缺包的 403 通知，也没有在 Windows 运行。架构与协议检查通过，审计原有 87 个错误、271 个警告未增减。

### 原版数据与共享编辑器增补后审

2026-12-31，governance_edge_post。参见[独立增补后审](governance-existing-post.md)及[本轮实测](../evidence/macos/service-governance/existing.md)。复核 TM3 的配置与 Server、UI 四条日志，同尺寸、同字号下使用统一宽度。TM5、TM7 引用的公共服务入口新增方法只有 Consul 调用。复查 TM1、`temporal.discovery`、TM2 及 TM6，面板查找、下载、启动与通知策略沿用原结论，保留用户选择的 UI 2.52.1。本目标 7 项增补后审通过，保留原登记键。

### 双向审查摘要

PARITY module.temporal TM5 governance_post APPROVED 368b5477299ba09c983fb567f379d8fe1206531c614de39887c686c1903b2ee0

PARITY module.temporal TM6 governance_post APPROVED 537a492d284ce289ea94d7eef3fd1885e37b4735de2fcf2dbdbedc424605ba05

PARITY module.temporal TM7 governance_post APPROVED 0cd0a898b84d1f43f7e8afab752d8ca0da1a49d5b3664c8ff39240af2eae6bd3

PARITY module.temporal TM1 governance_post APPROVED 2d391b3095f943a5bd9950beef35849045f29eb62884762b7550a2494ec117fe

PARITY module.temporal temporal.discovery governance_post APPROVED f6b4b23d64b4ddbd84c7c83acf6133649383ba260f05bb69d72dd53236c1506e

PARITY module.temporal TM3 governance_post APPROVED df9d93269596057dff6942021633417ef769aaf45639ffe5cd21a0a70d81569a

PARITY module.temporal TM2 governance_post APPROVED d82f97d5efa79a8e478f62a8b780d34c4ec4b466cde15124f3608a0c684d8c82
