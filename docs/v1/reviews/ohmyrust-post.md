# ohmyrust 存量维护独立后审

post-ohmyrust-independent。复核 b328ff58 至 7aff9358 及本批工作区，原版 c39c72df，macOS arm64。复核 ohmyrust-pre.md 的 29 条已验行为及 ohmyrust-scroll-pre.md 的 10 条共享探针关联记录。本批提交前的实测以父提交和 ohmyrust.md 中九个工作区 SHA-256 为定位依据。我逐一复算相符，另查第一批涉及的 DBGate PID、pgAdmin 临时包路径、共享格式化错误和 Neo4j 类型声明。对照原有清单，旧断言改列表时保留了 check 和 level，原有平台运行记录仍代表历史执行。

oh-checkfinal 的工作区测试编译通过。lib-final 外层八个库共 171 通过、6 忽略，子进程结果未重复计数。a4 为 0 错误、213 警告，状态 warn。静态审计结果不代表全仓质量门禁全部通过。

## 复用冻结索引的三项

核对 3cca3746 中各自索引、断言、引用、提交和证据原字节。六个方向沿用 CLOSED，未宣称重跑这些平台场景。

- caddy.consumers。逐处比对 Caddy 站点文本的换行、反代头、TLS、FastCGI、日志模板和写入顺序。对 String 的格式化改为传播错误。Sites 提前保存同一受管目录的父路径，未改站点 ID、退休日志范围或根目录归属。lib-final 的首站与稳定 ID 用例通过。
- NEO5。process.rs 只移动安全注释，私有组、正 PID 和 getpgid 比较仍相同。ProcessStatus 增加可选 generation 声明，Neo4j 退出事件已有代次判断，执行与存储均未变。平台进程组、无关进程保护测试通过。
- RFS6。composition.rs 的变更只把 DNS 的 hosts/host.json 父目录显式保存为 hosts，RustFS 注册、托盘和组控路径及返回值未变化。沿用冻结的服务与协议观察。

## 本轮真实服务验证

- apache.foreground-service。临时探针仍用原文件名，缺失改为返回 path。apache-oh 中 two_servers 的两套 httpd 分别响应并换代，ordinary_row 的预检失败保留先前服务，启动早退只采本轮诊断并区分 73 和 143。
- mongodb.dbgate。owner 仍由原 OnceLock 持有，写 PID 前仍需私有进程组与认证。mongo-oh 真实认证及查询成功，确认停面板不误停数据库、端口被占拒绝并可复开。D2 的 Node 重选、手选与外部 PID 界面沿用 mongodb-goal 历史记录交叉核查，未重跑该窗口。
- postgresql.pgadmin-companion。检查 owner 初始化、等待代次、目标复核、共享结果和监听归属。空值错误沿原调用链传播，未重新部署或跨实例复用。pg-oh 两例通过，17 和 18 并发打开结果相同，凭据标记保留，SQL 返回 42，停机回收，拒绝非归属监听。

## 工具分发与未变化的消费者

独立执行 python3 -B tests/verify-ohmyrust-tools.py，13 条全数匹配。tools/lib.rs 对旧对象先筛选再以对象兜底，只有 set_custom 的取值改为传播错误，操作表不变。下列每项的其他实现与 b328ff58 逐字节一致。结合对应旧窗口记录和本轮库测试，未重新执行下列十三条的 UI。

- tool.FileInfo.FI01 至 FI05。逐项核对目录与收藏入口、选择与取消、属性及缺失文件清旧、五种摘要与跨块源文件不变、滚动与快速换项。旧证据含 262400 字节和 128 MiB 反例。新库测试覆盖已选文件身份、过期、取消、关闭及收藏冲突。
- tool.SSLMake.SSL3 与 SSL4。核对九文件签发、证书匹配、跨目录复用及无效目录失败。原面板实测与本轮拒绝不安全输入、保护已有文件和失败恢复测试相符。
- tool.SystemEnv.ENV01 至 ENV06。核对入口及收藏、候选路径顺序、定位与编辑、查找替换和取消、确认写入及重开、系统只读与文件格式。旧 Finder 和输入实测由原记录界定。本轮五项库测试覆盖七个用户与两个系统路径、拒绝替换或链接及格式和权限保留。

## 本轮工具实窗

