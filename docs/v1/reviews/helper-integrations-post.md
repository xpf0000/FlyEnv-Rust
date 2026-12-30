# 帮助程序关联入口独立后审 · 工具箱端口查杀

审查人 `/root/consumers_post`。北京时间 2026-12-28。本次复核[关联入口前审](helper-integrations-pre.md)第一、二节中的 Port Kill 正式入口，反查邻近的 Process Kill 和 AI 端口释放边界。Windows 登录项、环境与 shell 的完整验收另列。启动组和 Linux 服务见[业务后审](helper-consumers-post.md)。

**结论范围。** 已追到桌面工具箱的真实端口查询、普通结束和显式 sudo。Linux 签名查询与终端有离线虚拟机证据，macOS 有正式 App 操作证据。Windows 系统命令、原生 Linux 和 Windows 桌面仍缺实跑。不能由此认定三端整体完成，也不能把端口工具的证据计给 AI 自动释放端口。

## 基线与方法

- 原版 `../FlyEnv` 固定在 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，工作区干净。Rust 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。已核两仓库 HEAD、现状、实际 diff 和未跟踪文件。起点 `/tmp/flyhelper.start` 共 111 行，SHA-256 为 `db4b2c323675798b948d5882a7c14ae4aa5a5d73e365aef288d4963957c70c46`。其中已有公共桥和测试改动，未见本次端口工具。仅按调用点归因。
- 从原版 `render/core/AppTool.ts`、`render/components/Tools`、`fork/module/Tool{,.win}/process.ts` 追到进程执行。反向查 Rust 的 `createToolsModule`、专属路由、provider、终端、Go 分派和正式调用者。核原版 `335beab3` 引入固定 Linux 只读动作、`966a44b6` 提取公共控制器、`3bcbd2c6:docs/task/linux-port-query-fix.md` 的旧查询覆盖刷新及带绑定能力的进程归属问题。Unix 创建时间、普通停止和 Windows 另对照 `1a276797`、`96a8f0bf`、`f84aed13` 及固定版本的实现与断言。
- 本次只读源码、脚本、临时日志和图像，独立解析两边控件坐标。实跑来自主实现者。审查人没有重建、运行 GUI、启动 guest、提权或结束进程。下文简写的日志名均对应 `/tmp/flyhelper-<名称>.log`，同名目录保存图像。临时路径仅供本次追溯。

## 从用户操作逐项对照

| 原版入口与动作 | 新版去向及反查 |
| --- | --- |
| 侧栏“工具箱”→ 开发 → Port Kill。原版 `Tools/Module.ts`、`PortKill/Module.ts` 分别为 21 和 5。目录、首页、搜索、收藏均可到达。 | `src/modules/Tools/Module.tsx` 的 `createToolsModule` 装配一次 `createPortTool`，Development 中排在 File Info 之后。首页和目录共用定义，搜索按标识或本地化名称筛选，详情复用收藏。新旧 `portkill.svg` SHA-256 都是 `2fb44624da40e7754d63d402dfbea8cfd8cce7c96abdf8f5636d3f6e11b410ae`。专属页面、工具宿主和收藏按钮均有对应代码。实跑覆盖从首页搜索进入，未见单独通过收藏退出重入的断言。 |
| `Tools/PortKill/Index.vue` 标题和收藏、可清空自动完成、搜索附加按钮、两种清理、Unix sudo、卡片树表。原版 `render/style/index.scss:1833–1885`。 | `src/modules/Tools/PortKill/{Index,Search,Table,Dialogs}.tsx` 保留顺序、英文占位 `Please Input Port`、上间距 30 和 20、勾选列 55、User 列 110、PID 和 COMMAND 等分及可选取文本。Windows 不显示 User 与 sudo。查询中搜索加载，无根、查询或停止中禁清理，未勾选再禁选中，停止中禁 sudo。核 `Tools/lang.ts` 的中英文标题、清理、警告、无匹配词条与原版 `lang/{zh,en}/{util,base}.json`。 |
| 输入后 change、按钮、选择历史和清空。原版 `store/searchHistory.ts` 按 port 与 process 分栏，查询前写入，置顶去重，正常最多十项，建议不分大小写双向包含。 | `Search.tsx` 按键、提交、blur、建议项和清空 → `Controller.search`。清空立即使旧请求失效并清行和错误，不删历史。首次读取与新写合并，保存失败不影响查询。Rust `Tools::history` 在工具数据目录写 `flyenv-search-history-key.json`，保留现有托管目录与符号链接检查。当前仅有端口数组。原版 localForage 的嵌套结构未见导入路径，重启取回新版自身的历史不能证明旧历史已接续。 |
| `Tools/ProcessControl/Controller.ts` 模块单例拥有请求和结果。相同在途查询合并，异值仅追最新，过时成功与失败均丢弃。code 200 为进度，终态释放监听。 | `Controller.ts` 的 revision、query、stopping 独立于页面。桥用单次 Promise 返回快照，要求有效正整数 id 和数组。当前有效失败清行并报告，真正空结果才警告，无匹配和查询失败分开。切换工具仍由原控制器收尾。工具 `inUse` 覆盖查询和停止，释放时调用 `sudo.close`。 |
| 原版 PID 定位、默认全展开、父子勾选和半选。选择与 sudo 属于当前页面。分别取选中项或全部平铺项，在确认之前固定 PID、sudo。 | `portRows`、`selectProcesses`、`Table` 保留原顺序和隐藏子项，向下联动再从叶到根确定半选。确认闭包只在同意后调用，取消、关闭不执行。两种提示独立，沿用原版 `Base._Confirm` 警告和禁止点击遮罩关闭。Unix sudo 初始关闭。成功要求严格 true，先提示再作废停止前结果并刷新最新查询，刷新失败另报。 |

