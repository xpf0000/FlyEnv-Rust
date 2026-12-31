# 服务治理增补前审 · R-Nacos、Consul 存量服务与共享编辑器

2026-12-31，governance_review，macOS。先独立追查原版源码、锁定依赖与历史，发出清单后才阅读 Rust 实现及主执行者的处置。双方清单一致。**实施前 APPROVED 限下述旧库接续、界面调整及用户已明确授权的 Consul 目录权限兼容。** 沿用[原 36 项计划](governance-plans-pre.md)，重点复核 `rnacos.server-lifecycle`、`rnacos.files`、`consul.server-lifecycle`、`consul.files`、`etcd.files` 和共用控件的其他调用者。

两仓均检查分支与 HEAD。原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 干净。Rust 最初 HEAD 为 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f`。增补前已有 317 个文件改动，按 `git ls-files --modified --others --exclude-standard -z` 的相对路径去重排序，每行文件内容 SHA-256、两个空格、相对路径、LF，清单 SHA-256 为 `d9b5f55baaea1fd5364e607ecf73587ea6c143788b7b82949700f3988784bc8f`。不重置最初起点。

## 独立原版清单

下列路径相对 `../FlyEnv/src`。B 为本次选定 RunPath 下的 server。正式入口从服务治理侧栏进入服务、配置文件、日志页。`fork/util/ServiceStart.ts` 以选中 bin 所在目录为默认 cwd，启动日志区分完整版本与 out、error，提前退出时取本次错误。R-Nacos 的存活等待为 1500 ms，Consul 默认 2000 ms。

1. **R-Nacos 0.8.6 与 0.7.10。** `fork/module/Rnacos/index.ts` 和引入提交 `38347f3f` 均以 `-e B/rnacos/rnacos.env` 启动，直接启动时缺文件也不先生成。已有 env 逐行 trim，略空行、整行注释，按首个等号分割，后值覆盖。最后强制 `RNACOS_DATA_DIR=B/rnacos/data`。两版共享该处数据，不要求手动导入、按版本分库或清空 Raft。配置页 `render/components/Rnacos/Config.vue` 在缺文件时请求 initConfig，首次内容按界面语言带实际目录，恢复默认另取模板。日志按当前完整版本分两页。点击控制台依 `b303f14f` 读取 rnacos.conf 并回退到 10848。
2. **Consul 2.0.3 配置。** `render/components/Consul/Config.vue` 取选中版本首段，和 `fork/module/Consul/index.ts` 启动共用 `B/consul/consul-2.json`。主文件已存在就保留，缺时生成主文件及 `consul-2.default`。模板设单服务器、bootstrap_expect 为 1、客户端回环和 UI 开启。Windows 依 `fdcd071f` 增 BoltDB。原版 `38052b81` 引入的初始化逻辑会在新建模块目录后调用 Node 的 chmod 设为 0777。这个目录模式可能源于原版自身，单凭权限值无法证明归属。
3. **Consul 进程与数据。** `Consul/aside.vue` 与 `setup.ts` 按实际启动的 version.bin 读取 `flyenv-consul-storage-dir`，缺省为 `B/consul/consul-2-data`。以 agent 传 `-config-file`、`-data-dir`、`-log-file`、`-bind`、`-pid-file`，分别对应该 JSON、选定库、consul.log、本机主地址与 consul.pid。停止期限依 `1e1782a4` 为 60 秒。运行时目录与链接控件用当前选中版本，HTTP 端口取配置 ports.http，默认 8500。日志页显示共享 consul.log。
4. **共享编辑器排布。** `render/components/Conf/index.vue`、`Log/index.vue`、`Log/tool.vue` 与 `render/style/index.scss` 第 331–366 行构成满高纵向卡片，正文 flex 1、内边距 8、溢出隐藏，编辑区占满正文。底栏不收缩，工具横排靠左并垂直居中。Element Plus 默认底栏上下 18、左右 20、上边线 1。常规按钮高 32 时单行共 69。Consul 没有通用设置切换或文档网址，显示打开、保存、恢复默认和载入、另存两组，组间 gap-3。保留保存变化标记和快捷键。主文件不可用时只读、控件禁用，单缺模板只禁用恢复默认。日志有打开、刷新、清空。加载或报错不应把底栏推到正文中部。
5. **缩略图。** `Conf/setup.ts`、`Log/setup.ts` 共用 `render/util/Editor.ts` 的 EditorConfigMake。两者都自动布局并继承字号、行高、主题和 `4d7db707` 的代码字体。配置按状态只读且不折行，日志只读并折行。两者均未指定独立缩略宽度。`Setup/EditorConfig/index.vue` 的预览同样沿用 Monaco 默认值。原版 yarn.lock 锁定的 Monaco 0.55.1 在 `editorOptions.js` 默认右侧、按比例、最多 120 列，依据剩余空间和字宽计算实际宽度。120 表示列数。

历史 `885e2c2b` 删除前的 `043533fa41973ca81e9bb3863a99314fb637bbe3` 有 `scripts/postgresql-pgadmin4-test.ts` 的 Consul 启动版本反例，以及 `scripts/service-web-panel-test.ts` 对 Consul 和 R-Nacos 的入口及端口断言。未发现可代替非空旧库重开或缩略图尺寸实测的原版断言。另核 `96a8f0bf` 在 Conf/setup.ts 保留的 Unix 受保护路径限制。

## 交换后的处置

主执行者报告 R-Nacos 旧目录有 db_lock、index、log_1 和 ns_instance_meta，既有日志有数据根、启动和 Raft 信息。Consul 目录为 0777，JSON 和模板为 0644，旧库有 node-id、raft/wal、server_metadata.json，启动输出含节点与版本。这些是交换材料。本审未读取用户数据。

- **旧库接续采用 ADAPT。** Rust 起点 `0296cfe5` 引入 R-Nacos 身份保护。目前 `rnacos/src/storage.rs` 在缺 data.identity 且目录非空时拒绝，`consul/src/storage.rs` 的 Registry 也拒绝无记录的非空目录。仅允许正式桌面同一运行根的精确原版默认布局。先核可信目录、本人所有、无越界或链接、配置与启动参数、所选 bin 和版本、完整 Raft 数据与同次原版运行记录。日志不得单独授权，不能拼接多次结果。R-Nacos 绑定共享目录、index 与分段，保留两版互换、运行期合法追加与轮换。Consul 按主版本核实 node-id、元数据和可重开 WAL，不能只凭快照推定完整。其他目录继续走现有授权和登记。
- **边界与失败。** 保留 [AGENTS.md](../../../AGENTS.md) 的既有安全和数据保护，包括桌面与临时根隔离、源目录绑定、配置 revision、程序指纹、回环限制及实际 PID 所属监听与就绪检查。仅当旧成员身份再核一致、启动就绪且未被取消时，在本宿主私有资料内原子登记必要身份。不得向旧库写 `.flyenv-release`、覆盖配置、复制凭据、改绑到新空库或要求手工导入。扫描、检查及失败不预写旧库接管记录。换包、换库、冲突、占用、残缺、外部非空库、软硬链接或所有权不明保留原拒绝，能预检的失败保留原 PID。已登记旧库重开不依赖未清空的历史日志。
- **权限项补充核准。** 起点 `crates/core/src/user_config/server.rs` 对原目录和文件检查所有者并拒绝组或其他人可写。即使文件是 0644，父目录 0777 仍会触发原配置不可用。初审保留该项，主执行者随后转达用户明确选择“允许，作为原版 Consul 的兼容修复”。仅允许新版在核实当前用户、原版正式路径和受信文件后，把 `server/consul` 本身从精确 0777 调整为 0755。用同一目录句柄核验身份，调整后复核，再走原配置与目录保护。不得递归、改其他权限模式、改文件、扩大至其他目录或模块、自动提权或绕过原保护。路径被替换、文件不可信或校验失败时不得据此放行。已为 0755 时不重复修改。
- **Consul 超龄拒启单独处理。** 主执行者报告 2.0.3 有包含完整 node-id、版本、运行成功和正常关闭的历史会话，随后两次同节点同版本均由 Consul 自身以 server_rejoin_age_max 拒绝。允许以完整成功会话交叉证明历史归属，后续同身份的超龄拒绝不能计为本次运行成功。仍须检查完整节点、匹配主版、启动记录、可信目录和 WAL。若 `server_metadata.json` 存在，须核验其文件安全与有效性。单纯缺失不应取代或否决其他充分证据，悬空链接不能视为缺失。已核对 [HashiCorp 参数文档](https://developer.hashicorp.com/consul/docs/reference/agent/configuration-file/general#server_rejoin_age_max)，默认期限为 168 小时，官方说明由操作者人工移除数据目录中的该文件以恢复。产品不修改此限制、不移除或重写元数据，不掩盖真实拒启。
- **本机一次性授权。** 主执行者另行确认后，用户回复“是本地单机，允许备份移出并验证启动”。仅授权主执行者针对本机单节点 Consul，将 `server_metadata.json` 备份并移出该节点的数据目录，随后验证启动。保留节点 ID、Raft、KV 与配置。授权不扩展到其他节点、其他文件或产品自动绕过 `server_rejoin_age_max`。本审未操作任何用户文件。
- **共享界面采用 REUSE。** `src/components/Conf/index.tsx` 的加载和不可用分支仅有最小高度的 Empty，允许让该分支占满剩余正文，保留错误与重试，固定底栏位置。用户明确要求全局对齐配置页缩略宽度。抽取 `Conf/Overview.tsx` 现有容器及字号算法，去掉 `Log/Overview.tsx` 独立 120/80 点和 96/64 列分支，覆盖普通日志、抽屉和 `src/modules/Setup/EditorSettings.tsx`。日志的换行预览、绘制和点击定位使用一致的有效列数。保留配置折叠、搜索、滚动、键盘、只读状态及个别专用工具已关闭缩略图的选择。

## 增补裁决 · Consul 未就绪时的停止与错误传播

governance_review，实施前 APPROVED，限 `consul.server-lifecycle`。先独立追踪原版启动、停止及 Rust 回收分支，发出建议后核实主执行者选择的 `OwnedService::begin_startup_interrupt(pid)`。沿用本轮原起点与计划，不改变其他服务的策略。

**原版及存量依据。** `fork/module/Consul/index.ts` 调用 `fork/util/ServiceStart.ts`，默认观察 2 秒存活。历史 `86ff55af`、`c1e56ebc` 与固定提交 `scripts/service-start-diagnostics-test.ts` 要求提前退出时保留退出码或信号及本次标准错误，排除旧日志和重复诊断。原版并未在此检查本地 leader。停止经 `fork/module/Base/index.ts` 的 INT 和 Consul 专属 60 秒期限，`shared/ServiceStop.ts` 对原目标重查，失败或残留不清登记。Rust 的 30 秒监听与 leader 就绪要求属于起点保护，继续保留。

**复现和原因。** 主执行者报告隔离的官方 2.0.3 使用 10 天前的元数据时每约 10 秒报告超龄拒绝，无公开 consul.pid。独立发送 SIGINT 的观测中，进程在首条错误约 59.81 秒后退出 1，元数据字节未变。本审未自行运行该实验。核读 `crates/modules/consul/src/service.rs`，原先满 30 秒只报就绪超时。尚无 ready PID 导致 begin_interrupt_stop 返回 false，继而 request_stop 关闭管道。`crates/platform/src/process.rs` 的监护进程由此执行整组回收，Darwin 对只剩僵尸的组再次发信号可能返回 EPERM。外层清理直接传播此错误会盖过启动原因。历史 `7cefcaa7` 的延迟清组专供无启动回执的外部 PID 监督，不能直接套用。

**允许的增量。**

- Consul 对仍属本次启动、尚未发布 PID 的 Unix 子进程显式调用新入口。目标只取私有工作目录中的本次 `launched.pid`，验证 PID 大于 1、不是监护进程且属于未回收的私有组。复用 `OwnedProcess::interrupt_member` 的归属复核，保留控制管道、宿主死亡回收与 WNOWAIT。不得用桌面 PID 文件、进程名或其他实例补选，不能全局忽略 EPERM，也不得调用 ready 来伪造运行态或发布桌面 PID。已就绪停止和 Windows Job 沿用原路径。
- 仍等满既有 30 秒就绪期限。超时保留就绪失败及既有 out、err 句柄中本次偏移之后的有界诊断，包含本次 server_rejoin_age_max 原因。不得靠匹配日志提前宣告失败或重试。清理失败时同时返回启动和回收错误。停止最多等 60 秒。超时仍保留 Stopping、子进程、所属计划和同次启动目标，观察不重发信号。显式再次停止时重验原目标后可再发 INT，不能因没有公开 PID 就改走关管道路径。确认迟到退出或重试回收后清理本次登记。
- 只对本次新建的私有空库持有 ReleaseClaim。旧版存量库不写、不撤 `.flyenv-release`。子进程未回收时不得 relinquish、覆盖 owner、把状态改成已清理或启动旧计划。确认退出后按 `crates/core/src/release_claim/unix.rs` 的原判定，只能撤回仍属本次、内容和身份未改且未产生其他数据的标记。部分库、被替换或链接的标记均保留。撤回失败同样不能覆盖启动原错。取消和代次过期不得触发回滚。

## 待实测与后审

1. 用隔离 HOME 和完整旧版样本，从正式窗口分别启动 R-Nacos 两版本、切换、停止及应用重开，用已有业务值回读验证同一库。Consul 2.0.3 核对原配置文本、节点、KV 与实际目录。分别反测占用、旧日志错配、链接、残缺、替换、异主、跨根、切换失败和清日志后重启。单测 0777 精确修复、其他模式和下级文件权限不变。分别覆盖元数据有效、合法移出后缺失、文件异常和超龄拒启，确认拒启不触发产品自行移除或二次启动。
2. 同尺寸核对 Consul 正常、加载、不可用、重试恢复和无选中版本时底栏位置与禁用状态。用最小及常用窗口、改字号和调整宽度，比较相同容器下配置、etcd 两类日志及另一日志调用者与设置预览。检查超长行、追加、缩略点击和拖动，不以看见侧栏代替宽度与定位验证。
3. 以隔离超龄单节点复现无公开 PID、30 秒就绪超时、保留本次拒绝原因及自有进程回收，核对元数据、节点、WAL、旁进程和监听。用可控子进程另验首次停止超时、轮询无重发、显式重试与迟到退出、假回执或换组、清理真失败时保留双重诊断和原 owner。新空库分别测原样标记、部分数据库及标记替换，旧库始终不写标记。回归正常停止延迟、取消、换版恢复和既有公共停止行为。

本次只做前审，未运行 UI、服务或构建，未修改产品、门禁或原签章。技术与平台验收另记。

## 边界增补前审 · 旧版健康检查、数据完整性和启动登记

2026-12-31，governance_edge_pre，ADAPT，实施前 APPROVED。限 `rnacos.server-lifecycle` 与 `consul.server-lifecycle`。沿用本文冻结的两仓起点、已有变更和授权范围。独立核读原版固定提交及两版上游源码后发出清单，再核对任务起点副本和当前候选实现。以下是本次准入范围与待验反例，不代替后审或平台实测。

### 原版与上游的成功条件

- 原版 `38347f3f` 与 `c39c72d` 的 `src/fork/module/Rnacos/index.ts` 都把 `RNACOS_DATA_DIR` 指向同一 `server/rnacos/data`，通过 `-e` 加载环境文件。固定提交的 `src/fork/util/ServiceStart.ts` 在 1500 毫秒观察期内捕获 spawn 失败或早退，期满后有实际 PID 才返回。原版写 PID 失败仅记日志。原版没有以特定 HTTP 路由作为所有版本的启动条件。按模块历史检索未见 R-Nacos 的 readiness 修复或相应原版脚本断言。
- 主执行者的离线 Linux 记录 `linux/vm1.log` 中，0.7.10 已输出 `rnacos started`，请求 `/nacos/v1/console/health/readiness` 持续返回 404。[0.7.10 路由](https://github.com/nacos-group/r-nacos/blob/v0.7.10/src/web_config.rs) 和 [健康处理](https://github.com/nacos-group/r-nacos/blob/v0.7.10/src/openapi/health.rs) 支持 `GET /health`，仅 HealthManager 成功时返回 200 和 `success`。[0.8.6 路由](https://github.com/nacos-group/r-nacos/blob/v0.8.6/src/web_config.rs) 和 [readiness](https://github.com/nacos-group/r-nacos/blob/v0.8.6/src/openapi/v1/console/mod.rs) 对同一内部状态返回 200 和 `OK`。服务端错误或状态不可用均不能算成功。
- Consul 原版 `src/render/components/Consul/aside.vue` 的历史修复 `292a6cb0` 明确按这次启动的 `version.bin` 取偏好，缺省时用该版本主版。配置与数据目录分开。原版 `src/fork/module/Consul/index.ts` 的 Windows 配置选 BoltDB。固定提交 `scripts/consul-stop-test.ts` 仍要求 Consul 的 60 秒停止期限及超时保留 PID。

### 允许的适配和反向验证

1. **R-Nacos 健康检查。** 起点 `crates/modules/rnacos/src/plan.rs` 对所有版本统一请求 readiness，会将实际健康的 0.7.10 判为启动失败。只允许按已核验的 0.7.10 版本把同一次请求换成对应的健康接口。继续校验监听所属子进程、HTTP 状态与对应正文、实际地址和端口、观察期、超时和取消。0.8.6 沿用现有探测。不得把 404、其他进程的响应或历史输出当成就绪，也不增加第二个请求。用仅回环网卡的来宾系统验证旧版真实监听、配置值、跨版重开及停止，分别反测非成功状态和不匹配的正文。
2. **R-Nacos PID。** 候选 `src/service.rs` 在 `launch` 内先执行 `bind_data`，再向私有 `rnacos.pid` 做不覆盖式写入。启动期间如有人抢占 PID 文件，旧库可能在整次启动失败后已有首次登记。保留 Rust 的私有 PID、进程归属和拒绝覆盖保护。持有本次 owner 并验证就绪后，先完成私有 PID 创建，再登记旧库，最后发布运行态。反测预检后抢占 PID 文件、登记前数据被换、取消和迟到退出。仅回收本次子进程及可以确认仍由本次创建的文件，不能误删同号的外来文件。未成功登记时不因退出时的 checkpoint 授予旧库归属。已登记库的保护和检查点仍按原生命周期执行。
3. **Consul Windows 默认路径。** `user_config::desktop_directory` 用 `ServerPaths::current` 或桌面偏好返回可读路径，`server_directory` 经 `for_service_profile` 取得带 Windows 扩展前缀的路径。候选 `storage.rs::pending` 直接比较会误判。只允许在对应模块比较同一盘符或 UNC 路径的两种表示，后续始终用受信的默认目录做归属检查。不得解析链接来放宽比较，不得把其他映射或其他安装项的目录视作默认。验证普通与扩展路径等价、不同盘符或共享名不等、外部路径仍须选择器授权。Windows 编译检查单独记录。
4. **旧库明显截断。** 在同一文件身份、完整启动记录和仍保留文件头的情况下验证首次接续与已经登记的重开。依据两版上游的 [0.7.10 索引](https://github.com/nacos-group/r-nacos/blob/v0.7.10/src/raft/filestore/raftindex.rs) 与 [0.8.6 索引](https://github.com/nacos-group/r-nacos/blob/v0.8.6/src/raft/filestore/raftindex.rs)，长度不超过 20 字节会触发新索引写入。旧库须在启动前拦截，检查偏移 8 后的长度前缀与实际可读范围。[日志初始化](https://github.com/nacos-group/r-nacos/blob/v0.8.6/src/raft/filestore/raftlog/mod.rs) 使用 32 字节头、4096 数据偏移及初始 1 MiB 文件。反测只剩头的日志段及仍保留伪短长度的索引。Consul 对照 [raft-wal 0.4.2](https://github.com/hashicorp/raft-wal/blob/v0.4.2/segment/format.go) 和 [bbolt 1.4.3](https://github.com/etcd-io/bbolt/blob/v1.4.3/internal/common/meta.go)，覆盖仅剩 32 字节头的段、首帧越界和无法容纳元页或已声明页的文件。按实际页大小判断，保留合法轮换、空库首次启动及 Windows BoltDB 的独立格式。其目的限于防止残缺旧库被初始化。不要引入第三方工具、全库扫描、自动修复或无依据的固定文件大小要求。

本次增补只读源码、历史、起点副本与隔离日志。未自行运行服务、UI 或构建，未读取用户数据，未改产品、旧签章和验收状态。

## 增补前审 · 同一份启动历史的两次读取

2026-12-31，governance_edge_pre，ADAPT，实施前 APPROVED。限定于 `desktop_store::History` 为上述两个服务首次重开旧库提供的历史证据。保持原有门禁起点。

**来源与现象。** 独立复核固定原版 `src/fork/util/ServiceStart.ts` 第 483–533 行及历史 `5d29e88b`、`548e4c52`。原版在 spawn 前以追加方式打开按版本区分的 out 和 error，保留可写的既有日志。历史还单独处理不可写的旧日志，未把文件状态变更时间作为业务身份。主执行者报告本机两个模块首次打开 out 后，文件的 ctime 变化，inode、mtime、权限和日志内容未变。第一次被拒，第二次均可通过。本审未访问本机文件。此现象只说明需要区分状态与证据变动，不推断所有平台打开日志均会改写 ctime。

**对应调用链。** 两个模块的 `storage/original.rs` 在计划准备时读取启动记录，`service.rs` 通过 `document.rs::open_logs` 和 `files::append_log_handle` 打开追加句柄，`before_spawn` 再取历史并和首次快照比较。原候选的相等判定直接使用 `platform/src/version_cache.rs` 的可执行文件 Fingerprint，该类型在 Unix 含 ctime 及纳秒部分。只为这两个读取时点之间的历史等价性调整判定。

- 每次读取继续用原有规则筛选受信根内最新的非空记录。保留模块和版本范围、时间冲突拒绝、单次调用证据、完整行与身份核对。保持单次读取前后的完整 Fingerprint 对比，包括 Unix ctime，验证所读句柄仍指向该路径，候选时间与实际文件相符，并确认已读足预期范围。
- 两次稳定快照比较同一精确路径、设备和文件号或 Windows 卷与文件 ID、长度、完整修改时间、当前受信权限及所有者。保留路径、链接数与平台既有检查。对原本读取的最多 4 MiB 尾部，比较 UTF-8 有损转换及裁去不完整行前的原始字节摘要。仅允许跨快照 ctime 单独变化。摘要仅在内存中用于同次启动，不保存日志内容，不扩大读盘范围。不要改全局 Fingerprint、安装身份、PID 或配置修订语义，也不要以自动重试掩盖首次失败。

**前后反例。** 在隔离夹具中让两次稳定读取之间仅 ctime 改变，确认其他字段一致并证明首次就可接续。再保留 inode 和长度改动证据字节并恢复 mtime，包含有损解码后文本相同的输入。另测同字节同 mtime 换文件、变更到另一合法权限、读取中变化、同时间候选冲突和更新的其他启动记录。后者均不得以本次旧快照登记。实测区分新装、首次重开和已登记后复开，不用第二次启动成功替代首次通过。