- tool.rsa-key-generator.R1 至 R6。对照 PEM 起始标签改写，按字节仍是原标签且从首位判断。R1 目录、收藏、搜索重开使用同一工具。R2 从 2048 步进至 2056，513 被拒后 1024 恢复。R3 刷新双清空与新配对输出。R4 边界、取消、替换与过期结果由库测试核验，合并时序沿用未改入口。R5.1 公钥和 R5.2 私钥各自匹配，剪贴板已恢复。R6.1 的 800 窗同一列，R6.2 的 1280 窗同一行。后审发现初稿两组证据方向颠倒，已复核更正后的清单和实测。
- ENC-01 和 ENC-02。enc-oh 两段实窗通过。目录进入、返回首页重开仍定位两侧输入。800 纵排，1280 与 1519 横排，清空一侧密钥保留另一侧。未改变运行时算法或注册。
- image-compress.batch。image-oh2 在隔离根生成两份 32×16 输出，原 64×32 文件保留，坏项单独失败。库测试另验覆盖模式备份字节。面板驱动改为按钮派发后等待系统面板，未撤销输出断言。
- tools.json-converter。json-oh2 的 800 实窗前段验证排序、格式化、压缩、双标签切回和取消后第二标签仍显示原文。改动仅涉及公共分发的无关对象检查。空文件导入后显示 Parse failed，关闭第二标签后第一标签原文仍在。另存面板确认后等待 Saved 提示 16 秒未命中，json-oh3 在确认前监听已捕获 Saved，导出内容为 Manually edited output。后续 Finder 定位验证 30 秒超时，未执行分栏重开断言。本次签署限上述双向观察。

## 共享滚动条探针关联的十项

两份回执均只改 ConfigScrollbar 的五文件组合摘要。复算所有探针摘要和退出码一致。scroll-neo4j 和 scroll-rustfs 均在实窗通过，短页、滚动和返回时滑块距底均为 100 pt。另十项全部实现与起点一致，逐项检查下列旧证据的适用性，沿用 CLOSED，未重跑各自的业务流程。

- NEO1 ui.frame NEO1.ui.frame 和 ui.controls NEO1.ui.controls。窗口与侧栏切换、横滚后 Java 展开及取消不经过改动处。
- NEO2 versions.catalog NEO2.versions.catalog 和 cache.restart NEO2.cache.restart。74 项降序目录、跨进程重探失败项和替换项逻辑保持。
- NEO3 dependency.cold NEO3.dependency.cold 和 wire.contract NEO3.wire.contract。冷启选择 Java 21、拒绝未知 bin 和额外端口的代码未改。
- NEO4 config.persist NEO4.config.persist 和 files.collision NEO4.files.collision。双安装配置及取消覆盖保护与滚动条测量无关。
- NEO6 service.consumers NEO6.service.consumers 和 versions.change NEO6.versions.change。组启动、托盘停止和卸载保留图数据的边界相同。
- RFS1 ui.frame RFS.ui.frame 和 ui.controls RFS.ui.controls。Common 的列数和固定操作列随窗宽的表现沿用原实测。
- RFS2 versions.change RFS.versions.change 和 cache.restart RFS.cache.restart。1.0.7 的下载及删除确认、仅重探已替换版本不受影响。
- RFS3 files.write RFS.files.write 和 files.collision RFS.files.collision。沿用导入另存字节比对、取消覆盖和受管文件拒绝。
- RFS4 panels.native RFS.panels.native 和 core.failure RFS.core.failure。取消后选择卷、拒绝被替换的 inode 均沿用原目录身份逻辑。
- RFS5 service.direct RFS.service.direct 和 config.effective RFS.config.effective。沿用双端口和认证检查，无效配置切换保留原监听。

## 本轮核对的行为 ID

- tool.FileInfo.FI01、tool.FileInfo.FI02、tool.FileInfo.FI03、tool.FileInfo.FI04、tool.FileInfo.FI05
- tool.SSLMake.SSL3、tool.SSLMake.SSL4
- tool.SystemEnv.ENV01、tool.SystemEnv.ENV02、tool.SystemEnv.ENV03、tool.SystemEnv.ENV04、tool.SystemEnv.ENV05、tool.SystemEnv.ENV06
- tool.rsa-key-generator.R1、tool.rsa-key-generator.R2、tool.rsa-key-generator.R3、tool.rsa-key-generator.R4、tool.rsa-key-generator.R5、tool.rsa-key-generator.R6

## 冻结验收索引逐项影响