### 发现后复核的差异

1. 原版 `Tools/Index.vue` 动态页面重建后恢复全展开。新版初版只重置勾选，折叠状态残留。修正为 `PortPage → owner.enter()` 清折叠、选择和半选，保留查询与数据。`ptests49` 新增重入断言通过。
2. 无根环的平铺结果可以非空。原版按树根 `arrs.length` 禁用按钮。新版初版按平铺长度判断，可能空表仍允许清除全部。以 Rust `port/tests.rs` 中 42、9、12 互为祖先的样本反查，现 `publish` 计算 `hasRows`，空态、勾选和清理共用该值。`ptests49` 的无根反例通过。混合有根和无根的异常列表仍保留原版“全部取平铺项”语义，不宣称复用 PID 风险消失。
3. Vue change 与原生 blur 时机不同。原生延后 150 ms 留给建议和清空点击，初版可能在输入新端口时先打开旧结果确认框。当前 `Search.change` 报告草稿与上次查询差异，`ask` 在 editing 期间不取旧 PID。源码已见拦截，尚缺在输入新端口后立即点击清理的联动证据。原版 `v-model.number` 仍有 `@change` 回填字符串，前导零、非数字尾缀、快速连续键入的控件归一化尚未双端逐项核实。
4. 旧版原生表把缩进加在弹性列自身。`natport48` 的 800 暗色与 1200 浅色图中，子行 User 和 COMMAND 比父行右移约 8 pt。原版只缩进 PID。当前 `Table.tsx` 将深度乘 16 放入列内的固定占位。`natport49` 的 Linux 800 已目检恢复对齐。`verify-port-dialogs.py` 增加父子 COMMAND 起点相等断言。
5. 原版 `shared/Process.unix.ts` 要求 PID 和 PPID 全为数字，日期首词符合大写一位、小写两位。初版 `port/unix.rs` 直接解析无符号整数，对首词只检查长度，能接受 `+20` 或 `xxx Nov` 这样的异常行。反馈后已见 digits 和首词模式检查，新增有符号 PID、PPID、日期及时间、无效星期格式和三位日期反例。`port-unit38` 早于这次改动，新反例暂按源码核实。

## 权限边界与失败结果