core.scope CAD.core.scope 保留同一受管根。改名仍按站点 ID 归属，退休清理未扩大。
service.consumers CAD.service.consumers 配置生成原文不变，既有首站、冲突、组和托盘证据仍适用。
core.scope RFS.core.scope DNS 的路径拆分不影响 RustFS 专有静态包、共享配置与双日志。
service.consumers RFS.service.consumers 未调整服务选择和所有权，原组控及 MCP 重启边界仍适用。
wire.contract RFS.wire.contract 注册和参数解析未改，保留冻结期真实路径及伪参数拒绝样本。
core.failure NEO5.core.failure 类型声明不影响占用端口后的失败和释放重试。
service.direct NEO5.service.direct 进程组检查代码相同，JVM 与双端口的身份判断未变。
service.transition NEO5.service.transition 已有代次去重逻辑不变，未新增切页或退出事件。
database.empty NEO5.database.empty 未改新根口令配置、启动和首次写入路径。
database.existing NEO5.database.existing 离线副本及查询路径不使用变更的类型声明。
database.guard NEO5.database.guard 缺失、替换、符号链接拒绝逻辑未变，保留旧摘要观察。
tasks.owner NEO5.tasks.owner 进程私有组归属判断及 staging 回收路径不变。

### 沿用 neo4j-post.md 的逐项结论及排除原因

下列原审记录与冻结验收索引逐项对照。此处保留其历史实测范围，未将共享探针复测扩大到其他入口。

core.entry NEO1.core.entry 默认选择先于任何行操作。
core.scope NEO1.core.scope 注册和跨桥类型不变，其他行保留原内容。
ui.frame NEO1.ui.frame 固定列不挡启动，横滚后弹出层保持完整。
ui.controls NEO1.ui.controls 实机命中而非只测布局，缺依赖按进程隔离。
ui.extras NEO1.ui.extras 不支持行保留警示，拒绝为不可验证程序配置命令。
files.write NEO4.files.write 异目录实测，同一目标重写和受管别名拒绝由 config_exchange 覆盖。
files.collision NEO4.files.collision 系统覆盖决策和受保护路径各有反例。
panels.native NEO4.panels.native 原空目标在配置定位失败，明确传 config 后通过。
service.consumers NEO6.service.consumers 双安装另验启动组版本不改偏好，原版无该模块 MCP。
messages.error NEO1.messages.error 独立消息与旧通知负断言同时成立。
messages.lifetime NEO1.messages.lifetime 同代消费一次，未专门强制组轮询抢先。
installations.first NEO2.installations.first 不靠点击补选，首屏证据与双安装分列。
installations.coexist NEO2.installations.coexist 真实双路径与非零探测夹具等级分开。
installations.path NEO2.installations.path 私有 profile 和真实命令，不改用户 shell。
installations.rows NEO2.installations.rows 八列、越界悬停和命令对象一起复核。
versions.catalog NEO2.versions.catalog 长列表末行另有受控数据，非目录截图代替下载。
versions.change NEO6.versions.change 删除范围与进程回收路径未改，新版另验安装和撤销删除。
static.initial NEO2.static.initial 无总量时不假定完成。
static.partial NEO2.static.partial 部分进度与完成回执分开判定。
static.cancel NEO2.static.cancel 取消走真实传输，坏摘要拒绝另有核心反例。
dependency.cold NEO3.dependency.cold 拒绝同路径换主版本，原版 21 和 25 手选另有实机图。
config.persist NEO4.config.persist 显式目标默认值和 Finder 路由一致。
config.effective NEO4.config.effective 配置重启策略三项与真实连接互补。
logs.rotate NEO4.logs.rotate 轮转锁、硬链接和公共 LogReader 另验。
tasks.partial NEO2.tasks.partial 控制器夹具与真实发布回执分别记录。
cache.restart NEO2.cache.restart 冷暖命中、未变对照与非零退出均可辨认。
wire.contract NEO3.wire.contract 标准、旧请求与专属操作分验，未改 schema。

tool N/A 数据库服务由侧栏进入，不在工具箱注册。
interaction N/A 没有工具结果二级编辑，配置、日志和版本交互分别验收。
dynamic N/A 固定服务表和虚拟版本列表，不生成按内容高度展开的结果表单。
batch N/A 仅单文件配置和单版本操作，不接收多输入转换。
packages N/A 原版只有 Static，外部安装只发现，不提供包管理器安装。
upgrade N/A 没有 Homebrew 升级预览或 revision 操作。
sql N/A 原版连接图数据库通过 Browser 与 Bolt，不管理 SQL 连接或还原向导。
project N/A 没有项目目录或项目运行时选择入口。
drawer N/A 原版无独立连接抽屉，详情与菜单纳入服务表验收。
terminal N/A 无 Neo4j 专属交互式终端会话，PATH 与别名另验。

### 沿用 rustfs-post.md 的逐项结论及排除原因

下列原审记录与冻结验收索引逐项对照。此处保留其历史实测范围，未将共享探针复测扩大到其他入口。

core.entry RFS.core.entry 空根只预置两行目录，直接进入 Static。失效偏好首开自动选中 1.0.7，未点行即持久化并显示默认 data。
core.failure RFS.core.failure a666d213 前重开会跟随替换软链。storage 回归现拒绝跳转、同名新 inode、第二安装目录、probe 与被替换的 bin，拒绝时原设置字节不变，重新选择可用。
ui.frame RFS.ui.frame Common 同一 CONFIG 输入，中文暗色 800 与 1440、英文浅色 1200 整窗分别 2、4、3 列。另测窄窗详情往返、1440 折叠还原。
ui.controls RFS.ui.controls 窄窗横滚后 alias 位移超过 20 点，操作与控制列位移均小于 2 点。选中行可见完整 RustFS 宽字标。Common 的 20 个复选框各出现一次。
ui.extras RFS.ui.extras 五页顺序为服务、版本管理、配置文件、日志、错误日志。版本页只显示 Static，行菜单 PATH 在 Alias 上方，配置页无恢复默认。
files.write RFS.files.write 真实导入含 ap-south-1 的草稿并另存 rustfs-custom.conf，读回等于导入字节，原配置在显式保存前不变。document 另验同目录及跨目录导出。
files.collision RFS.files.collision 同名覆盖先取消保留 protected，确认替换后仅目标更新。后端拒绝受管配置、软链、目录与缺父目录，失败未遗留暂存。
panels.native RFS.panels.native 选择数据卷连续取消两次后确认，落盘 dev/inode 与所选一致，81311 在该卷运行。配置打开和另存各两次取消，再次打开核对目录。Finder 核验选中配置与日志。
service.direct RFS.service.direct 失效偏好首开直接点行启动，PID 79009 独占 52087、52088，server . 的 cwd 为默认卷，健康、认证 S3 与 Console 可用，停机后两端口关闭。
service.transition RFS.service.transition 核实 launched.pid 和命令后暂停子进程两秒，启动按钮禁用。运行中错误配置保留 82222 与预览版选择，修正后直接切换 82294。
messages.error RFS.messages.error API 被占两次均收到一条顶部错误消息，含实际端口，y=16，首次水平中心约 600，旧通知关闭按钮为零。
messages.lifetime RFS.messages.lifetime 首次手关，再次等 6.5 秒自动消失。SIGTERM 结束 79647，手关退出消息后轮询 3 秒无重弹，再次启动得到 79907。
installations.first RFS.installations.first 两版空选择未点行自动落盘 preview.1；同根两版有效偏好保持稳定版；单版失效偏好回落稳定版；空根首开版本页。
installations.coexist RFS.installations.coexist 实际两版按 1.1.0-preview.1、1.0.7 降序共存，先后核验 PID 76489、76543 和相同 S3 标记。invalid 实窗中 exit 41 行保留红色路径且没有启动按钮，正常行仍可用。非零退出、伪首行和畸形版本由 releases 单测拒绝。
installations.path RFS.installations.path 私有 profiles 下 zsh -lic 首命中稳定版，env/rustfs 软链、rfslocal 别名文件与实际 --version 相符。实窗未向 PATH 注入 RustFS。
installations.rows RFS.installations.rows 真实行悬停编辑 Local 并按回车写入，菜单进入别名编辑并保存。ServiceTable、InstalledRows、InstalledAlias 对照固定列、坏行与操作对象。
versions.catalog RFS.versions.catalog 双行 Static 显示完整 preview.1；MCP list_online_versions 安装后重读 installed=true。公共 StaticVersions 区别空目录与刷新失败，排序单测覆盖复合后缀。
versions.change RFS.versions.change 无归档缓存下载官方 1.0.7，收据 SHA-256 为 4b8c7cf0…0813f。删除返回再取消仍有收据，确认 Force Delete 后目录消失。
static.initial RFS.static.initial 实窗 starting 显示下载中 0 B，2× 图 y=587 的轨道无蓝色填充；未知总量已收字节另由 StaticVersions 受控样本覆盖。
static.partial RFS.static.partial 实网 receiving 显示 3%，y=587 像素行蓝色连续 11 px，含两端轨道 412 px；完成帧 installed 为绿色勾选和卸载。
static.cancel RFS.static.cancel 切服务再返回取消，未发布目录，重试冷装成功。坏 ZIP 摘要不符后丢弃，重取时取消不改相邻缓存。
config.persist RFS.config.persist document 实测空种子无组及其他用户权限，外改 CRLF 拒绝旧 revision，重读不改 inode，只读失败保留原文，恢复写权限后保留 CRLF 和等号。
config.effective RFS.config.effective 运行时将 RUSTFS_ADDRESS 改为 bad:port，切换失败原进程继续监听。还原后切换，实际 52346、52347 与认证读取均成功。
logs.rotate RFS.logs.rotate 旧文件改名再生成含“日志”的新文件，刷新后取消清空保持内容，确认后新文件零字节、旧文件不变，Finder 选中 rustfs-1.0.7-start-out.log。
tasks.owner RFS.tasks.owner Packages 持有下载，重复安装被拒，跨页可取消。控制器卸载重挂与取消合并由 StaticController 覆盖；switch 宿主退出后 51780 与 51781 均无监听。
tasks.partial RFS.tasks.partial StaticController 夹具区分发布成功后刷新不全和安装失败；实机 MCP 拒绝缺少短语的卸载，服务仍运行，确认后回收且卷和配置保留。
cache.restart RFS.cache.restart 独立子进程三次均枚举两个测试版本，累计 --version 执行数依次 [1,1]、[1,1]、[2,1]，仅替换的预览版重探。