1. **专属请求。** `src/modules/Tools/{Wire.ts,contract.json}` 与 `crates/modules/tools/src/lib.rs` 成对注册 `getPortPids`、`portHistory`、`stopPortProcesses`、`portSudo`。正式调用为 `tools.ext.*`。Rust `port.rs` 验证 1 至 5 位十进制，范围 1 至 65535。查询只收端口，拒绝额外字段。应用注入已有 TerminalManager，Cargo 增加工作区终端 crate 和 rustix process 功能。未见为了端口工具引入新外部服务、网络请求或任意命令接口。
2. **Linux。** 原版 `shared/Process.ts:328–393` → `helper-go/linux.go` → `module/tool.go`。Rust `port/unix.rs::owners` 只在 Linux 通过 `Endpoint::business_peer` 确定当前版本和目标后签名调用 `tools.getPortPids`。固定 `/usr/bin/lsof -nP -i:<port>` 取归属，覆盖 TCP 和 UDP，未加 LISTEN 限制。缺帮助程序、无法读取或响应不合法须报错。未在此查询入口赋予常驻程序任意发信号的能力。
3. **macOS 与 Unix 进程表。** macOS 使用普通账户的 `/usr/sbin/lsof` 和参数数组。与原版通过环境解析 lsof 有路径差异。仅退出码 1 且两路输出皆空视为空，成功无行、坏行和其他退出均报错。两 Unix 分支有候选才执行普通 `/bin/ps axww -o user=,pid=,ppid=,lstart=,command=`，C 语言环境和 UTC，15 秒、16 MiB。对照 `Process.unix.ts` 和 `ProcessSnapshot.ts` 按完整根 PID、子孙及创建时间建树，跨根去重，跳过早于现父进程的旧子项。不会把进程号当命令行关键词。
4. **Windows。** 正式原版 `Tool.win/process.ts:45` 导入 `Process.win.ts:219`。新版 `port/windows.rs` 和 `tcp.ps1`、`list.ps1` 使用系统 PowerShell 的 EncodedCommand。查本地 TCP 所有状态，限 60 秒和 2 MiB，仅指定 ObjectNotFound 为空，接受标量和数组，过滤 PID 0、去重，异常输出报错。仅有候选再读 10 MiB 限额的 CIM 表及 UTC 创建时间。与原版普通权限一致，未要求选择提权方式。PowerShell、CIM 及 taskkill 的系统实测待补。
5. **普通结束。** 原版 `killPids → ProcessKillStrict` 对应 `Ports::targets → os::stop`。Rust 保留确认、当前快照及 PID 成员校验，过期或夹带目标会在发信号前失败。原版页面固定列表，未在执行端做同样的代次校验。这一保护未改变正常按钮步骤，无法保证之后数字 PID 不被复用。Unix 逐项按当前用户 SIGKILL，保序去重，非法项与权限错误聚合，仅已消失幂等。Windows 使用一次系统 taskkill，参数为 `/F` 和依次 `/PID`，10 秒、命令行长度限制，不拆分重试。只有明确非零且所有目标均已消失才幂等，拒绝访问不算消失。普通失败不自动转 UAC、sudo 或 Helper。
6. **显式 sudo。** 原版 `ProcessControl/SudoKill.ts` 和 `XTermExecDialog/index.vue` 对应 `Sudo.ts`、`SudoDialog`、`Ports::sudo`。只收确认的 PID 子集。非法项警告，合法范围 2 至 2147483647，无有效项拒绝。同一在途集合共用，不同集合忙时拒绝。固定 `/usr/bin/sudo /bin/kill -9 --` 加独立数字参数，通过交互终端处理。丢启动回执只尝试恢复同一目标，关闭前先定取消或已收结果，再等待挂载和回收，回收失败另告警。仅真实零退出显示绿色成功，关闭后才向上层结算。Windows 无控件，Rust 也拒绝。普通搜索、确认和取消都不会主动创建该终端。

## 运行记录与反例

| 证据 | 已核内容与边界 |
| --- | --- |
| `port-unit38` | 本机 Rust 五项通过，另 61 项过滤。含非法端口、合法边界、命令行数字误命中、根去重、重用 PPID、环、错误 ps、缺确认、跨快照及非成员拒绝、受控 sleep 收到信号 9、十条历史持久化与收藏不变。没有覆盖每个系统命令的所有异常退出。 |
| `ptests38`、`ptests49`、`nsh49` | 前两组日志分别有三组、四组断言通过。核 `tests/architecture/port-kill.mjs` 的查询切换清空、迟到错误、停止前快照、重复停止、非布尔回复、成功后刷新失败、子树与半选、终端挂载期间取消、丢失回执、非零退出和回收失败。使用受控 runtime 和 channel。NSH 检查与构建有成功记录。 |
| `port-app40` | `tests/ui/verify-port-kill.py` 的实际 macOS `App.tsx` 使用隔离数据和一次性本机监听者。由工具箱搜索进入，检查 sudo 默认关闭、无行和未选禁用、取消全部后目标仍活。确认仅结束选中的测试 PID，子进程实际收到 SIGKILL，未开 sudo，刷新同时有成功和空提示。重启取回历史，选中和清空。该次只有一个受控监听者，不能证明多目标异常的系统执行。 |
| `suite34` | 离线 Debian 13 ARM64 guest。应用请求经签名查询核 Nginx 81、18088，Apache 83，Caddy 84，FrankenPHP 85，Tomcat 86，Numa 53、10553。断言是预期 PID 在返回的树中，允许其为后代。另查临时端口 42859，`crates/application/tests/helper.rs` 仅选测试 sleep 子进程。缺确认拒绝，确认后同一会话可恢复，检查输入未回显、退出 0、关闭后不可恢复、目标收到信号 9。该次覆盖终端后端，未操作 Linux 原生窗口。 |
| `wincheck45` | 日志含 flyenv-tools 等 crate 的检查与最终完成，也有 warnings。无实际 Windows 进程列表、权限拒绝、TIME_WAIT 或 taskkill 结果。 |

**中间失败。** `port-unit37` 的历史重开测试持锁报 inUse。当前先释放原 Tools 再在同一目录重开，`port-unit38` 通过。`port-app38` 在查找工具箱侧栏时超时。`port-app39` 通过第一轮，在重开后对输入框调用 press 失败。现脚本隔离可见模块并在输入框键入首位再选历史，`port-app40` 两次启动路径通过。前两次失败不能用于证明重启后的历史。

### 反查帮助程序不可用与协议

- 原版 `fork/Helper.ts` 在 Unix 未就绪时通知安装并抛错。Rust `platform/src/helper.rs::business_peer` 的 Linux 探测使用签名版本。确定未就绪时由 `ModuleClient.specific` 的交互请求经 `src/bridge/index.ts` 和 `App.tsx:13` 触发 `helper.need`，同时原查询仍失败。业务拒绝、无法确定的回执和其他执行错误不会因此重发停止操作。未在真实 Linux 桌面走完缺帮助程序、取消安装、重查的连续动作。
- `suite34` 还明确记录 `TestLinuxPortOwnershipQuery` 通过。核 `helper-go/linux_test.go:339` 注入错误 PATH，以真实回环监听进程检查自身 PID，关闭后查空。该 Go 分派用例和前述应用签名查询分别证明不同的执行层。没有据此推断用户已配置额外的 `FLYENV_TEST_PORT_OWNERS`。
- `crates/application/tests/wire/tools.rs` 给 macOS 设置本机监听与受控 sleep，拒绝未确认目标，结束后查信号。非 macOS 的部分结果和 `portSudo` 正向 DTO 使用样本。协议匹配不能算对应系统已执行。服务端校验边界和实际调用证据分开列在上表。

## 同状态画面与操作复核

**复拍入口。** `python3 tests/parity/verify-original-renderer.py --views port-kill --screenshots-dir <原版目录>`，再用 `python3 tests/ui/verify-port-dialogs.py --screenshots-dir <原生目录> --renderer-log <原版目录>/port-kill-renderer.log`。真实 macOS 操作另见 `python3 tests/ui/verify-port-kill.py --screenshots-dir <应用目录>`。控制器和 Rust 探针可分别按 `node --experimental-transform-types tests/architecture/port-kill.mjs`、`cargo test -p flyenv-tools --lib port::` 定向回放。请在隔离测试环境执行会创建监听者或发信号的用例。