tool N/A Rustfs/Module.ts 注册对象存储服务，没有工具箱卡片。
interaction N/A Common 为配置字段与选择器，原版没有可继续编辑的转换结果，字段联动归配置断言。
dynamic N/A 原版无转换输出撑开和重置占位的工作流，卡片布局按整窗核对。
batch N/A Static 每次只处理一个版本，配置每次一份，无多输入批处理。
database N/A 原版为 S3 单卷对象服务，没有数据库接管向导，空卷及既有对象保护由卷与服务断言核验。
packages N/A Index.vue 仅 Static，已装扫描可发现系统二进制，未提供包管理安装入口。
upgrade N/A 原版没有 Homebrew 升级预览和执行入口。
sql N/A 无 SQL 连接档案和数据库备份恢复功能。
project N/A 不注册项目目录和项目解释器。
dependency N/A 配置内可选凭据与 KMS 路径不构成独立模块依赖选择页。
drawer N/A Console 由系统浏览器打开，没有应用内抽屉。
terminal N/A fork 启动后台服务，原版没有交互终端会话。

## cf94fedd 之后的维护复核

核对旧实测所列两个 owner 文件与 cf94fedd 提交的字节一致。此次 DBGate 和 pgAdmin 直接返回同一个 ok_or_else 的 Result，保留 OnceLock、错误码和诊断文字。未改目标校验、面板归属、认证、回收或等待顺序。新版 SHA-256 如下。

- af2f1c8de158425c674b81464fe76fabd5b1a2185356979e6406bd360ae9a15a crates/modules/mongodb/src/dbgate/mod.rs
- 8ba43dd82ce9ff3324eb6b8ddd4b7b618402e34607afcfeb3d9e90bf9f6db38f crates/modules/postgresql/src/pgadmin/mod.rs

DNS、FTP、HTTP Serve、MCP、n8n 五模块六文件中九处发送在接收端关闭时原本就返回单元值。改用 unwrap_or(()) 后通知次数、先后顺序及工作线程返回值不变。args.rs 仅对五种工具的长度断言换行。cleanup-check 外层共 53 项通过、5 项忽略。json-oh4 新增一次独立补验，已通过可编辑导出、Finder 定位、保存 720 pt 分栏并重开恢复。保留上文旧轮超时记录。

mongo-new 的真实 MongoDB 端口 52315，DBGate 3001，认证后查到测试库并停止。pg-new 两项通过，拒绝外部监听，两个实例端口 52671、52737 分别注册，pgAdmin 5051 两次完成回收。last-clippy 返回 0，architecture-final 通过。FTP 的额外缩进用 git diff -w 复核，除四处通知外无执行变化。

PARITY tool.EncryptDecryptText ENC-01 post-ohmyrust-independent APPROVED a05383223a503c73d2a75b2e17befc726a9790f2e5a58d629632f7150524c856

PARITY tool.EncryptDecryptText ENC-02 post-ohmyrust-independent APPROVED 95481e169d290440f907b42d8e22ef70fa60de6fb67696b3006054803005cf54