- `origport42` 对 `natport46` 的 19 对图，独立解析 224 个位置和尺寸值，最大差 1.125 pt。早期原生夹具直接摆放页面和标题，手调上、左、右和底部间距，不能证明工具宿主的真实布局。
- `origport48` 对 `natport48` 改走 `createToolsModule`。macOS 前两组结束，1519 已产八图但单次脚本超过 30 秒，不能按整批成功计。修正后的 `natport49` 将同一窗口的选择与弹框拆成两段，18 段和九组终态均通过。
- 原版 `tests/parity/original-renderer/port-kill-{adapters.mjs,captures.cjs}` 运行原版 Tools、PortKill、Element Plus 确认框和终端对话框。注入历史及进程树，替换 IPC、停止和终端执行。原生 `tests/ui/PortKillProbe.tsx` 经正式工具栏搜索进入，注入同一数据、模拟执行和终端通道。两边都在 macOS 渲染。选择系统分支只改变相应控制逻辑，无法证明在另两种操作系统上使用系统字体、交互、授权与进程 API 的表现。
- 三种尺寸为 800 × 640 中文暗色、1200 × 800 英文浅色、1519 × 934 英文浅色。每种尺寸均检查 macOS、Linux、Windows 的空表、历史、勾选、收起、结束选中确认、结束全部确认，两种 Unix 另有 sudo 执行中和完成。进程 5011 选中连带 5012，5020 不选。折叠后重开仍保留选中，取消两种确认后继续操作。Unix 先取消再确认，Windows 同意后直接由普通停止回调完成。

| 控件 | 800 | 1200 | 1519 |
| --- | --- | --- | --- |
| 标题行 x、y、宽、高 | 88、85、669、55 | 563、85、594、55 | 563、85、913、55 |
| 卡片 x、y、宽、高 | 88、254、669、357 | 563、254、594、517 | 563、254、913、651 |

逐行重读 `origport48/port-kill-renderer.log` 和 `natport49.log`，按平台、宽度、状态配对，核实两边各 66 张 PNG 在场。按脚本所列选择器独立计算标题、输入、附加搜索、第一清理按钮、卡片、首条历史或首行、确认取消键或终端与底部动作。249 个矩形共 996 个数值，最大绝对差 1.125 pt，出现在 800 宽的中文按钮宽度，未超 2 pt。确认框只量了取消键，未量所有文本和图标。复核时两份日志 SHA-256 分别为 `50f4c8ff051a96310976fd010590c95e4128d3fdc2d7bc3caee4e5baf52f713f` 和 `78ebec458acc6b0114e3a8954224418df262732364d9ab1ead32e44d72e174c6`。

**目检与保留差异。** 抽看 800 暗色选中、Windows 800 历史、1200 全部确认、原生 1200 终端成功和正式 App 刷新。新版字重略粗，暗色收藏星更淡，工具栏搜索框左缘约向左 16 pt。原版夹具只装载 Port Kill，原生列出当前可用工具，完整目录条目不能据图逐个对齐。历史建议顺序同为 8133、81，原生图可见焦点蓝框和清除图标，原版脚本通过 DOM 派发输入后截图没有这两项。尚缺由相同实体输入动作确认焦点差异。正式 App 的刷新图可见成功和端口未占用两条提示及空表。

原生量测没有 hidden 项。两种 Unix 的 1200 和 1519 各两种终端状态共八项报告 `clipped: true`，脚本只比较坐标和尺寸。目检 1200 完成图，绿色 Success、光标和操作按钮可见。原版夹具只切换结束状态，无实际 PTY 输出可对照。终端边缘、长命令与大量输出滚动仍需真实窗口检查，保留此标记。

## 关联范围与仍需复现的动作

- 原版 Process Kill 的关键词匹配走普通进程表。它与端口页共用旧控制器和显式 sudo，未查到其查询依赖帮助程序。当前没有其完整关键词页面的迁移证据。Port Kill 搜索不能充当该页面的证明。
- 原版 `AI/Chat/tool.vue`、`Fn/{Nginx,Apache,Util}.ts` 和 MySQL、MariaDB、Memcached 的指定启动故障任务会按匹配文本处理。Unix 去重端口后普通结束。Windows `Tool.win/process.ts:75` 的 `tools.killPorts` 为独立动作，限 TCP Listen 和身份复核，权限拒绝才可能升级。原版 AI 回调未核业务 code 有误报风险。反查新版只见相关词条与动作名，未找到对应正式 AI 任务到该动作的业务调用。记录为未覆盖。未见将其扩展成普通启动、查询或工具按钮的自动清理。
- 后续在隔离 Windows 核无匹配、非监听连接、非法 PID、普通结束失败与自然消失，检查无 UAC、无第二次结束。在 Linux 和 macOS 核缺 lsof、退出 1 带 stderr、端口释放后为空、未授权普通信号失败、用户明确选择 sudo 后取消。仅使用本次创建的目标。保留清理前后存活、目录与历史不变的断言。