PARITY module.neo4j NEO5 post-ohmyrust-independent APPROVED 249e315bb6212cac29cc004662017f53590a4272dfebe836b02ae4acc876fe4f

PARITY module.rustfs RFS6 post-ohmyrust-independent APPROVED d3a69b489bd2656cd4b74fbcebdeebdab5f9776d70980b521cade364c879f7cb

PARITY module.apache apache.foreground-service post-ohmyrust-independent APPROVED df350d7d5fda416093f45a84f6233e804c67ff1481eaef792080aa69ec9e8b4a

PARITY module.caddy caddy.consumers post-hosts-consumer-independent APPROVED 34d97e84695f98bd7f6dcab354601393cd7e7486cf840d9c78133672ae4c71a2

PARITY tool.ImageCompress image-compress.batch post-ohmyrust-independent APPROVED 8a0c1cd24e054941e9201051bd5dbbdf77decba056a7bb68b10c5ce177369a8a

PARITY module.mongodb mongodb.dbgate post-ohmyrust-independent APPROVED b5b08d8b63c86609c44ac1c4ee81526c5b1656ac982117bcc82a435f1e4d4f14

PARITY module.postgresql postgresql.pgadmin-companion post-ohmyrust-independent APPROVED a5dc0c0dd55249fb54f9c45e7d6f507e6ad62c165e7f7140d0f551c52142dc5d

PARITY tool.FileInfo tool.FileInfo.FI01 post-ohmyrust-independent APPROVED 492defaa631cdf38527b5175b364e46407c34772effd66aae65d5273fab74dc4

PARITY tool.FileInfo tool.FileInfo.FI02 post-ohmyrust-independent APPROVED 43ee5cf7426b46e6fb185c9a8bcd5348f5c4ed1b05800dc3fa3ef05d9b96e1ac

PARITY tool.FileInfo tool.FileInfo.FI03 post-ohmyrust-independent APPROVED 69a912b023e5c45f94017b70f8493fc2e517a29749bf3cad340d7bb8f1aeb9d0

PARITY tool.FileInfo tool.FileInfo.FI04 post-ohmyrust-independent APPROVED a4dfe66f353ea4ec2782628fb353dd70ad863692af1c06ff599184e7b1606c21

PARITY tool.FileInfo tool.FileInfo.FI05 post-ohmyrust-independent APPROVED 222cbfb54aaa70e1604babfcaf905c45aee11d76db7d65534c8164eec9acf4ef

PARITY tool.SSLMake tool.SSLMake.SSL3 post-ohmyrust-independent APPROVED 57abb65a811a0e74953acb84f4da4abb6da9d52dfa70646256d957e3cd505c0e

PARITY tool.SSLMake tool.SSLMake.SSL4 post-ohmyrust-independent APPROVED 134aa051e912edd22cd8349179a53c36df9247d3b61c33ec9aa89d3fd54b713c

PARITY tool.SystemEnv tool.SystemEnv.ENV01 post-ohmyrust-independent APPROVED bdced3301c2d96e395f51e20acce086883c33d10bdd1020378aa981699748a22

PARITY tool.SystemEnv tool.SystemEnv.ENV02 post-ohmyrust-independent APPROVED 79f763c40cef95e6d23a14c673562d2c82e6911f3ad0010534b820468a2fc956

PARITY tool.SystemEnv tool.SystemEnv.ENV03 post-ohmyrust-independent APPROVED 85829f0ea74ba3e20a6d8dd52f4c85a2199f3744dafee1802abc7fb910a678c7

PARITY tool.SystemEnv tool.SystemEnv.ENV04 post-ohmyrust-independent APPROVED ffa80a0379b7a8899cec0ac4ff803876540e86dcb74c52af6473117403373218

PARITY tool.SystemEnv tool.SystemEnv.ENV05 post-ohmyrust-independent APPROVED be68c8e01f5935cdec5d6f6a1803a226e660e7d335e238cb7200dabef19483d9

PARITY tool.SystemEnv tool.SystemEnv.ENV06 post-ohmyrust-independent APPROVED a2c44860101916398475a79f7c25d9529aac03c0b87e23ab67c570a7dcaebadb

PARITY tool.rsa-key-generator tool.rsa-key-generator.R1 post-ohmyrust-independent APPROVED 37ceb61029860530e729a6819f68c59cbeb3f6bf119df39ea49a4478c160928c

PARITY tool.rsa-key-generator tool.rsa-key-generator.R2 post-ohmyrust-independent APPROVED 448bf0e359d4f0ec9310304644b5140a7fc5cc85c679e990bc1cbadff82539d8

PARITY tool.rsa-key-generator tool.rsa-key-generator.R3 post-ohmyrust-independent APPROVED c02a060cadb5a98692a5b6f5b1278a92ff5eb4b835f0c73e1b8de4f89a88272b

PARITY tool.rsa-key-generator tool.rsa-key-generator.R4 post-ohmyrust-independent APPROVED 20928bbf436595d3e425f33001c3b1e48109bd0fb37d3f66be241dbbdf359b38

PARITY tool.rsa-key-generator tool.rsa-key-generator.R5 post-ohmyrust-independent APPROVED 241d83ff4a330b731cc2f1ba4709d07f2e05c96421bc20402a1b6b4246b3bca2

PARITY tool.rsa-key-generator tool.rsa-key-generator.R6 post-ohmyrust-independent APPROVED 31fe182ff78ed6005c56395041f16b529281b3650d5368a2a17d7ea77a709883

历史摘要保留于此，原审查归 post-ohmyrust-independent。

`PARITY tool.JsonParse tools.json-converter post-ohmyrust-independent APPROVED 20e93bdcaa73d872dc94d1d1967006fe1a890ea447224a5165dd7a1888f3ae49`

PARITY module.neo4j NEO1 post-ohmyrust-independent APPROVED 20cf7892d9a2c632d3ff12cc28b30b595455d282006da9083c5e2e87e919d55e

PARITY module.neo4j NEO2 post-ohmyrust-independent APPROVED a9b6271f6876fd8e788f87cc755d7a8e63d6b3f4a92ae5675eec6783f2f334b1

PARITY module.neo4j NEO3 post-ohmyrust-independent APPROVED ece3a11c92bed7dc1ab170acb05698004568af0c068a3cd715b0db2c9118f180

PARITY module.neo4j NEO4 post-ohmyrust-independent APPROVED 62e833467d72a8254d97b1d58af0ff24afb06cc321cba840a7d3c064780c449d

PARITY module.neo4j NEO6 post-ohmyrust-independent APPROVED 8897f9b3445cf5e2dd54468fee3fce3ef6633da2f60ed126740300fdaa87441e

PARITY module.rustfs RFS1 post-ohmyrust-independent APPROVED b6cd8bbc39d5b6e0570504cc88f6919a9a20cb5fee1c4d84c492bc9861974763

PARITY module.rustfs RFS2 post-ohmyrust-independent APPROVED 51ae4bb74b9eedc45a256334c88ebd50dd9eee28dc9c2ee5e574aaf817f4b3ac

PARITY module.rustfs RFS3 post-ohmyrust-independent APPROVED a92048266e024a1be39cebd7ff2529806313f40d6f38442a10e04784f1536d72

PARITY module.rustfs RFS4 post-ohmyrust-independent APPROVED aacc04ca648f8b94a34d3e8b07a3394500c2b993382449a2430402f504b96c9b

PARITY module.rustfs RFS5 post-ohmyrust-independent APPROVED 7b10f209bd97f14770f68a34598cdaebace61ad2b576eaa6aac9abaa9d5a9906

## 9b6fae8d · 原版静态安装复核

post-ohmyrust-independent 复核 Caddy、ClickHouse、Mailpit、MinIO、Neo4j、Nginx、RustFS 七份探针。9b6fae8d 更新 StaticVersions 对外部安装的断言，要求不再显示 Unmanaged，且卸载按钮禁用。逐份对照 mprobe 日志，两例均成功。回执仅更新该探针摘要，独立重算一致。caddy.consumers、NEO1–6、RFS1–6 原业务实现与证据不变，复签仅覆盖共享探针变化。原版目录例外由对应模块声明，未放宽这三个模块的删除权限。未据此认定重新运行其完整工作流。

## FrankenPHP 共享实现增量复核

7315700b 至 a826c4f0 的[独立影响审查](frankenphp-service-post.md)由 `/root/post` 完成。仅更新该表列明的既有行为摘要，保留原审查角色和证据。没有对这些目标重新迁移或扩大验收范围。

公共工具条变更与摘要复核见 [独立增量后审](file-tools-post.md)（/root/post）。

## Tomcat 共享文件 L1 影响复核 · 2026-12-24

本次复核由 /root/post（tomcat-independent-post）独立完成。PARITY 行中的原 reviewer 标识保留历史归属，本次增量结论由本段复核人负责。按[复核范围](tomcat-post.md)仅更新下列既有行为的摘要，未扩大原验收。

- caddy.consumers。adb6b1d7、e857368d。Hosts 初始仍为 PHP。核对 save、firstCaddySite 的原有条件、Sites 整表唯一 ID 及日志清理分支。新站点通过独立操作和 type 过滤，未替换 Caddy 实例或改名与清理逻辑。uisite 的 PHP 切回、添加后取消和原表不变已通过，未重跑旧首站及组控。

- postgresql.pgadmin-companion。7aff9358。新增共享站点存储与许可引用只交给 Tomcat。pgAdmin 的 Python 选择、凭据保留、任务复用及监听归属检查未动。

- RFS6。fcbf11b2。RustFS 注册、指定版本组控、托盘、MCP 及拒绝伪造写入的专属参数解码均未调整。旧协议方法数仅对应原实测版本。

- image-compress.batch。7aff9358。Rust 组合根对 Tomcat 的注入不进入压缩工具的授权与目录处理。缩图、坏项隔离和覆盖备份的原断言有效。

### caddy.consumers · Tomcat 站点保存后的 Hosts 预览

2026-12-24，/root/post（tomcat-independent-post）独立复核 12839597 后的共享文件差异。原 reviewer 字段保留历史归属，本次影响判断由本段复核人负责。仅 src/modules/Hosts/Module.tsx 触及本项摘要，替回起点字节可重现旧摘要。新增 preview 只传给 Tomcat 分支，SystemHosts 的可选回调只对该分支启用。PHP 初始选择、保存条件、首站启动和 Caddy 实例未变。uisite7 的五段实窗通过，含从 Tomcat 切回 PHP 打开并取消新增后站点记录不变。复核 adb6b1d7、e857368d 的引用与原文，保留首站 HTTP、组控和按 ID 隔离日志结论。本轮未重跑 Caddy 或写入系统 hosts。

## Tomcat 面板注册的 L2 增量复核

/root/post 对 tools.json-converter 的本次影响复核为 APPROVED。逐份比较 75bc79e8 的登记实现，只有 ext/flyenv-native/src/lib.rs 添加 mod tomcat 及同宿主 TomcatPanel 注册。原 FlyEnv 的 import_json_converter、export_json_converter 与 7aff9358 的方法体相同，JsonConverter.tsx 的调用和按标签保存草稿逻辑未变。沿用[既有双向观察](../evidence/macos/ohmyrust.md)中 800 窗口排序、格式化、压缩、标签切换、取消后两份草稿保留。本轮未重跑 JsonParse，不扩大到原 Finder 超时和分栏重开。原 post-ohmyrust-independent 仅负责历史审查。

PARITY tool.JsonParse tools.json-converter /root/post APPROVED 59f53e60857947191711d4c21a402088b5c4895b12dc317d7d4062f1ff2eb602


### caddy.consumers · 站点与常驻 Helper 接入后的增量复核

2026-12-26，/root/review（post-hosts-consumer-independent）仅批准 793c0b0c 至 0f5c09f9 对本项的影响。按提交内六份实现重算摘要，工作区另有 Hosts 加载态改动，不计入提交。原审查人仅负责历史结论。

- CAD.service.consumers。新增无 PHP 确认、许可及域名同步状态，首站仍在保存成功后按新增、列表单项、无应用错误及有效 Caddy 端口触发。组合根仍检查可见性、已加载服务状态、完整列表和修订，实例经 firstSiteReady 与原组控启动。核查 verify-caddy-first-site.py 和 /tmp/fe-first-caddy，2.11.2 实例 PID 87950 在 63268 返回 HTTP 200 及预期正文。首次冲突运行因 rebuilt App.tsx 作废。/tmp/fe-caddy-frozen 重测 63379 冲突保留站点，释放后编辑未启动。/tmp/fe-caddy-tls9 的两组 Caddy 与 FrankenPHP HTTPS 实测通过。
- CAD.core.scope。原版 Caddy/Host.ts 按 ID 保持改名稳定。Rust store.rs 添加授权和域名查询，未改 ID 分配及退休日志分支，caddy.rs、retired_logs.rs 和 Caddy 服务实现未变。核对 [旧证据](../evidence/macos/caddy-delta.md) 两条引文和冻结索引，沿用 e857368d 的日志隔离及 adb6b1d7 的其他服务消费者证据。本轮未重跑组控、托盘、MCP 或日志清理，不据此关闭站点模块。
